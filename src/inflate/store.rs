//! The records that the lanes leave: where they are, completing those that the tables can't resolve, and finding out how
//! much of the input they stand for.
use super::input::peek;
use super::lanes::{LANES, State};
use super::scan::count_same;
use super::tables::*;
use crate::common::*;
use core::ops::Range;

/// The most steps in a batch
pub(super) const BATCH: usize = 64;
/// The most records per lane and round. With ten lanes, one round has room for the largest blocks of zlib and many others, which have 16384
/// symbols, and for local differences. With less room for these, some data takes up to 1.6 times as long. (With 1984, an M1 and an M4 take 2 to
/// 5% longer.)
pub(super) const MOST: usize = 1992;
/// How far it is from one part of a record to the next one, and the size of a bank. There is one for each lane, or for several of them if the
/// round is small (see [`State::spread`]). It isn't a multiple of 4 KB, so that the lanes don't compete for the same places in the cache.
pub(super) const STRIDE: usize = MOST;
/// The entries, the rests, and x
pub(super) const PARTS: usize = 2 + HAS_X as usize;
/// The replay takes so many records at once.
pub(super) const GROUP: usize = if HAS_X { 8 } else { 16 };

/// One part of a record, in the CPU's byte order. (It can begin anywhere, because the records can be in a buffer for bytes.)
pub(super) type Number = [u8; 4];

/// All records of a round. The parts of record i are the numbers i, i + [`STRIDE`] and so on. So there are banks of [`STRIDE`] records, one
/// behind the other. A small round only uses the first ones, which takes less memory and less of the caches. On x86-64, there is also a store
/// that only has room for small rounds.
#[cfg(all(target_arch = "x86_64", target_feature = "sse2"))]
pub(super) type Numbers = [Number];
#[cfg(not(all(target_arch = "x86_64", target_feature = "sse2")))]
pub(super) type Numbers = [Number; NUMBERS];
/// Functions get a reference to this one, so that they need one register less where the length isn't known.
pub(super) type Store<'a> = &'a mut Numbers;
/// So many numbers are enough for any round,
pub(super) const NUMBERS: usize = LANES * PARTS * MOST;
/// and so many records for each lane at the end of a large output, and for a small one.
pub(super) const FEW: usize = STRIDE / 3;

/// The entry, the rest and x of a step. (See `replay/mod.rs`.)
type Record = [u32; 3];

/// Takes one symbol after the other in lane k, up to one that the tables can't resolve: there can be a literal in front of it that they
/// have. Writes their records (see `replay/mod.rs`), but none from number `end` on. Returns whether the last one was the end of a block.
#[cold]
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
        set(store, lanes.step[k], record);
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
        let last = lanes.step[k];
        let [e, rest, _] = get(store, last - 1);
        let steps = |i: usize| part(&store[..], last as usize + i * STRIDE - n as usize..last as usize + i * STRIDE);
        let num = count_same(steps(0), steps(1), e, rest);

        lanes.step[k] -= num;
        finish(store, t, data, lanes, k, last)
    }
}

/// Goes through some records, whose first one starts at bit `pos`, up to one that starts at bit `to` or behind it. Returns its
/// number and where it starts. (Both of its callers are long, and need it once for each lane.)
#[inline(never)]
pub(super) fn walk(store: &Store, t: &Tables, steps: Range<u32>, mut pos: u32, to: u32) -> (u32, u32) {
    let mut i = steps.start;
    while i < steps.end && pos < to {
        let record = get(store, i);
        pos += match step_bits(t, record) {
            0 => finished_bits(record), // or completed
            n => n,
        };
        i += 1;
    }
    (i, pos)
}

#[inline(always)]
pub(super) fn get(store: &Store, step: u32) -> Record {
    // (There is one check if the last part comes first.)
    let number = |i: usize| u32::from_ne_bytes(*part(&store[..], step as usize + i * STRIDE));
    let x = if HAS_X { number(2) } else { 0 };
    let rest = number(1);
    [number(0), rest, x]
}
/// Whether this record is the end of a block
pub(super) fn is_end(store: &Store, step: u32) -> bool {
    get(store, step)[0] & UNKNOWN == END_OF_BLOCK
}
pub(super) fn set(store: &mut Store, step: u32, record: Record) {
    for i in (0..PARTS).rev() {
        *part_mut(&mut store[..], step as usize + i * STRIDE) = record[i].to_ne_bytes();
    }
}
