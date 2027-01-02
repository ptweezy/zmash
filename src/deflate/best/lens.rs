//! Codes whose lengths take few bits in the header
//!
//! What a length takes there depends on all the others, and which lengths are the best depends on what they take. So [`Lens::search`] goes in
//! circles. A shortest path finds the lengths with which a block takes the least if they cost what they did in the last header. How much of
//! the code space they take isn't fixed there, it only has a price. So Huffman's algorithm then makes a code that is like them and takes all
//! of the space, and this code has the next header.
//!
//! Bits are whole numbers here, with a few more digits behind the point for smaller blocks. So the codes are the same on all CPUs, also on those
//! without floating-point numbers.
//!
//! Numbers are [`hidden`] where the compiler would write something twice, or in a longer way, if it knew them.
use super::numbers::{Numbers, numbers};
use super::*;
use core::mem::offset_of;

/// The whole code space: a codeword of n bits takes 2^-n of it.
const WHOLE: u32 = 1 << 15;
/// Up to so many unused symbols in a row can all get codewords, as runs are short in the header.
const GAP: usize = 12;
/// When a multiple of four tries is left, the search starts again: as if the last header had other codewords, whose lengths come from this number.
/// Many of them are long then.
const OTHER: u64 = -0x050b_8821i64 as u64;
/// This is the number of the first symbol in the tree. The pairs of each alphabet have the numbers in front of its symbols. Those below 256 are
/// for the classes, and 0 stands for nothing.
const TREE: usize = 256 + OFFSETS;
/// Everything weighs so little that it's in a class before this one.
const LAST: u32 = 8 * 127 + 256;
/// The first step of literals and lengths. The first one of offsets is 64 places behind it. The steps go on in front of these.
const FIRST: usize = 319;

/// What the shortest path has for a symbol, in 32 places. The first 12 are for the lengths from 1 to 12: the least that everything up to here
/// takes if the symbol has that length. From `NOW` on, there is the same for each of them, minus what the codewords would take if all symbols
/// had that length.
type Step = [i32; 32];
/// The least of the first 12
const LEAST: usize = 12;
/// Its number
const SYMBOL: usize = 14;
/// If its length isn't a repeated one, the last symbol before it that has a codeword is that of the step behind this one.
const BACK: usize = 15;
const NOW: usize = 16;
/// How often the symbol comes, and that times 2, 3 and 4
const TIMES: usize = 28;
/// What takes nothing has this number. All others are up to 1.4 * 2^30 less or 2^27 more. As all of its bytes are the same, it's fast to fill
/// memory with it.
const NOTHING: i32 = 0x6060_6060;
/// Costs in the header are so much higher, or else [`Numbers::less`] couldn't compare them. What is added to them is so much lower.
const MORE: i32 = 1 << 23;
/// The whole code space never costs more than this.
const DEAREST: i32 = 1 << 23;

zeroable! {
    #[repr(C, align(64))]
    pub(crate) struct Lens {
        /// For literals and lengths, and for offsets: what the whole code space costs, and which number the steps end in front of
        prices: [i32; 2],
        ends: [u16; 2],
        /// A bit is 1 << `shift`.
        shift: u32,
        /// For each symbol of the header: what it takes there with its extra bits
        head: [i32; 20],
        /// For each length: what its part of the code space costs
        space: [i32; 20],
        /// What each symbol and pair weighs until it becomes a part of a pair. These are negative numbers, because nothing comes last.
        weights: [i32; TREE + 512],
        /// The code with which the block takes the least so far. It's here because x86-64 CPUs are slow with places that are 4 KB apart.
        best: Counts,
        /// The first symbol of each class. For each symbol: the next one in its class, then the pair that it is a part of, and at last its part of
        /// the code space. The last 12 numbers are only there so that the steps begin where a line of the cache does.
        above: [u32; 1024 + 12],
        steps: [Step; 512 + 8],
    }
}
// Some CPUs take longer for four numbers that are in two of these lines.
const _: () = assert!(offset_of!(Lens, steps) % 64 == 0);

/// 8 times the binary logarithm of a weight, with straight lines between the powers of two, rounded down, plus 8 * 127. These are the highest bits
/// of a floating-point number.
#[inline(always)]
fn class_of(weight: i32) -> u32 {
    let x = (weight & i32::MAX) as u32;
    let zeros = x.leading_zeros();
    8 * (157 - zeros) + (x << zeros >> 28)
}

impl Lens {
    /// Looks for codes with which a block takes few bits together with its header, makes them, and returns how many bits that is. The first ones
    /// are Huffman's. So many `tries` come after these, but none if they take more than `most` bits. They start from the header that the last
    /// search has left in the stream.
    #[inline(never)]
    pub(super) fn search(&mut self, stream: &mut Stream, counts: &Counts, tries: usize, most: u64) -> u64 {
        let (mut tries, mut least, mut start) = (tries as i32, !0u32, stream.guessed());
        // Each symbol takes at least 5 bits with the static codes, and `most` is a bit more than all of them together. So the number of symbols is
        // never more than 2^22 after the shift. Where there is none, a block never has more than 2^21 of them.
        self.shift = (most as u32 | 0x7fff).leading_zeros().saturating_sub(8);
        loop {
            no_unrolling();
            let code = if tries < 0 {
                &self.best
            } else {
                for k in 0..19 {
                    no_unrolling();
                    self.head[k] =
                        ((stream.len_cost(k) as i32 + EXTRA[PRECODE - EOB - 1 + k] as i32) << self.shift) + MORE;
                }
                // The offsets come first, as their pairs have numbers of lengths.
                let mut i = hidden(1);
                loop {
                    no_unrolling();
                    if least == !0 {
                        self.list(counts, i, most as u32 >> 17)
                    } else {
                        self.find(numbers(), i)
                    }
                    // Sorting takes no more than about half a step for each byte that the block has with the static codes.
                    shortest(&mut self.weights, &mut self.above, i, 31 * (tries as usize % 2), most as u32 / 16);
                    if i == 0 {
                        break chunk(&self.above, TREE);
                    }
                    i -= 1;
                }
            };
            let size = stream.size(counts, code) as u32;
            if size < least {
                (least, self.best) = (size, *chunk(&self.above, TREE));
            }
            if tries <= 0 || least > most as u32 {
                if size <= least {
                    return least as u64;
                }
                // With -1 tries, the best code is made again.
                tries = 0;
            }
            tries -= 1;
            if tries % 4 == 0 && tries > 0 {
                start = OTHER.wrapping_mul(tries as u64);
            }
            if start != 0 {
                stream.guess(core::mem::take(&mut start));
            }
        }
    }

    /// Lists the symbols of an alphabet that a block has, and those in short gaps between them. Each symbol weighs as much as it is there, and so
    /// much `more`. Otherwise, rare ones in large blocks would often get codewords with more than 14 bits, and what makes codes without these takes
    /// up to 15% more for the others.
    #[inline(never)]
    fn list(&mut self, counts: &Counts, i: usize, more: u32) {
        let Lens { prices, ends, shift, weights, steps, .. } = self;
        let i = i % 2;
        let (mut symbol, last) = (i * OFFSETS, OFFSETS + i * COLUMNS - 1);
        let first = FIRST + 2 * hidden(i * COLUMNS);
        // Behind the first step, there are some that take nothing.
        steps[first % 512 + 1..][..6].as_flattened_mut().fill(NOTHING);
        // The place for the next symbol, and the one behind the last used symbol. After a long gap, it goes on there.
        let (mut end, mut used, mut sum) = (first, first, 0);
        loop {
            no_unrolling();
            let times = (counts[symbol] << *shift) as i32;
            sum += times;
            weights[TREE + symbol] = 0;
            if times != 0 {
                no_unrolling();
                weights[TREE + symbol] = i32::MIN + times + (more << *shift) as i32;
                if used > end + GAP {
                    end = used;
                }
                used = end - 1;
            }
            let step = &mut steps[end % 512];
            step[SYMBOL] = symbol as i32;
            *chunk_mut(step, TIMES) = [times, 2 * times, 3 * times, 4 * times];
            end -= 1;
            if symbol >= last {
                break;
            }
            symbol += 1;
        }
        (ends[i], prices[i]) = (used as u16, sum / 2 * 3);
    }

    /// Finds the best lengths of an alphabet for the last header and price. Then each symbol gets a weight with which Huffman's code has the
    /// same lengths, unless others are nearly as good.
    #[inline(never)]
    fn find<C: Numbers>(&mut self, cpu: C, i: usize) {
        let Lens { prices, ends, head, space, weights, steps, .. } = self;
        let i = i % 2;
        // The code space of literals and lengths costs more than a run can save.
        let far = prices[0];
        let mut k = 0;
        while k < 19 {
            no_unrolling();
            space[k] = prices[i] >> k;
            k = hidden(k + 1);
        }
        let [zero, again, zeros] = [head[0] - MORE, head[16] - MORE, head[17] - MORE];
        let repeat = again;
        let again = cpu.all(again);

        let (first, end) = (FIRST + i * 64, ends[i] as usize);
        if end >= first {
            return;
        }
        // What the places up to here take without a header, if all have the same length
        let mut sums = [0; 12];
        let mut at = first;
        let more = cpu.all(-MORE);
        // The least that everything takes up to here, and up to the last used symbol, whose step is in front of `back`. These are `MORE` less, and
        // all numbers of a vector are the same. What zeros take since then
        let (mut least, mut run, mut back) = (cpu.all(NOTHING - MORE), 0, at);
        let mut before = least;
        loop {
            no_unrolling();
            let Some([step, last, _, d, c, b, a]) = steps[at % 512..].first_chunk_mut::<7>() else { break };
            if last[TIMES] != 0 {
                no_unrolling();
                (before, run, back) = (least, 0, at);
            }
            // After a long gap, and at the beginning, everything seems to take less, so that no run goes over that.
            if step[SYMBOL] != last[SYMBOL] + 1 {
                no_unrolling();
                before = cpu.sub(before, cpu.all(far));
            }
            // Perhaps none of the symbols since the last used one have codewords.
            let none = cpu.add(before, cpu.all(run.min(zeros)));
            step[BACK] = if cpu.first(none) < cpu.first(least) { back } else { at } as i32;
            run += zero;
            least = cpu.less(none, least);
            let mut times = cpu.load(chunk(step, TIMES - 8), 8 / C::N);
            let next = cpu.all(C::N as i32 * step[TIMES]);
            // The least with a length that is repeated, and with one that is sent as it is, but without `least`
            let (mut old, mut new) = (cpu.all(0x7f << 24), cpu.all(0x7f << 24));
            for q in 0..12 / C::N {
                no_unrolling();
                let (head, space) = (cpu.load(chunk(head, 1), q), cpu.load(chunk(space, 1), q));
                let [a, b, c, d] = [&*a, &*b, &*c, &*d].map(|step| cpu.load(chunk(step, NOW), q));
                let sum = cpu.load(&sums, q);
                let same = cpu.add(cpu.less(cpu.less(cpu.less(a, b), c), d), again);
                let now = cpu.less(same, cpu.add(cpu.sub(head, sum), least));
                cpu.store(chunk_mut(step, NOW), q, now);
                let own = cpu.add(space, times);
                let sum = cpu.add(sum, own);
                cpu.store(&mut sums, q, sum);
                (old, new) = (cpu.less(old, cpu.add(sum, same)), cpu.less(new, cpu.add(head, own)));
                cpu.store(chunk_mut(step, 0), q, cpu.add(sum, now));
                times = cpu.add(times, next);
            }
            // Each place waits for the least of the one before. This way, that's only a few steps.
            least = cpu.least(cpu.less(cpu.add(old, more), cpu.add(cpu.add(new, more), least)));
            step[LEAST] = cpu.first(least) + MORE;
            at -= 1;
            if at <= end {
                break;
            }
        }

        at = end;
        // The way back. `run` counts places, which are 32 for each of the next symbols with the same length and weight. What these are is only
        // known after the first one.
        let (mut run, mut k, mut own, mut weight, mut taken) = (0i32, 0, 0, 0, 1);
        loop {
            no_unrolling();
            at += 1;
            let Some(before) = steps[at % 512..].first_chunk::<9>() else { break };
            let step = &before[0];
            run -= 32;
            if run < 0 {
                // Any length is possible: this is the shortest one of the best.
                let (mut shorter, mut all);
                all = 0;
                k = 15;
                loop {
                    no_unrolling();
                    shorter = all;
                    k = (k + 1) % 16;
                    all = step[k];
                    let more = all > step[LEAST];
                    if !more {
                        break;
                    }
                }
                // It weighs more if a shorter codeword is nearly as good, and less if a longer one is.
                let longer = step[k + 1];
                let [this, half, quarter]: [i32; 3] = *chunk(&*space, k + 1);
                own = this;
                weight = i32::MIN + (own - (all - longer + half).max((shorter - all).min(quarter))).max(1);
            }
            if run <= 0 {
                // It repeats the length of the 6, 5, 4 or 3 symbols before it, or it has a length of its own.
                run = hidden(6 * 32u32) as i32;
                loop {
                    no_unrolling();
                    let more = before.as_flattened()[run as u8 as usize + NOW + k] + repeat > step[NOW + k];
                    if !more {
                        break;
                    }
                    run -= 32;
                    if run == 2 * 32 {
                        run = 0;
                        at = step[BACK] as usize;
                        break;
                    }
                }
            }
            weights[TREE + hidden(step[SYMBOL] as u32) as usize % 512] = weight;
            taken += own;
            if at >= first {
                break;
            }
        }
        // The space gets more expensive if they take too much of it. Once its price is 1, each part of it costs 0, and it stays like that for the
        // rest of the search: then only the symbols and the header count.
        prices[i] = taken.min(DEAREST);
    }
}

/// Huffman's code for the weights of an alphabet, as the parts of the code space that its symbols take. Codewords can still be too long.
///
/// Symbols with nearly the same weight are in one class, which is a sorted list, unless there are so many of them that sorting takes too long. The
/// pairs get heavier and heavier, so they are in order without one: they count down from the first symbol. If symbols weigh the same, they are in
/// order, too, or with a `turn` of 31, each 32 are the other way round. For sorting, at most so many `steps` pass other symbols.
#[inline(never)]
fn shortest(weights: &mut [i32; TREE + 512], above: &mut [u32; 1024 + 12], i: usize, turn: usize, mut steps: u32) {
    let i = hidden(i * COLUMNS);
    let end = TREE + OFFSETS + i;
    // The first class that has a symbol
    let (mut next, mut class) = (end, LAST);
    loop {
        no_unrolling();
        next = (next - 1) % 1024;
        if next < TREE + OFFSETS / COLUMNS * i {
            break;
        }
        let symbol = (next ^ turn) % 1024;
        let weight = weights[symbol];
        let mut one = 0;
        if weight != 0 {
            let new = class_of(weight);
            if new < class {
                no_unrolling();
                class = new;
            }
            let mut at = new as usize % 256;
            loop {
                no_unrolling();
                one = above[at] as usize % 1024;
                if weights[one] >= weight || steps == 0 {
                    break;
                }
                steps -= 1;
                at = one;
            }
            above[at] = symbol as u32;
        }
        above[symbol] = hidden(one) as u32;
    }
    // The lightest pair
    let mut pair = next;
    'tree: loop {
        no_unrolling();
        let (mut weight, mut two) = (i32::MIN, hidden(0u32));
        loop {
            no_unrolling();
            let mut one = above[class as usize % 256] as usize % 1024;
            if one == 0 && class < LAST {
                no_unrolling();
                class += 1;
                continue;
            }
            if weights[pair] < weights[one] {
                one = pair;
                pair = (pair - 1) % 1024;
            } else {
                // Only the whole code was left, and the last pair stays without a second member.
                if one == 0 {
                    break 'tree;
                }
                above[class as usize % 256] = above[one];
            }
            weight += weights[one] & i32::MAX;
            weights[one] = 0;
            above[one] = next as u32;
            two ^= 1;
            if two == 0 {
                break;
            }
        }
        weights[next] = weight;
        next = (next - 1) % 1024;
    }
    // Everything takes half as much as the pair that it is a part of, but not less than 1.
    let mut part = 2 * WHOLE - 1;
    loop {
        no_unrolling();
        above[next] = part;
        next = (next + 1) % 1024;
        if next == end {
            break;
        }
        part = above[above[next] as usize % 1024].div_ceil(2);
    }
}

#[cfg(test)]
impl Lens {
    /// Between two searches, all classes are empty, and nothing weighs anything.
    pub(super) fn check(&self) {
        assert!(self.above[..256].iter().all(|&x| x == 0));
        assert!(self.weights.iter().all(|&x| x == 0));
    }

    /// Makes that true again after there was junk.
    pub(super) fn repair(&mut self) {
        self.above[..256].fill(0);
        self.weights.fill(0);
    }
}

#[cfg(test)]
mod tests {
    use super::numbers::Plain;
    use super::*;
    use crate::deflate::tests::Random;
    use crate::mem::Heap;

    /// With vectors and without them, all symbols weigh the same, also in the largest blocks. In debug builds, `Plain` checks the range of the numbers.
    #[test]
    fn same_weights_on_all_cpus() {
        let [mut a, mut b, mut c]: [Heap<Lens>; 3] = core::array::from_fn(|_| Heap::new().unwrap());
        for seed in 1..=if cfg!(miri) { 3 } else { 300 } {
            let r = &mut Random::new(seed);
            // Each symbol comes up to so many times, and many aren't there. No block has more than 2^21 symbols.
            let (most, rare) = (1 + r.size(1 << 21), r.below(8));
            let (mut counts, mut left): (Counts, usize) = ([0; SYMBOLS + 8], 1 << 21);
            for _ in 0..r.size(2 * SYMBOLS) {
                let count = r.size(most).min(left);
                left -= count;
                counts[r.below(SYMBOLS)] += count as u32 >> (3 * r.below(1 + rare));
            }
            // With the static codes, each of them has at least 5 bits.
            let size = 5 * counts.iter().sum::<u32>();
            let shift = (size | 0x7fff).leading_zeros().saturating_sub(8);
            for lens in [&mut a, &mut b, &mut c] {
                lens.shift = shift;
                lens.list(&counts, 1, size >> 17);
                lens.list(&counts, 0, size >> 17);
            }
            for round in 0..6 {
                for k in 0..19 {
                    a.head[k] = ((1 + r.below(8) as i32 + EXTRA[PRECODE - EOB - 1 + k] as i32) << shift) + MORE;
                }
                [b.head, c.head] = [a.head; 2];
                let i = 1 - round % 2;
                if r.below(3) == 0 {
                    a.prices[i] = 1 + r.below(DEAREST as usize) as i32;
                    [b.prices[i], c.prices[i]] = [a.prices[i]; 2];
                }
                a.find(Plain::<1>, i);
                b.find(numbers(), i);
                c.find(Plain::<4>, i);
                for other in [&b, &c] {
                    assert_eq!(a.prices, other.prices, "case {seed}, round {round}");
                    assert!(a.weights == other.weights, "case {seed}, round {round}");
                    assert!(a.steps == other.steps, "case {seed}, round {round}");
                }
            }
        }
    }
}
