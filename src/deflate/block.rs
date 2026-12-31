//! From matches to compressed blocks: what the match finders of all levels hand over, and what becomes of it.
//!
//! A match finder goes through the input from start to end. Whenever it has the matches of a piece, about 16 KB, it calls
//! [`Stream::add`] with the end of this piece and with the list of its [`Matches`]. All other bytes of the piece are
//! literals, which are read from the input, so a match finder never has to touch them.
//!
//! The matches become tokens right away, and those get counted. A block consists of one or more pieces: neighbors are
//! joined as long as that makes the output smaller, which can be told well enough from their counts.
use super::NoSpace;
use super::bits::BitWriter;
use super::codes::{LITLEN, code_mut, known};
use super::counts::*;
use super::header::Header;
use super::table::{self, Constants, Table};
use super::tables::{EXTRA, PRECODE_PLACE, SYMBOLS, length_slot};
use super::tokens::*;
use super::write::write;
#[cfg(test)]
use super::{Parts, table::CONSTANTS};
use crate::common::*;
use crate::cpu::hidden;
#[cfg(test)]
use crate::mem::{Junk, Reused, spoil};
use crate::mem::{Plain, keep, seen_as};

zeroable! {
    /// The matches of one piece of the input, in its order, which don't overlap. The match finder fills them in, in its own memory.
    ///
    /// Match i says that the bytes from `base + start[i]` to `base + end[i]` are the same as those that begin `offset[i]`
    /// bytes earlier, which can be 1 to 32768. That it's true is up to the match finder. If it isn't, then the output is wrong, but
    /// nothing else happens. A match has at least 3 bytes but can be as long as the piece: it gets split here.
    ///
    /// The three lists are apart, because that suits SIMD on both sides: `vpcompressd` can write 16 entries at a time,
    /// which needs some room behind the last one. In return, the encoder may read there, too, so the lists have to be
    /// [`SLACK`](Matches::SLACK) longer than the entries in use. What is in there doesn't matter.
    #[repr(C)]
    #[derive(Clone, Copy)]
    pub(crate) struct Matches<T: ?Sized = [u32]> {
        /// Where in the input position 0 is. It can be before the piece, which saves match finders a subtraction.
        pub(crate) base: usize,
        /// The number of the last one. The first one has number 1: entry 0 is for the match finder, and the encoder doesn't look at it.
        pub(crate) count: usize,
        /// Starts, ends and offsets, one list after the other: see [`parts`](Matches::parts). So the encoder needs only one reference
        /// for all of it, whatever size a match finder's lists have.
        pub(crate) lists: T,
    }
}

impl<const ALL: usize> Matches<[u32; ALL]> {
    /// Where they start, where they end, and their offsets
    #[inline(always)]
    pub(crate) fn parts<const ROOM: usize>(&mut self) -> [&mut [u32; ROOM]; 3] {
        const { assert!(ALL == 3 * ROOM) };
        let [start, end, offset] = self.lists.as_chunks_mut().0 else { unreachable!() };
        [start, end, offset]
    }
}

impl Matches {
    pub(crate) const SLACK: usize = BATCH;

    /// Where one starts and ends, and its offset
    pub(super) fn get(&self, i: usize) -> [usize; 3] {
        [0, 1, 2].map(|k| self.lists[k * (self.lists.len() / 3) + i] as usize)
    }

    /// Whether they are in their order, inside of this piece, and true, and none leads to a place in front of the stream. This is for
    /// debug assertions.
    pub(super) fn are_right(&self, input: &[u8], [mut at, end]: [usize; 2]) -> bool {
        (1..=self.count).all(|i| {
            let [from, to, offset] = self.get(i);
            let (from, to) = (self.base + from, self.base + to);
            let fits =
                at <= from && from + MIN_MATCH <= to && to <= end && (1..=from.min(WINDOW_SIZE)).contains(&offset);
            at = to;
            fits && input[from..to] == input[from - offset..to - offset]
        })
    }
}

/// One more than the pieces that wait at most until it's decided which of them become a block together
const PIECES: usize = 16;

zeroable! {
    /// What a segment with more than [`small::MOST`](super::small::MOST) new bytes needs. If there is a [`First`](super::small::First)
    /// already, then `work` stays there, because a stream goes on with what is in it.
    #[repr(C)]
    pub(crate) struct Large {
        pub(super) work: Work,
        _line: [u8; size_of::<Work>().next_multiple_of(64) - size_of::<Work>()],
        /// The tokens of all pieces that wait. They begin where a line of the cache does, for the vectors in front of them.
        pub(super) list: List<[[u8; 4]; CAPACITY + VIEW]>,
    }
}
zeroable! {
    /// What a stream is working on
    #[repr(C)]
    pub(crate) struct Work {
        blocks: Blocks,
        header: Header,
        /// The latest symbols, for the levels that want to know what they cost. Behind them is how many bytes they are from.
        recent: Counts,
        /// The result of [`Stream::lengths`]
        typical: Lengths,
        counter: Counter,
    }
}
zeroable! {
    /// Nobody needs any of this until there are matches.
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Blocks {
        pieces: [Piece; PIECES],
        /// It also has the codes, and what they are made with: see [`table::before`].
        table: Table,
    }
}
plain_struct! { Blocks { pieces: [Piece; PIECES], table: Table } }
impl Work {
    /// Memory for a match finder. What is in there when it's done doesn't matter.
    #[inline(always)]
    pub(super) fn before<T: Plain>(&mut self) -> &mut T {
        seen_as(&mut self.blocks)
    }
}

#[cfg(test)]
impl Work {
    pub(super) fn spoil(&mut self, junk: &mut Junk) {
        let Work { recent, typical, header, counter, blocks } = self;
        assert!(counter.is_empty());
        spoil(blocks, junk);
        spoil(recent, junk);
        spoil(typical, junk);
        header.spoil(junk);
    }
}

/// Makes the codes for a block, and returns the size of all codewords together. If it's `smooth`, a shorter header is worth longer
/// codewords.
#[inline(never)]
fn make_codes(table: &mut Table, counts: &Counts, smooth: bool) -> u64 {
    let (runs, codes) = table::before(table);
    let offsets = [OFFSETS as u16, MAX_CODELEN as u16];
    runs.make(code_mut(codes, LITLEN), &counts[..=OFFSETS], [0, LITLEN_LIMIT as u16], smooth)
        + runs.make(code_mut(codes, 0), &counts[OFFSETS..=SYMBOLS], offsets, smooth)
}

impl Header {
    /// Makes codes for a piece with so many words. Returns the size of the block's tokens with them, with a header, and that with the static
    /// codes. There is no header if these are most likely better.
    fn choose_codes(&mut self, table: &mut Table, counts: &mut Counts, words: u32) -> [u64; 2] {
        // If there are many tokens, a shorter header isn't worth longer codewords.
        let mut size = make_codes(table, counts, words < 8192);
        let (runs, codes) = table::before(table);
        // How many symbols there are in front of this one. Those of the offsets have taken the place of the first 32.
        let sum = |symbol: usize| runs.sums[symbol % 512];
        // Every second offset has one extra bit more than those before it, and so has every fourth length, except for the last one, 285. If the
        // compiler knew how many rounds these are, it would write down all of them.
        let mut extra = 13 * (sum(32) + sum(285));
        for i in 0..hidden(13usize) {
            no_unrolling();
            extra -= sum(4 + 2 * i) + sum((265 + 4 * i).min(285));
        }
        // Static codewords of literals and lengths have 8 bits, except for those of 9 and 7. The others have 5.
        let fixed = (extra + 5 * sum(32) + 8 * sum(288) + 2 * sum(256) - sum(144) - sum(280)) as u64;
        size += extra as u64;
        // This is about how long a header is. It takes longer than the codes, and half of the messages with 256 bytes don't need it.
        let parts = codes[LITLEN][1] + codes[0][1];
        if size + 90 + 6 * parts as u64 >= fixed {
            return [u64::MAX, fixed];
        }
        [size + self.make(runs, codes), fixed]
    }
}

zeroable! {
    /// How long the codeword of each symbol is, with 0 for unused ones
    pub(crate) struct Lengths {
        pub(crate) litlen: [u8; NUM_LITLEN],
        pub(crate) offset: [u8; NUM_OFFSET],
    }
}

/// [`Stream::price`] for large segments at levels 1 and 2, where a part of the tokens and literals in a piece is enough if there are so
/// [`MANY`]. By chance, two samples of the same data look a bit different, so it's higher than without them.
pub(crate) const SAMPLED: u32 = 2700;
pub(crate) const MANY: usize = 3000;

/// The largest stored block
pub(crate) const STORED_MAX: usize = 65535;
/// The largest piece at levels 1 to 3. Even a match that is as long as this fits into the list behind the last block.
pub(crate) const BLOCK_MAX: usize = 1 << 21;
/// The largest block of several pieces, and how large it may get in the output, in 256ths of a bit: 512 KB. Then more blocks
/// hardly cost anything, and larger numbers wouldn't fit everywhere, such as in the mantissa of a float.
const JOINED_MAX: usize = 1 << 23;
const JOINED_SIZE: u32 = 1 << 30;

zeroable! {
    /// A part of the input whose tokens are in the list. It becomes a block, or a part of one.
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Piece {
        /// Where it starts in the input, and its first word in the list. It ends where the next one starts.
        at: usize,
        word: u32,
        /// A bit for each row of matches that it needs in the table
        rows: u32,
        /// About how many bits it takes as a block, times 256, and how many less if it is joined with the one before, or
        /// [`UNKNOWN`] as long as that hasn't been calculated. A piece that is the whole segment has neither.
        size: u32,
        gain: u32,
        counts: Counts,
    }
}
plain_struct! { Piece { at: usize, word: u32, rows: u32, size: u32, gain: u32, counts: Counts } }
/// A piece and the two behind it, if they are there. This way, one look at `i` is enough.
#[inline(always)]
fn three(pieces: &mut [Piece; PIECES], i: usize) -> Option<&mut [Piece; 3]> {
    if i > PIECES - 3 { None } else { pieces[i..].first_chunk_mut() }
}
const UNKNOWN: u32 = !0;

/// The part of a stream that gets compressed in one go. If all of it is there from the start, that's the only one.
#[derive(Clone, Copy)]
pub(crate) struct Segment<'a> {
    /// The bytes to compress are those from `from` on. Matches can refer to the ones in front of them, too: that's either the
    /// last [`HISTORY`] bytes of the stream so far, or more, or else all that there are.
    pub(crate) input: &'a [u8],
    /// The same bytes, and then either nothing, or [`PADDING`] zeros or more
    pub(crate) padded: &'a [u8],
    /// If this is 0, then nothing may be left of what a match finder knows. Otherwise, it has seen everything before.
    pub(crate) from: usize,
    /// So many bytes in front of that aren't in the output yet, because they are going to be stored.
    pub(crate) unwritten: usize,
    /// The position of `input` in the stream. Tables have positions in the stream, so that they stay right when the input
    /// comes from somewhere else in the next segment.
    pub(crate) base: usize,
    /// Whether the stream ends here
    pub(crate) last: bool,
    /// Whether nothing behind it can refer to it: the stream ends here, or forgets everything.
    pub(crate) closed: bool,
    /// Whoever decompresses the stream has these bytes already: they only have to get known to the match finder.
    pub(crate) known: bool,
}

impl<'a> Segment<'a> {
    /// A stream that is there from the start to the end
    pub(crate) fn whole(input: &'a [u8]) -> Segment<'a> {
        Segment { input, padded: input, from: 0, unwritten: 0, base: 0, last: true, closed: true, known: false }
    }
}

/// So many zeros behind the input are enough for all match finders.
pub(crate) const PADDING: usize = 2240;
/// More than the largest offset, so that match finders can also compare some bytes in front of a match
pub(crate) const HISTORY: usize = WINDOW_SIZE + 16;

/// One match finder only hands over to another one if more than this is left of the segment. So bytes that wait to be stored always have
/// more behind them than a segment with few tokens can have.
const HAND_OVER: usize = 1 << 14;

/// A segment on its way into the output
#[repr(C)] // What is used most comes first, which makes the code for x86-64 shorter.
pub(crate) struct Stream<'a, 'o> {
    pub(crate) segment: Segment<'a>,
    pub(crate) out: &'a mut BitWriter<'o>,
    pub(super) list: &'a mut List,
    work: &'a mut Work,
    pub(crate) constants: &'a Constants,
    /// What one more block costs in bits, except for the 2 for each symbol in its header
    pub(crate) price: u32,
    /// How many bytes a token has to stand for on average before that one takes over, or goes on
    pub(crate) least: u32,
    /// If this isn't 0, the next batch may be from a table of numbers: 3 at the start of a segment, and 2 after a piece that hardly gets
    /// smaller. It stays like this until one isn't.
    pub(crate) table: u8,
    /// Whether the match finder is the one for long matches, or has to be that from the next piece on
    pub(crate) long: bool,
    /// Whether a piece of the segment had long matches
    pub(crate) any_long: bool,
    /// Whether the segment is a short input that becomes one block with the static codes
    pub(crate) few: bool,
    /// Whether [`lengths`](Self::lengths) has to know the symbols, as at levels 4 to 8
    pub(crate) learns: bool,
    /// Whether the last piece and the one before are better as two blocks. Then the data has changed.
    pub(crate) changed: bool,
    /// So many pieces wait, in the order of the input. The next one starts where they end.
    waiting: usize,
    /// How much of the input is in blocks that are written. What is between this and the first piece is going to be stored,
    /// in blocks as large as possible.
    pub(crate) written: usize,
    /// The segment begins behind so many bits of the output.
    start: u64,
}

impl<'a, 'o> Stream<'a, 'o> {
    /// A stream with a single segment
    #[cfg(test)]
    pub(crate) fn new(input: &'a [u8], out: &'a mut BitWriter<'o>, memory: &'a mut Parts) -> Stream<'a, 'o> {
        let Large { work, list, .. } = Reused::get(&mut memory.large).unwrap();
        Stream::go_on(Segment::whole(input), CONSTANTS.for_ever(), out, list, work)
    }

    /// A stream that begins with this segment, or goes on with it
    // Only on 64-bit ARM, this and `take` need fewer bytes within their callers.
    #[cfg_attr(not(target_arch = "aarch64"), inline(never))]
    pub(crate) fn go_on(
        segment: Segment<'a>,
        constants: &'a Constants,
        out: &'a mut BitWriter<'o>,
        list: &'a mut List,
        work: &'a mut Work,
    ) -> Stream<'a, 'o> {
        let (start, written) = (out.position(), segment.from - segment.unwritten);
        // `write` looks at where the second piece begins, even if there is none yet.
        let [first, next, ..] = &mut work.blocks.pieces;
        (first.at, first.word, next.word) = (segment.from, 0, 0);
        Stream {
            segment,
            out,
            list,
            work,
            constants,
            learns: false,
            changed: false,
            price: 900,
            long: false,
            any_long: false,
            least: u32::MAX,
            table: 3,
            few: false,
            start,
            written,
            waiting: 0,
        }
    }

    /// Goes on with the next piece, which is everything up to `end`. Pieces of 16 KB are best. [`BLOCK_MAX`] is the most, and
    /// a block of it has to have less than 2 MB, because [`estimate`] counts in 256ths of a bit. The last one ends where the input does:
    /// with it, everything gets written.
    ///
    /// The output never gets larger than if the whole segment were stored, however the pieces are cut.
    pub(crate) fn add(&mut self, matches: &Matches, end: usize) -> Result<(), NoSpace> {
        if self.few {
            // This is all of the segment, even if a finder has stopped in front of the last few bytes, where it can't look anything up.
            debug_assert!(self.at() == self.segment.from && self.segment.input.len() < end + 8, "only a part");
            // It has all of what there is to write, too.
            const { assert!(super::batches::FEW <= HAND_OVER) };
            debug_assert!(self.segment.unwritten == 0);
            write_few(&self.segment, matches, self.out, self.list, &self.constants.table);
            return self.out.fits();
        }
        let at = self.at();
        debug_assert!(end - at <= BLOCK_MAX);
        debug_assert!(self.segment.known || matches.are_right(self.segment.input, [at, end]), "a match that isn't one");
        let mut maker = Maker::new(self.segment.padded, [at, end], matches);
        loop {
            if by_chance(4) {
                self.write(true);
            }
            let known = self.segment.known;
            let [done, long] = self.take(&mut maker);
            // With the highest number, no other finder takes over.
            let long = long ^ (self.least < u32::MAX && by_chance(4));
            self.any_long |= long;
            if known {
                self.next().at = end;
                break;
            }
            // Another match finder takes over if it is the better one for data like this, and if enough is left to pay for the change.
            // It does the same piece again.
            if (long != self.long) & (self.segment.input.len() - end > HAND_OVER) {
                if !long {
                    // For this one, the segment ends here. What is going to be stored is left to the next one.
                    self.write(true);
                    (self.segment.input, self.segment.last) = (part(self.segment.input, ..self.at()), false);
                }
                self.long = long;
                break;
            }
            self.changed = self.waiting > 0 && self.gain(self.waiting - 1) == 0;
            self.waiting += 1;
            if done {
                if end == self.segment.input.len() {
                    self.write(true);
                }
                break;
            }
        }
        self.out.fits()
    }

    /// Where the next piece begins
    #[inline(never)]
    pub(crate) fn at(&self) -> usize {
        self.work.blocks.pieces[self.waiting % PIECES].at
    }
    #[inline(always)]
    fn next(&mut self) -> &mut Piece {
        &mut self.work.blocks.pieces[self.waiting % PIECES]
    }
    /// The first piece, and the one that begins where it ends
    #[inline(always)]
    fn first(&mut self) -> &mut [Piece; 2] {
        self.work.blocks.pieces.first_chunk_mut().unwrap()
    }

    /// Writes everything up to `end` as a block of its own, with the codes that [`size`](Self::size) has made last. It takes so many bits
    /// with them, and with the static ones. In front of its tokens, there are [`HEAD`] other words. No token is for a length and an offset
    /// together. Afterwards, there can be anything in all of these words. Only what [`add`](Self::add) gets is joined with other pieces, and the
    /// two don't mix.
    pub(crate) fn block(&mut self, end: usize, tokens: &mut [[u8; 4]], sizes: [u64; 2]) -> Result<(), NoSpace> {
        debug_assert!(are_right(&tokens[HEAD..], &self.segment.input[..end], self.at()), "a match that isn't one");
        let [piece, next] = self.first();
        (piece.rows, next.at) = (0, end);
        self.write_as(Some(tokens), sizes);
        self.first()[0].at = end;
        self.out.fits()
    }

    /// How many bits a block with these symbols takes, with a header, if each codeword takes such a part of the code space, see [`known`]
    pub(crate) fn size(&mut self, counts: &Counts, space: &Counts) -> u64 {
        let Work { header, blocks: Blocks { table, .. }, .. } = &mut *self.work;
        let (_, codes) = table::before(table);
        // The end of the block comes only once, so if there are longer codewords than that, it nearly always has one of them.
        if space[EOB] < 2
            || !known(code_mut(codes, LITLEN), 0, &space[..OFFSETS])
            || !known(code_mut(codes, 0), OFFSETS, &space[OFFSETS..SYMBOLS])
        {
            make_codes(table, space, false);
        }
        let (runs, codes) = table::before(table);
        let size = header.make(runs, codes);
        table::fill(table, &self.constants.reversed, 0);
        size + size_with(counts, table)
    }

    /// The entries of all symbols after that
    pub(crate) fn table(&self) -> &Table {
        &self.work.blocks.table
    }

    /// How many bits it takes in the header that a codeword has another length than the one before it: 8 if no other one has this length
    #[inline(always)]
    pub(crate) fn len_cost(&self, len: usize) -> u64 {
        (self.work.header.precode_lens >> (3 * PRECODE_PLACE[len % 32])).wrapping_sub(1) % 8 + 1
    }

    /// From now on, [`len_cost`](Self::len_cost) is right for a header with these codewords, each with 3 bits, in the order in which they are sent.
    /// Returns the ones before.
    #[inline(always)]
    pub(crate) fn guess(&mut self, lens: u64) -> u64 {
        core::mem::replace(&mut self.work.header.precode_lens, lens)
    }

    /// The codewords of the last header
    #[inline(always)]
    pub(crate) fn guessed(&self) -> u64 {
        self.work.header.precode_lens
    }

    /// Makes one more piece, as large as there is room for in the list, but doesn't add it to the others yet. Returns whether
    /// this was all, and whether its tokens are so long that the match finder for long matches is the better one. That one isn't
    /// as fast as the others where a match goes on and on.
    #[cfg_attr(not(target_arch = "aarch64"), inline(never))]
    fn take(&mut self, maker: &mut Maker) -> [bool; 2] {
        // In a dictionary, only the symbols can be of interest.
        if self.segment.known && !self.learns {
            return [true; 2];
        }
        // If the list may get full, blocks get written first. A piece that still has too many tokens gets cut there, and the rest is the next
        // one. At levels 4 to 8, half of the list stays free: what waits also says whether the data has changed, and so which strings get looked
        // up. That is tuned for blocks of up to 32K words.
        let words = self.next().word as usize + most_words(maker.end - maker.at);
        if self.waiting == PIECES - 1 || !self.list.has_room(words << self.learns as u32) {
            self.write(false);
        }
        let Work { counter, recent, blocks, .. } = &mut *self.work;
        let rest = blocks.pieces.get_mut(self.waiting..);
        let Some([piece, after]) = rest.and_then(|pieces| pieces.first_chunk_mut()) else { return [true; 2] };
        let word = piece.word as usize;
        let (next, direct) = prof!(list, maker.fill(self.list, word));
        count!(tokens, next - word);
        count!(matches, maker.matches.count);
        count!(starts, 1);
        let (words, input) = (part(&self.list.words, word..next), self.segment.input);
        let is_all = self.waiting == 0 && maker.at == input.len();
        let (bytes, tokens) = (maker.at - piece.at, next - word + direct);
        // A sample is enough for the codes of a large block, but not where even good codes hardly save anything.
        let sampled = (tokens >= MANY) & (self.price == SAMPLED) & !is_all;
        let mut weight = if sampled { WEIGHT } else { 1 };
        loop {
            piece.rows = prof!(count, counter.count(words, input, weight, &mut piece.counts));
            if is_all {
                break;
            }
            piece.size = estimate(&piece.counts, counter.nothing(), self.price);
            // Looking for tables of numbers takes time, so that's only after about every second piece whose codewords have more than 3.5
            // bits for each byte, and never after the first one, which has no matches at its start. `price` is in the size of tiny ones,
            // too. The place in the stream decides, not the one in `input`: the output doesn't depend on how much of the stream that has.
            let end = self.segment.base.wrapping_add(maker.at);
            if end & 0x4000 != 0 && piece.size as usize > bytes * 900 + (1 << 18) {
                self.table = 2;
            }
            if weight == 1 || piece.size as usize / 2048 < bytes {
                break;
            }
            weight = 1;
        }
        if self.learns {
            learn(recent, &piece.counts, bytes);
        }
        piece.gain = UNKNOWN;
        (after.at, after.word) = (maker.at, next as u32);
        [
            maker.is_done(),
            (if maker.matches.count <= 1 { 0 } else { bytes as u64 }) >= tokens as u64 * self.least as u64,
        ]
    }

    /// How much smaller the output gets if a piece is joined with the next one, which is there, too
    #[inline(never)]
    fn gain(&mut self, i: usize) -> u32 {
        let Some([a, b, next]) = three(&mut self.work.blocks.pieces, i) else { return 0 };
        if b.gain == UNKNOWN {
            let apart = a.size + b.size;
            let long = next.at - a.at > JOINED_MAX || apart > JOINED_SIZE;
            b.gain = if long { 0 } else { apart.saturating_sub(estimate(&a.counts, &b.counts, self.price)) };
        }
        b.gain
    }

    /// Writes `all` pieces as blocks, or as many as it takes until half of the list is free. Before that, neighbors get joined as long as
    /// this makes the output smaller, those first that gain the most. The last block may go on in the next piece, so it stays if it can.
    #[inline(never)]
    fn write(&mut self, all: bool) {
        loop {
            let [first, next] = self.first();
            let words = next.word - first.word;
            // The piece that is joined with the one before it, or else the first one, which becomes a block. When all are joined, that
            // remains so for those behind it.
            let (mut done, mut most) = (0, 0);
            prof!(
                join,
                for i in 1..self.waiting {
                    let gain = self.gain(i - 1);
                    if gain > most {
                        (done, most) = (i, gain);
                    }
                }
            );
            if let Some([a, b, next]) = three(&mut self.work.blocks.pieces, done.wrapping_sub(1)) {
                add_all(&mut a.counts, &b.counts);
                (a.rows, a.size) = (a.rows | b.rows, a.size + b.size - most);
                (a.gain, next.gain) = (UNKNOWN, UNKNOWN);
            } else {
                if (self.waiting == 0) | (self.waiting == 1 && !all && words <= CAPACITY as u32 / 2) {
                    break;
                }
                self.write_block();
            }
            if done < self.waiting && self.waiting < PIECES {
                self.work.blocks.pieces.copy_within(done + 1..self.waiting + 1, done);
                self.waiting -= 1;
            }
        }
        // The tokens that are left move to the front. Without a piece, there are none: then the first two begin at the same word, or the
        // first one is at the front already.
        let [Piece { word: first, .. }, Piece { word: next, .. }] = self.first();
        let (mut end, words) = (4 * *next as usize, *next - *first);
        (*first, *next) = (0, words);
        keep(self.list.words.as_flattened_mut(), &mut end, 4 * words as usize);
    }

    /// Writes the first piece as a block.
    fn write_block(&mut self) {
        let Work { header, blocks: Blocks { table, pieces }, .. } = &mut *self.work;
        let [Piece { word, counts, .. }, Piece { word: next, .. }, ..] = pieces;
        counts[EOB] = 1;
        // No block can have the last two of both codes, even if its counts are those of samples, and nothing is behind them.
        counts[286..288].fill(0);
        counts[OFFSETS + 30..][..4].fill(0);
        let sizes = prof!(codes, header.choose_codes(table, counts, *next - *word));
        if !self.write_as(None, sizes) {
            // The size came from samples, and was wrong. So the block gets stored after all.
            #[cfg(test)]
            MISLED.set(MISLED.get() + 1);
            const LARGE: u64 = 1 << 60; // For `[1 << 60; 2]`, macOS would call a function.
            self.write_as(None, [LARGE, LARGE]);
        }
    }

    /// Writes the first piece as a block that takes so many bits with the codes in memory and with the static ones, or stores it. Its tokens are in
    /// the list, or they are given. Returns `false`, and nothing is written, if the block turns out to be too large.
    fn write_as(&mut self, mut given: Option<&mut [[u8; 4]]>, [dynamic, fixed]: [u64; 2]) -> bool {
        let [Piece { at: from, word, rows, .. }, Piece { at: end, word: next, .. }] = *self.first();
        let (at, words) = (word as usize, next.wrapping_sub(word) as usize);
        let done = end == self.segment.input.len();
        let last = done && self.segment.last;
        count!(blocks, 1);
        let bits = 3 + dynamic.min(fixed);
        let start = self.out.position();
        let coded = start + self.stored_size(from, false) + bits;
        let stored = start + self.stored_size(end, last);
        // Even if everything after this block gets stored, it all has to stay below the limit. Stored, the bytes up to here would take
        // so many bits at least, as 64 KB need more than one header.
        let bytes = end - self.segment.from + self.segment.unwritten;
        let limit = self.start + bytes as u64 * 8 + (bytes >> 16) as u64 * 40;
        // A decoder copies stored bytes about 20 times as fast as it decodes others, so codes have to save more than a 512th. Only the best
        // level, whose tokens are given, takes what it can get.
        let least = if given.is_none() { (end - from) as u64 / 64 } else { 0 };
        let most = if done { stored } else { stored.min(limit + 1) };
        let coded_is_less = coded + least < stored && coded < most;
        let before = self.out.bits();
        if coded_is_less || done {
            // Everything in front of this block, or this one, too
            let end = if coded_is_less { from } else { end };
            store(part(self.segment.input, self.written..end), last && !coded_is_less, self.out);
        }
        if !coded_is_less {
            return true;
        }
        let Work { header, blocks: Blocks { table, .. }, .. } = &mut *self.work;
        let table = if dynamic < fixed {
            prof!(header, header.write(last, table, &self.constants.reversed, self.out));
            prof!(tables, table::fill(table, &self.constants.reversed, rows));
            table
        } else {
            self.out.put(last as u64 | (BLOCK_STATIC as u64) << 1, 3);
            &self.constants.table
        };
        if let Some(given) = &mut given {
            let mut tokens = &mut **given;
            while tokens.len() > HEAD {
                // A head can't be for all of them. It takes the place of tokens that are written already.
                let count = (tokens.len() - HEAD).min(COUNT - 1);
                *there(tokens.first_chunk_mut()) = [count as u32, 0, 0].map(u32::to_le_bytes);
                prof!(write, write(table, part(tokens, ..HEAD + count), &[], self.out));
                tokens = part_mut(tokens, count..);
            }
        } else {
            prof!(write, write(table, part(part(&self.list.words, at..), ..words), self.segment.input, self.out));
        }
        self.out.append(table[EOB]);
        // With counts of samples, the size was only an estimate until now.
        let size = self.out.position();
        debug_assert!(size == coded || given.is_none() && self.first()[0].counts[SAMPLES] != 0);
        let fits = size < most;
        if fits {
            self.written = end;
        } else {
            self.out.back(before);
        }
        fits
    }

    /// Forgets the symbols of earlier streams. Whoever asks for [`lengths`](Self::lengths) has to do this when a stream begins.
    #[inline(never)]
    pub(crate) fn forget(&mut self) {
        self.work.recent.fill(0);
    }

    /// Whether there are symbols that say something about the next ones
    pub(crate) fn has_learned(&self) -> bool {
        self.work.recent[SYMBOLS] != 0
    }

    /// Takes about 1024 of the first bytes for the latest symbols, as there are none yet, or some of those in front of the segment, and
    /// returns how many different ones there are.
    fn sample(&mut self) -> u32 {
        let (recent, Segment { input, from, .. }) = (&mut self.work.recent, self.segment);
        let bytes = input.get(from.saturating_sub(8192)..).unwrap_or_default();
        let (bytes, mut used) = (&bytes[..bytes.len().min(8192)], 0);
        let mut at = 0;
        while let Some(&byte) = bytes.get(at) {
            let count = &mut recent[byte as usize];
            used += (*count == 0) as u32;
            *count += 1;
            // The distance changes, because in many files, bytes with the same distance are of the same kind.
            at += 1 + bytes.len() / 1200 + at / 64 % 4;
        }
        recent[SYMBOLS] = 4096;
        used
    }

    /// How long the codewords of the latest symbols would be, and how many 16ths of a bit a byte takes with them on average, and a
    /// literal
    ///
    /// Before anything is known, literals have typical lengths, which depend on how many different bytes there are, and the
    /// others have none. How often each byte comes would be misleading, because matches take away what is common. Behind a dictionary,
    /// they take more of it, and short messages have the static codes, whose literals are long.
    pub(crate) fn lengths(&mut self) -> (u32, u32) {
        // Once a stream is written to its end, nobody needs them.
        if self.written == self.segment.input.len() && self.segment.last {
            return (0, 0);
        }
        let new = !self.has_learned();
        let used = if new { self.sample() } else { 0 };
        let Work { recent, typical: lens, .. } = &mut *self.work;
        let bytes = recent[SYMBOLS].max(1);
        // The literals alone, as if there were no matches. What this writes gets replaced.
        let (literals, number) = lengths(&recent[..EOB], &mut lens.litlen);
        let mut literals = 16 * literals / number.max(1);
        let size = lengths(&recent[..OFFSETS], &mut lens.litlen).0
            + lengths(&recent[OFFSETS..SYMBOLS], &mut lens.offset).0
            + extra_size(recent) as u32;
        // These are the symbols of one piece, or of about 64 KB and of some hundred short messages at most, before a finder for those
        // takes the stream. A literal has up to 15 bits, and a match has up to 48 for at least 3 bytes.
        debug_assert!(size <= 16 * (BLOCK_MAX as u32 + (1 << 19)), "{size} bits for {bytes} bytes");
        let mut average = 16 * size / bytes;
        if new {
            self.forget();
            let lens = &mut self.work.typical;
            // The logarithm, rounded, but at least 1. The sample has nothing but literals, so all others have 0 already.
            let behind = self.segment.known || self.segment.from > 0;
            let square = used * used;
            let len = (if behind { 8 * square } else { square } | 2).ilog2().div_ceil(2) as u8;
            set_bytes(&mut lens.litlen[..EOB], len);
            average = 56;
            literals += 12; // That's what they take without matches. With them, it becomes a bit more.
        }
        (average, literals)
    }

    /// The lengths that [`lengths`](Self::lengths) has found
    #[inline(always)]
    pub(crate) fn typical(&self) -> &Lengths {
        &self.work.typical
    }

    /// The size in bits of what isn't written yet up to `end`, if that is stored
    fn stored_size(&self, end: usize, last: bool) -> u64 {
        stored_size(self.out.position(), end - self.written, last)
    }

    /// The size of the output in bytes
    #[cfg(test)]
    pub(crate) fn finish(self) -> usize {
        self.out.bits().bytes()
    }
}

/// Whether tokens stand for the bytes from `at` to the end of the input, as [`Stream::block`] needs them. This is for debug assertions.
fn are_right(tokens: &[[u8; 4]], input: &[u8], mut at: usize) -> bool {
    let (mut tokens, mut right) = (tokens.iter(), true);
    let extra = |token: &[u8; 4], symbol: usize| {
        let bits = EXTRA[symbol - LENGTHS] as u32;
        (u16::from_le_bytes([token[0], token[1]]) as usize) >> (16 - bits)
    };
    while let (Some(token), true) = (tokens.next(), right) {
        let symbol = index(token);
        if symbol < EOB {
            right = input.get(at) == Some(&(symbol as u8));
            at += 1;
            continue;
        }
        let Some(offset) =
            tokens.next().filter(|offset| (LENGTHS..OFFSETS).contains(&symbol) && index(offset) >= OFFSETS)
        else {
            return false;
        };
        let len =
            (3..=MAX_MATCH).find(|&len| length_slot(len - 3).0 == symbol - LENGTHS).unwrap_or(0) + extra(token, symbol);
        let slot = index(offset) - OFFSETS;
        let base = if slot < 4 { slot } else { (2 + slot % 2) << (slot / 2 - 1) };
        let far = 1 + base + extra(offset, slot + OFFSETS);
        right = far <= at.min(WINDOW_SIZE)
            && at + len <= input.len()
            && input[at..at + len] == input[at - far..at - far + len];
        at += len;
    }
    right && at == input.len()
}

/// Writes a whole segment as a single block with the static codes, or stores it if that isn't larger. Without a look at how often there
/// is what, messages of 64 bytes take half as many instructions. There has to be room for all tokens in the list.
#[inline(never)]
pub(crate) fn write_few(segment: &Segment, matches: &Matches, out: &mut BitWriter, list: &mut List, table: &Table) {
    let Segment { input, padded, from, last, .. } = *segment;
    debug_assert!(matches.are_right(input, [from, input.len()]), "a match that isn't one");
    let mut maker = Maker::new(padded, [from, input.len()], matches);
    let before = out.bits();
    let in_vain = are_in_vain(segment, matches);
    if !in_vain || cfg!(debug_assertions) {
        let (words, _) = maker.fill(list, 0);
        debug_assert!(maker.is_done());
        out.put(last as u64 | (BLOCK_STATIC as u64) << 1, 3);
        write(table, part(&list.words, ..words), input, out);
        out.append(table[EOB]);
        if out.position() < before.size + stored_size(before.size, input.len() - from, last) {
            debug_assert!(!in_vain, "static codes would have been smaller");
            return;
        }
        out.back(before);
    }
    store(part(input, from..), last, out);
}

/// Whether it is clear beforehand that static codes don't make a segment of less than 64 KB smaller, because it has hardly any matches, and
/// many bytes that get 9 bits. To look for that takes a small part of the time to write them.
#[cfg_attr(not(target_arch = "aarch64"), inline(never))]
pub(super) fn are_in_vain(segment: &Segment, matches: &Matches) -> bool {
    // The checks that can't fail say no if they do, because that takes less code than a panic.
    let Some(bytes) = segment.input.get(segment.from..) else { return false };
    if matches.count >= bytes.len() / 128 {
        return false;
    }
    // The bytes from 144 on. If 256 of them have the same place in their blocks, the sum is too small, which only costs time.
    let mut large = [0u8; 16];
    for block in bytes.as_chunks::<16>().0 {
        no_unrolling();
        for (large, &byte) in large.iter_mut().zip(block) {
            *large = large.wrapping_add((byte >= 144) as u8);
        }
    }
    let (lists, mut matched) = (&matches.lists, 0);
    for i in 1..=matches.count {
        no_unrolling();
        let [start, end] = [0, 1].map(|list| lists.get(list * (lists.len() / 3) + i));
        let (Some(start), Some(end)) = (start, end) else { return false };
        matched += end.wrapping_sub(*start);
    }
    // A byte in a match saves up to 9 bits. Besides its bytes, a stored block has up to 32 bits more than one with static codes.
    large.iter().map(|&large| large as u32).sum::<u32>() >= 9 * matched + 32
}

/// The size in bits of `len` stored bytes after `position` bits. The last block of a stream exists even if it is empty.
#[cfg_attr(not(target_arch = "aarch64"), inline(never))]
fn stored_size(position: u64, len: usize, last: bool) -> u64 {
    let to_whole_byte = (position + 3).wrapping_neg() % 8;
    let size = 3 + to_whole_byte + 32 + more_blocks(len) * 40 + len as u64 * 8;
    if len | last as usize == 0 { 0 } else { size }
}

/// How many stored blocks so many bytes need behind the first one. From 4 GB on, it's one more for each 4 GB, or a few more. (The exact
/// number is `(len - 1) / STORED_MAX`, but a division by multiplying takes several times as much code.)
#[inline(always)]
pub(super) const fn more_blocks(len: usize) -> u64 {
    let len = len as u64;
    (len.wrapping_add(len >> 16) >> 16) + (len >> 32)
}

#[cfg(test)]
std::thread_local! {
    /// A random number if blocks have to end, and match finders to take turns or change what they look up, at random places. With 0, they
    /// don't.
    pub(crate) static CHANCE: core::cell::Cell<u64> = const { core::cell::Cell::new(0) };
    /// How many blocks were larger than their samples have said, and got stored
    pub(crate) static MISLED: core::cell::Cell<u32> = const { core::cell::Cell::new(0) };
}

/// This is true for one of `n` calls in unit tests that have set `CHANCE`, and otherwise never.
#[inline(always)]
#[allow(unused_variables)]
pub(super) fn by_chance(n: u64) -> bool {
    #[cfg(test)]
    if CHANCE.get() != 0 {
        CHANCE.set(CHANCE.get().wrapping_mul(0x5851_f42d_4c95_7f2d).wrapping_add(1) | 1 << 63);
        return CHANCE.get() >> 33 & 0x3fff_ffff < 0x4000_0000 / n;
    }
    false
}

/// Appends stored blocks.
pub(super) fn store(mut bytes: &[u8], last: bool, out: &mut BitWriter) {
    let mut done = bytes.len() | last as usize == 0;
    while !done {
        let (now, rest) = bytes.split_at(bytes.len().min(STORED_MAX));
        (bytes, done) = (rest, rest.is_empty());
        out.put_stored(last & done, now.len());
        out.put_bytes(now);
    }
}
