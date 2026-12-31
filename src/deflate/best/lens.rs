//! Codes whose lengths take few bits in the header
//!
//! What a length takes there depends on all the others, and which lengths are the best depends on what they take. So [`Lens::search`] goes in
//! circles. A shortest path finds the lengths with which a block takes the least if they cost what they did in the last header. How much of
//! the code space they take isn't fixed there, it only has a price. So Huffman's algorithm then makes a code that is like them and takes all
//! of the space, and this code has the next header.
//!
//! Numbers are [`hidden`] where the compiler would write something twice, or in a longer way, if it knew them.
use super::*;
use core::array::from_fn;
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
const LAST: u32 = 2048 + 1280;
/// The first step of literals and lengths. The first one of offsets is 64 places behind it. The steps go on in front of these.
const FIRST: usize = 319;

/// What the shortest path has for a symbol, in 32 places. The first 12 are for the lengths from 1 to 12: the least that everything up to here
/// takes if the symbol has that length. From `NOW` on, there is the same for each of them, minus what the codewords would take if all symbols
/// had that length.
type Step = [f32; 32];
/// The least of the first 12
const LEAST: usize = 12;
/// How often the symbol comes, as a negative number
const TIMES: usize = 13;
/// Its number. This one and the next are the bits of integers.
const SYMBOL: usize = 14;
/// If its length isn't a repeated one, the last symbol before it that has a codeword is that of the step behind this one.
const BACK: usize = 15;
const NOW: usize = 16;

zeroable! {
    #[repr(C, align(64))]
    pub(crate) struct Lens {
        /// For literals and lengths, and for offsets: what the whole code space costs, in bits, and which number the steps end in front of
        prices: [f32; 2],
        ends: [u16; 2],
        /// For each symbol of the header: what it takes there with its extra bits
        head: [f32; 20],
        /// For each length: what its part of the code space costs, and itself as a number
        space: [f32; 20],
        lens: [f32; 20],
        /// What each symbol and pair weighs until it becomes a part of a pair. These are negative numbers, because the bits of light ones are less
        /// then, as integers, and nothing comes last.
        weights: [f32; TREE + 512],
        /// The code with which the block takes the least so far. It's here because x86-64 CPUs are slow with places that are 4 KB apart.
        best: Counts,
        /// The first symbol of each class. For each symbol: the next one in its class, then the pair that it is a part of, and at last its part of
        /// the code space. The last 9 numbers are only there so that the steps begin where a line of the cache does.
        above: [u32; 1024 + 9],
        /// Six steps with zeros are behind the first one of each alphabet.
        steps: [Step; 512 + 8],
    }
}
// Some CPUs take longer for four numbers that are in two of these lines.
const _: () = assert!(offset_of!(Lens, steps) % 64 == 0);

/// These are single instructions, unlike `min` and `max` on x86. On ARM, it's the other way round, which only matters for the first one.
#[inline(always)]
fn less(a: f32, b: f32) -> f32 {
    if cfg!(target_arch = "aarch64") {
        a.min(b)
    } else if a < b {
        a
    } else {
        b
    }
}
#[inline(always)]
fn more(a: f32, b: f32) -> f32 {
    if a > b { a } else { b }
}

/// The sum as it would be in memory. The registers of x86 CPUs without SSE have more bits, and these would lead to another output there.
#[inline(always)]
fn add(a: f32, b: f32) -> f32 {
    let sum = a + b;
    if cfg!(all(target_arch = "x86", not(target_feature = "sse"))) {
        f32::from_bits(hidden(sum.to_bits()))
    } else {
        sum
    }
}

#[inline(always)]
fn count(x: u32) -> f32 {
    x as i32 as f32
}

/// Four numbers from number 4 * q on
#[inline(always)]
fn four(x: &[f32], q: usize) -> &[f32; 4] {
    &x.as_chunks::<4>().0[q]
}

impl Lens {
    /// Looks for codes with which a block takes few bits together with its header, makes them, and returns how many bits that is. The first ones
    /// are Huffman's. So many `tries` come after these, but none if they take more than `most` bits. They start from the header that the last
    /// search has left in the stream.
    #[inline(never)]
    pub(super) fn search(&mut self, stream: &mut Stream, counts: &Counts, tries: usize, most: u64) -> u64 {
        let (mut tries, mut least, mut start) = (tries as i32, !0u32, stream.guessed());
        loop {
            no_unrolling();
            let code = if tries < 0 {
                &self.best
            } else {
                // The offsets come first, as their pairs have numbers of lengths.
                let mut i = hidden(1);
                loop {
                    no_unrolling();
                    if hidden(least) == !0 {
                        self.list(counts, i, most as u32 >> 17)
                    } else {
                        self.find(stream, i)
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
        let Lens { prices, ends, weights, steps, .. } = self;
        let i = i % 2;
        let (mut symbol, last) = (i * OFFSETS, OFFSETS + i * COLUMNS - 1);
        let first = FIRST + 2 * hidden(i * COLUMNS);
        // The place for the next symbol, and the one behind the last used symbol. After a long gap, it goes on there.
        let (mut end, mut used, mut sum) = (first, first, 0.0);
        loop {
            no_unrolling();
            // This way, nothing is 0.0 instead of -0.0, whose bits aren't 0.
            let times = -(counts[symbol] as i32) as f32;
            sum += times;
            weights[TREE + symbol] = times;
            if times.to_bits() != 0 {
                no_unrolling();
                weights[TREE + symbol] = times - more as f32;
                if used > end + GAP {
                    end = used;
                }
                used = end - 1;
            }
            let step = &mut steps[end % 512];
            (step[SYMBOL], step[TIMES]) = (f32::from_bits(symbol as u32), times);
            end -= 1;
            if symbol >= last {
                break;
            }
            symbol += 1;
        }
        (ends[i], prices[i]) = (used as u16, sum * -1.5);
    }

    /// Finds the best lengths of an alphabet for the last header and price. Then each symbol gets a weight with which Huffman's code has the
    /// same lengths, unless others are nearly as good.
    #[inline(never)]
    fn find(&mut self, stream: &Stream, i: usize) {
        let Lens { prices, ends, head, space, lens, weights, steps, .. } = self;
        let i = i % 2;
        // The code space of literals and lengths costs more than a run can save.
        let far = prices[0];
        let price = &mut prices[i];
        let mut half = *price;
        for i in 0..19 {
            no_unrolling();
            head[i] = count(stream.len_cost(i) as u32 + EXTRA[PRECODE - EOB - 1 + i] as u32);
            (lens[i], space[i]) = (count(i as u32), half);
            half *= 0.5;
        }
        let again = head[16];

        let (first, end) = (FIRST + i * 64, ends[i] as usize);
        if end >= first {
            return;
        }
        // What the places up to here take without a header, if all have the same length
        let mut sums = [0.0; 12];
        let mut at = first;
        // The least that everything takes up to here, and up to the last used symbol, whose step is in front of `back`. What zeros take since then
        let (mut least, mut before, mut run, mut back) = (0.0, 0.0, 0.0, at);
        loop {
            no_unrolling();
            let Some([step, last, _, d, c, b, a]) = steps[at % 512..].first_chunk_mut::<7>() else { break };
            if last[TIMES].to_bits() != 0 {
                no_unrolling();
                (before, run, back) = (least, 0.0, at);
            }
            // After a long gap, and at the beginning, everything seems to take less, so that no run goes over that.
            if step[SYMBOL].to_bits() != last[SYMBOL].to_bits() + 1 {
                no_unrolling();
                before = add(before, -far);
            }
            // Perhaps none of the symbols since the last used one have codewords.
            let zeros = add(before, less(run, head[17]));
            step[BACK] = f32::from_bits(if zeros < least { back } else { at } as u32);
            run += head[0];
            least = less(zeros, least);
            let times = step[TIMES];
            // The least with a length that is repeated, and with one that is sent as it is, but without `least`. Anything is less than what is there at
            // first. (With NaN, that would be true, too, but not in Valgrind on ARM.)
            let (mut old, mut new) = ([f32::from_bits(0x7f << 24); 4], [f32::from_bits(0x7f << 24); 4]);
            for q in 0..3 {
                no_unrolling();
                let (head, lens, space) = (four(&head[1..], q), four(&lens[1..], q), four(&space[1..], q));
                let [a, b, c, d] = [&*a, &*b, &*c, &*d].map(|step| four(&step[NOW..], q));
                let sum = &mut sums.as_chunks_mut::<4>().0[q];
                let same: [f32; 4] = from_fn(|k| add(less(less(less(a[k], b[k]), c[k]), d[k]), again));
                step[NOW..].as_chunks_mut::<4>().0[q] = from_fn(|k| less(same[k], add(add(head[k], -sum[k]), least)));
                let own: [f32; 4] = from_fn(|k| add(space[k], -(lens[k] * times)));
                *sum = from_fn(|k| add(sum[k], own[k]));
                let repeated: [f32; 4] = from_fn(|k| add(sum[k], same[k]));
                let alone: [f32; 4] = from_fn(|k| add(head[k], own[k]));
                old = from_fn(|k| less(old[k], repeated[k]));
                new = from_fn(|k| less(new[k], alone[k]));
                step.as_chunks_mut::<4>().0[q] = from_fn(|k| less(repeated[k], add(alone[k], least)));
            }
            // Each place waits for the least of the one before. This way, that's only a few steps.
            let best: [f32; 4] = from_fn(|k| less(old[k], add(new[k], least)));
            least = less(less(best[0], best[1]), less(best[2], best[3]));
            step[LEAST] = least;
            at -= 1;
            if at <= end {
                break;
            }
        }

        at = end;
        // The way back. `run` counts places, which are 32 for each of the next symbols with the same length and weight. What these are is only
        // known after the first one.
        let (mut run, mut k, mut own, mut weight, mut taken) = (0, 0, run, before, 0.5);
        loop {
            no_unrolling();
            at += 1;
            let Some(before) = steps[at % 512..].first_chunk::<9>() else { break };
            let step = &before[0];
            run -= 32;
            if run < 0 {
                // Any length is possible: this is the shortest one of the best.
                let (mut shorter, mut all);
                all = 0.0;
                (k, own) = (15, *price);
                loop {
                    no_unrolling();
                    shorter = all;
                    own *= 0.5;
                    k = (k + 1) % 16;
                    all = step[k];
                    let more = all > step[LEAST];
                    if !more {
                        break;
                    }
                }
                // It weighs more if a shorter codeword is nearly as good, and less if a longer one is.
                let longer = step[k + 1];
                let half = own * 0.5;
                weight = add(more(add(add(all, -longer), half), less(add(shorter, -all), half * 0.5)), -own);
            }
            if run <= 0 {
                // It repeats the length of the 6, 5, 4 or 3 symbols before it, or it has a length of its own.
                run = hidden(6 * 32u32) as i32;
                loop {
                    no_unrolling();
                    let more = add(before.as_flattened()[run as u8 as usize + NOW + k], again) > step[NOW + k];
                    if !more {
                        break;
                    }
                    run -= 32;
                    if run == 2 * 32 {
                        run = 0;
                        at = step[BACK].to_bits() as usize;
                        break;
                    }
                }
            }
            weights[TREE + hidden(step[SYMBOL].to_bits()) as usize % 512] = weight;
            taken = add(taken, own);
            if at >= first {
                break;
            }
        }
        // The space gets more expensive if they take too much of it. Its price never becomes 0, from which there would be no way back.
        *price = taken;
    }
}

/// Huffman's code for the weights of an alphabet, as the parts of the code space that its symbols take. Codewords can still be too long.
///
/// Symbols with nearly the same weight are in one class, which is a sorted list, unless there are so many of them that sorting takes too long. The
/// pairs get heavier and heavier, so they are in order without one: they count down from the first symbol. If symbols weigh the same, they are in
/// order, too, or with a `turn` of 31, each 32 are the other way round. For sorting, at most so many `steps` pass other symbols.
#[inline(never)]
fn shortest(weights: &mut [f32; TREE + 512], above: &mut [u32; 1024 + 9], i: usize, turn: usize, mut steps: u32) {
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
        let bits = weights[symbol].to_bits() as i32;
        let mut one = 0;
        if bits != 0 {
            let new = bits as u32 >> 20;
            if new < class {
                no_unrolling();
                class = new;
            }
            let mut at = new as usize % 256;
            loop {
                no_unrolling();
                one = above[at] as usize % 1024;
                if weights[one].to_bits() as i32 >= bits || steps == 0 {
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
        let (mut weight, mut two) = (0.0, hidden(0u32));
        loop {
            no_unrolling();
            let mut one = above[class as usize % 256] as usize % 1024;
            if one == 0 && class < LAST {
                no_unrolling();
                class += 1;
                continue;
            }
            if (weights[pair].to_bits() as i32) < weights[one].to_bits() as i32 {
                one = pair;
                pair = (pair - 1) % 1024;
            } else {
                // Only the whole code was left, and the last pair stays without a second member.
                if one == 0 {
                    break 'tree;
                }
                above[class as usize % 256] = above[one];
            }
            weight += weights[one];
            weights[one] = 0.0;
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
    /// Between two searches, all classes are empty, nothing weighs anything, and there are the steps with zeros.
    pub(super) fn check(&self) {
        assert!(self.above[..256].iter().all(|&x| x == 0));
        assert!(self.weights.iter().all(|&x| x.to_bits() == 0));
        for first in [FIRST, FIRST + 64] {
            let zeros = &self.steps[first + 1..][..6];
            assert!(zeros.as_flattened().iter().all(|x| x.to_bits() == 0));
        }
    }

    /// Makes that true again after there was junk.
    pub(super) fn repair(&mut self) {
        self.above[..256].fill(0);
        self.weights.fill(0.0);
        for first in [FIRST, FIRST + 64] {
            self.steps[first + 1..][..6].fill([0.0; 32]);
        }
    }
}
