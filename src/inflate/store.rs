//! The records that the lanes leave: where they are, completing those that the tables can't resolve, and finding out how
//! much of the input they stand for.
use super::input::peek;
use super::lanes::{LANES, State};
use super::replay::Records;
use super::scan::count_same;
use super::tables::*;
use crate::common::*;
use core::array::from_fn;
use core::ops::Range;

/// The most steps in a batch
pub(super) const BATCH: usize = 64;
/// The most records per lane and round. A store on ARM can reach the third part from the first one, and it isn't a
/// multiple of 4 KB, so that the lanes don't compete for the same places in the cache.
pub(super) const STRIDE: usize = 2040;
/// The entries, the rests, and x
pub(super) const PARTS: usize = 2 + HAS_X as usize;
/// The replay takes so many records at once.
pub(super) const GROUP: usize = if HAS_X { 8 } else { 16 };

zeroable! {
    /// All records of a round: for every lane, [`STRIDE`] numbers for each of the parts
    #[repr(C, align(64))]
    pub(super) struct Store {
        pub(super) lanes: [[u32; PARTS * STRIDE]; LANES],
    }
}

/// The entry, the rest and x of a step. (See `replay/mod.rs`.)
type Record = [u32; 3];

/// Takes one symbol after the other in lane k, up to one that the tables can't resolve: there can be a literal in front of it that they
/// have. Writes their records (see `replay/mod.rs`), but none from number `end` on. Returns whether the last one was the end of a block.
#[cold]
#[inline(never)]
fn finish(store: &mut Store, t: &Tables, data: &[u8], lanes: &mut State, k: usize, end: u32) -> bool {
    loop {
        let s = t.symbol(peek(data, lanes.pos[k] as u64));
        let (mut e, mut offset, mut bits) = (s.entry, DUMMY_OFFSET as u32, s.bits);
        if s.len != 0 {
            (e, offset) = (SPECIAL | (s.len - MIN_MATCH as u32) << 24, s.offset);
            if offset == 0 {
                (e, offset, bits) = (UNKNOWN, DUMMY_OFFSET as u32, 1);
            }
        }
        let is_literal = e & SPECIAL != SPECIAL;
        let record = if HAS_X {
            [e, 0, offset_x(offset, bits, 0)]
        } else {
            // With an empty row, the number of bits in the entry counts.
            let row = if e & END_OF_BLOCK == END_OF_BLOCK { e & NO_OFFSET } else { LONG };
            [e & !ROW | row | bits, (offset - 1) << 16, 0]
        };
        store.set(k, lanes.step[k] as usize, record);
        lanes.pos[k] += bits;
        lanes.step[k] += 1;
        if !is_literal || bits >= LITLEN_BITS as u32 || lanes.step[k] == end {
            return e & UNKNOWN == END_OF_BLOCK;
        }
    }
}

/// The bits that such a step has used
fn finished_bits(record: Record) -> u32 {
    if HAS_X { record[2] & 0xff } else { record[0] & 63 }
}

/// The input bits that a step used, or 0 if the tables can't resolve it
#[inline(always)]
#[allow(clippy::unnecessary_cast)] // The table doesn't have the same type everywhere.
pub(super) fn step_bits(t: &Large, [e, rest, x]: Record) -> u32 {
    if HAS_X { x & 0xff } else { t.step_bits[(e & ROW) as usize | rest as u8 as usize] as u32 }
}

lanes_fn! {
    /// Helps lane k, which got stuck in the last `n` steps, a multiple of 8: takes the step that the tables can't resolve.
    /// Returns whether that was the end of a block.
    pub(super) fn help(store: &mut Store, t: &Tables, data: &[u8], lanes: &mut State, k: usize, n: u32) -> bool {
        // It has written the same record again and again.
        let last = lanes.step[k] as usize;
        let [e, rest, _] = store.get(k, last - 1);
        let parts = store.lanes[k].as_chunks::<STRIDE>().0;
        let steps = |i: usize| part(&parts[i], last - n as usize..last);
        let num = count_same(steps(0), steps(1), e, rest);

        lanes.step[k] -= num;
        finish(store, t, data, lanes, k, last as u32)
    }
}

/// Goes through some records, whose first one starts at bit `pos`, up to one that starts at bit `to` or behind it. Returns its
/// number and where it starts.
pub(super) fn walk(store: &Store, t: &Tables, lane: u32, steps: Range<u32>, mut pos: u32, to: u32) -> (u32, u32) {
    let lane = part(&store.lanes, lane as usize);
    let mut i = steps.start;
    while i < steps.end && pos < to {
        let record = get(lane, i as usize);
        pos += match step_bits(t, record) {
            0 => finished_bits(record), // or completed
            n => n,
        };
        i += 1;
    }
    (i, pos)
}

/// Record number `step` of a lane
#[inline(always)]
fn get(lane: &[u32; PARTS * STRIDE], step: usize) -> Record {
    let parts = lane.as_chunks::<STRIDE>().0;
    from_fn(|i| if i < PARTS { *part(&parts[i], step) } else { 0 })
}

impl Store {
    #[inline(always)]
    pub(super) fn get(&self, lane: usize, step: usize) -> Record {
        get(part(&self.lanes, lane), step)
    }
    /// Whether this record is the end of a block
    pub(super) fn is_end(&self, lane: usize, step: usize) -> bool {
        part(part(&self.lanes, lane), step) & UNKNOWN == END_OF_BLOCK
    }
    pub(super) fn set(&mut self, lane: usize, step: usize, record: Record) {
        for (numbers, v) in part_mut(&mut self.lanes, lane).as_chunks_mut::<STRIDE>().0.iter_mut().zip(record) {
            *part_mut(numbers, step) = v;
        }
    }

    /// The records `steps` of a lane. Behind them, there can be some without any output, so that these are whole groups. That changes
    /// the [`GROUP`] behind `steps`. All of their numbers are 0, because even bytes that get written behind the output must not depend on
    /// other streams.
    pub(super) fn records(&mut self, lane: usize, steps: Range<u32>) -> Records<'_> {
        let (start, end) = (steps.start as usize, steps.end as usize);
        let mut parts = part_mut(&mut self.lanes, lane).as_chunks_mut::<STRIDE>().0.iter_mut();
        Records(from_fn(|_| {
            let numbers = parts.next().unwrap();
            *chunk_mut(numbers, end) = [0; GROUP];
            part_mut(part_mut(numbers, start..), ..(end - start).next_multiple_of(GROUP))
        }))
    }
}
