//! The level above these: the nearest match of each length up to 16 and a longer one for each position, and the cheapest way through
//! all of them, in two passes
//!
//! 1. [`rows`] looks up all positions of a region in the tables that some of the lengths have, and finds the long matches. The other
//!    lengths follow when the ways get there, for [`PART`] positions at a time. What the first pass has of them stays for the last one.
//! 2. [`ways`] finds the cheapest way through each group of 4096 positions. The first pass goes backward through the groups, and only
//!    through a part of each, to see which symbols come. The last pass goes forward. Its prices come from the symbols of the groups around,
//!    above all of the next few, and it knows what it costs to go on behind each group.
//! 3. The last pass gives its matches to the stream, which makes blocks of them.
use super::rows::{self, FRONT, LONGEST, PART, PARTS, REGION, Rows};
use super::simd::*;
use super::ways::{self, BEHIND, GROUP, PLACES};
use super::*;
use crate::cpu::hidden;
use crate::deflate::batches::equal;
use crate::deflate::tables::length_slot;
use crate::deflate::tokens::{CAPACITY, LENGTHS, List, OFFSETS, VIEW};
#[cfg(test)]
use crate::mem::{Junk, spoil};
use core::mem::offset_of;

/// How often it looks for the cheapest way
const PASSES: usize = 2;
const GROUPS: usize = REGION / GROUP;
/// With so many bytes, a stream gets large tables.
pub(crate) const LARGE: usize = 1 << 14;
/// Messages with fewer bytes than this get the prices of the static codes, because nearly all of them become blocks with these.
const SHORT: usize = 128;
/// What each symbol adds to its count. With each group, a count gets smaller by an eighth, so it needs some bits for fractions.
const ONE: u32 = 256;
type Counts = [u32; 512];
/// A group has at most a third as many matches.
const LIST: usize = GROUP / 2;
const _: () = assert!(LIST > GROUP / MIN_MATCH + 1 + Matches::SLACK);

zeroable! {
    /// The first numbers are what all others need, and each list begins where a page of memory does: the shortest code has these places.
    #[repr(C)]
    pub(crate) struct Passes {
        /// How often each symbol came in the groups that the pass has been through, times [`ONE`] or more, and less with each group. There
        /// are more numbers than symbols.
        counts: Counts,
        /// The price of each symbol with its extra bits, and behind them those of all lengths - 3
        pub(super) prices: [u8; 2016],
        /// So many passes are left.
        passes: usize,
        /// The number of the first position in [`Rows::bytes`], which are [`FRONT`] more than those of the region. It may go around.
        first: u32,
        /// The smallest tables have 64 * 2^bits sets.
        bits: u32,
        /// The matches of a group
        matches: Matches<[u32; 3 * LIST]>,
        /// How many bytes the step from each position of a group has, or 1 for a literal
        pub(super) steps: [u16; GROUP],
        /// What it costs from there on up to the end of the region, with a [`LITERAL`](ways::LITERAL)
        pub(super) costs: [u16; PLACES],
        pub(super) rows: Rows,
        /// The counts of the first pass for each group and those behind it
        behind: [Counts; GROUPS],
    }
}

zeroable! {
    /// What a compressor has for this level
    #[repr(C)]
    pub(crate) struct Nine {
        pub(crate) passes: Passes,
        pub(crate) list: List<[[u8; 4]; CAPACITY + VIEW]>,
    }
}

// On the heap, a structure of at least 4 MB begins where a page of memory does. So in 64-bit programs, these lists do that, too.
const _: () = assert!(size_of::<Passes>() >= 1 << 22);
const _: () =
    assert!(size_of::<usize>() < 8 || offset_of!(Passes, steps) % 4096 == 0 && offset_of!(Passes, rows) % 4096 == 0);

simd! {
    pub(crate) fn compress(cpu, work: &mut Passes, stream: &mut Stream) -> Result<(), NoSpace> {
        let Segment { input, mut from, closed, mut known, .. } = stream.segment;
        // The finder for long matches never takes over: it would give text back, and the next region would begin there.
        (stream.price, stream.least) = (300, u32::MAX);
        if from == 0 {
            work.guess(input);
            work.first = WINDOW_SIZE as u32 + 1;
            // Smaller tables save more time and memory than what they miss is worth. With 64 KB, it's half of all sets. A stream begins with
            // the ones for 4 KB, until there is so much that all of it gets into larger ones.
            let len = if closed {
                input.len()
            } else if known || input.len() >= LARGE {
                1 << 17
            } else {
                4096
            };
            work.bits = ((len - (len >> 16)) as u32 | 512).ilog2().min(16) - 9;
        }
        loop {
            // Otherwise, the compiler would write all this once for each case.
            (from, known) = (hidden(from), hidden(known));
            let only = hidden(closed & (from == 0) & (input.len() <= REGION));
            let size = prof!(search, work.rows.find(&mut work.first, work.bits, cpu, input, from, only, known));
            if !known {
                work.matches.base = from;
                // What isn't known yet costs as much as the end, which is nothing. So the first pass lets matches go on there.
                work.costs[..size + 1].fill(ways::NOTHING);
                work.costs[size + 1..][..BEHIND].fill(ways::FAR);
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
                        // The first pass is only there for the prices, so a part of each group is enough: an eighth of it if the input has
                        // more than 64 KB, a quarter above 32 KB, and otherwise half. In the two smaller ones, each symbol counts twice.
                        let less = work.bits.max(5) - 4;
                        // The parts of a group have places from this one on down. The first pass has those that it makes one group after the
                        // other, so that the last one finds them there. What only that one makes takes the places of the groups before,
                        // which it doesn't need any more.
                        let first = (start + (start >> less)) / PART + GROUP / PART - 1;
                        let half = start + (GROUP >> less);
                        let (made, end, one) = if last { (half, start + GROUP, ONE) } else { (0, half, ONE << (less / 2)) };
                        let end = size.min(end);
                        let behind = &mut work.behind[group];
                        let counts = if last {
                            for (behind, counts) in behind.as_chunks_mut::<8>().0.iter_mut().zip(work.counts.as_chunks::<8>().0) {
                                no_unrolling();
                                behind.iter_mut().zip(counts).for_each(|(behind, count)| *behind += count);
                            }
                            behind
                        } else {
                            &work.counts
                        };
                        let table = (end < SHORT).then_some(&stream.constants.table);
                        prof!(price, ways::set(&mut work.prices, counts, table));
                        // No position is so near to the first place that a match could end there.
                        let (mut to, mut cut) = (end, usize::MAX);
                        while to > start {
                            no_unrolling();
                            let part = (to - 1) / ROWS * ROWS;
                            let place = first.wrapping_sub(part / PART);
                            if (to == end || to % PART == 0) && part >= made {
                                prof!(offsets, rows::fill_in(cpu.into(), &mut work.rows, input, from, part / PART * PART, place));
                            }
                            cut = prof!(find, ways::find(cpu.into(), work, part, to, cut, place));
                            to = part;
                        }
                        at = prof!(walk, work.walk(input, at.max(start), end, one, first));
                        i += 1;
                        if last {
                            prof!(join, stream.add(&mut work.matches, from + at))?;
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
            from += size;
            if from < input.len() || !closed {
                work.rows.go_on(size, from);
            }
            if from >= input.len() {
                return Ok(());
            }
        }
    }
}

impl Passes {
    /// Puts junk into all that an earlier stream may have changed.
    #[cfg(test)]
    pub(crate) fn spoil(&mut self, junk: &mut Junk) {
        spoil(self, junk);
    }

    /// Guesses how often each symbol comes: of the literals, mostly those that are among the first bytes. If all of them cost the same,
    /// noise with few symbols would become matches, and its literals would look expensive from then on.
    #[inline(always)]
    fn guess(&mut self, input: &[u8]) {
        let (literals, others) = self.counts.split_at_mut(256);
        for (literal, other) in literals.iter_mut().zip(others) {
            no_unrolling();
            (*literal, *other) = (1, 40);
        }
        for &byte in input.iter().take(1024) {
            no_unrolling();
            literals[byte as usize] = ONE;
        }
    }

    /// Goes on along the way from a position until it comes to the end of a group or behind it. Counts the symbols of that group, each
    /// as `one`, and lists its matches. `first` is where the group has its first part. Returns where the way is.
    #[inline(always)]
    fn walk(&mut self, input: &[u8], mut at: usize, to: usize, one: u32, first: usize) -> usize {
        let Passes { rows, steps, counts, matches, .. } = self;
        for count in counts.iter_mut() {
            no_unrolling();
            *count -= *count >> 3;
        }
        // `matches.count` is only written at the end. Apple's CPUs seem to take a place for another one that is a multiple of 16 KB away: if the
        // loop wrote it for each match, and what it reads from the stack were at such a place, level 9 would take up to 55% more time.
        let (mut count, base) = (0, matches.base);
        while at < to {
            no_unrolling();
            let (here, place) = (base + at, at % REGION);
            let mut symbol = rows.bytes[FRONT + place] as usize;
            let len = steps[at % GROUP] as usize;
            // Whatever the steps say, this ends. For literals, the CPU doesn't wait for their length.
            let mut next = at + 1;
            if len > 1 {
                let part = &rows.parts[first.wrapping_sub(at / PART).min(PARTS - 1)];
                let near = part.near[(len - MIN_MATCH).min(LONGEST - MIN_MATCH)][at % PART] as usize;
                let by = pick(len > LONGEST, rows.hash[place] as usize >> 16, near) + 1;
                // Now and then, two strings have the same hash value, or one has that of an empty entry. One that is too far away never
                // comes here, because of its price, but this doesn't have to rely on that. Up to 16 bytes are one comparison.
                if by <= here && by <= WINDOW_SIZE && equal(input, here + len.max(16), here, by) >= len {
                    symbol = LENGTHS + length_slot(len.wrapping_sub(MIN_MATCH)).0;
                    counts[(OFFSETS + offset_symbol(by as u32 - 1)) % 512] += one;
                    count += 1;
                    let i = count % LIST;
                    let [starts, ends, offsets] = matches.parts::<LIST>();
                    next = at + len;
                    (starts[i], ends[i], offsets[i]) = (at as u32, next as u32, by as u32);
                }
            }
            counts[symbol % 512] += one;
            at = next;
        }
        matches.count = count;
        at
    }
}
