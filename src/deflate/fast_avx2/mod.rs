//! The match finder of the fast levels for CPUs with AVX2. Other match finders go from match to match, and what they do next
//! depends on what they have just found. CPUs can't guess that, and lose more time with wrong guesses than with the work
//! itself. So hardly any branch depends on the data here, apart from the ends of loops: instead, each pass does one small
//! step for a whole batch of the input, up to 32 places at once, and hands a list to the next one.
//!
//! 1. [`find`](avx2::find) looks for one of each 1, 2 or 3 positions in a hash table that has the last position with each
//!    hash value. What it finds goes into a list, the hits. In long matches, one hit follows the other, all with the same
//!    offset, so only those count that have another offset than the one before. After a batch with long matches, it looks up
//!    one of 3 positions, whatever the level.
//! 2. [`compare`](avx2::compare) finds out how many of the 7 bytes in front of each hit and of the 24 from there on are the
//!    same.
//! 3. [`choose`](avx2::choose) decides what is worth it, from the first hit to the last one. This is a dynamic program that
//!    remembers only a few ways, for 32 parts of the list at once. Where there are only a few different bytes, literals have
//!    short codes, so matches have to be longer there. Then [`trace`](avx2::trace) follows the best way back from its end to
//!    its start.
//! 4. [`collect`](avx2::collect) finds out where those that were chosen really end, and adds them to the list for the
//!    encoder. Where two overlap, the first one wins.
use super::NoSpace;
use super::batches::{self, Batch, Found, POSITION_BITS, ROOM, ROUND, Space, Table};
use super::block::{Segment, Stream};
use crate::common::*;
use crate::cpu::Avx2;
use crate::mem::{self, Index};

mod avx2;
#[cfg(test)]
mod plain;
#[cfg(test)]
mod tests;

/// The first pass always handles so many slots of 1, 2 or 3 positions together,
const SLOTS: usize = 64;
/// so this is a multiple of 6 times that,
const BATCH: usize = (1 << 14) / (6 * SLOTS) * (6 * SLOTS);
/// and it goes less than this far beyond the end of the input.
const _: () = assert!(3 * SLOTS <= ROUND);
/// All bytes of a slot that its match has for sure are its last position and those behind that. The bytes that get compared
/// begin 8 in front of it, and there are 32 of them. The first one only makes this simpler: it doesn't count.
const BACK: usize = 8;

/// The table has 2 to the power of so many entries. Above their positions are the first bits of the 4 bytes there.
const TABLE_BITS: u32 = 14;
/// How many positions a slot has after a batch with long matches. Fewer look-ups find nearly as much there.
const LONG: usize = 3;
/// Whether a batch has long matches: it has only a few, and not because there is nothing to find. `more` is how many go on
/// behind the bytes that get compared.
fn are_long(matches: usize, more: usize) -> bool {
    matches < 600 && 4 * more > matches
}
/// How many positions a slot has: `step`, or [`LONG`] if the last batch had `long` matches. But there is one for each position if the
/// batch needs other strings than most.
fn step_for(b: &Batch, long: bool) -> usize {
    if long && b.strings == 0 { LONG } else { batches::denser(b.step as usize, b.base.wrapping_add(b.from)) }
}
/// Multiplier for the hash of 4 bytes
const FACTOR: u32 = 0x9e37_79b1;
/// The list of hits gets cut into so many parts of the same size.
const LANES: usize = 32;
/// Each part has so many hits, or a multiple of that.
const ROWS: usize = 8;
/// There are never more hits in a batch.
const HITS: usize = 1 << 14;
const _: () = assert!(BATCH < HITS);
/// Room for so many hits, and a bit more, so that a number with 14 bits is always the first one of 16. It's more than that
/// because CPUs take what is a multiple of 4 KB apart for the same place at first, and wait for what they write there.
type List = [u16; 2 * ROOM];
const _: () = assert!(2 * ROOM == HITS + 512);
/// One number for each lane
type Row = [u8; LANES];

/// What a hit's `far` is above this counts twice. That's nearly only so if all bytes that got compared are the same, and then its
/// match is probably longer.
const LONGER: u8 = 241;
/// How much less than [`Batch::cost`] a match costs, by the number of leading zeros of its offset. These are the lowest 3 bits of `far`.
/// Only 32768 has none, and the fast version takes it for a small one.
const NEARER: [u8; 16] = [7, 0, 1, 2, 3, 5, 5, 5, 5, 5, 7, 7, 7, 7, 7, 7];

/// So many entries of each list come before the first hit.
const AHEAD: usize = 16;

/// What there is to know about the hits, in three lists behind [`AHEAD`] entries. All places are in the window.
///
/// 1. The first of the 32 bytes that are compared for each hit
/// 2. Two numbers with 8 bits. The first one, `near`, is how many of the 7 bytes before the hit aren't in its match, plus 8 times the
///    distance from the hit before, or 31 if that is more. The second one, `far`, is 8 times the bytes from 7 before the hit to the
///    end of its match, plus what matches with small offsets cost less. So 8 times something is what it is worth in eighths of a
///    literal.
/// 3. Where the same bytes were before, and after the second pass, how far away that is
///
/// They have the memory of the matches, which take their place: [`collect`](avx2::collect) puts the start, end and offset of what was
/// chosen there.
#[inline(always)]
fn hits(found: &mut Found) -> &mut [List; 3] {
    mem::seen_as(&mut found.lists)
}
zeroable! {
    // The vectors of `found` begin at multiples of their size, so none of them is spread over two lines of the cache.
    #[repr(C, align(64))]
    pub(crate) struct FastAvx2 {
        pub(super) space: Space,
        table: Table,
        lists: Lists,
    }
}
zeroable! {
    /// What the passes hand to each other besides the hits. All vectors up to `chosen` begin at multiples of their size. The small lists
    /// come first, so that a short input only needs two pages.
    #[repr(C, align(64))]
    struct Lists {
        /// The next rows of the same list on their way from the first 16 vectors to the last 16. There, they are `near` for all
        /// lanes, `far` for all lanes, and so on.
        rows: [Row; (1 + 4) * 2 * ROWS],
        /// What gets into the table for some slots
        new: [[u32; 8]; SLOTS / 8],
        /// Where in the table each of them gets
        index: [[Index<TABLE_BITS>; 8]; SLOTS / 8],
        /// One bit for each hit of 8 rows: whether it was chosen
        chosen: [Row; HITS / LANES / 8],
        /// Where in the table the last segment has ended, see [`batches::shift`]
        used: u64,
        /// Whether the matches of the last batch were long
        long: bool,
        /// There is a row for each hit of the first lane, the next one after it, and so on: 255 if a match isn't worth it, or
        /// else the way before it: 0 for the best one until then, 1 for the second, 2 for the third
        choice: [Row; HITS / LANES + ROWS],
    }
}
const _: () = assert!((core::mem::offset_of!(FastAvx2, space.memory.found.lists)).is_multiple_of(32));

impl FastAvx2 {
    #[inline(always)] // It is only used once.
    pub(crate) fn compress(&mut self, cpu: Avx2, step: usize, stream: &mut Stream) -> Result<(), NoSpace> {
        let Segment { from, known, .. } = stream.segment;
        let FastAvx2 { table, space, lists } = self;
        lists.long &= from != 0;
        let shift = batches::shift(table, &mut lists.used, &stream.segment);
        batches::compress(step, stream, space, &mut move |b, found, _| {
            avx2::passes(cpu, known, b, shift.wrapping_add(b.base as u32), table, lists, found)
        })
    }
}
