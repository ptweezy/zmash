//! The borders of blocks: a shortest path over the lanes. The best way to the end of a lane is the best one to where
//! its last block starts, and that block. It takes the information in its symbols, and a header that depends on which
//! ones it has. Each lane could be the first one of the last block, but only a few of them are in the running at a
//! time.
use super::walk::Group;
use super::*;
use crate::deflate::simd::VECTORS;

/// So many starts of the last block are in the running.
const STARTS: usize = 8;
/// Offsets have only 30 symbols. The last two are the sums of both alphabets. They are negative numbers, which makes
/// them symbols like the others: one more of them makes everything else longer.
pub(super) const ALL: usize = SYMBOLS - 2;

/// About how large a header is, in 1/256 bits: so much for each block, for each literal and each other symbol that it
/// has, and for each row of them. The sums are a row, too.
const HEADER: i32 = 23_000;
const LITERAL: i32 = 512;
const OTHER: i32 = 1024;
const ROW: i32 = 576;
/// The same for a block that is stored
const STORED: i32 = 48 * 256;
/// If a block that goes on has more symbols than this, only half of them count. Then twice their number, together with
/// those of a region, is never more than 2^21. Up to there, the logarithm is the same on all CPUs.
const HALF: u32 = (1 << 20) - (MOST * SEGMENT) as u32;

zeroable! {
    // What is used the most comes first, which makes instructions shorter.
    #[repr(C)]
    pub(super) struct Borders {
        /// For each start of the last block: how many groups there are before it, and the size of everything in 1/256
        /// bits, also if that block is stored
        at: [i32; STARTS],
        sizes: [i32; STARTS],
        stored: [i32; STARTS],
        /// The last group with each symbol, and a 0 on both sides. The first group is 1.
        last: [i32; SYMBOLS + 2],
        /// How often each symbol comes since each start. If it hasn't been seen since then, this is an old number.
        counts: [[u32; STARTS]; SYMBOLS],
        /// Where the last block begins if there are only so many groups
        from: [u32; BLOCKS.next_power_of_two()],
        /// The symbols that a group has
        some: [u16; 512],
    }
}

impl Borders {
    /// Finds the best blocks for some lanes, which have so many bytes each. In front of them is what's done already of
    /// a block that goes on, or nothing. Returns how many blocks there are.
    #[inline(always)]
    pub(super) fn find(&mut self, front: &Counts, groups: &[Group], part: usize, ends: &mut [usize; BLOCKS]) -> usize {
        // The front is the first group. All starts are at its begin at first, and its size doesn't matter, as all ways
        // have it. A block that goes on is never stored. And if the front is empty, no block is only that, because one
        // that begins with it is a bit cheaper than one behind it.
        let (raw, before) = (part as i32 * 2048, sum(front));
        (self.at, self.sizes) = ([0; STARTS], [0; STARTS]);
        self.stored = [STORED - 16 - raw + (((before > 0) as i32) << 30); STARTS];
        (self.last[0], self.last[SYMBOLS + 1]) = (0, 0);
        let mut sums = [0u32; 2];
        for symbol in 0..SYMBOLS {
            no_unrolling();
            let mut count = front[symbol] >> (before > HALF) as u32;
            if symbol < ALL {
                let sum = &mut sums[(symbol >= OFFSETS) as usize];
                *sum = sum.wrapping_sub(count);
            } else {
                count = sums[symbol - ALL];
            }
            (self.counts[symbol], self.last[symbol + 1]) = ([count; STARTS], count.min(1) as i32);
        }
        let mut n = 1;
        // The numbers of the starts from the first to the last one, with 4 bits for each
        let mut order = 0x7654_3210u32;
        loop {
            // Which start is the best one so far? The lowest bits of its size get its number. And a new start takes the
            // place of one that a neighbor makes superfluous: both have nearly the same symbols, or one takes much
            // more. (A start without symbols still has an old sum here, which does no harm.)
            let (mut least, mut out, mut most, mut newer) = (i32::MAX, 0, 0, (0, 0u32));
            let mut place = hidden(4 * STARTS as u32);
            loop {
                no_unrolling();
                place -= 4;
                let k = (order >> place) as usize % STARTS;
                self.stored[k] += raw;
                let older = (self.sizes[k].min(self.stored[k]), self.counts[ALL][k]);
                least = least.min(older.0 & !15 | k as i32);
                let more = older.0 - newer.0;
                let each = (more.unsigned_abs() + 30 * 256).wrapping_mul(4) / (newer.1.wrapping_sub(older.1) | 1);
                let score = (each as u64 * each as u64).wrapping_mul(newer.1.wrapping_neg() as u64);
                if score > most {
                    (most, out) = (score, if more > 0 { place } else { place + 4 });
                }
                newer = older;
                if place == 0 {
                    break;
                }
            }
            self.from[n % self.from.len()] = self.at[least as usize % STARTS] as u32;
            let Some(group) = groups.get(n - 1) else { break };
            let (k, low) = ((order >> out) as usize % STARTS, (1 << out) - 1);
            order = order & low | order >> 4 & !low | (k as u32) << 28;
            least &= !15;
            (self.at[k], self.sizes[k], self.stored[k]) = (n as i32, least + HEADER, least + STORED);
            n += 1;
            self.group(n as i32, group);
        }
        // Backward from start to start, where each one learns the end of its block. Then in order
        let mut next = 0;
        while n > 0 {
            no_unrolling();
            let place = n % self.from.len();
            (n, next) = (core::mem::replace(&mut self.from[place], next as u32) as usize, n);
        }
        let mut count = 0;
        for end in &mut ends[1..] {
            no_unrolling();
            if next == 0 {
                break;
            }
            (*end, next) = (next - 1, self.from[next % self.from.len()] as usize);
            count += 1;
        }
        count
    }

    /// Puts the symbols of a group into the last block, for all of its starts.
    #[inline(never)]
    fn group(&mut self, group: i32, new: &Group) {
        // The compiler would unroll the innermost loop if it knew the number of starts.
        let starts = 4 * (hidden(1usize) % 2 + 1);
        let Borders { at, sizes, last, counts, some, .. } = self;
        // The symbols that the group has, without branches that CPUs can't predict
        let mut n = 0;
        for (s, &count) in new.iter().enumerate() {
            no_unrolling();
            some[n % 512] = s as u16;
            n += (count != 0) as usize;
        }
        for &s in &some[..n % 512] {
            no_unrolling();
            let s = (s as usize).min(SYMBOLS - 1);
            let count = new[s] as i16 as u32;
            let each = if s < EOB { LITERAL } else { OTHER };
            let (left, right) = (last[s], last[s + 2]);
            let last = core::mem::replace(&mut last[s + 1], group);
            let starts = at[..starts].as_chunks::<4>().0.iter().zip(sizes[..starts].as_chunks_mut::<4>().0);
            for (row, (at, sizes)) in counts[s].as_chunks_mut::<4>().0.iter_mut().zip(starts) {
                no_unrolling();
                let weight = hidden(count.wrapping_neg()) as i16 as i32;
                // All bits if the block doesn't have a symbol. A new one is a row if it has no neighbors, and makes one
                // of two rows if it has both.
                let missing = |last: i32| -> [i32; 4] { core::array::from_fn(|k| -((at[k] >= last) as i32)) };
                let (new, left, right) = (missing(last), missing(left), missing(right));
                let head: [i32; 4] =
                    core::array::from_fn(|k| new[k] & (each - ROW + (left[k] & ROW) + (right[k] & ROW)));
                let before: [u32; 4] = core::array::from_fn(|k| row[k] & !new[k] as u32);
                *row = before.map(|n| n.wrapping_add(count));
                // With the logarithm for the middle of both numbers, this is nearly the difference of n * log(n). A
                // product of numbers with 16 bits is fast on all CPUs.
                let more = before.map(|n| {
                    let middle = n.wrapping_mul(2).wrapping_add(count);
                    log(if VECTORS { middle } else { (middle as i32).unsigned_abs() }) as i32 * weight
                });
                *sizes = core::array::from_fn(|k| sizes[k].wrapping_add(more[k]).wrapping_add(head[k]));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::deflate::tests::Random;
    use std::vec::Vec;

    /// A block in a simple version of the search: its counts with a 0 on both sides, and the size of everything up to
    /// its end, also if it's stored
    struct Slow {
        counts: [i64; SYMBOLS + 2],
        sizes: [i64; 2],
    }

    impl Slow {
        fn new(before: i64) -> Slow {
            Slow { counts: [0; SYMBOLS + 2], sizes: [before + HEADER as i64, before + STORED as i64] }
        }
        /// The first one, with what's done already
        fn first(front: &Counts) -> Slow {
            let mut block = Slow::new(0);
            for (s, &count) in front[..ALL].iter().enumerate() {
                let count = if sum(front) > HALF { count / 2 } else { count } as i64;
                block.counts[s + 1] = count;
                block.counts[ALL + 1 + (s >= OFFSETS) as usize] -= count;
            }
            block.sizes = [0, if sum(front) > 0 { i64::MAX / 2 } else { STORED as i64 }];
            block
        }
        fn add(&mut self, group: &Group, bytes: usize) {
            for (s, &count) in group.iter().enumerate().filter(|x| *x.1 > 0) {
                let (count, before) = (count as i16 as i64, self.counts[s + 1]);
                if before == 0 {
                    let rows = 1 - [s, s + 2].iter().filter(|&&s| self.counts[s] != 0).count() as i64;
                    self.sizes[0] += (if s < EOB { LITERAL } else { OTHER }) as i64 + rows * ROW as i64;
                }
                self.sizes[0] -= count * log((2 * before + count).unsigned_abs() as u32) as i64;
                self.counts[s + 1] += count;
            }
            self.sizes[1] += bytes as i64 * 2048;
        }
        fn size(&self) -> i64 {
            self.sizes[0].min(self.sizes[1])
        }
    }

    /// The lanes of some blocks, at most so many blocks with so many lanes each
    fn lanes(r: &mut Random, blocks: usize, most: usize) -> Vec<Group> {
        let mut lanes = std::vec![];
        for _ in 0..1 + r.below(blocks) {
            // Those with all literals have to be stored.
            let kinds = if r.below(4) == 0 { 256 } else { 1 + r.below(60) };
            let (base, literals) = (r.below(256), if kinds == 256 { 100 } else { r.below(100) });
            for _ in 0..1 + r.below(most) {
                let mut lane = [0; SYMBOLS];
                for _ in 0..if kinds == 256 { 200 } else { r.below(200) } {
                    if r.below(100) < literals {
                        lane[(base + r.below(kinds)) % 256] += 1;
                    } else {
                        lane[EOB + 1 + r.below(1 + kinds % 29)] += 1;
                        lane[OFFSETS + r.below(1 + kinds % 30)] += 1;
                        lane[ALL + 1] -= 1;
                    }
                    lane[ALL] -= 1;
                }
                lanes.push(lane.map(|count: i16| count as u16));
            }
        }
        lanes
    }

    /// With few lanes, the search finds the best blocks. With many, they are nearly as good.
    #[test]
    fn finds_the_best_blocks() {
        let mut borders: Heap<Borders> = Heap::new().unwrap();
        let mut ends = [0; BLOCKS];
        let mut all = [0; 2];
        for seed in 0..if cfg!(miri) { 4 } else { 400 } {
            let r = &mut Random::new(seed);
            let few = seed % 4 < 3;
            let groups = if few { lanes(r, 4, 2) } else { lanes(r, 20, 32) };
            let mut front = [0; SYMBOLS + 8];
            if r.below(2) > 0 {
                let (times, before) = ([1, 1000][r.below(2)], lanes(r, 2, 3));
                for lane in before {
                    front[..ALL].iter_mut().zip(&lane).for_each(|(all, &count)| *all += count as u32 * times);
                }
            }
            // What is in memory doesn't matter.
            let junk = r.below(1 << 20) as u32;
            (borders.last, borders.from) = ([junk as i32; _], [junk; _]);
            (borders.counts, borders.some) = ([[junk; STARTS]; SYMBOLS], [junk as u16; _]);
            let count = borders.find(&front, &groups, 200, &mut ends);

            let (mut starts, mut best) = (std::vec![Slow::first(&front)], 0);
            for group in &groups {
                starts.push(Slow::new(best));
                starts.iter_mut().for_each(|start| start.add(group, 200));
                best = starts.iter().map(Slow::size).min().unwrap();
            }
            let (mut block, mut size, mut from) = (Slow::first(&front), 0, 0);
            for (b, &end) in ends[1..count + 1].iter().enumerate() {
                assert!(end > from || b == 0 && sum(&front) > 0, "{seed}: an empty block");
                groups[from..end].iter().for_each(|group| block.add(group, 200));
                size = block.size();
                (block, from) = (Slow::new(size), end);
            }
            assert_eq!(from, groups.len(), "{seed}");
            if few {
                // The search leaves out the lowest bits of each size.
                assert!(size - best <= 16 * groups.len() as i64, "{seed}: {size} instead of {best}");
            } else {
                all = [all[0] + size, all[1] + best];
            }
        }
        assert!(all[0] - all[1] <= all[1] / 5000, "{all:?}");
    }
}
