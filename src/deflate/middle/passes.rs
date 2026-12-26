//! The level above these: the nearest match of each length up to 16 and a longer one for each position, and the cheapest way through
//! all of them, in two passes
//!
//! 1. [`rows`] finds the matches of a region.
//! 2. [`ways`] finds the cheapest way through each group of 4096 positions. The first pass goes backwards through the groups, and only
//!    through half of each, to see which symbols come. The last pass goes forwards. Its prices come from the symbols of the groups around,
//!    above all of the next few, and it knows what it costs to go on behind each group.
//! 3. The last pass gives its matches to the stream, which makes blocks of them.
use super::rows::{FRONT, LONGEST, REGION, Rows, SETS};
use super::simd::*;
use super::ways::{self, BEHIND, GROUP, LITERAL, PLACES};
use super::*;
use crate::cpu::hidden;
use crate::deflate::batches::equal;
use crate::deflate::best::slot;
use crate::deflate::tokens::{LENGTHS, OFFSETS};
use crate::mem::zeroed;
#[cfg(test)]
use crate::mem::{Junk, spoil};
use alloc::boxed::Box;

/// How often it looks for the cheapest way
const PASSES: usize = 2;
const GROUPS: usize = REGION / GROUP;
/// Messages with fewer bytes than this get the prices of the static codes, because nearly all of them become blocks with these.
const SHORT: usize = 128;
/// What each symbol adds to its count. It is much more than what [`guess`](Passes::guess) says, so that this doesn't matter for long.
const ONE: u32 = 256;
type Counts = [u32; 512];
/// A group has at most a third as many matches.
const LIST: usize = GROUP / 2;
const _: () = assert!(LIST > GROUP / MIN_MATCH + 1 + Matches::SLACK);

zeroable! {
    /// The first numbers are what all others need, and each list begins where a page of memory does: the shortest code has these places.
    #[repr(C)]
    pub(crate) struct Passes {
        /// How often each symbol came in the groups that the pass has been through, times [`ONE`], and less with each group. There are more
        /// numbers than symbols.
        counts: Counts,
        /// The price of each symbol with its extra bits, and behind them those of all lengths - 3
        pub(super) prices: [u8; 2016],
        /// So many passes are left.
        passes: usize,
        /// The number of the first position in [`Rows::bytes`], which are [`FRONT`] more than those of the region. It may go around.
        first: u32,
        /// The matches of a group
        matches: Matches<[u32; 3 * LIST]>,
        /// How many bytes the first step from each position has, or 1 for a literal
        pub(super) steps: [u16; REGION],
        /// What it costs from there on up to the end of the region, with a [`LITERAL`]
        pub(super) costs: [u16; PLACES],
        pub(super) rows: Rows,
        /// The counts of the first pass for each group and those behind it
        behind: [Counts; GROUPS],
    }
}

simd! {
    #[inline(never)]
    pub(crate) fn compress(cpu, work: &mut Passes, stream: &mut Stream) -> Result<(), NoSpace> {
        let Segment { input, mut from, closed, known, .. } = stream.segment;
        // The finder for long matches never takes over: it would give text back, and the next region would begin there.
        (stream.price, stream.least) = (300, u32::MAX);
        let mut bits = SETS;
        if from == 0 {
            work.guess(input);
            work.first = WINDOW_SIZE as u32 + 1;
            if closed && input.len() <= 1 << 16 {
                // Smaller tables save more time than what they miss is worth. With 64 KB, it's half of all sets.
                bits = ((input.len() - (input.len() >> 16)) as u32 | 128).ilog2() - 1;
            }
        }
        loop {
            let size = prof!(search, work.rows.find(&mut work.first, bits, cpu, input, from, known));
            if !known {
                work.matches.base = from;
                work.costs[..size + BEHIND].fill(ways::FAR);
                work.costs[size] = LITERAL;
                let table = (from > 0 && size < SHORT).then_some(&stream.constants.table);
                work.passes = PASSES;
                while work.passes > 0 {
                    let mut i = 0;
                    let mut at = 0;
                    // An empty segment also needs a block.
                    loop {
                        // Otherwise, the compiler would write all this once for each pass.
                        let last = hidden(work.passes) == 1;
                        let group = (if last { i } else { size.saturating_sub(1) / GROUP - i }) % GROUPS;
                        let start = group * GROUP;
                        let mut end = size.min(start + GROUP);
                        let behind = &mut work.behind[group];
                        let counts = if last {
                            for (behind, counts) in behind.as_chunks_mut::<8>().0.iter_mut().zip(work.counts.as_chunks::<8>().0) {
                                no_unrolling();
                                behind.iter_mut().zip(counts).for_each(|(behind, count)| *behind += count);
                            }
                            behind
                        } else {
                            // The first pass is only there for the prices, so half of each group is enough. Nothing is known yet about
                            // the positions behind it, so no match goes on there.
                            end = (start + end).div_ceil(2);
                            work.costs[end] = LITERAL;
                            &work.counts
                        };
                        prof!(price, ways::set(&mut work.prices, counts, table));
                        prof!(find, ways::find(cpu.into(), work, start, end));
                        at = prof!(walk, work.walk(input, at.max(start), end));
                        i += 1;
                        if last {
                            prof!(join, stream.add(from + at, &work.matches))?;
                        } else {
                            work.behind[group] = work.counts;
                            at = if group == 0 { size } else { 0 };
                        }
                        if at >= size {
                            break;
                        }
                    }
                    work.passes -= 1;
                }
            }
            work.rows.go_on(size);
            from += size;
            if from >= input.len() {
                return Ok(());
            }
        }
    }
}

impl Passes {
    pub(crate) fn new() -> Option<Box<Passes>> {
        zeroed()
    }

    /// Puts junk into all that an earlier stream may have changed.
    #[cfg(test)]
    pub(crate) fn spoil(&mut self, junk: &mut Junk) {
        spoil(self, junk);
        self.rows.after_junk();
    }

    /// Whoever begins with many matches keeps them, even if literals are cheaper. So the first prices come from the number of different
    /// bytes, and a bit from how often each one comes.
    #[inline(always)]
    fn guess(&mut self, input: &[u8]) {
        for count in &mut self.counts {
            no_unrolling();
            *count = 1;
        }
        let mut some = 0;
        for &byte in input[..input.len().min(GROUP)].iter().step_by(4) {
            no_unrolling();
            let count = &mut self.counts[byte as usize];
            some += (*count == 1) as u32 * 8;
            *count = (*count).max(513) + 2;
        }
        for count in &mut self.counts[EOB..] {
            no_unrolling();
            *count = some;
        }
    }

    /// Goes on along the way from a position until it comes to the end of a group or behind it. Counts the symbols of that group, and
    /// lists its matches. Returns where that is.
    #[inline(always)]
    fn walk(&mut self, input: &[u8], mut at: usize, to: usize) -> usize {
        let Passes { rows, steps, counts, matches, .. } = self;
        // An input begins with prices that are a guess. Its first region forgets faster what comes from them.
        let shift = if matches.base == 0 { 2 } else { 3 };
        for count in counts.iter_mut() {
            no_unrolling();
            *count -= *count >> shift;
        }
        matches.count = 0;
        while at < to {
            no_unrolling();
            let (here, place) = (matches.base + at, at % REGION);
            let (mut symbol, mut len) = (rows.bytes[FRONT + place] as usize, steps[place] as usize);
            if len > 1 {
                // All longer ones have the same row.
                let row = (len - 1).min(LONGEST);
                let by = rows.near[row][WINDOW_SIZE + place] as usize + 1;
                let offset = &mut rows.symbols_at(place)[row.wrapping_sub(2) % 16];
                // Now and then, two strings have the same hash value, or one has that of an empty entry. One that is too far away never
                // comes here, because of its price, but this doesn't have to rely on that.
                if by <= here && by <= WINDOW_SIZE && equal(input, here + len, here, by) == len {
                    symbol = LENGTHS + slot(len.wrapping_sub(MIN_MATCH)).0;
                    counts[(OFFSETS + *offset as usize) % 512] += ONE;
                    matches.count += 1;
                    let i = matches.count % LIST;
                    let [starts, ends, offsets] = matches.parts::<LIST>();
                    (starts[i], ends[i], offsets[i]) = (at as u32, (at + len) as u32, by as u32);
                } else {
                    *offset = 31;
                    len = 1;
                }
            }
            counts[symbol % 512] += ONE;
            // Whatever the steps say, this ends.
            at += len.max(1);
        }
        at
    }
}
