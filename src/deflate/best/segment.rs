//! A segment of the input with its lanes side by side
use super::find::{self, Long, NEXT};
use super::path::{HALF, VECTORS};
use super::*;
use core::cell::Cell;

/// What each row has for every lane: number 1 is the byte, and numbers 3 to 16 are the symbols of the nearest matches with so many bytes. Number
/// [`LONG`] is the symbol of the nearest match with more than that, and then comes the one of the longest match. The numbers in [`LENS`] have the
/// lengths of these two, minus 3, or 0 if there is none.
pub(super) const ENTRIES: usize = 19;
pub(super) const BYTE: usize = 1;
pub(super) const LONG: usize = 17;
pub(super) const LENS: [usize; 2] = [0, 2];

pub(super) type Rows = [[Row; ENTRIES]; ROWS + 1];

zeroable! {
    /// Rows are numbered from the end of the lanes: number 1 has the last position of each. So everything goes up in memory, although ways are
    /// found from back to front.
    #[repr(C, align(64))]
    pub(super) struct Segment {
        pub(super) rows: Rows,
        /// The best step from each position, see [`path`](path())
        pub(super) steps: [Row; ROWS + 1],
        /// What it costs from a position on, modulo 256. The first ones are the rows behind the end of the lanes, and row 1 has number [`REACH`].
        pub(super) cost: [Row; REACH + ROWS + 1],
        /// Where it begins, how many bytes it has, and how many of them each lane
        pub(super) from: usize,
        pub(super) len: usize,
        pub(super) part: usize,
        /// So many rows from the end of each lane on take part in a pass.
        pub(super) few: usize,
        /// All bits that the lengths of its matches with more than 16 bytes have, minus 3, or 0 if there are none
        pub(super) longest: u8,
        /// All bits that its bytes have
        pub(super) most_byte: u8,
    }
}

impl Segment {
    /// Lays the lanes of a segment of a region side by side.
    #[inline(never)]
    pub(super) fn lay(&mut self, source: &Source, long: &mut Long, k: usize) {
        let size = source.rows.min(ROWS);
        let from = source.base + k * LANES * size;
        (self.from, self.len, self.part) = (from, source.end - from, size);
        let nearest = source.finder.nearest(from);
        // Lanes without any of the input have zeros, so that nobody looks for long matches there, but it doesn't matter which symbols they get.
        let end = (self.len + size).min(LANES * size);
        long.find(nearest, source.input, from, self.len + LANES * size);
        let mut all = [0; 2];
        let mut at = 0;
        loop {
            no_unrolling();
            all[0] |= u32::from_ne_bytes(*chunk(&long.own[BYTE], at));
            all[1] |= u32::from_ne_bytes(*chunk(&long.own[LENS[1]], at));
            at += 4;
            if at >= end {
                break;
            }
        }
        let [bytes, lens] = all.map(|all| {
            let all = all | all >> 16;
            (all | all >> 8) as u8
        });
        (self.longest, self.most_byte) = (lens, bytes);
        for entry in 0..ENTRIES {
            no_unrolling();
            let mut which = entry;
            if entry > 2 {
                let offsets: &[u16; SEGMENT + 8] =
                    if entry > LONG { chunk(&long.offs, 0) } else { chunk(nearest, (entry - 3) * NEXT) };
                // The first one of these has its rows already, so there is room for symbols.
                which = 0;
                let mut at = 0;
                loop {
                    // Behind the end of the input are no matches. The finder knows that only for some places.
                    let from: [u16; 8] = *chunk(offsets, at.min(self.len));
                    let to: &mut [u8; 8] = chunk_mut(&mut long.own[0], at);
                    for k in 0..8 {
                        to[k] = if VECTORS {
                            // A float has the symbol in its exponent and in the bit behind it.
                            ((((2 * from[k] as i32 + 1) as f32).to_bits() >> 22) as u16).saturating_sub(256) as u8
                        } else {
                            offset_symbol(from[k] as u32) as u8
                        };
                    }
                    at = hidden(at + 8);
                    if at >= end {
                        break;
                    }
                }
            }
            // If somebody mixes the first and the second half of the lanes like cards, five times, then what belongs to the same place in each lane
            // is side by side. Nobody needs the costs before the first pass, so there is room in them. Byte by byte, that would take much longer than
            // to get each row from all lanes.
            let mut now: &mut [u8; find::LONG] = there(long.own.get_mut(which));
            let mut next: &mut [u8; find::LONG] = chunk_mut(self.cost.as_flattened_mut(), 0);
            let mut left = hidden(5u32);
            while VECTORS {
                let mut at = 0;
                loop {
                    let [a, b]: [[u8; 16]; 2] = [*chunk(now, at), *chunk(now, at + LANES / 2 * size)];
                    let mut mixed = [0; 32];
                    for k in 0..16 {
                        (mixed[2 * k], mixed[2 * k + 1]) = (a[k], b[k]);
                    }
                    *chunk_mut(next, 2 * at) = mixed;
                    at = hidden(at + 16);
                    if at >= LANES / 2 * size {
                        break;
                    }
                }
                core::mem::swap(&mut now, &mut next);
                left -= 1;
                if left == 0 {
                    break;
                }
            }
            for i in 0..size {
                no_unrolling();
                let row = there(self.rows[size - i].get_mut(entry));
                if VECTORS {
                    *row = *chunk(now, LANES * i);
                    continue;
                }
                for (lane, to) in row.iter_mut().enumerate() {
                    no_unrolling();
                    *to = *part(now, lane * size + i);
                }
            }
        }
        // The first turn compares the costs behind the lanes with what is in this place. If it has nothing of this input, it can have the same ones
        // from an input before. But this one is never 0 in the first turn.
        if !VECTORS {
            self.cost[REACH - 2][0] = 0;
        }
        // Before the first pass, each byte costs so much, but all of them no more than a match.
        for i in 0..REACH {
            no_unrolling();
            self.cost[size + REACH - 1 - i] = [(DROP as usize).saturating_sub(i * FIRST) as u8; LANES];
        }
    }

    /// Puts the first rows of each lane behind the end of the lane before it, with what they cost in the last pass, compared to the row right behind
    /// it. Behind the last lane is the first one of the next segment. At the end of the input, there have to be zeros: what an earlier input has left
    /// in the next segment would change the way. Of the `lanes`, only those stay on that have other costs behind them now. If the first half of them
    /// `waits`, nothing happens there as long as there are some in the second half.
    #[inline(always)]
    pub(super) fn behind(&mut self, next: Option<&Segment>, lanes: &mut Row, waits: bool) {
        if !VECTORS {
            // Each lane also needs what is behind the next one if that one is short.
            for lane in (0..LANES).rev() {
                no_unrolling();
                lanes[lane] &= self.behind_one(next, lane);
            }
            return;
        }
        let far = self.part.min(ROWS) * LANES;
        let next = |row: usize| next.map_or(0, |next| next.cost.as_flattened()[row * LANES + far]);
        let base = next(REACH - 1);
        let cost = Cell::from_mut(self.cost.as_flattened_mut()).as_slice_of_cells();
        // First comes the second half of the lanes, because short ones also need what is behind the next one.
        let mut from = HALF;
        loop {
            no_unrolling();
            // Half a row, one lane farther. Behind the last lane, this is from another row.
            let half =
                |row: usize| chunk::<HALF, _>(cost, row * LANES + far + 1 + from % LANES).each_ref().map(Cell::get);
            let (first, mut change) = (half(REACH - 1), [0; HALF]);
            // The longest match ends in the first one of these rows. There are at least 16.
            for row in (REACH - 3 - (self.longest | 13) as usize..REACH).rev() {
                no_unrolling();
                let now = half(row);
                for (i, to) in cost[row * LANES + from % LANES..][..HALF].iter().enumerate() {
                    let new = now[i].wrapping_sub(first[i]);
                    change[i] |= new ^ to.get();
                    to.set(new);
                }
                cost[row * LANES + LANES - 1].set(next(row).wrapping_sub(base));
            }
            // Behind the last lane is nothing, or the next segment, which doesn't change from turn to turn. If the compiler knew which element this
            // is, it would do all of them in pieces, unless it has this project's settings.
            if from != 0 {
                change[hidden(HALF - 1) % HALF] = 0;
            }
            let these: &mut [u8; HALF] = chunk_mut(lanes, from);
            for i in 0..HALF {
                these[i] &= mask(change[i] != 0) as u8;
            }
            if from == 0 {
                break;
            }
            if waits && *these != [0; HALF] {
                *chunk_mut(lanes, 0) = [0; HALF];
                break;
            }
            from = hidden(0);
        }
    }

    /// The same for a single lane, if those behind it are done. Returns all bits if it has other costs behind it now.
    #[inline(never)]
    pub(super) fn behind_one(&mut self, next: Option<&Segment>, lane: usize) -> u8 {
        let part = self.part.min(ROWS);
        if lane * part >= self.len {
            // It has none of the input.
            return 0;
        }
        let (mut first, mut change) = (0, 0);
        for row in (REACH - 3 - (self.longest | 13) as usize..REACH).rev() {
            no_unrolling();
            // The last lane comes in front of the first one of the next segment.
            let (from, other) = if lane < LANES - 1 { (Some(&*self), lane + 1) } else { (next, 0) };
            let cost = from.map_or(0, |from| from.cost.as_flattened()[(row + part) * LANES + other]);
            if row == REACH - 1 {
                first = cost;
            }
            let (new, to) = (cost.wrapping_sub(first), &mut self.cost[row][lane]);
            change |= new ^ *to;
            *to = new;
        }
        // The next segment doesn't change from turn to turn.
        mask(change != 0 && lane != LANES - 1) as u8
    }

    /// The position of a lane's row
    #[inline(always)]
    pub(super) fn at(&self, row: usize, lane: usize) -> usize {
        self.from + (lane + 1) * self.part - row
    }
}
