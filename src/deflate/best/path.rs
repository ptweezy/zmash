//! The cheapest way from each position to the end
//!
//! Costs are numbers modulo 256, and that is enough: if a match goes from one place to another, then the first place costs at most as much
//! more as the match does, and at most as much less as two literals, or as the rest of the token that leads over the second place. So all
//! costs that can matter for a place are near each other, and their differences are right. What is farther away belongs to a match that isn't
//! there, and its price is 255.
use super::segment::*;
use super::*;

/// The cost of the row behind one, compared to what all costs of that row are relative to
pub(super) const MIDDLE: u8 = 100;

/// The steps are numbers: how many bytes they have up to 16, this one for the nearest match with more, then one for the longest match with any length
/// above 16, and one for the longest match with all of its bytes. Those with all bytes can also have a few less with the same symbol.
pub(super) const LONGER: u8 = LONG as u8;

/// The longest length with each symbol, minus 3, from the symbol for 17 and 18 on
static LAST: [u8; 17] = {
    let (mut last, mut i, mut len) = ([0; 17], 0, 14);
    while i < 17 {
        while length_slot(len).0 == 11 + i {
            len += 1;
        }
        last[i] = len as u8 - 1;
        i += 1;
    }
    last
};
/// For a length above 16, minus 3: the number of its symbol is the larger one of what these two say for a 4th and for a 16th of it, and then come
/// the lowest bits that say how many shorter lengths have the same symbol, also for a 16th.
static SLOTS: [[u8; 16]; 3] = {
    let (mut slots, mut i) = ([[0; 16], [0; 16], [1, 3, 7, 7, 15, 15, 15, 15, 31, 31, 31, 31, 31, 31, 31, 31]], 3);
    while i < 16 {
        slots[0][i] = length_slot(4 * i + 3).0 as u8;
        slots[1][i] = if i > 3 { length_slot(16 * i).0 as u8 } else { 0 };
        i += 1;
    }
    slots
};

zeroable! {
    #[repr(C, align(64))]
    pub(super) struct Work {
        /// The least cost of the last 4 rows up to a place: a ring
        least: [Row; 256],
        /// What it costs from the end of each long match on, and least from one of its last 4 bytes on
        ends: [[Row; 2]; 2],
        /// A step for each match with up to 16 bytes that would be better with a cheaper offset. Row 0 never has one.
        pub(super) wanted: [Row; ROWS + 1],
    }
}

simd! {
    /// Finds the cheapest step from each position in some lanes. With `hope`, that's afterwards, and it notes where a match could still be the
    /// best step, if there is one with a cheaper offset that is farther away.
    pub(super) fn path(cpu, segment: &mut Segment, work: &mut Work, prices: &Prices, lanes: &Row, hope: bool) {
        let Segment { rows, steps, cost, few: count, any_long, most_byte, .. } = segment;
        let Work { least, ends, wanted } = work;
        let any_long = *any_long && !hope;
        let [one, middle, half] = [1, MIDDLE, 128].map(|x| cpu.all(x));
        for place in if any_long { 3 } else { REACH }..(*count).min(ROWS) + REACH {
            for part in 0..LANES / S::N {
                no_unrolling();
                if place >= REACH {
                    let row = place + 1 - REACH;
                    let [behind, entries] = rows[row - 1..].first_chunk().unwrap();
                    let way = if hope { WAYS } else { row % WAYS };
                    let own = &prices.ways[row % WAYS];
                    let lens: &[u8; 32] = chunk(own, LENGTHS);
                    let offsets = cpu.table_32(chunk(own, OFFSETS));
                    // What is added to costs, so that the one of the row behind is in the middle
                    let up = cpu.sub(middle, cpu.row(&cost[place - 1], part));
                    let long = LENS.map(|i| cpu.row(&entries[i], part));
                    let longest = if any_long { cpu.largest(long[1]) } else { 0 };
                    if longest > 0 {
                        // Where do the long matches end, if that's somewhere else than for the row behind?
                        for i in 0..2 {
                            no_unrolling();
                            let next = cpu.add(long[i], one);
                            let same = cpu.or(cpu.equal(long[i], cpu.add(cpu.row(&behind[LENS[i]], part), one)), cpu.equal(cpu.min(next, one), next));
                            let mut new = !cpu.bits([same; 4]) & (!0 >> (64 - S::N));
                            while new != 0 {
                                no_unrolling();
                                let lane = (part * S::N + new.trailing_zeros() as usize) % LANES;
                                new &= new - 1;
                                let end = place - 3 - entries[LENS[i]][lane] as usize;
                                ends[i][0][lane] = cost[end][lane];
                                ends[i][1][lane] = least[(end + 3) % 256][lane];
                            }
                        }
                    }
                    let [mut best, mut step, mut number] = [255, 1, 3].map(|x| cpu.all(x));
                    for i in 0..14 {
                        no_unrolling();
                        let entry = cpu.row(&entries[3 + i], part);
                        let price = cpu.look_up_32(&prices.both[way][i], entry);
                        let all = cpu.plus(price, cpu.add(cpu.row(&cost[place - 3 - i], part), up));
                        best = cpu.min(best, all);
                        // Of equally good ones, the longest is better.
                        step = cpu.choose(cpu.equal(best, all), number, step);
                        number = cpu.add(number, one);
                    }
                    if longest > 0 {
                        // The longest match, if it's shorter: for each symbol that is possible with all of its lengths, the best one of the
                        // last 4 of these. The first symbol has only two.
                        let signed = cpu.add(long[1], half);
                        let two = [17, 18].map(|len| cpu.add(cpu.row(&cost[place - len], part), up));
                        let two = cpu.min(two[0], two[1]);
                        let (mut shorter, mut behind) = (cpu.all(255), two);
                        for (i, &last) in LAST.iter().enumerate() {
                            no_unrolling();
                            if last > longest {
                                break;
                            }
                            if i > 0 {
                                behind = cpu.add(cpu.row(&least[(place - last as usize) % 256], part), up);
                            }
                            let price = cpu.plus(behind, cpu.all(lens[11 + i]));
                            shorter = cpu.min(shorter, cpu.or(price, cpu.above(cpu.all(last ^ 128), signed)));
                        }
                        let lens = cpu.table_32(lens);
                        number = cpu.all(LONGER);
                        for i in 0..2 {
                            no_unrolling();
                            let len = long[i];
                            // All bytes of a match, or a few less if these lengths have the same symbol
                            let by_16 = cpu.and(cpu.shifted_16(len, 4), cpu.all(15));
                            let by_4 = cpu.min(cpu.and(cpu.shifted_16(len, 2), cpu.all(63)), cpu.all(16));
                            let slot = cpu.max(cpu.look_up_small(&SLOTS[0], by_4), cpu.look_up_small(&SLOTS[1], by_16));
                            let less = cpu.and(len, cpu.look_up_small(&SLOTS[2], by_16));
                            let [end, of_4] = ends[i].each_ref().map(|row| cpu.row(row, part));
                            let end = cpu.choose(cpu.equal(cpu.max(less, cpu.all(3)), less), of_4, end);
                            // Length 258 has a symbol of its own.
                            let full = cpu.equal(len, cpu.all(255));
                            let end = cpu.choose(full, cpu.row(&cost[place - MAX_MATCH], part), end);
                            let end = cpu.choose(cpu.equal(len, cpu.all(15)), two, cpu.add(end, up));
                            let mut all = cpu.plus(cpu.look_up_in(lens, cpu.sub(slot, full)), end);
                            if i == 1 {
                                let whole = all;
                                all = cpu.min(all, shorter);
                                number = cpu.sub(number, cpu.equal(all, whole));
                            }
                            all = cpu.plus(all, cpu.look_up_in(offsets, cpu.row(&entries[LONG + i], part)));
                            best = cpu.min(best, all);
                            step = cpu.choose(cpu.equal(best, all), number, step);
                            number = cpu.add(number, one);
                        }
                    }
                    let literal = cpu.look_up_256(chunk(own, 0), cpu.row(&entries[BYTE], part), *most_byte);
                    let now = cpu.min(best, cpu.plus(middle, literal));
                    step = cpu.choose(cpu.equal(best, now), step, one);
                    let (on, own) = (cpu.row(lanes, part), cpu.row(&cost[place], part));
                    if hope {
                        let good = cpu.and(cpu.equal(cpu.min(best, cpu.add(own, up)), best), on);
                        cpu.set_row(&mut wanted[row], part, cpu.and(step, good));
                    } else {
                        let old = cpu.row(&steps[row], part);
                        cpu.set_row(&mut steps[row], part, cpu.choose(on, step, old));
                        cpu.set_row(&mut cost[place], part, cpu.choose(on, cpu.sub(now, up), own));
                    }
                }
                if any_long {
                    let up = cpu.sub(half, cpu.row(&cost[place], part));
                    let last = [1, 2, 3].map(|i| cpu.add(cpu.row(&cost[place - i], part), up));
                    let now = cpu.min(cpu.min(half, last[0]), cpu.min(last[1], last[2]));
                    cpu.set_row(&mut least[place % 256], part, cpu.sub(now, up));
                }
            }
        }
    }
}

/// The same for CPUs without SIMD, one place after the other. Each step is a number, with its cost in front, so that the least one is the best step, and
/// CPUs have nothing to guess.
#[inline(never)]
pub(super) fn plain(segment: &mut Segment, work: &mut Work, prices: &Prices, lanes: &Row, hope: bool) {
    let Segment { rows, steps, cost, few: count, any_long, .. } = segment;
    let Work { least, wanted, .. } = work;
    let any_long = *any_long && !hope;
    for place in if any_long { 3 } else { REACH }..(*count).min(ROWS) + REACH {
        for lane in 0..LANES {
            no_unrolling();
            let at = place * LANES + lane;
            let cost = cost.as_flattened_mut();
            if place >= REACH {
                let row = place + 1 - REACH;
                let way = if hope { WAYS } else { hidden(row) % WAYS };
                let (own, both) = (&prices.ways[row % WAYS], &prices.both[way]);
                let entries = rows[row].as_flattened();
                let entry = |i: usize| entries[(i * LANES + lane) % (ENTRIES * LANES)] as usize;
                let up = MIDDLE.wrapping_sub(cost[at - LANES]);
                let there = |cost: u8| cost.wrapping_add(up) as u32;
                let step = |cost: u32, number: usize| cost << 8 | (31 - number as u32);
                let mut best = step(MIDDLE as u32 + own[entry(BYTE)] as u32, 1);
                for i in 0..14 {
                    no_unrolling();
                    let price = both[i][entry(3 + i) % 32] as u32;
                    best = best.min(step(price + there(cost[at - (3 + i) * LANES]), 3 + i));
                }
                if any_long && entry(LENS[1]) > 0 {
                    // Two lengths have the first symbol, and four or more have each of the others.
                    let two = there(cost[at - 17 * LANES]).min(there(cost[at - 18 * LANES]));
                    let four = |len: usize| if len == 15 { two } else { there(least[(place - len) % 256][lane]) };
                    for i in 0..2 {
                        no_unrolling();
                        let offset = own[OFFSETS + entry(LONG + i) % 32] as u32;
                        let len = entry(LENS[i]);
                        let all = if len != 255 && (len == 15 || shorter(len) >= 3) {
                            four(len)
                        } else {
                            there(cost[at - (len + 3) * LANES])
                        };
                        let number = LONGER as usize + i;
                        best = best.min(step(all + own[LENGTHS + length_slot(len).0] as u32 + offset, number + i));
                        for (k, &last) in LAST[..if i > 0 { 17 } else { 0 }].iter().enumerate() {
                            no_unrolling();
                            if last as usize > len {
                                break;
                            }
                            best = best.min(step(four(last as usize) + own[LENGTHS + 11 + k] as u32 + offset, number));
                        }
                    }
                }
                let step = 31 - (best % 32) as u8;
                let on = lanes[lane] > 0;
                if hope {
                    wanted[row][lane] = if on && step > 1 && best >> 8 <= there(cost[at]) { step } else { 0 };
                } else if on {
                    steps[row][lane] = step;
                    cost[at] = ((best >> 8) as u8).wrapping_sub(up);
                }
            }
            if any_long {
                // The least cost of 4 rows. They are numbers modulo 256, but those of rows near each other never differ by much.
                let own = cost[at];
                let more = [1, 2, 3].map(|i| cost[at - i * LANES].wrapping_sub(own) as i8);
                least[place % 256][lane] = own.wrapping_add(more[0].min(more[1]).min(more[2]).min(0) as u8);
            }
        }
    }
}

/// How many shorter lengths than one, minus 3, have the same symbol
#[inline(always)]
pub(super) fn shorter(x: usize) -> usize {
    x & SLOTS[2][x / 16 % 16] as usize
}
