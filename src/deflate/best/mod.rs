//! The smallest output: the shortest path, for 32 parts of a segment side by side
//!
//! The input goes through it in regions, so that memory doesn't grow with it:
//! 1. [`find`] finds the nearest match of every length for each position. A [`Segment`] has 32 lanes, which are as many parts of the input
//!    with the same size, one behind the other. What belongs to the same place in each lane is side by side in memory.
//! 2. Some passes over the region find the shortest [`path`](path()) with the prices of each block, and [`walk`] counts the symbols on it. The next
//!    prices come from these, and the [`borders`] of blocks change between some of the passes. Trials with other prices find out which ones
//!    lead to a smaller output. Before the last pass, neighbors become one block if that takes less, but not in the largest regions.
//! 3. The blocks that end in the region are written. The last one goes on in the next region.
mod borders;
mod find;
mod lens;
mod numbers;
mod path;
mod price;
mod segment;
#[cfg(test)]
mod tests;
mod walk;

use super::NoSpace;
use super::batches::equal;
use super::block::Stream;
use super::counts::{Counts, log, size_with, sum};
use super::middle::Cpu;
use super::middle::simd::Simd;
use super::table::Table;
use super::tables::*;
use super::tokens::{ENTRY, HEAD, LENGTHS, OFFSETS, float, pairs};
use crate::common::*;
use crate::cpu::hidden;
use crate::mem::Heap;
use borders::{ALL, Borders};
use core::cell::Cell;
use core::hint::select_unpredictable as choose;
use find::{Finder, Long};
use lens::Lens;
use path::{Work, path, plain, single};
use price::{Bits, Prices, UNIT, WAYS, mix};
use segment::Segment;
use walk::Group;

/// So many parts of a segment are done side by side.
const LANES: usize = 32;
type Row = [u8; LANES];
/// Each of them has at most so many bytes.
const ROWS: usize = 528;
const SEGMENT: usize = LANES * ROWS;
/// Behind the end of a lane, there are so many rows, one more than the longest match needs. The first row of a lane has this number, from its end.
const REACH: usize = MAX_MATCH + 2;
/// Costs in the next lane are at most so many half bits less than the first one there.
const DROP: u8 = 80;
/// Before the first pass, each byte behind the end of a lane costs so many half bits.
const FIRST: usize = 5;

/// A region has at most so many segments.
const MOST: usize = 8;
/// There are at most so many blocks in a region, with the one that goes on, and with one in front of them, which has nothing but an end. Behind these
/// are the two for trials.
const BLOCKS: usize = MOST * LANES + 4;
/// This one has the sample and the prices for trials. The one before it ends where the sample begins.
const TRIAL: usize = BLOCKS - 1;
/// A block that goes on ends when it has more tokens than that. Trials count some of them three times, and with those of a region, that's never
/// more than 2^21: up to there, the logarithm is the same on all CPUs.
const LARGE: usize = (1 << 21) / 3 - MOST * SEGMENT;
/// With glibc, the structure for this level is larger than it has to be: blocks of more than 32 MB always come from the system there, which has
/// zeros for free. If a smaller one has been in use before, glibc clears all of it, and that takes longer than a small input.
const PADDED: usize = if cfg!(all(target_env = "gnu", target_pointer_width = "64")) { 33 << 20 } else { 0 };

/// Inputs with fewer bytes need fewer passes. Those with less than twice as many also try the static codes.
const SMALL: usize = 1 << 9;

/// So many passes go over the whole region.
const PASSES: usize = 7;
/// Sets of them. Behind these, blocks get new borders. At level 9, that's only behind the trials.
const BORDERS: usize = 1 << 1 | 1 << 3;
/// This one has trials.
const CUT: usize = 2;
/// These look for cheaper offsets.
const OFFERS: usize = 1 << 3 | 1 << 4;
/// Prices for these go on in the direction of the last change.
const MOMENTUM: usize = 1 << 4 | 1 << 5;
/// Prices for these come from codes that are nearly those of the stream.
const TRIES: usize = 1 << 5 | 1 << 6 | 1 << PASSES;
/// If matches are longer than so many thirds of a lane, a pass has a turn for each lane of a segment. There is a digit for each pass, the first one
/// last, and one for the static codes in front of them. No match is longer than 5 lanes.
const TURNS: u32 = 0x336f_6f6f;
/// If only little is left of a block, these do that for all matches longer than a single third. A match that ends with its lane, and not where it
/// should, matters more there.
const FLAT: usize = 1 << 4 | 1 << 6;

/// The laps of trials, with a digit for each one, the first one last. Those with a 0 go on with the prices from the lap before, and the others begin
/// with prices of their own. Level 10 has ten laps, and five or six for blocks with only a few KB. The second of these are for blocks where a
/// literal costs less than 3 bits. Level 9 has four laps, and three for such small blocks.
const LAPS: [[u64; 2]; 2] = [
    [
        4 << 36 | 9 << 32 | OTHERS << 28 | LONGER << 16 | NEAR << 4 | OWN,
        9 << 36 | OTHERS << 28 | LONGER << 16 | NEAR << 4 | OWN,
    ],
    [LONGER << 12 | NEAR << 4 | OWN, 6 << 20 | LONGER << 12 | EVEN << 4 | OWN],
];
const FEW_LAPS: [u64; 2] = [OWN << 12 | EVEN << 8 | LONGER, OWN << 8 | EVEN << 4 | LONGER];
/// Those of the symbols that the block has
const OWN: u64 = 1;
/// The same with only a few matches, and at level 10, each length costs at least so many 512ths of a bit
const LONGER: u64 = 2;
const DEAR: u16 = 13_000;
/// Those of the symbols that the block has, but with other lengths, and without offset 1: these symbols of matches get cheaper, and all others
/// dearer. The first bit is for the shortest length, and bit 31 for offset 1.
const OTHERS: u64 = 3;
const CHEAPER: u64 = !0 << 32 | 0x0faf_2357;
/// With 4 and the larger numbers, all lengths and offsets cost 2 bits and their extra bits. That makes short matches nearby cheap, such as those in
/// arrays of numbers. Literals cost as many bits as the number says, and with this one as much as in the block, but at least 4 bits and at most 8.
/// So if a literal is cheap, such as a zero, matches with it are still cheaper.
const EVEN: u64 = 5;
/// The same, but offsets cost what they would if each byte began the nearest match with 3 bytes. In records with a counter, many of these are
/// equally far away. Without this, such an offset can stay too dear.
const NEAR: u64 = 7;

zeroable! {
    /// The final way, up to where it is known
    #[repr(C)]
    struct Way {
        /// The input up to here has tokens, and so many tokens there are.
        at: usize,
        count: usize,
        /// The same up to the best end of the block so far
        to: usize,
        token: usize,
        /// So many of the tokens are in blocks that are written already.
        first: usize,
        /// The last match can still go on with the same offset. This is the same up to its start, or to that of the last literal.
        offset: usize,
        begin: usize,
        start: usize,
        /// How much more the tokens behind the best end cost in this block than in the next one. If it's less than 0, there is a better end behind
        /// them.
        sum: i32,
        /// How much more each symbol costs in this block, and each byte
        less: [i32; SYMBOLS],
        byte: i32,
        /// In front of the first one is room for a head. A token has at least one byte.
        tokens: [[u8; 4]; HEAD + LARGE + MOST * SEGMENT + REACH],
    }
}
zeroable! {
    #[repr(C)]
    pub(crate) struct Best {
        finder: Finder,
        passes: Passes,
        /// Only glibc needs this: see [`PADDED`].
        spare: [u8; PADDED.saturating_sub(size_of::<(Passes, Finder)>())],
    }
}

zeroable! {
    #[repr(C, align(64))]
    struct Passes {
        which: usize,
        /// How far the way goes on behind the start of each lane
        over: [u32; MOST * LANES + 1],
        /// How often each symbol comes in the block that gets prices
        counts: Counts,
        /// What's done already of the block that goes on, and nothing for the others
        fronts: [Counts; 2],
        /// The same from before, while they change
        old: Counts,
        /// Each block ends behind so many lanes of the region. The first one has number 1.
        ends: [usize; BLOCKS],
        /// What each symbol costs in it
        bits: [Bits; BLOCKS],
        /// The symbols on the way through each lane, in the last pass and in the one before
        groups: [[Group; MOST * LANES]; 2],
        prices: Prices,
        lens: Lens,
        /// It comes right behind something that is aligned, and so its rows are, too. Otherwise, some CPUs need up to a quarter more time for it.
        borders: Borders,
        /// The lanes of a segment that take part in a pass have all bits here, and the others have none.
        on: Row,
        work: Work,
        long: Long,
        /// It is large, so it's behind the others: what is near the start takes less code.
        way: Way,
        segments: [Segment; MOST],
    }
}

impl Best {
    pub(crate) fn new() -> Option<Heap<Best>> {
        Heap::new()
    }

    /// Compresses a segment of a stream. Level 9 has `less` to do.
    #[inline(never)]
    pub(crate) fn compress(&mut self, less: bool, stream: &mut Stream) -> Result<(), NoSpace> {
        let Best { finder, passes, .. } = self;
        let super::Segment { input, from, known, .. } = stream.segment;
        finder.start(from);
        // No tokens are left from other inputs.
        (passes.way.at, passes.way.token, passes.way.first) = (from, 0, 0);
        let source = Source { cpu: Cpu::get(), less, finder, input, base: 0, end: 0, lanes: 0, rows: 0, few: 0 };
        let mut region = Region { passes, source, stream, many: false, picked: 0, flat: false };
        loop {
            // The region begins where the last one has ended. All of its lanes have the same number of rows, but the last ones can have fewer bytes.
            let Region { passes, source, .. } = &mut region;
            let input = source.input;
            let base = passes.way.at;
            (source.base, source.end) = (base, input.len().min(base + MOST * SEGMENT));
            prof!(find, source.finder.see(input, base, input.len().min(source.end + find::MORE)));
            if known {
                // Only the finder has to know this. It's never more than one region.
                return Ok(());
            }
            let lanes = region.run();
            region.write(lanes);
            region.stream.out.fits()?;
            if region.source.end == region.source.input.len() {
                return Ok(());
            }
        }
    }
}

impl Passes {
    /// The first lane of a block, and the one behind it
    #[inline(always)]
    fn lanes(&self, b: usize) -> [usize; 2] {
        *chunk(&self.ends, b - 1)
    }

    /// Moves the tokens of the block, up to its best end, to the start of the list, and counts their symbols. Behind those of offsets are the sums of
    /// both alphabets, which are negative numbers for [`Borders`]. Returns how many tokens there are.
    #[inline(never)]
    fn tally(&mut self) -> usize {
        (self.over, self.counts, self.fronts) = ([0; MOST * LANES + 1], [0; SYMBOLS + 8], [[0; SYMBOLS + 8]; 2]);
        // The next token begins a block, so the end in front of it is the best one so far.
        self.way.sum = -1;
        let Way { first, token, tokens, .. } = &mut self.way;
        let tokens = Cell::from_mut(&mut tokens[HEAD..]).as_slice_of_cells();
        let from = part(tokens, core::mem::replace(first, *token)..*token);
        for (from, to) in from.iter().zip(tokens) {
            no_unrolling();
            let token = from.get();
            to.set(token);
            *part_mut(&mut self.counts, (u32::from_le_bytes(token) >> ENTRY) as usize) += 1;
        }
        let count = from.len();
        let matches = sum(&self.counts[OFFSETS..SYMBOLS]);
        self.counts[ALL] = matches.wrapping_sub(count as u32);
        self.counts[ALL + 1] = matches.wrapping_neg();
        self.fronts[0] = self.counts;
        count
    }

    /// Adds up so many 256ths of the counts and of the old ones. Each symbol keeps at least an eighth of its count.
    #[inline(never)]
    fn blend(&mut self, now: i32, old: i32) {
        for (count, &before) in self.counts[..ALL].iter_mut().zip(&self.old) {
            no_unrolling();
            let n = *count as i32;
            *count = ((n * now + before as i32 * old + 255) >> 8).max((n + 7) >> 3) as u32;
        }
    }

    /// The symbols on the way through a block in one of the last two passes, and what's done already if that's the block that goes on
    #[inline(never)]
    fn count(&mut self, b: usize, number: usize) {
        self.counts = self.fronts[(b > 1) as usize];
        let [from, end] = self.lanes(b);
        let which = (self.which + number) % 2 * (MOST * LANES);
        for at in which + from..which + end {
            // The compiler makes less code if it knows nothing about this number.
            let group = there(self.groups.as_flattened().get(hidden(at)));
            for (all, counts) in self.counts.as_chunks_mut::<4>().0.iter_mut().zip(group.as_chunks::<4>().0) {
                no_unrolling();
                *all = core::array::from_fn(|i| all[i].wrapping_add(counts[i] as u32));
            }
        }
    }
}

/// A region with all that its passes need
struct Region<'a, 's, 'o> {
    passes: &'a mut Passes,
    source: Source<'a>,
    stream: &'a mut Stream<'s, 'o>,
    /// Whether there are so many blocks that each of them gets less work: that takes about as long for one lane as for 32.
    many: bool,
    /// Isn't 0 if the pass has found cheaper offsets, which only the next one can use.
    picked: u8,
    /// Whether the pass does that for the block
    flat: bool,
}

impl Region<'_, '_, '_> {
    /// Finds the best prices, blocks, and ways. Returns how many lanes are done.
    #[inline(never)]
    fn run(&mut self) -> usize {
        self.many = false;
        let Region { passes, source, .. } = self;
        let size = source.end - source.base;
        // A short input is a single lane, because then a pass knows everything behind it. With other bytes in front of the region, matches are
        // longer. So lanes have to be, too, or else each match would reach over some of them. Up to half a region, segments are only half full,
        // because blocks can begin at more places with shorter lanes.
        let rest = (size - (size > 0) as usize) as u32;
        let room = if source.less() { SEGMENT } else { SEGMENT / 2 };
        let segments = (rest / room as u32 + 1).min(MOST as u32);
        let rows = (rest / (segments * LANES as u32) + 1).max((rest + 1).min(64 << (source.base > 0) as u32));
        // The longest match has nearly as many bytes as two lanes with 129 to 135. Some repetitions would take up to 18 times as much with these.
        let rows = if (129..136).contains(&rows) { 136 } else { rows };
        (source.lanes, source.rows) = ((rest / rows) as usize + 1, rows as usize);
        source.few = source.rows;
        let mut k = 0;
        while k * LANES < source.lanes {
            no_unrolling();
            prof!(lists, part_mut(&mut passes.segments, k).lay(source, &mut passes.long, k));
            k = hidden(k + 1);
        }
        // The block that goes on is all that's left of the last region.
        passes.way.count = passes.tally();
        (passes.way.first, passes.way.offset) = (0, 0);
        (passes.which, passes.ends[1]) = (1, source.lanes);
        // Each digit is the number of a pass: those of level 10, and those of level 9
        let mut left = if size < SMALL { 0x632u32 } else { 0x654_3210 };
        let mut fixed = u64::MAX;
        // With a match over more than two lanes or a quarter of the input, there may not be much else than repetitions.
        let repeats = 2 * (passes.segments[0].longest as usize + 3) > size.min(8 * self.source.rows);
        if size < 2 * SMALL || repeats {
            // The prices of the static codes are known from the start, so a single pass with many turns finds the smallest output with them.
            self.fixed();
            self.passes.count(1, 1);
            // No other codes would be better if the best ones for its symbols take much more: for repetitions, that's an eighth.
            let size;
            (size, fixed) = self.price(TRIAL - 1, 48, 0);
            let least = (37 - repeats as u64) * fixed / 32 + 16 * !repeats as u64;
            if least <= size {
                return self.source.lanes;
            }
        }
        // The first prices come from all symbols that are known by now and from some bytes of the region. Those of matches are equally likely. In
        // larger inputs, the symbols of the way with the static codes don't count, because they would lead to others like it.
        if size >= SMALL {
            self.passes.counts = self.passes.fronts[0];
        }
        self.literals();
        let (mut count, mut total) = (1, 0);
        while left != 0 {
            let number = left as usize % 16;
            left >>= 4;
            // In the largest regions, this would take 1% of the time for 0.01% of the size, but not if they become less than 4 KB.
            let join = size <= (MOST - 1) * SEGMENT || total < 8 << 12;
            if number == PASSES - 1 && count > 1 && join && !self.source.less() {
                count = self.join(count);
            }
            // Before the trials, tables of numbers can have cheap zeros instead of matches, and borders where other bytes get cheap. So a small input
            // with many zeros also has trials for a single block.
            let mut single = u64::MAX;
            if number == CUT && count > 1 && size < 4096 {
                let end = core::mem::replace(&mut self.passes.ends[1], self.source.lanes);
                self.passes.count(1, 0);
                if 16 * self.passes.counts[0] as usize > size {
                    single = self.trials(1, TRIAL - 1);
                }
                self.passes.ends[1] = end;
            }
            let (before, mut b) = (total, count);
            (total, self.picked) = (0, 0);
            loop {
                total += self.block(b, number);
                b -= 1;
                if b == 0 {
                    break;
                }
            }
            if single < total {
                // These sizes come from samples, so the next passes have to go on with both borders and prices.
                (count, total) = (1, 0);
                self.passes.ends[1] = self.source.lanes;
                self.passes.bits[1] = self.passes.bits[TRIAL - 1];
                self.pass(1, CUT);
            }
            self.passes.which += 1;
            // If a pass has found the same symbols in each lane as the one before, only the last one is left, unless others can find something better.
            // This is for level 10: at level 9, blocks get their borders behind the trials. Those of level 10 are still to come behind pass 1, and they
            // find the many short matches in tables of numbers. So there it only counts if hardly any of the bytes in these blocks get smaller, or if
            // they take less than 32 bytes. Behind the trials, it counts for small inputs that take more than 3 bits for each byte: others may need
            // cheaper offsets. Behind pass 3, it counts if that one hasn't found any.
            let bytes = (self.source.end - self.stream.at()) as u64;
            let enough = match left {
                0x6_5432 => !(256..7 * bytes).contains(&total),
                0x6543 => size <= 8 << 10 && before.min(total) >= 3 * bytes,
                _ => left == 0x654 && self.picked == 0,
            };
            if !self.source.less() && enough {
                let [one, other] = self.passes.groups.each_ref().map(|all| all.as_flattened());
                let mut i = self.source.lanes * SYMBOLS;
                while i > 0 && one.get(i - 1) == other.get(i - 1) {
                    no_unrolling();
                    i -= 1;
                }
                if i == 0 {
                    left = PASSES as u32 - 1;
                }
            }
            if if self.source.less() { 1 << CUT } else { BORDERS } >> number & 1 != 0 {
                count = prof!(ends, self.cut());
                self.many = count >= (size / 1024).max(32);
                if self.many || self.source.less() {
                    // After the last cut, only the last pass is left.
                    left = if number == 1 { 0x643 } else { 0x6 };
                }
            }
        }
        if fixed <= total {
            // The static codes are the best ones after all.
            (count, self.passes.which) = (1, 1);
            self.passes.ends[1] = self.source.lanes;
            self.fixed();
        }
        // If the input goes on, the last lane is done again in the next region, as what comes behind it isn't known. So is the last block if it's
        // short: the one before goes on, too.
        let start = *part(&self.passes.ends, count - 1);
        let mut lanes = self.source.lanes;
        if self.source.end < self.source.input.len() {
            lanes = if start > (MOST - 3) * LANES { start } else { MOST * LANES - 1 };
        }
        lanes
    }

    /// A pass over all of the region with the static codes
    #[inline(never)]
    fn fixed(&mut self) {
        mix(&self.passes.counts, &self.stream.constants.table, 0, &mut self.passes.bits[1]);
        self.pass(1, PASSES);
    }

    /// Finds the tokens of the final way, and writes the blocks that end in the region.
    #[inline(always)]
    fn write(&mut self, lanes: usize) {
        let (mut b, mut lane, mut over) = (1, 0, 0);
        loop {
            no_unrolling();
            let Passes { way, bits, ends, segments, groups, .. } = &mut *self.passes;
            let [now, next]: &[Bits; 2] = chunk(bits, b);
            debug_assert!(lane <= *part(ends, b), "a block without lanes");
            // That's the sum where a block begins. Anywhere else, the differences are the same as before.
            if way.sum == -1 {
                for ((less, &now), &next) in way.less.iter_mut().zip(now).zip(next) {
                    no_unrolling();
                    *less = now as i32 - next as i32;
                }
                // In a stored block, each byte costs 8 bits.
                way.byte = ((now[0] == 0) as i32 - (next[0] == 0) as i32) << 12;
            }
            // The best end of a block can also be in the first lane behind it. That one has the prices of the next block.
            let is_end = lane == *part(ends, b);
            let (segment, bits) = (part(segments, lane / LANES), choose(is_end, next, now));
            over = prof!(collect, segment.walk(&self.source, bits, lane % LANES, over, &mut groups[0][0], Some(way)));
            if is_end {
                self.end(b);
                b += 1;
            }
            lane += 1;
            if lane == lanes {
                break;
            }
        }
        // The last block ends here, or it goes on with these tokens.
        let way = &mut self.passes.way;
        (way.to, way.token) = (way.at, way.count);
        let large = way.count > LARGE;
        if large {
            // That's for the compiler, which would make a single condition of both.
            core::hint::cold_path();
        }
        if self.source.end == self.source.input.len() || large {
            self.end(b);
        }
    }

    /// Writes a block up to its best end.
    #[inline(never)]
    fn end(&mut self, b: usize) {
        let count = self.passes.tally();
        let tries = if self.many { 4 } else { 24 >> self.source.less() as u32 };
        let sizes = prof!(codes, self.price(b, 4, tries));
        let way = &mut self.passes.way;
        // Whether all of this fits is known at the end of the region.
        _ = prof!(write, self.stream.block(way.to, part_mut(&mut way.tokens, ..HEAD + count), [sizes.0, sizes.1]));
    }

    /// One pass over a block, with prices from the symbols on its last way. Returns the size of that. No pass has the number `PASSES`, so this one
    /// only returns the size.
    #[inline(never)]
    fn block(&mut self, b: usize, number: usize) -> u64 {
        let is = |passes: usize| passes >> number & 1 != 0;
        let passes = &mut *self.passes;
        if passes.which > 1 {
            passes.count(b, is(MOMENTUM) as usize);
        }
        if is(MOMENTUM) {
            passes.old = passes.counts;
            passes.count(b, 0);
            passes.blend(512, -256);
        }
        // The bytes of a block that goes on begin in front of the region.
        let ([from, end], source) = (self.passes.lanes(b), &self.source);
        let start = if b == 1 { self.stream.at() } else { source.base + from * source.rows };
        let bytes = (source.base + end * source.rows).min(source.end) - start;
        let mut size = if number == CUT {
            self.trials(b, b)
        } else {
            let (part, tries) = if is(TRIES) { (4, if self.many { 1 } else { 3 }) } else { (48, 0) };
            let sizes = prof!(prices, self.price(b, part, tries));
            sizes.0.min(sizes.1)
        };
        if number < PASSES {
            // With a single offset, it matters less where a match ends, because all pieces get joined.
            let mut offsets = 0;
            for &count in &self.passes.counts[OFFSETS..SYMBOLS] {
                no_unrolling();
                offsets += (count > 0) as u32;
            }
            self.flat = is(FLAT) && offsets > 1 && size < bytes as u64 / 4;
            self.pass(b, number);
        }
        // The stream stores the bytes of a block if they take less. 65,535 of them have a header with 5 bytes. Such a block has no prices, and that's
        // how `write` knows it.
        let stored = 8 * (bytes + 5 * (bytes / 65535 + 1)) as u64;
        if stored < size {
            size = stored;
            self.passes.bits[b % BLOCKS].fill(0);
        }
        size
    }

    /// Finds new borders for the blocks. Returns how many blocks there are.
    #[inline(always)]
    fn cut(&mut self) -> usize {
        let Passes { borders, fronts, groups, ends, which, .. } = &mut *self.passes;
        borders.find(&fronts[0], part(&groups[*which % 2], ..self.source.lanes), self.source.rows as i32 * 2048, ends)
    }

    /// Joins neighbors that take less together, and all blocks if that's still less. Borders come from estimates, but here each block gets real codes.
    /// Returns how many blocks are left.
    #[inline(never)]
    fn join(&mut self, count: usize) -> usize {
        // The last block, its size, and that of all others
        let (mut b, mut size, mut all) = (1, self.block(1, PASSES), 0);
        for next in 2..=count {
            no_unrolling();
            let end = *part(&self.passes.ends, next);
            *part_mut(&mut self.passes.ends, b + 1) = end;
            let more = self.block(b + 1, PASSES);
            if let Some(two) = self.extend(b, end, size + more) {
                size = two;
            } else {
                all += size;
                (b, size) = (b + 1, more);
            }
        }
        // For two blocks, the loop has asked this already.
        if b > 1 && count > 2 && self.extend(1, *part(&self.passes.ends, b), all + size).is_some() {
            b = 1;
        }
        b
    }

    /// Gives a block another end, unless it takes more than `most` with it. Returns its size then.
    #[inline(always)]
    fn extend(&mut self, b: usize, end: usize, most: u64) -> Option<u64> {
        let old = core::mem::replace(part_mut(&mut self.passes.ends, b), end);
        let size = self.block(b, PASSES);
        if size > most {
            *part_mut(&mut self.passes.ends, b) = old;
            return None;
        }
        Some(size)
    }

    /// Counts some of the bytes in the region, up to about 32,768. Each symbol of a match comes as often as 1/32 of them.
    #[inline(always)]
    fn literals(&mut self) {
        let Region { passes, source, .. } = self;
        let all = (source.end - source.base) as u32;
        // These are 256ths of a byte, so it's hardly ever a whole number that would always leave out the same columns of a table.
        let step = (all >> 7 | 1).max(256);
        for count in &mut passes.counts[LENGTHS..ALL] {
            no_unrolling();
            *count += 8 * all / step + 1;
        }
        let mut at = 0;
        while at >> 8 < all {
            no_unrolling();
            passes.counts[*part(source.input, source.base + (at >> 8) as usize) as usize] += 1;
            at += step;
        }
    }

    /// Gives a block the prices for the counted symbols, and returns its size with them and with the static codes. So many 64ths of the prices are
    /// the best possible ones, and the rest are those of codewords. With some `tries`, these are nearly the ones that it will have in the stream.
    #[inline(never)]
    fn price(&mut self, b: usize, mut part: u32, tries: usize) -> (u64, u64) {
        let Region { passes: Passes { counts, bits, lens, .. }, stream, .. } = self;
        counts[EOB] = 1;
        counts[ALL..SYMBOLS].fill(0);
        let bits = part_mut(bits, b);
        let other = size_with(counts, &stream.constants.table);
        // If Huffman's codes take much more than the static ones, others hardly ever take less than these.
        let size = lens.search(stream, counts, tries, 70 * other / 64);
        let mut table = stream.table();
        if other <= size && tries > 0 {
            // The block will have the static codes. Before the last passes, other prices may still lead to better ones.
            (table, part) = (&stream.constants.table, 0);
        }
        mix(counts, table, part, bits);
        (size, other)
    }

    /// Finds better prices for a block. There are many sets of prices that lead to ways with just the symbols that they are right for, and some of
    /// them are better than others. So after a jump to other prices, some laps find the next such set. All of this only looks at a part of the block.
    /// Returns about how many bits the block takes with the best ones.
    #[inline(never)]
    fn trials(&mut self, b: usize, to: usize) -> u64 {
        self.passes.old = self.passes.counts;
        // About an eighth of the block in its middle, but at least the lanes that it has in one segment
        let [from, end] = self.passes.lanes(b);
        let (size, rows) = (end - from, self.source.rows);
        let k = (from + size * 3 / 8) / LANES * LANES;
        let lanes = [from.max(k), end.min(k + LANES)];
        *chunk_mut(&mut self.passes.ends, TRIAL - 1) = lanes;
        let all = (size * rows) as u32;
        let some = ((lanes[1] - lanes[0]) as u32).max(1);
        // If that's more than a third of it, the last rows of each lane are enough. They have to be so many less that no match reaches over the
        // others, because the costs there are from another pass.
        let few = ((all / (3 * some)) as usize).max(128);
        if few + REACH <= rows {
            self.source.few = few;
        }
        let times = 256 * all / (some * self.source.few as u32).max(1);
        // Blocks with only a few KB are worth fewer laps.
        let (less, small) = (self.source.less(), all < 6 << 10);
        let (mut left, mut laps) = ((all >> 10).clamp(5, 10), OWN);
        if less {
            (left, laps) = (4 - small as u32, FEW_LAPS[small as usize]);
        }
        let mut least = u64::MAX;
        while left != 0 {
            no_unrolling();
            let lap = laps % 16;
            if lap > 0 {
                self.passes.counts = self.passes.old;
                if lap == LONGER || lap == OTHERS {
                    let mut cheaper = if lap == OTHERS { CHEAPER } else { 0 };
                    for count in &mut self.passes.counts[LENGTHS..ALL] {
                        no_unrolling();
                        *count = if cheaper & 1 != 0 { 3 * *count } else { *count >> 7 };
                        cheaper >>= 1;
                    }
                }
                if lap == NEAR {
                    // Which offsets the nearest matches with 3 bytes have
                    let Region { passes: Passes { counts, segments, .. }, source, .. } = self;
                    for i in hidden(OFFSETS)..SYMBOLS {
                        no_unrolling();
                        *part_mut(counts, i) = 1;
                    }
                    for at in lanes[0]..lanes[1] {
                        no_unrolling();
                        for row in 1..=source.few {
                            no_unrolling();
                            let symbol = part(&part(segments, at / LANES).rows, row)[3][at % LANES];
                            *part_mut(counts, OFFSETS + symbol as usize) += 1;
                        }
                    }
                }
                self.price(TRIAL, 32, 0);
                // Otherwise, the compiler makes a call of this for each of the ways above.
                let lap = hidden(lap);
                let bits = &mut self.passes.bits[TRIAL];
                if lap == LONGER && !less {
                    for bits in &mut bits[LENGTHS..OFFSETS] {
                        no_unrolling();
                        *bits = (*bits).max(DEAR);
                    }
                }
                if lap == OWN && !less {
                    let cheap = bits[..EOB].iter().any(|&bits| {
                        no_unrolling();
                        bits < 3 * 512
                    });
                    laps = LAPS[small as usize][cheap as usize];
                    left += (small && cheap) as u32;
                }
                if lap > OTHERS {
                    let [low, high] = if [EVEN, NEAR].contains(&lap) { [4, 8] } else { [lap as u16; 2] };
                    for bits in &mut bits[..EOB] {
                        no_unrolling();
                        *bits = (*bits).max(512 * low).min(512 * high);
                    }
                    // (These are two loops because LLVM's code for Hexagon leaves out the last rounds of a single one with a condition.)
                    let end = if lap == NEAR { OFFSETS } else { SYMBOLS };
                    for i in LENGTHS..end {
                        no_unrolling();
                        *part_mut(bits, i) = 512 * (2 + (*part(&EXTRA, i - EOB - 1) & 95) as u16);
                    }
                    // Behind the offsets are the least prices of all that are farther away.
                    for i in OFFSETS + 1..end {
                        no_unrolling();
                        bits[i + 31] = bits[i];
                    }
                }
            }
            self.pass(TRIAL, CUT);
            // The symbols of the block if all of it is like this part. Some of those that it had before stay in it.
            self.passes.count(TRIAL, 1);
            self.passes.blend(times as i32, 16);
            let sizes = prof!(prices, self.price(TRIAL, 32, 0));
            let size = sizes.0.min(sizes.1);
            if size < least {
                // If this part of a large block is noise, the first prices are the best ones for the rest of it.
                least = if less && end - from > LANES { size.min(7 * all as u64) } else { size };
                let best = self.passes.bits[TRIAL];
                *part_mut(&mut self.passes.bits, to) = best;
            }
            laps >>= 4;
            left -= 1;
        }
        self.source.few = self.source.rows;
        least
    }

    /// One pass over a block: the cheapest ways with its prices, from the last lane to the first one, and the symbols on them. Some passes also look
    /// for cheaper offsets.
    #[inline(never)]
    fn pass(&mut self, b: usize, number: usize) {
        let [from, end] = self.passes.lanes(b);
        prof!(prices, self.passes.prices.set(part(&self.passes.bits, b)));
        for k in (from / LANES..(end + LANES - 1) >> 5).rev() {
            no_unrolling();
            for (lane, on) in self.passes.on.iter_mut().enumerate() {
                no_unrolling();
                *on = (((k * LANES + lane).wrapping_sub(from) < end - from) as u8).wrapping_neg();
            }
            // The best steps depend on what's behind each lane, and a turn only knows what the last one has found there. The lanes of a single
            // segment can be short, so that matters more: there, it has to be from a turn with the same prices. If matches are longer than a lane,
            // each turn only makes one more lane right. As long as prices still change, that's only worth its time if they are longer than two.
            let Region { source, passes, .. } = &*self;
            let least = if self.flat { 1 } else { (TURNS >> (4 * number)) as usize % 16 };
            let turns = if 3 * (part(&passes.segments, k).longest as usize + 3) > least * source.rows {
                LANES
            } else {
                1 + (!source.less() && (2..=LANES).contains(&source.lanes)) as usize
            };
            for turn in 0..turns {
                no_unrolling();
                let again = self.turn(k, false, turn == 0, turns == LANES);
                // Else, each lane would get the same steps again. The first turn has other prices than the last pass, so what's behind the lanes can
                // still change in the second one. Without that, a match can end with each lane, but this only matters for the final way.
                if !again && (turn > 0 || turns < LANES || number < PASSES - 1) {
                    break;
                }
            }
            let picks = OFFERS >> number & 1 != 0;
            if picks {
                self.turn(k, true, true, false);
            }
            let Region { passes, source, picked, .. } = self;
            let Passes { bits, groups, work, segments, over, which, on, .. } = &mut **passes;
            let (segment, bits) = (part_mut(segments, hidden(k)), part(bits, b));
            if picks {
                *picked |= prof!(select, segment.pick(source, bits, work.wanted()));
            }
            if number == PASSES - 1 {
                continue;
            }
            for lane in 0..LANES {
                no_unrolling();
                if on[lane] != 0 {
                    let at = hidden(k * LANES + lane);
                    let over: &mut [u32; 2] = chunk_mut(over, at);
                    let group = there(groups.as_flattened_mut().get_mut((*which + 1) % 2 * (MOST * LANES) + at));
                    over[1] = prof!(walk, segment.walk(source, bits, lane, over[0], group, None));
                }
            }
        }
    }

    /// Finds the best steps for the lanes of a segment, or offsets that would be better. `every` says whether there is a turn for each lane. Returns
    /// whether something else was behind the lanes than in the last turn.
    #[inline(never)]
    fn turn(&mut self, k: usize, hope: bool, first: bool, every: bool) -> bool {
        let Region { passes, source, .. } = self;
        let Passes { prices, work, segments, on, .. } = &mut **passes;
        let (these, others) = there(segments.split_at_mut_checked(k + 1));
        let segment = part_mut(these, k);
        segment.few = source.few;
        let behind = if (k + 1) * LANES < source.lanes { others.first() } else { None };
        // Only AVX2 does all lanes at once. Else, the first half only gets its turns after those of the second one, because it needs what these find.
        let waits = every && !first && (cfg!(not(target_arch = "x86_64")) || source.cpu.is_none());
        let mut change = *on;
        if !hope {
            prof!(path, segment.behind(behind, &mut change, waits));
        }
        // The first turn is for all lanes, and the others are only for those that may get other steps.
        let lanes = if first { &*on } else { &change };
        let any = change != [0; LANES];
        if !path::VECTORS && every && any {
            // Without SIMD, it takes less time to do one lane after the other, from the last one on. Each one then knows at once what's behind it.
            for lane in (0..LANES).rev() {
                no_unrolling();
                segment.behind_one(behind, lane);
                if on[lane] != 0 {
                    single(segment, work, prices, on, lane..lane + 1, hope);
                }
            }
            return false;
        }
        if any || first {
            prof!(
                path,
                match source.cpu {
                    Some(cpu) => path(cpu, segment, work, prices, lanes, hope),
                    None if path::VECTORS => plain(segment, work, prices, lanes, hope),
                    // For a short input, there is less to go through, but all lanes need to know that there are no wishes.
                    None => single(segment, work, prices, lanes, 0..source.lanes + hope as usize * LANES, hope),
                }
            );
        }
        any
    }
}

impl Way {
    /// Goes on with the next step of the final way, and makes its tokens.
    ///
    /// The path has only chosen the symbol of each offset, so the nearest one that costs as little is looked for here. Matches in a row with the same
    /// offset are one that has been cut. Where two lanes meet, there can be more pieces than it needs, so all of these are joined.
    #[inline(always)]
    fn push(source: &Source, way: &mut Way, len: usize, bits: &Bits, [first, second]: [usize; 2]) {
        let is_match = second != EOB;
        // Each literal has another number here, and none is an offset.
        let mut offset = !way.at;
        if is_match {
            offset = source.cheapest(way.at, len, bits, first, 32);
        }
        if offset != way.offset {
            (way.begin, way.start, way.offset) = (way.at, way.count, offset);
        }
        if way.sum < 0 {
            (way.sum, way.to, way.token) = (0, way.begin, way.start);
        }
        // Behind the last block is none, so this can be any number there.
        way.sum = way
            .sum
            .wrapping_add(*part(&way.less, first))
            .wrapping_add(*part(&way.less, second))
            .wrapping_add(len as i32 * way.byte);
        way.at += len;
        let tokens = &mut way.tokens[HEAD..];
        // `pairs` only needs the symbol of the offset and its extra bits. As in `token`, a float has them, and that of twice the number has the right
        // exponent for it.
        let far = (float((offset as u32).wrapping_sub(1)) + (1 << 23)) >> 6;
        *part_mut(tokens, way.start) = choose(is_match, far, (first as u32) << ENTRY).to_le_bytes();
        way.count = way.start + 1;
        if is_match {
            way.count = pairs(tokens, way.start, (way.at - way.begin) as u32);
            // Only the last two pieces can change if it goes on, so the first one of three stays as it is.
            let last = way.count.wrapping_sub(4);
            if last as isize > way.start as isize {
                (way.begin, way.start) = (way.begin + MAX_MATCH, last);
            }
        }
    }
}

/// What a region is made from
struct Source<'a> {
    cpu: Option<Cpu>,
    less: bool,
    finder: &'a mut Finder,
    input: &'a [u8],
    /// Where the region begins and ends
    base: usize,
    end: usize,
    /// The region has so many lanes with so many rows, except that the last one can have fewer.
    lanes: usize,
    rows: usize,
    /// So many rows from the end of each lane on take part in a pass.
    few: usize,
}

impl Source<'_> {
    /// Whether it's level 9, which has fewer passes, laps, turns, and tries. Where all CPUs have SIMD, that level never comes here.
    #[inline(always)]
    fn less(&self) -> bool {
        self.less && !Cpu::ALWAYS
    }

    /// The first offset of a match that costs as little as its symbol says, or the cheapest one of `steps` if there may be one that costs less
    #[inline(never)]
    fn cheapest(&self, at: usize, len: usize, bits: &Bits, symbol: usize, steps: usize) -> usize {
        // The lists only know strings of 17 bytes. A longer match has several of them, and it can only be where the rarest one is, too: that's the one
        // whose next place is the farthest one. The others can have thousands of places in a run of zeros.
        let (mut place, mut most, mut i) = (0, 0, 0);
        let start = self.finder.place(at);
        let links: &[u16; 256] = self.finder.back(find::TOP, start + WINDOW_SIZE);
        loop {
            no_unrolling();
            let link = links[i % 256];
            (place, most) = choose(link >= most, (start + i, link), (place, most));
            i += 1;
            if i + find::TOP > len {
                break;
            }
        }
        let links: &[u16; WINDOW_SIZE + 1] = self.finder.back(len.min(find::TOP), place);
        // What each symbol of an offset costs, and what the cheapest one farther away does. All of them are less than 32.
        let (prices, further): (&[u16; 32], &[u16; 32]) = (chunk(bits, OFFSETS), chunk(bits, SYMBOLS));
        let mut price = prices[symbol % 32];
        let mut left = if further[symbol % 32] < price { steps } else { 1 } as isize;
        price += 1;
        let (mut far, mut best) = (0, 0);
        loop {
            no_unrolling();
            far += links[WINDOW_SIZE - far] as usize + 1;
            // The match can't begin in front of the input.
            if far > WINDOW_SIZE.min(at) {
                break;
            }
            let new = prices[offset_symbol(far as u32 - 1) % 32];
            if new < price && (len <= find::TOP || equal(self.input, at + len + 16, at, far) >= len) {
                (price, best) = (new, far);
            }
            left -= 1;
            if left <= 0 && best > 0 {
                break;
            }
        }
        best
    }
}
