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
/// The same for a block without codes of its own: it's stored, or it has the static codes. Their header is smaller, but a
/// block should save a little more than that.
const PLAIN: i32 = 30 * 256;
/// About how much a literal takes with the static codes, and how much more a match does without its extra bits. Most
/// literals have 8 bits there, and some have 9.
const STATIC: [i32; 2] = [65 * 32, 4 * 256];

zeroable! {
    #[repr(C, align(16))]
    pub(super) struct Borders {
        /// A column for each start of the last block. First comes how often that has each symbol, with zeros in front
        /// of them and behind them.
        rows: [[u32; STARTS]; SYMBOLS + 4],
        /// Where the last block starts if there are only so many lanes, like in the row [`AT`]
        from: [u32; BLOCKS.next_power_of_two()],
        /// The symbols that a lane has
        some: [u16; 512],
    }
}
/// The row with how many literals and lengths there are
const SUMS: usize = ALL + 1;
/// The one with the size of everything in 1/256 bits
const SIZE: usize = SYMBOLS + 2;
/// The one that says where the block starts: the lower half is how many lanes there are before it, and the upper one is
/// how many blocks.
const AT: usize = SYMBOLS + 3;

impl Borders {
    /// Finds the best blocks for some lanes. If they are stored, each one takes `raw`, in 1/256 bits. In front of them
    /// is what's done already of a block that goes on, with its sums, or nothing. Returns how many blocks there are.
    #[inline(never)]
    pub(super) fn find(&mut self, front: &Counts, groups: &[Group], raw: i32, ends: &mut [usize; BLOCKS]) -> usize {
        // All starts are in front of the first lane at first, and have what's done already. How much that takes doesn't
        // matter, as all ways have it.
        let mut count = 0;
        for (row, &next) in self.rows.iter_mut().zip(front) {
            no_unrolling();
            *row = [count; STARTS];
            count = next;
        }
        // The best sizes if the last block is stored or has the static codes, and where that starts. At first, each other
        // one has a header that isn't counted. A block that goes on only has codes of its own: here, it takes more than a
        // new one, which takes its place at once.
        let first = if front[ALL] == 0 { PLAIN - HEADER } else { PLAIN + 1 };
        let mut plain = [(first, 0); 2];
        // The numbers of the starts from the first to the last one, with 4 bits for each
        let mut order = 0x7654_3210u32;
        let mut n = 0;
        loop {
            // Which start is the best one so far? And a new start takes the place of one that a neighbor makes
            // superfluous: both have nearly the same symbols, or one takes much more.
            let (mut least, mut start) = plain[(plain[1].0 < plain[0].0) as usize];
            let (mut out, mut most, mut newer) = (0, 0, (0, 0u32));
            let mut place = 4 * STARTS as u32;
            loop {
                no_unrolling();
                place -= 4;
                order = order.rotate_left(4);
                let k = order as usize % STARTS;
                let older = (self.rows[SIZE][k] as i32, self.rows[SUMS][k]);
                if older.0 < least {
                    (least, start) = (older.0, self.rows[AT][k]);
                }
                let (more, larger) =
                    if older.0 > newer.0 { (older.0 - newer.0, place) } else { (newer.0 - older.0, place + 4) };
                let each = (more as u32 + 30 * 256).wrapping_mul(4) / (newer.1.wrapping_sub(older.1) | 1);
                let score = (each as u64 * each as u64).wrapping_mul(newer.1.wrapping_neg() as u64);
                if score > most {
                    (most, out) = (score, larger);
                }
                newer = older;
                if place == 0 {
                    break;
                }
            }
            self.from[n % self.from.len()] = start;
            let Some(group) = groups.get(n) else { break };
            // A block that starts here has one more in front of it than the last one of the best way.
            let next = (start | 0xffff) + 1 + n as u32;
            let [all, matches] = *chunk::<2, _>(group, ALL);
            let fixed = -(all as i16 as i32 * STATIC[0] + matches as i16 as i32 * STATIC[1]);
            for (best, more) in plain.iter_mut().zip([raw, fixed]) {
                no_unrolling();
                if least + PLAIN < best.0 {
                    *best = (least + PLAIN, next);
                }
                best.0 += more;
            }
            let k = (order >> out) as usize % STARTS;
            order ^= (order ^ order >> 4) >> out << out;
            order |= (k as u32) << 28;
            (self.rows[AT][k], self.rows[SIZE][k]) = (next, (least + HEADER) as u32);
            n += 1;
            self.group(k, group);
        }
        // The way back
        let count = (self.from[n % self.from.len()] >> 16) as usize + 1;
        let mut b = count;
        while b > 0 {
            no_unrolling();
            *part_mut(ends, b) = n;
            n = self.from[n % self.from.len()] as u16 as usize;
            b -= 1;
        }
        count
    }

    /// Clears the column of a new start, and puts the symbols of a lane into the last block, for all of its starts.
    #[inline(never)]
    fn group(&mut self, k: usize, new: &Group) {
        let Borders { rows: [counts @ .., sizes, _], some, .. } = self;
        // The symbols that the lane has, without branches that CPUs can't predict. Behind them is one that doesn't
        // exist.
        let (mut n, mut s) = (0, 0);
        loop {
            no_unrolling();
            some[n % 512] = s as u16;
            let Some(&count) = new.get(s) else { break };
            counts[s + 1][k % STARTS] = 0;
            n += (count != 0) as usize;
            s += 1;
        }
        for &s in some.iter() {
            no_unrolling();
            let s = s as usize;
            // The symbol and its neighbors, with 4 starts at a time if there are vectors
            const N: usize = if path::VECTORS { 4 } else { 1 };
            const PARTS: usize = STARTS / N;
            let Some(rows) = counts.get_mut(s..s + 3) else { break };
            let rows = rows.as_flattened_mut().as_chunks_mut::<N>().0;
            let less = ROW - if s < EOB { LITERAL } else { OTHER };
            let mut i = 0;
            while i < PARTS {
                no_unrolling();
                let count = new[s] as i16 as i32;
                let row = rows[PARTS + i];
                // All bits if the block doesn't have a symbol. A new one is a row if it has no neighbors, and makes one
                // of two rows if it has both. This is how much less the header gets.
                let missing = |row: [u32; N]| row.map(|n| -((n == 0) as i32));
                let (new, left, right) = (missing(row), missing(rows[i]), missing(rows[2 * PARTS + i]));
                let head: [i32; N] = core::array::from_fn(|k| new[k] & (less + (left[k] + right[k]) * ROW));
                let now = row.map(|n| n.wrapping_add(count as u32));
                rows[PARTS + i] = now;
                // With the logarithm for the middle of both numbers, this is nearly the difference of n * log(n). A
                // product of numbers with 16 bits is fast on all CPUs.
                let more: [i32; N] = core::array::from_fn(|k| {
                    let middle = row[k].wrapping_add(now[k]);
                    log(if VECTORS { middle } else { (middle as i32).unsigned_abs() }) as i32 * count
                });
                let sizes = &mut sizes.as_chunks_mut::<N>().0[i];
                *sizes = core::array::from_fn(|k| sizes[k].wrapping_sub(more[k].wrapping_add(head[k]) as u32));
                i = hidden(i + 1);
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
    /// its end, also if it's stored or has the static codes
    struct Slow {
        counts: [i64; SYMBOLS + 2],
        sizes: [i64; 3],
    }

    impl Slow {
        fn new(before: i64) -> Slow {
            let plain = before + PLAIN as i64;
            Slow { counts: [0; SYMBOLS + 2], sizes: [before + HEADER as i64, plain, plain] }
        }
        /// The first one, with what's done already
        fn first(front: &Counts) -> Slow {
            let mut block = Slow::new(0);
            for (s, &count) in front[..ALL].iter().enumerate() {
                let count = count as i64;
                block.counts[s + 1] = count;
                block.counts[ALL + 1 + (s >= OFFSETS) as usize] -= count;
            }
            let plain = if front[ALL] != 0 { i64::MAX / 2 } else { (PLAIN - HEADER) as i64 };
            block.sizes = [0, plain, plain];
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
            for (&count, each) in group[ALL..].iter().zip(STATIC) {
                self.sizes[2] -= count as i16 as i64 * each as i64;
            }
        }
        fn size(&self) -> i64 {
            self.sizes.into_iter().min().unwrap()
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
            let mut front: Counts = [0; SYMBOLS + 8];
            if r.below(2) > 0 {
                let (times, before) = ([1, 1000][r.below(2)], lanes(r, 2, 3));
                for lane in before {
                    let more = lane.map(|count| (count as i16 as u32).wrapping_mul(times));
                    front.iter_mut().zip(more).for_each(|(all, count)| *all = all.wrapping_add(count));
                }
            }
            // What is in memory doesn't matter.
            let junk = r.below(1 << 20) as u32;
            (borders.rows, borders.from, borders.some) = ([[junk; STARTS]; _], [junk; _], [junk as u16; _]);
            let count = borders.find(&front, &groups, 200 * 2048, &mut ends);

            let (mut starts, mut best) = (std::vec![Slow::first(&front)], 0);
            for group in &groups {
                starts.push(Slow::new(best));
                starts.iter_mut().for_each(|start| start.add(group, 200));
                best = starts.iter().map(Slow::size).min().unwrap();
            }
            let (mut block, mut size, mut from) = (Slow::first(&front), 0, 0);
            for (b, &end) in ends[1..count + 1].iter().enumerate() {
                assert!(end > from || b == 0 && front[ALL] != 0, "{seed}: an empty block");
                groups[from..end].iter().for_each(|group| block.add(group, 200));
                size = block.size();
                (block, from) = (Slow::new(size), end);
            }
            assert_eq!(from, groups.len(), "{seed}");
            if few {
                assert_eq!(size, best, "{seed}");
            } else {
                all = [all[0] + size, all[1] + best];
            }
        }
        assert!(all[0] - all[1] <= all[1] / 5000, "{all:?}");
    }
}
