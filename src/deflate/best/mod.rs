//! The smallest output: the shortest path, for 32 parts of a segment side by side
//!
//! The input goes through it in regions, so that memory doesn't grow with it:
//! 1. [`find`] finds the nearest match of every length for each position. A [`Segment`] has 32 lanes, which are as many parts of the input
//!    with the same size, one behind the other. What belongs to the same place in each lane is side by side in memory.
//! 2. Some passes over the region find the shortest [`path`](path()) with the prices of each block, and [`walk`] counts the symbols on it. The next
//!    prices come from these, and the [`borders`] of blocks change between some of the passes. Trials with other prices find out which ones
//!    lead to a smaller output.
//! 3. The blocks that end in the region are written. The last one goes on in the next region.
mod borders;
mod find;
mod lens;
mod path;
mod price;
mod segment;
#[cfg(test)]
mod tests;
mod walk;

use super::NoSpace;
use super::block::Stream;
use super::counts::{Counts, log, size_with, sum};
use super::middle::Cpu;
use super::middle::simd::Simd;
use super::table::Table;
use super::tables::*;
use super::tokens::{ENTRY, HEAD, LENGTHS, OFFSETS, index, pairs, token};
use crate::common::*;
use crate::cpu::hidden;
use crate::mem::{self, Heap};
use borders::{ALL, Borders};
use find::{Finder, Long};
use lens::Lens;
use path::{Work, path, plain};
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
/// Costs behind the end of a lane are at most so many half bits less than the first one there.
const DROP: u8 = 80;
/// Before the first pass, each byte behind the end of a lane costs so many half bits.
const FIRST: usize = 5;

/// A region has at most so many segments.
const MOST: usize = 20;
/// There are at most so many blocks in a region, with the one that goes on, and with one in front of them, which has nothing but an end. Behind these
/// are the two for trials.
const BLOCKS: usize = MOST * LANES + 4;
/// This one has the sample and the prices for trials. The one before it ends where the sample begins.
const TRIAL: usize = BLOCKS - 1;
/// A block that goes on ends when it has more tokens than that: larger numbers wouldn't fit everywhere.
const LARGE: usize = 1 << 20;

/// Inputs with fewer bytes try other first prices, and the static codes. With fewer than that, they are a single block, and they need fewer passes with
/// even less.
const SMALL: usize = 1 << 14;
const LEAST: usize = 1 << 10;
const TINY: usize = 1 << 9;

/// So many passes go over the whole region.
const PASSES: usize = 7;
/// Sets of them. In front of these, blocks get new borders. The first one of them has trials, too.
const BORDERS: usize = 1 << CUT | 1 << 4;
const CUT: usize = 2;
/// These look for cheaper offsets.
const OFFERS: usize = 1 << 3 | 1 << 4;
/// Prices for these go on in the direction of the last change.
const MOMENTUM: usize = 1 << 4 | 1 << 5;
/// Prices for these come from codes that are nearly those of the stream.
const TRIES: usize = 1 << 5 | 1 << 6;

/// The laps of trials. Most of them go on from the lap before, but some begin somewhere else: at the best prices so far (1), at the first ones or
/// those of the static codes (2), or at a way that has only a few matches (3). These are the first two bits. The other ones say which length symbols
/// get cheaper by the first of the next two numbers, in 256ths of a bit, while all others get dearer by the second one. Small inputs have the first
/// three laps, and large ones have all but the first two.
static LAPS: [u64; 11] = [
    lap(1, 0, 0, 0),
    lap(2, 0, 0, 0),
    lap(1, 0, 0, 384),
    lap(3, 0x0aaa_aaaa, 128, 0),
    0,
    0,
    lap(2, 0x0faf_2357, 384, 1536),
    0,
    0,
    lap(1, 0x0aaa_aaaa, 256, 384),
    0,
];

/// The numbers become 512ths of a bit, like prices.
const fn lap(from: u64, which: u64, less: u64, more: u64) -> u64 {
    2 * more << 48 | 2 * less << 32 | from << 30 | which
}

zeroable! {
    /// The final way, up to where it is known
    #[repr(C)]
    struct Way {
        /// The input up to here has tokens.
        at: usize,
        /// These end here. In front of them is room for a head. A token has at least one byte.
        count: usize,
        /// The last match can still go on with the same offset. It has so many bytes, with the literals behind it that it could also have, and its tokens
        /// begin at `start`.
        start: usize,
        long: usize,
        offset: usize,
        /// How much less the tokens of the block would cost in the next one, and where that was the least so far: that's the best end for it. Here is the
        /// next smaller number, or 0 before the first token.
        sum: i32,
        least: i32,
        to: usize,
        token: usize,
        /// How much less each symbol costs in the next block
        less: [i32; SYMBOLS],
        tokens: [[u8; 4]; HEAD + LARGE + MOST * SEGMENT + REACH],
    }
}
zeroable! {
    #[repr(C)]
    pub(crate) struct Best {
        passes: Passes,
        finder: Finder,
        /// With this, it's more than 32 MB. Such blocks always come from the system, which has zeros for free. If a smaller one has been in use
        /// before, glibc clears all of it, and that takes longer than a small input.
        spare: [u8; (33 << 20) - size_of::<(Passes, Finder)>()],
    }
}

zeroable! {
    #[repr(C, align(64))]
    struct Passes {
        which: usize,
        way: Way,
        /// How often each symbol comes in the block that gets prices, and how often it was before
        counts: Counts,
        old: Counts,
        /// What's done already of the block that goes on, and nothing for the others
        fronts: [Counts; 2],
        /// Each block ends behind so many lanes of the region. The first one has number 1.
        ends: [usize; BLOCKS],
        /// What each symbol costs in it
        bits: [Bits; BLOCKS],
        /// How far the way goes on behind the start of each lane
        over: [u32; MOST * LANES + 1],
        /// The symbols on the way through each lane, in the last pass and in the one before
        groups: [[Group; MOST * LANES]; 2],
        prices: Prices,
        borders: Borders,
        lens: Lens,
        work: Work,
        long: Long,
        segments: [Segment; MOST],
    }
}

impl Best {
    pub(crate) fn new() -> Option<Heap<Best>> {
        Heap::new()
    }

    /// Compresses a segment of a stream.
    #[inline(never)]
    pub(crate) fn compress(&mut self, _step: usize, stream: &mut Stream) -> Result<(), NoSpace> {
        let Best { finder, passes, .. } = self;
        let super::Segment { input, from, known, .. } = stream.segment;
        finder.start(from);
        (passes.way.at, passes.way.count, passes.way.sum, passes.way.least) = (from, HEAD, 0, 0);
        loop {
            // The region begins where the last one has ended. All of its lanes have the same number of rows, but the last ones can have fewer bytes.
            let base = passes.way.at;
            let size = (input.len() - base).min(MOST * SEGMENT);
            let end = base + size;
            prof!(find, finder.see(input, base, input.len().min(end + find::MORE)));
            if known {
                // Only the finder has to know this. It's never more than one region.
                return Ok(());
            }
            // A short input is a single lane, because then a pass knows everything behind it. With other bytes in front of the region, matches are longer.
            // So lanes have to be, too, or else each match would reach over some of them.
            let some = (size as u32).max(1);
            let segments = (some / SEGMENT as u32 + 1).min(MOST as u32);
            let rows = if some > 128 {
                ((some - 1) / (segments * LANES as u32) + 1).max(64 << (base > 0) as u32)
            } else {
                some
            };
            let lanes = (some - 1) / rows + 1;
            let (lanes, rows) = (lanes as usize, rows as usize);
            let source = Source { cpu: Cpu::get(), finder: &*finder, input, base, end, lanes, rows, few: rows };
            let mut region = Region { passes: &mut *passes, source, stream: &mut *stream };
            let blocks = region.run();
            region.write(blocks)?;
            if end == input.len() {
                return Ok(());
            }
        }
    }
}

impl Passes {
    /// The first lane of a block, and the one behind it
    #[inline(always)]
    fn lanes(&self, b: usize) -> [usize; 2] {
        [*part(&self.ends, b - 1), *part(&self.ends, b)]
    }

    /// Gives a block the prices of another one.
    #[inline(never)]
    fn copy(&mut self, from: usize, to: usize) {
        *part_mut(&mut self.bits, to) = *part(&self.bits, from);
    }

    /// The symbols of all tokens up to this one
    #[inline(never)]
    fn tally(&mut self, end: usize) {
        self.counts = [0; SYMBOLS + 8];
        for token in part(&self.way.tokens, HEAD..end) {
            no_unrolling();
            *part_mut(&mut self.counts, index(token) % 512) += 1;
        }
    }

    /// The symbols on the way through a block in one of the last two passes, and what's done already if that's the block that goes on
    #[inline(never)]
    fn count(&mut self, b: usize, number: usize) {
        self.counts = self.fronts[(b > 1) as usize];
        let [from, end] = self.lanes(b);
        for group in part(&self.groups[(self.which + number) % 2], from..end) {
            for (all, counts) in self.counts.as_chunks_mut::<4>().0.iter_mut().zip(group.as_chunks::<4>().0) {
                no_unrolling();
                *all = core::array::from_fn(|i| all[i] + counts[i] as u32);
            }
        }
    }
}

/// A region with all that its passes need
struct Region<'a, 's, 'o> {
    passes: &'a mut Passes,
    source: Source<'a>,
    stream: &'a mut Stream<'s, 'o>,
}

impl Region<'_, '_, '_> {
    /// Finds the best prices, blocks, and ways. Returns how many blocks there are.
    #[inline(never)]
    fn run(&mut self) -> usize {
        let Region { passes, source, .. } = self;
        for k in 0..(source.lanes + LANES - 1) >> 5 {
            no_unrolling();
            prof!(lists, part_mut(&mut passes.segments, k).lay(source, &mut passes.long, k));
        }
        passes.tally(passes.way.count);
        passes.fronts[0] = passes.counts;
        passes.over = [0; MOST * LANES + 1];
        passes.ends[1] = source.lanes;
        let size = source.end - source.base;
        let mut left: u32 = if size < TINY {
            0b100_1100
        } else if size < SMALL {
            0b111_1100
        } else {
            0b111_1111
        };
        let mut fixed = u64::MAX;
        if size < SMALL {
            // The prices of the static codes are known from the start, so a single pass finds the smallest output with them.
            let first;
            (first, fixed) = self.fixed(0);
            if first >= fixed {
                // They may be the best ones, so their way has to be, too.
                (_, fixed) = self.fixed(1);
            }
            // No other codes would be better if they take much more for the symbols of this way.
            if 35 * fixed / 32 + 16 <= first {
                return 1;
            }
        }
        let (mut count, mut total) = (1, 0);
        self.passes.which = 0;
        while left != 0 {
            let number = left.trailing_zeros() as usize;
            left &= left - 1;
            self.passes.which += 1;
            if self.passes.which == 1 {
                // The first prices come from some bytes of the region. All symbols of matches are equally likely.
                self.passes.counts = self.passes.fronts[0];
                self.literals([0, self.source.lanes], 5);
            } else if BORDERS >> number & 1 != 0 && size >= LEAST {
                // Lanes of very small inputs have too few symbols for blocks of their own.
                count = prof!(ends, self.cut());
            }
            total = 0;
            for b in (1..=count).rev() {
                no_unrolling();
                total += self.block(b, number);
            }
        }
        if fixed <= total {
            // The static codes are the best ones after all.
            (count, self.passes.ends[1]) = (1, self.source.lanes);
            self.fixed(1);
        }
        count
    }

    /// Writes the blocks that end in the region. Their final way gets its tokens.
    #[inline(never)]
    fn write(&mut self, blocks: usize) -> Result<(), NoSpace> {
        // If the input goes on, the last lane is done again in the next region, as what comes behind it isn't known. So is the last block if it's short: the
        // one before goes on, too.
        let last = self.source.end == self.source.input.len();
        let start = *part(&self.passes.ends, blocks - 1);
        let lanes = if last {
            self.source.lanes
        } else if start > (MOST - 5) * LANES {
            start
        } else {
            MOST * LANES - 1
        };
        let (mut b, mut over, mut lane) = (1, 0, 0);
        loop {
            let Passes { way, bits, ends, segments, groups, .. } = &mut *self.passes;
            // Otherwise the compiler would keep a pointer for everything that has one of these numbers.
            (b, lane) = (hidden(b), hidden(lane));
            let is_end = lane == *part(ends, b);
            if way.least == 0 || lane == lanes {
                // This is the best end so far.
                (way.to, way.token) = (way.at, way.count);
                for (i, less) in way.less.iter_mut().enumerate() {
                    no_unrolling();
                    *less = part(bits, b)[i] as i32 - part(bits, b + 1)[i] as i32;
                }
            }
            if lane < lanes {
                // The best end of a block can also be in the first lane behind it.
                let bits = part(bits, b + is_end as usize);
                over = prof!(
                    collect,
                    part(segments, lane / LANES).walk(
                        &self.source,
                        bits,
                        lane % LANES,
                        over,
                        &mut groups[0][0],
                        Some(way)
                    )
                );
                if !is_end {
                    lane += 1;
                    continue;
                }
            }
            (way.sum, way.least) = (0, 0);
            let (to, token) = (way.to, way.token);
            if lane == lanes && !last && token <= LARGE {
                return Ok(());
            }
            // Only an empty input needs a block without tokens.
            if token > HEAD || self.source.base == self.source.end {
                self.passes.tally(token);
                let sizes = prof!(codes, self.price(b, 4, 24));
                prof!(write, self.stream.block(to, part(&self.passes.way.tokens, ..token), [sizes.0, sizes.1]))?;
            }
            // The tokens of the next block move to the start of the list.
            let way = &mut self.passes.way;
            let left = way.count - token + HEAD;
            mem::keep(way.tokens.as_flattened_mut(), &mut (way.count * 4), left * 4);
            way.count = left;
            // The last match goes on if it's a part of the next block.
            if way.start < token {
                way.offset = 0;
            } else {
                way.start -= token - HEAD;
            }
            if lane == lanes {
                return Ok(());
            }
            (b, lane) = (b + 1, lane + 1);
        }
    }

    /// One pass over a block, with prices from the symbols on its last way. Returns the size of that.
    #[inline(never)]
    fn block(&mut self, b: usize, number: usize) -> u64 {
        let is = |passes: usize| passes >> number & 1 != 0;
        let passes = &mut *self.passes;
        if is(MOMENTUM) {
            passes.count(b, 1);
            passes.old = passes.counts;
        }
        if passes.which > 1 {
            passes.count(b, 0);
        }
        if is(MOMENTUM) {
            for (now, &old) in passes.counts.iter_mut().zip(&passes.old) {
                no_unrolling();
                *now = (2 * *now as i32 - old as i32).max((*now as i32 + 7) >> 3) as u32;
            }
        }
        let (part, tries) = if is(TRIES) { (4, 3) } else { (if number == CUT { 32 } else { 48 }, 0) };
        let sizes = prof!(prices, self.price(b, part, tries));
        if number == CUT {
            self.trials(b);
        }
        self.pass(b, number);
        sizes.0.min(sizes.1)
    }

    /// Finds the way with the prices of the static codes, for all lanes as one block. Trials begin with the best prices for its symbols, too. Returns its
    /// size with other codes and with these.
    #[inline(never)]
    fn fixed(&mut self, number: usize) -> (u64, u64) {
        let passes = &mut *self.passes;
        passes.which = 1;
        mix(&passes.counts, &self.stream.constants.table, 0, &mut passes.bits[1]);
        self.pass(1, number);
        self.passes.count(1, 1);
        self.price(TRIAL - 1, 48, 0)
    }

    /// Finds new borders for the blocks. Returns how many blocks there are.
    #[inline(never)]
    fn cut(&mut self) -> usize {
        let Passes { borders, fronts, groups, ends, which, .. } = &mut *self.passes;
        borders.find(&fronts[0], part(&groups[*which % 2], ..self.source.lanes), self.source.rows, ends)
    }

    /// Counts some of the bytes in these lanes, up to about 32,768. Each symbol of a match comes as often as 1/2^`few` of them.
    #[inline(never)]
    fn literals(&mut self, lanes: [usize; 2], few: u32) {
        let Region { passes, source, .. } = self;
        let [mut at, end] = lanes.map(|lane| (source.base + lane * source.rows).min(source.end));
        let all = (end - at) as u32;
        let step = all / (1 << 15) + 1;
        for count in &mut passes.counts[LENGTHS..SYMBOLS] {
            no_unrolling();
            *count += ((all / step) >> few) + 1;
        }
        while at < end {
            no_unrolling();
            passes.counts[*part(source.input, at) as usize] += 1;
            at += step as usize;
        }
    }

    /// Gives a block the prices for the counted symbols, and returns its size with them and with the static codes. So many 64ths of the prices are the
    /// best possible ones, and the rest are those of codewords. With some `tries`, these are nearly the ones that it will have in the stream.
    #[inline(never)]
    fn price(&mut self, b: usize, mut part: u32, tries: usize) -> (u64, u64) {
        let Region { passes: Passes { counts, bits, lens, .. }, stream, .. } = self;
        counts[EOB] = 1;
        counts[ALL..SYMBOLS].fill(0);
        let bits = part_mut(bits, b);
        let other = size_with(counts, &stream.constants.table);
        // If Huffman's codes take much more than the static ones, others hardly ever take less than these.
        let size = lens.search(stream, counts, tries, 67 * other / 64);
        let mut table = stream.table();
        if other <= size {
            // The block will have the static codes.
            (table, part) = (&stream.constants.table, 0);
        }
        mix(counts, table, part, bits);
        (size, other)
    }

    /// Gives the trial block prices. Returns its size with the best codes.
    #[inline(never)]
    fn guess(&mut self) -> u64 {
        let (size, other) = self.price(TRIAL, 48, 0);
        size.min(other)
    }

    /// Finds better prices for a block. There are many sets of prices that lead to ways with just the symbols that they are right for, and some of
    /// them are better than others. So after a jump to other prices, some laps find the next such set. All of this only looks at a part of the block.
    #[inline(never)]
    fn trials(&mut self, b: usize) {
        // About an eighth of the block in its middle, but at least the lanes that it has in one segment
        let [from, end] = self.passes.lanes(b);
        let (size, rows) = (end - from, self.source.rows);
        let k = (from + size * 3 / 8) / LANES;
        let lanes = [from.max(k * LANES), end.min((k + ((size + 8 * LANES - 1) >> 8)) * LANES)];
        self.passes.ends[TRIAL - 1..=TRIAL].copy_from_slice(&lanes);
        let all = (size * rows) as u32;
        let some = ((lanes[1] - lanes[0]) as u32).max(1);
        self.passes.old = self.passes.counts;
        let laps = if self.source.end - self.source.base < SMALL {
            &LAPS[..3]
        } else {
            // If that's more than a third of it, the last rows of each lane are enough.
            self.source.few = ((all / (3 * some)) as usize).max(128).min(rows);
            self.passes.copy(b, TRIAL - 1);
            // Blocks with only a few KB are worth fewer laps.
            &LAPS[2..][..(all as usize >> 10).min(9)]
        };
        let times = 256 * all / (some * self.source.few as u32);
        let mut least = u64::MAX;
        for &lap in laps {
            no_unrolling();
            if lap != 0 {
                let from = lap >> 30 & 3;
                if from == 3 {
                    self.passes.counts = self.passes.fronts[1];
                    self.literals(lanes, 9);
                    self.guess();
                } else {
                    self.passes.copy(if from == 1 { b } else { TRIAL - 1 }, TRIAL);
                }
                for (i, bits) in self.passes.bits[TRIAL][LENGTHS..OFFSETS].iter_mut().enumerate() {
                    no_unrolling();
                    *bits = (*bits as i32
                        + if lap >> i & 1 != 0 { -((lap >> 32) as u16 as i32) } else { (lap >> 48) as i32 })
                    .max(0) as u16;
                }
            }
            self.pass(TRIAL, CUT);
            // The symbols of the block if all of it is like this part, with some of those that it had before
            self.passes.count(TRIAL, 1);
            let passes = &mut *self.passes;
            for (count, &old) in passes.counts.iter_mut().zip(&passes.old[..ALL]) {
                no_unrolling();
                *count = (*count * times + old * 16 + 255) >> 8;
            }
            let size = prof!(prices, self.guess());
            if size < least {
                least = size;
                self.passes.copy(TRIAL, b);
            }
        }
        self.source.few = rows;
    }

    /// One pass over a block: the cheapest ways with its prices, from the last lane to the first one, and the symbols on them.
    #[inline(never)]
    fn pass(&mut self, b: usize, number: usize) {
        let passes = &mut *self.passes;
        prof!(prices, passes.prices.set(part(&passes.bits, b)));
        let [from, end] = passes.lanes(b);
        for k in (from / LANES..(end + LANES - 1) >> 5).rev() {
            no_unrolling();
            self.pass_segment(b, number, k);
        }
    }

    /// The same for the lanes that the block has of a segment. Some passes also look for cheaper offsets.
    #[inline(never)]
    fn pass_segment(&mut self, b: usize, number: usize, k: usize) {
        let Region { passes, source, .. } = self;
        let [from, end] = passes.lanes(b);
        let Passes { bits, groups, prices, work, segments, over, which, .. } = &mut **passes;
        let bits = part(bits, b);
        let mut on = [0; LANES];
        for (lane, on) in on.iter_mut().enumerate() {
            no_unrolling();
            *on = (((k * LANES + lane).wrapping_sub(from) < end - from) as u8).wrapping_neg();
        }
        let picks = b != TRIAL && OFFERS >> number & 1 != 0;
        part_mut(segments, k).few = source.few;
        // Where lanes are short, what's behind them matters more. So it has to be from a pass with the same prices.
        let turns = if source.lanes == 1 || source.lanes > LANES || source.few < source.rows {
            1
        } else if number == 1 {
            16
        } else {
            2
        };
        let mut turn = 2 - turns;
        while turn < 2 + picks as i32 {
            no_unrolling();
            if turn < 2 {
                let (these, others) = there(segments.split_at_mut_checked(k + 1));
                let behind = if (k + 1) * LANES < source.lanes { others.first() } else { None };
                let change = prof!(path, part_mut(these, k).behind(behind, &on));
                if !change && turn > 2 - turns {
                    // Each lane would get the same steps again.
                    turn = 2;
                    continue;
                }
            }
            let segment = part_mut(segments, k);
            prof!(
                path,
                match source.cpu {
                    Some(cpu) => path(cpu, segment, work, prices, &on, turn == 2),
                    None => plain(segment, work, prices, &on, turn == 2),
                }
            );
            turn += 1;
        }
        let segment = part_mut(segments, k);
        if picks {
            prof!(select, segment.pick(source, bits, work.wanted()));
        }
        for lane in 0..LANES {
            no_unrolling();
            if on[lane] != 0 && number != PASSES - 1 {
                let at = k * LANES + lane;
                over[at + 1] =
                    prof!(walk, segment.walk(source, bits, lane, over[at], &mut groups[(*which + 1) % 2][at], None));
            }
        }
    }
}

impl Way {
    /// Goes on with the next step of the final way, and makes its tokens.
    ///
    /// The path has only chosen the symbol of each offset, so the nearest one that costs as little is looked for here. Matches in a row with the same
    /// offset are one that has been cut. Where two lanes meet, there can be more pieces than it needs, and literals between them that it has, too. So
    /// all of these are joined.
    #[inline(never)]
    fn push(&mut self, source: &Source, bits: &Bits, [first, second]: [usize; 2], len: usize) {
        let (at, old, literal) = (self.at, self.offset, second == EOB);
        let offset = if !literal {
            source.cheapest(at, len, bits, first - OFFSETS, 32)
        } else if self.least != 0 && part(source.input, at) == part(source.input, at - old) {
            old
        } else {
            0
        };
        if offset == 0 || offset != old {
            if self.sum <= self.least {
                (self.least, self.to, self.token) = (self.sum - 1, at, self.count);
            }
            (self.offset, self.long, self.start) = (offset, 0, self.count);
        } else if self.least == 0 {
            // It's the last match before this block or region that goes on here, so the block can only end in front of it.
            (self.least, self.to, self.token) = (-1, at - self.long, self.start);
        }
        // Behind the last block is none, so this can be any number there.
        self.sum = self.sum.wrapping_add(*part(&self.less, first)).wrapping_add(*part(&self.less, second));
        self.at += len;
        self.long += len;
        if literal {
            self.literal(first);
            return;
        }
        *part_mut(&mut self.tokens, self.start) = token(0, 0, offset as u32).to_le_bytes();
        // One or two bytes behind the last piece with 258 bytes cost less as literals than another match.
        let mut rest = self.long as u32 % MAX_MATCH as u32;
        if rest > 2 {
            rest = 0;
        }
        self.count = pairs(&mut self.tokens, self.start, self.long as u32 - rest);
        for &byte in part(source.input, self.at - rest as usize..self.at) {
            no_unrolling();
            self.literal(byte as usize);
        }
        if self.long > 2 * MAX_MATCH {
            // The first piece of it stays as it is.
            self.long -= MAX_MATCH;
            self.start += 2;
        }
    }

    #[inline(never)]
    fn literal(&mut self, byte: usize) {
        *part_mut(&mut self.tokens, self.count) = ((byte as u32) << ENTRY).to_le_bytes();
        self.count += 1;
    }
}

/// What a region is made from
struct Source<'a> {
    cpu: Option<Cpu>,
    finder: &'a Finder,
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
    /// The first offset of a match that costs as little as its symbol says, or the cheapest one of `steps` if there may be one that costs less
    #[inline(never)]
    fn cheapest(&self, at: usize, len: usize, bits: &Bits, symbol: usize, steps: usize) -> usize {
        let links: &[u16; WINDOW_SIZE + 1] = self.finder.back(len.min(find::TOP), self.finder.place(at));
        // What each symbol of an offset costs, and what the cheapest one farther away does. All of them are less than 32.
        let (prices, further): (&[u16; 32], &[u16; 32]) = (chunk(bits, OFFSETS), chunk(bits, SYMBOLS));
        let symbol = symbol % 32;
        let mut price = prices[symbol] + 1;
        let mut left = if further[symbol] < prices[symbol] { steps } else { 1 } as isize;
        let (mut far, mut best) = (0, 0);
        loop {
            no_unrolling();
            far += links[WINDOW_SIZE - far] as usize + 1;
            if far > WINDOW_SIZE {
                break;
            }
            let new = prices[offset_symbol(far as u32 - 1) % 32];
            // The lists only know the first bytes of longer ones.
            if new < price && find::same(self.input, at + find::TOP, at + len, far) {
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
