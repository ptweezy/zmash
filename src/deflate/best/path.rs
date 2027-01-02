//! The cheapest way from each position to the end
//!
//! Costs are numbers modulo 256, and that is enough: if a match goes from one place to another, then the first place costs at most as much
//! more as the match does, and at most as much less as two literals, or as the rest of the token that leads over the second place. So all
//! costs that can matter for a place are near each other, and their differences are right. What is farther away belongs to a match that isn't
//! there, and its price is higher than all others. Behind the end of a lane, costs come from another turn or pass, so there, they can be too far
//! apart. Then the way isn't the cheapest one, but each of its steps is still possible.
//!
//! Steps are numbers, too: how many bytes they have up to 16, [`LONG`] for the nearest match with more, then one for the longest match with any
//! length above 16, and one for the longest match with all of its bytes. Those with all bytes can also have a few less with the same symbol.
use super::price::{SINGLE, WAY};
use super::segment::*;
use super::*;
use crate::mem;
use core::ops::Range;

/// The cost of the row behind one, compared to what all costs of that row are relative to
const MIDDLE: u8 = 100;
/// How good a literal is that costs nothing. Any step that can be the best one is between that and 0, or up to 100 better.
const MOST: u8 = 255 - MIDDLE;

/// Where the prices of lengths and of offsets begin in a way of [`Prices`]
const LENS_AT: usize = SINGLE + LENGTHS;
const OFFSETS_AT: usize = SINGLE + OFFSETS;
/// The symbol of a match that isn't there
const NONE: u8 = 31;

/// For a length above 16, minus 3: the number of its symbol, minus 11, is the larger one of what the first two say for a 4th and for a 16th of it.
/// Then come the lowest bits that say how many shorter lengths have the same symbol, also for a 16th. Behind that is the longest length with each
/// symbol, as 255 minus this number.
static SLOTS: [[u8; 16]; 5] = {
    let (mut slots, mut x) = ([[0; 16]; 5], 0);
    slots[2] = [1, 3, 7, 7, 15, 15, 15, 15, 31, 31, 31, 31, 31, 31, 31, 31];
    while x < 255 {
        let slot = length_slot(x).0;
        if x > 63 {
            slots[1][x / 16] = slot as u8 - 11;
        } else if x > 13 {
            slots[0][x / 4] = slot as u8 - 11;
        }
        slots[3 + slot / 16][slot % 16] = 255 - x as u8;
        x += 1;
    }
    slots
};

zeroable! {
    #[repr(C, align(64))]
    pub(super) struct Work {
        /// For the nearest and the longest match of each lane that have more than 16 bytes: what it costs from the end on, and then at least from one
        /// of the last 4 bytes on. The first row is only there for smaller vectors, for which these begin in the middle of it.
        ends: [Row; 5],
        /// Number i has the least one of the costs with numbers from i - 3 to i, compared to the last one of these. That's for matches with more than
        /// 18 bytes. When all of that is over, the [wishes](Work::wanted) are here, from number 3 on.
        least: [Row; 3 + REACH + ROWS],
        room: Room,
    }
}

/// The `K` rows that end in front of this byte. It can be in the middle of a row, and then all of these are in the middle of two.
#[inline(always)]
fn view<const K: usize>(rows: &[Row], end: usize) -> &[Row; K] {
    chunk(part(rows.as_flattened(), end - K * LANES..).as_chunks().0, 0)
}
#[inline(always)]
fn view_mut<const K: usize>(rows: &mut [Row], end: usize) -> &mut [Row; K] {
    chunk_mut(part_mut(rows.as_flattened_mut(), end - K * LANES..).as_chunks_mut().0, 0)
}
/// Whether a lane isn't 0
#[inline(always)]
fn any<S: Simd>(cpu: S, x: S::V) -> bool {
    if S::N == 32 { cpu.bits([cpu.equal(x, cpu.all(0)); 4]) as u32 != !0 } else { cpu.largest(x) != 0 }
}

simd! {
    /// Finds the cheapest step from each position in some lanes. With `hope`, that's after a pass, and it notes where a match could still be the
    /// best step, if there is one with a cheaper offset that is farther away.
    pub(super) fn path(cpu, segment: &mut Segment, work: &mut Work, prices: &Prices, lanes: &Row, hope: bool) {
        let Segment { rows, steps, cost, few: count, longest, most_byte, .. } = segment;
        let Work { ends, least, .. } = work;
        let longest = if hope { 0 } else { *longest as usize };
        let any_long = longest > 0;
        let ([none, ones], [one, low, most]) = ([0, 255].map(|x| cpu.all(x)), [1, 15, MOST].map(|x| cpu.known(x)));
        // Each round is for one vector, and all views of rows end with it.
        let parts = LANES / S::N;
        let load = |row: &Row| cpu.row(row, parts - 1);
        let save = |row: &mut Row, x| cpu.set_row(row, parts - 1, x);
        let slots = mem::table(&SLOTS);
        // Vectors without a lane that is on are left out, but with `hope`, all rows get something.
        let (mut first, mut by) = (0, 1);
        if parts > 1 && !hope {
            let [low, high] = [0, 1].map(|part| any(cpu, cpu.row(lanes, part)));
            if low != high {
                (first, by) = (high as usize, 2);
            }
        }
        // For long matches, this begins with the rows that the longest ones can reach.
        let mut at = hidden((REACH - 4 - longest) * parts) + first;
        while at < ((*count).min(ROWS) + REACH - 4) * parts {
            no_unrolling();
            let (part, end) = (at % parts, S::N * (at + 1) + 4 * LANES);
            if at >= (REACH - 4) * parts {
                let row = at / parts + 5 - REACH;
                // The entries of the row behind but the first one, and then its own
                let end_of_entries = LANES * (row * ENTRIES + ENTRIES - 1) + S::N * (part + 1);
                let entries: &[Row; 2 * ENTRIES - 1] = mem::table(view(rows.as_flattened(), end_of_entries));
                let own = mem::table(&prices.ways[if hope { WAYS } else { row % WAYS }]);
                // What it costs behind a match with x + 3 bytes has number 256 - x in both: with that many, or at least with up to 3 less.
                let costs: &[Row; REACH] = mem::table(view(cost, end));
                let from: &mut [Row; REACH] = view_mut(least, end + 3 * LANES);
                let old = load(&costs[REACH - 1]);
                let down = cpu.add(most, load(&costs[REACH - 2]));
                // The first step is a literal, or with `hope` what there is.
                let mut best = if hope {
                    cpu.sub(down, old)
                } else {
                    cpu.minus(most, cpu.look_up_256(chunk(own, SINGLE), load(&entries[ENTRIES]), *most_byte))
                };
                // One less than the bytes of each step. No step has two.
                let mut step = none;
                let mut number = one;
                // Takes the next one if it's at least as good.
                macro_rules! take {
                    ($new:expr) => {
                        let new = $new;
                        number = cpu.sub(number, ones);
                        best = cpu.max(best, new);
                        step = cpu.choose(cpu.equal(best, new), number, step);
                    };
                }
                let long = any_long && any(cpu, load(&entries[ENTRIES + 1]));
                if long {
                    // Where does each long match end, if that's somewhere else than for the row behind? One with 258 bytes doesn't need this.
                    let differ = |behind, i| cpu.without(ones, cpu.equal(cpu.max(load(&entries[ENTRIES - 1 + i]), one), cpu.plus(behind, one)));
                    let differ = [differ(cpu.row(&rows[row - 1][0], part), 0), differ(load(&entries[1]), 2)];
                    let mut new = cpu.bits([0, 1, 2, 3].map(|i| differ[i / parts % 2])) & ((!0u32 << (LANES - S::N)) as u64 * 0x1_0000_0001);
                    while new != 0 {
                        no_unrolling();
                        let to = new.trailing_zeros() as usize % 64;
                        let lane = to % LANES;
                        new &= new - 1;
                        let end = entries.as_flattened()[(ENTRIES - 1) * LANES + 2 * to - lane].wrapping_neg() as usize;
                        let ends: &mut [Row; 4] = view_mut(ends, S::N * (part + 1) + 4 * LANES);
                        ends.as_flattened_mut()[to] = costs[end][lane];
                        ends.as_flattened_mut()[2 * LANES + to] = from[end][lane];
                    }
                }
                for i in 0..14 {
                    no_unrolling();
                    let price = cpu.look_up_32(chunk(own, 32 * i), load(&entries[ENTRIES + 2 + i]));
                    take!(cpu.minus(cpu.sub(down, load(&costs[REACH - 4 - i])), price));
                }
                if long {
                    let ends: &[Row; 4] = view(ends, S::N * (part + 1) + 4 * LANES);
                    let two = cpu.max(cpu.sub(down, load(&costs[REACH - 18])), cpu.sub(down, load(&costs[REACH - 19])));
                    let mut i = hidden(0);
                    loop {
                        no_unrolling();
                        let len = load(chunk(entries.as_flattened(), (ENTRIES - 1) * LANES + 2 * (i & 32)));
                        let by_16 = cpu.and(cpu.shifted_16(len, 4), low);
                        let by_4 = cpu.and(cpu.shifted_16(len, 2), low);
                        // Length 258 has a symbol of its own.
                        let full = cpu.equal(len, ones);
                        let slot = cpu.sub(cpu.max(cpu.look_up_small(&slots[0], by_4), cpu.look_up_small(&slots[1], by_16)), full);
                        // All bytes of a match, or a few less if these lengths have the same symbol: if there are more than 2 shorter ones
                        let fewer = cpu.and(len, cpu.look_up_small(&slots[2], by_16));
                        let [end, of_4] = [0, 2].map(|k| load(chunk(ends.as_flattened(), k * LANES + (i & 32))));
                        let end = cpu.choose(cpu.above(fewer, cpu.all(slots[0][5])), of_4, end);
                        let end = cpu.choose(full, load(&costs[REACH - 1 - MAX_MATCH]), end);
                        let end = cpu.choose(cpu.equal(len, low), two, cpu.sub(down, end));
                        // If the nearest match is the longest one, it has a symbol, but no length.
                        let end = cpu.minus(end, cpu.equal(len, none));
                        let whole = cpu.minus(end, cpu.look_up_32(chunk(own, LENS_AT + 11), slot));
                        let mut all = whole;
                        if i != 0 {
                            // The longest match, if it's shorter: for each symbol whose lengths are all possible, the best one of the last 4
                            let last: &[u8; 32] = chunk(slots.as_flattened(), 48);
                            let (mut k, mut next, mut end) = (12, none, two);
                            loop {
                                no_unrolling();
                                let yes = cpu.above(slot, next);
                                all = cpu.max(all, cpu.and(cpu.minus(end, cpu.all(own[LENS_AT - 1 + k % 32])), yes));
                                next = cpu.sub(next, ones);
                                if !any(cpu, yes) {
                                    break;
                                }
                                end = cpu.sub(down, load(&from[1 + last[k % 32] as usize]));
                                k += 1;
                            }
                            number = cpu.sub(number, cpu.equal(all, whole));
                        }
                        let offset = load(chunk(entries.as_flattened(), (ENTRIES - 1 + LONG) * LANES + (i & 32)));
                        take!(cpu.minus(all, cpu.look_up_32(chunk(own, OFFSETS_AT), offset)));
                        if i != 0 {
                            break;
                        }
                        i = hidden(32);
                    }
                }
                // Other lanes keep what they have.
                let on = cpu.row(lanes, part);
                let step = cpu.and(step, on);
                // No match needs this one any more.
                save(&mut from[0], step);
                if !hope {
                    save(&mut view_mut::<1>(cost, end)[0], cpu.choose(on, cpu.sub(down, best), old));
                    let steps: &mut [Row; 1] = view_mut(steps, end - (REACH - 1) * LANES);
                    let old = cpu.without(load(&steps[0]), on);
                    save(&mut steps[0], cpu.or(cpu.sub(step, on), old));
                }
            }
            if any_long {
                let costs: &[Row; 4] = view(cost, end);
                let down = cpu.add(load(&costs[3]), ones);
                let more = |all, i: usize| cpu.larger(all, cpu.sub(down, load(&costs[i])));
                save(&mut view_mut::<1>(least, end)[0], cpu.sub(down, more(more(more(ones, 0), 1), 2)));
            }
            at = hidden(at + by);
        }
    }
}

/// Without SIMD, half a row is done at a time: the compiler makes vectors of 16 bytes from that if the CPU has them.
pub(super) const HALF: usize = 16;
type Half = [u8; HALF];
/// Whether it has them. Else, what a loop does for all lanes costs too much for those that don't need it.
pub(super) const VECTORS: bool = cfg!(all(
    any(
        target_feature = "sse2",
        target_feature = "neon",
        target_feature = "altivec",
        target_feature = "lsx",
        target_feature = "v",
        target_feature = "simd128"
    ),
    not(zmash_narrow)
));

/// More than any literal costs, and still less than 256 with the price of an offset
const HIGH: u8 = 160;

zeroable! {
    /// What [`plain`](plain()) needs for half a row
    #[repr(C, align(16))]
    struct Room {
        /// Which lanes get new steps
        on: Half,
        rows: [Half; 32],
        /// The length symbol for 258 bytes, for 257, and so on
        slots: [u8; 272],
        /// All bits are set with `hope`.
        hope: u32,
    }
}

#[inline(always)]
fn each(f: impl Fn(usize) -> u8) -> Half {
    let mut all = [0; HALF];
    for lane in 0..HALF {
        all[lane] = f(lane);
    }
    all
}
/// One bit for each lane
#[inline(always)]
fn bits(f: impl Fn(usize) -> bool) -> u32 {
    let one = |lane: usize| (f(lane) as u32) << lane;
    let four = |lane: usize| one(lane) | one(lane + 1) | one(lane + 2) | one(lane + 3);
    four(0) | four(4) | four(8) | four(12)
}
/// Takes a step where it's better than the best one so far, and counts for how many steps that one has been the best. As the last step comes first,
/// and number 0 last, that's in the end the number of the best one.
#[inline(always)]
fn take(best: &mut Half, age: &mut Half, new: impl Fn(usize) -> u8) {
    for lane in 0..HALF {
        let old = best[lane];
        best[lane] = old.min(new(lane));
        age[lane] = if best[lane] == old { age[lane].wrapping_add(1) } else { 0 };
    }
}
/// The `K` halves of rows that begin with this byte
#[inline(always)]
fn from<const K: usize>(rows: &[Row], at: usize) -> &[Half; K] {
    chunk(part(rows.as_flattened(), at..).as_chunks().0, 0)
}
#[inline(always)]
fn from_mut<const K: usize>(rows: &mut [Row], at: usize) -> &mut [Half; K] {
    chunk_mut(part_mut(rows.as_flattened_mut(), at..).as_chunks_mut().0, 0)
}

/// The same as [`path`](path()) for CPUs without SIMD, but with vectors of 16 bytes that the compiler makes from loops over half a row
#[inline(never)]
pub(super) fn plain(segment: &mut Segment, work: &mut Work, prices: &Prices, lanes: &Row, hope: bool) {
    // With SIMD on all CPUs, nobody calls this.
    there((!Cpu::ALWAYS).then_some(()));
    let Segment { rows, steps, cost, few: count, longest, .. } = segment;
    let Work { least, room, .. } = work;
    room.hope = mask(hope);
    let longest = if hope { 0 } else { *longest as usize };
    let any_long = longest > 0;
    let longest = longest.max(14);
    for x in (0..longest + 1).rev() {
        room.slots[255 - x] = length_slot(x).0 as u8;
    }
    // For a match with 18 bytes, the least cost behind 17 and 18 bytes is the right one, as if 3 bytes less had the same symbol.
    room.slots[255 - 12] = 11;
    // Each round is for half a row. Row 1 has number `FIRST` here, and those in front of it are only there for the longest matches.
    const FIRST: usize = 249;
    let count = *count;
    let start = FIRST + 14 - longest;
    // Whether a half has nothing to do
    let off = [0, HALF].map(|half| !hope && *chunk::<HALF, _>(lanes, half) == [0; HALF]);
    for at in (start * LANES..(count.min(ROWS) + FIRST) * LANES).step_by(HALF) {
        no_unrolling();
        let half = at & HALF;
        if off[half / HALF] {
            continue;
        }
        room.on = *chunk(lanes, half);
        if at >= FIRST * LANES {
            let i = at - (FIRST - 1) * LANES;
            let row = at / LANES - (FIRST - 1);
            let entries = from(&rows[row], half);
            let own = &prices.ways[if hope { WAYS } else { row % WAYS }];
            half_row(
                entries,
                room,
                chunk_mut(steps.as_flattened_mut(), i),
                from_mut(cost, i),
                from_mut(least, i + 3 * LANES),
                own,
            );
        }
        if any_long {
            // The least one of 4 costs, compared to the last one of these
            let i = at - (FIRST - (REACH - 18)) * LANES;
            let costs: &[Half; 7] = mem::table(from(cost, i));
            from_mut::<7>(least, i)[6] = each(|i| {
                let up = 128u8.wrapping_sub(costs[6][i]);
                [0, 2, 4]
                    .into_iter()
                    .fold(128, |all, row| u8::min(all, costs[row][i].wrapping_add(up)))
                    .wrapping_sub(up)
            });
        }
    }
}

/// Finds the steps for half a row. In all arrays, every second element belongs to this half, from the first one on. In `costs`, the row has number
/// 2 * (REACH - 1), and those behind it are in front. Where that has the cost behind a match, `least` has the least one with up to 3 bytes less.
#[inline(never)]
fn half_row(
    entries: &[Half; 2 * ENTRIES - 1],
    room: &mut Room,
    steps: &mut Half,
    costs: &mut [Half; 2 * REACH - 1],
    least: &mut [Half; 2 * REACH - 1],
    own: &[u8; WAY],
) {
    let up = each(|i| MIDDLE.wrapping_sub(costs[2 * (REACH - 2)][i]));
    let (mut best, mut age) = ([255; HALF], [0; HALF]);
    // A bit for each match with more than 16 bytes: first the nearest one of each lane, then the longest one. If the compiler could see that both
    // parts come from the same kind of loop, it would make a much longer one of them.
    let none = |entry: usize| hidden(bits(|i| entries[2 * entry][i] == 0) as usize);
    let mut left = !(none(LENS[0]) | none(LENS[1]) << 16) as u32;
    if left > room.hope {
        // The least cost behind 17 and 18 bytes
        least[482] =
            each(|i| costs[482][i].wrapping_add(up[i]).min(costs[484][i].wrapping_add(up[i])).wrapping_sub(up[i]));
        // What the longest match costs if it's shorter: the least for all symbols in front of its own, each with the longest length that has it
        let last: &[u8; 32] = mem::table(chunk(SLOTS.as_flattened(), 48));
        let cost = |k: usize, lane: usize| {
            least[2 + 2 * last[k] as usize][lane].wrapping_add(up[lane]).saturating_add(own[LENS_AT + k])
        };
        let mut few = [HIGH; HALF];
        let mut k = 11;
        while k < 29 {
            no_unrolling();
            room.rows[k] = few;
            few = each(|i| few[i].min(cost(k, i)));
            k = hidden(k + 1);
        }
        // For the nearest and the longest match of each lane: the costs behind them (0 and 1), their prices (2 and 3), and what the longest one costs
        // if it's shorter (5). For those that aren't there, prices are as high as possible.
        room.rows[2] = [255; HALF];
        room.rows[3] = [255; HALF];
        room.rows[5] = [255; HALF];
        while left != 0 {
            no_unrolling();
            let bit = left.trailing_zeros() as usize;
            left &= left - 1;
            // The symbols of the longest matches are one row behind those of the nearest ones, and their lengths are two rows behind.
            let (lane, twice) = (bit % HALF, (bit + (bit & HALF)) % 48);
            let x = !entries.as_flattened()[2 * LENS[0] * HALF + twice + 2 * (bit & HALF)] as usize;
            let slot = room.slots[x] as usize;
            let offset = own[OFFSETS_AT + entries.as_flattened()[2 * LONG * HALF + twice] as usize % 32];
            // All bytes of a match, or a few less if these lengths have the same symbol
            let from = if room.slots[x + 3] as usize == slot { &*least } else { &*costs };
            room.rows.as_flattened_mut()[bit] = from[2 + 2 * x][lane];
            room.rows.as_flattened_mut()[2 * HALF + bit] = own[LENS_AT + slot % 32] + offset;
            room.rows.as_flattened_mut()[4 * HALF + bit] = room.rows[slot % 32][lane] + offset;
        }
        let rows = &room.rows;
        best = each(|i| rows[1][i].wrapping_add(up[i]).saturating_add(rows[3][i]));
        take(&mut best, &mut age, |i| rows[5][i]);
        take(&mut best, &mut age, |i| rows[0][i].wrapping_add(up[i]).saturating_add(rows[2][i]));
    }
    // The prices for each length come behind those for the length before, and the ones of literals are behind them all.
    let table = |i: u8| -> &[u8; 256] { chunk(own, 2 * i.wrapping_sub(16) as usize) };
    let mut end = 240u8;
    loop {
        no_unrolling();
        let row = end - 16;
        let from: &[u8; 16] = chunk(entries.as_flattened(), 4 * HALF + 2 * row as usize);
        let [a, b] = [0, 8].map(|at| u64::from_le_bytes(*chunk(from, at)));
        if a != b || a != a.rotate_left(8) {
            break;
        }
        end = row;
        *chunk_mut(room.rows.as_flattened_mut(), row as usize) = [table(row)[a as usize % 256]; HALF];
        if end == 16 {
            break;
        }
    }
    let mut i = 0u8;
    // Between the byte and the first symbol of a match, there is a length.
    let mut gap = 2 * HALF;
    loop {
        no_unrolling();
        // All look-ups come first, because a CPU can only load a vector fast when its bytes have been stored for a while.
        let (table, from): (_, &[u8; 272]) = (table(i), chunk(entries.as_flattened(), gap + i as usize));
        loop {
            no_unrolling();
            let (from, to): (&[u8; 4], &mut [u8; 4]) =
                (chunk(from, i as usize), chunk_mut(room.rows.as_flattened_mut(), i as usize));
            to[0] = table[from[0] as usize];
            to[1] = table[from[1] as usize];
            to[2] = table[from[2] as usize];
            to[3] = table[from[3] as usize];
            i = i.wrapping_add(4);
            if i.is_multiple_of(16) {
                break;
            }
        }
        gap = 4 * HALF;
        if i == end {
            break;
        }
    }
    let rows = &room.rows;
    let mut n = 0;
    while n < 14 {
        no_unrolling();
        take(&mut best, &mut age, |i| costs[486 + 2 * n][i].wrapping_add(up[i]).saturating_add(rows[14 - n][i]));
        n += 1;
    }
    // The last one is a literal, or with `hope` what is there. No step has 2 bytes.
    let on = room.on;
    age = each(|i| age[i].wrapping_sub(on[i]));
    let from: &Half = chunk(costs.as_flattened(), 2 * (REACH - 2) * HALF + (room.hope & 32) as usize);
    take(&mut best, &mut age, |i| from[i].wrapping_add(up[i]).saturating_add(rows[0][i]));
    let step = each(|i| age[i] & on[i]);
    // No match needs this one any more.
    least[0] = step;
    if room.hope & 32 == 0 {
        *steps = each(|i| step[i].wrapping_sub(on[i]) | steps[i] & !on[i]);
        let cost = &mut costs[2 * (REACH - 1)];
        *cost = each(|i| best[i].wrapping_sub(up[i]) & on[i] | cost[i] & !on[i]);
    }
}

/// The same as [`path`](path()) for CPUs without SIMD, one lane after the other. `which` are the only ones that it looks at.
#[inline(never)]
pub(super) fn single(
    segment: &mut Segment,
    work: &mut Work,
    prices: &Prices,
    lanes: &Row,
    which: Range<usize>,
    hope: bool,
) {
    // With SIMD on all CPUs, nobody calls this.
    there((!Cpu::ALWAYS).then_some(()));
    let Segment { rows, steps, cost, few: count, .. } = segment;
    for row in 1..=(*count).min(ROWS) {
        let entries = &rows[row];
        let own = &prices.ways[if hope { WAYS } else { row % WAYS }];
        let (matches, literals) = (own.as_chunks::<32>().0, chunk::<256, _>(own, SINGLE));
        let (lengths, offsets) = (chunk::<32, _>(own, LENS_AT), chunk::<32, _>(own, OFFSETS_AT));
        // The costs from the row that the longest match reaches up to this one
        let costs: &mut [Row; MAX_MATCH + 1] = chunk_mut(cost, row + 1);
        for lane in which.start..which.end.min(LANES) {
            no_unrolling();
            let mut step = 0;
            if lanes[lane] != 0 {
                let up = MIDDLE.wrapping_sub(costs[MAX_MATCH - 1][lane]);
                let cost = |len: usize| costs[(MAX_MATCH - len) % 512][lane].wrapping_add(up) as u32;
                // The least cost behind a match or up to 3 bytes less, compared to the one for 3 less. This is where the match ends.
                let least = |end: u8| {
                    let costs: &[Row; 4] = chunk(costs, end as usize);
                    let near = costs[3][lane];
                    let less = (0..3).fold(0, |all, i| i8::min(all, costs[i][lane].wrapping_sub(near) as i8));
                    near.wrapping_add(less as u8).wrapping_add(up) as u32
                };
                // The number of each step is behind its cost, so that the longest one of the best wins. The first one is a literal, or with `hope`
                // what there is.
                let mut best = (cost(!hope as usize) + literals[entries[BYTE][lane] as usize] as u32) << 8 | 31;
                // If a match isn't there, no longer one is.
                let mut n = 1;
                while n < 15 && entries[n + 2][lane] != NONE {
                    no_unrolling();
                    let all = cost(n + 2) + matches[n - 1][entries[n + 2][lane] as usize % 32] as u32;
                    best = best.min(all << 8 | (31 - n as u32));
                    n += 1;
                }
                // The nearest and the longest match with more than 16 bytes. If that's the same one, it's only the longest.
                let mut i = if entries[LENS[1]][lane] > 0 && !hope { 0 } else { 2 };
                while i < 2 {
                    no_unrolling();
                    let x = entries[LENS[i]][lane];
                    if x > 0 {
                        let offset = offsets[entries[LONG + i][lane] as usize % 32] as u32;
                        let mut slot = length_slot(x as usize).0 % 32;
                        // All bytes of a match, or up to 3 less if these lengths have the same symbol. Of 18 bytes, that's only one less, and 258 have
                        // a symbol of their own.
                        let two = cost(18).min(cost(17));
                        let mut all = lengths[slot] as u32
                            + match x {
                                15 => two,
                                255 => cost(258),
                                16.. if shorter(x as usize) > 2 => least(!x),
                                _ => cost(x as usize + 3),
                            };
                        best = best.min((all + offset) << 8 | (16 - 2 * i as u32));
                        if i > 0 && slot > 11 {
                            // What the longest match costs if it's shorter: the least for all symbols in front of its own, each with the longest length
                            // that has it
                            all = two + lengths[11] as u32;
                            while slot > 12 {
                                no_unrolling();
                                slot -= 1;
                                all = all.min(least(SLOTS.as_flattened()[48 + slot]) + lengths[slot] as u32);
                            }
                            best = best.min((all + offset) << 8 | 15);
                        }
                    }
                    i += 1;
                }
                // No step has 2 bytes.
                step = 31 - (best % 32) as u8;
                step += (step > 0) as u8;
                if !hope {
                    steps[row][lane] = step + 1;
                    costs[MAX_MATCH][lane] = ((best >> 8) as u8).wrapping_sub(up);
                }
            }
            if hope {
                work.wanted()[row][lane] = step;
            }
        }
    }
}

impl Work {
    /// For each match with up to 16 bytes that would be better with a cheaper offset: how many it has, minus 1. All others are 0, and nobody ever
    /// writes to row 0.
    pub(super) fn wanted(&mut self) -> &mut [Row; ROWS + 1] {
        chunk_mut(&mut self.least, 3)
    }
}

/// How many shorter lengths than one, minus 3, have the same symbol
#[inline(always)]
pub(super) fn shorter(x: usize) -> usize {
    x & SLOTS[2][x / 16 % 16] as usize
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::deflate::tests::Random;
    use crate::mem::Heap;
    use std::vec::Vec;

    /// Rows with matches that could be there, and costs and prices like real ones
    fn random(r: &mut Random, segment: &mut Segment, prices: &mut Prices) {
        let Segment { rows, cost, .. } = segment;
        let most = if cfg!(miri) { 40 } else { ROWS + 100 };
        segment.few = 1 + r.size(most);
        let any_long = r.below(4) > 0;
        (segment.longest, segment.most_byte) = (0, 255 >> r.below(4));
        let rows = &mut rows[1..=segment.few.min(ROWS)];
        // Costs jump where a lane ends in the rows behind. No lane has fewer than 64 positions.
        let jumps = r.below(3) * r.below(9);
        for lane in 0..LANES {
            let mut sum = r.below(256);
            for row in 0..REACH {
                if row < REACH - 63 && r.below(300) < jumps {
                    sum += if r.below(2) > 0 { 120 + r.below(17) } else { r.below(256) };
                }
                cost[row][lane] = (sum + r.below(8)) as u8;
                sum += r.below(3) * (row > REACH - 40) as usize;
            }
            for entries in &mut *rows {
                let mut symbol = 8 + r.below(16);
                for (i, entry) in entries.iter_mut().enumerate() {
                    symbol += r.below(5) / 3;
                    entry[lane] = match i {
                        BYTE => r.next() as u8 & segment.most_byte,
                        _ if LENS.contains(&i) => 0,
                        _ if i < LONG && symbol < 30 => symbol as u8,
                        _ => NONE,
                    };
                }
            }
            // The longest one of the matches with more than 16 bytes, and a nearer one that is shorter. The first ones begin in the rows behind.
            const BEHIND: usize = 300;
            for i in [1, 0] {
                let mut end = r.below(BEHIND + 60);
                while any_long && end < BEHIND + rows.len() {
                    let (len, symbol) = (17 + r.size(600), r.below(30) as u8);
                    for row in (end + 17).max(BEHIND)..(end + len + 1).min(BEHIND + rows.len()) {
                        let (entries, x) = (&mut rows[row - BEHIND], ((row - end).min(MAX_MATCH) - 3) as u8);
                        // If the nearest match isn't shorter, it's the longest one, and then only its symbol is there.
                        let x = if i > 0 || x < entries[LENS[1]][lane] { x } else { 0 };
                        (entries[LENS[i]][lane], entries[LONG + i][lane]) = (x, symbol);
                        segment.longest |= x;
                    }
                    end += len + r.size(100);
                }
            }
        }
        // Often all lanes have the same symbols from some length on, or none has a match. Some rows only look like that. Still, where a match isn't
        // there, no longer one is.
        if r.below(3) == 0 {
            for entries in &mut *rows {
                let (first, every) = (3 + r.below(14), [8, LANES, 1][r.below(20).min(2)]);
                let same = entries[first];
                for (i, entry) in entries[..LONG].iter_mut().enumerate().skip(3) {
                    *entry = core::array::from_fn(|lane| {
                        if i < first { entry[lane].min(same[lane % every]) } else { entry[lane % every] }
                    });
                }
            }
        }
        for (way, prices) in prices.ways.iter_mut().enumerate() {
            let lens: [u8; 32] = core::array::from_fn(|i| if i < 29 { 4 + r.below(39) as u8 } else { 255 });
            let offsets: [u8; 32] = core::array::from_fn(|i| if i < 30 { 6 + r.below(54) as u8 } else { 192 });
            for (i, price) in prices.iter_mut().enumerate() {
                *price = match i {
                    0..SINGLE => lens[length_slot(i / 32).0].saturating_add(offsets[i % 32]),
                    _ if way == WAYS => 0,
                    OFFSETS_AT.. => offsets[i - OFFSETS_AT],
                    LENS_AT.. => lens[i - LENS_AT],
                    _ => 2 + r.below(32) as u8,
                };
            }
        }
    }

    /// With SIMD and without it, the steps, the costs and the wishes are the same.
    #[test]
    fn same_steps_on_all_cpus() {
        for seed in 1..if cfg!(miri) { 3 } else { 100 } {
            let steps = |cpu: Option<Cpu>, vectors: bool| {
                let r = &mut Random::new(seed);
                let (mut segment, mut prices): (Heap<Segment>, Heap<Prices>) =
                    (Heap::new().unwrap(), Heap::new().unwrap());
                random(r, &mut segment, &mut prices);
                let mut work: Heap<Work> = Heap::new().unwrap();
                mem::spoil(&mut *work, &mut |bytes| bytes.fill_with(|| r.next() as u8));
                // Most lanes are on, but sometimes only those of one half.
                let on = if r.below(8) > 0 { r.next() | r.next() | r.next() } else { 0xffff << (16 * r.below(2)) };
                let on = core::array::from_fn(|lane| (on >> lane & 1) as u8 * 255);
                let mut all = Vec::new();
                for hope in [false, true] {
                    match cpu {
                        Some(cpu) => path(cpu, &mut segment, &mut work, &prices, &on, hope),
                        None if vectors => plain(&mut segment, &mut work, &prices, &on, hope),
                        None => single(&mut segment, &mut work, &prices, &on, 0..LANES, hope),
                    }
                    all.extend_from_slice(segment.steps.as_flattened());
                    all.extend_from_slice(segment.cost.as_flattened());
                }
                all.extend_from_slice(work.wanted()[1..=segment.few.min(ROWS)].as_flattened());
                all
            };
            let want = steps(None, false);
            for (i, cpu) in [None, Some(Cpu::Loops), Cpu::get()].into_iter().enumerate() {
                let at = steps(cpu, true).iter().zip(&want).position(|(a, b)| a != b);
                assert_eq!(at, None, "case {seed}, number {i}");
            }
        }
    }
}
