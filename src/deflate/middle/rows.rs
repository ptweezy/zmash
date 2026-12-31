//! For the level above these: the nearest match of many lengths for each position, and the longest one.
//!
//! Each of these lengths has a table with the last four places of each string. A hash value says where in the table a string belongs.
//! An entry has the lower bits of that value, with the position added to them, so its difference to an entry from before is the
//! distance if both strings are the same. If they aren't, it's a much larger number, except for one string of 2^17. So whoever takes
//! a match has to compare its bytes.
use super::find::List;
use super::path::{Column, Turned, turn};
use super::simd::*;
use super::ways::GROUP;
use super::*;
use crate::cpu::hidden;
use crate::deflate::batches::equal;
use crate::mem::fetch;
use core::mem::offset_of;

/// The lengths from 3 on have tables, up to this one.
pub(super) const LONGEST: usize = 16;
const TABLES: usize = LONGEST;
/// Each table has 64 sets of four entries, or up to 2^9 times as many.
pub(super) const SETS: u32 = 9;
/// How large the tables of the lengths are, two bits for each length - 1: 0 without a table, and each larger number has twice as many
/// sets. The others come from their neighbors, see [`fill_in`].
const MANY: u32 = 0b10_00_00_00_10_00_00_10_00_11_10_10_11_11_00_00;
/// The same for inputs of less than 16 KB
const FEW: u32 = 0b10_00_00_00_00_00_00_10_00_00_10_00_10_10_00_00;
/// How many tables these are
const fn tables(sizes: u32) -> usize {
    ((sizes | sizes >> 1) & 0x5555_5555).count_ones() as usize
}
/// The most positions of a region
pub(super) const REGION: usize = 1 << 15;
/// So many bytes in front of a region stay there. Strings that begin in the last few of them end in the region, so they get into the
/// tables with it.
pub(super) const FRONT: usize = 16;
/// The entry of a position has the hash value above so many bits.
pub(super) const PLACE: u32 = 15;
/// Makes a hash value one byte longer. It's 5 more than a multiple of 8: both numbers beside it have few factors of 2.
const FACTOR: u32 = 0x93d7_65dd;
/// So many places with the same string are compared.
const WALK: u32 = 32;
/// The set of a position gets into the cache while the last ones in front of it are looked up, which are so many.
const SOON: usize = 64;
/// What [`fill_in`] makes at once is for so many positions.
pub(super) const PART: usize = 2 * ROWS;
/// So many numbers have room behind those of a part, for the last ones that [`fill_in`] writes and reads.
const MORE: usize = 32;
/// So many parts of a region have room at the same time: half of all, which are the most that both passes need, and half of a group
pub(super) const PARTS: usize = (REGION + GROUP) / PART / 2;

pub(super) type Table = [[u32; 4]; 64 << SETS];
/// What the tables have found, a row for each of them. The first one is that of the last table, and has the positions in front of the
/// region, too. What is behind the last one makes whole pages of all this.
type Found = [u16; WINDOW_SIZE + tables(MANY) * (REGION + GAP) + 6 * ROWS];
/// The least that is between two rows, which is enough for [`FRONT`]
const GAP: usize = 64;
type Hash = [u32; REGION + 4096];

zeroable! {
    /// What there is to know about all matches of a part
    #[repr(C, align(64))]
    pub(super) struct Part {
        /// How far away the nearest match of each position is - 1, or a larger number if there is none: a row for each length from 3 to
        /// [`LONGEST`]. Behind the positions of the part come a few more.
        pub(super) near: [[u16; PART + MORE]; LONGEST - 2],
        /// The symbols of all of them, those of each position together. The two halves of the lowest byte of its place change places.
        pub(super) symbols: Turned,
    }
}

zeroable! {
    #[repr(C)]
    pub(super) struct Rows {
        /// The bytes of the region, behind [`FRONT`] others
        pub(super) bytes: [u8; REGION + 4096],
        found: Found,
        /// All tables, in halves of the largest ones: three take two of them, and five take one. The last one may have another half.
        sets: [[[u32; 4]; 32 << SETS]; 11 + 1],
        /// What [`fill_in`] has made
        pub(super) parts: [Part; PARTS],
        /// Which positions of a part have to compare a byte, and a list of them
        unsure: List<u8>,
        places: Places,
        /// The hash values of the strings that begin there. When nobody needs them any more, the longest matches take their place: how many
        /// bytes one has, which only counts if there are more than [`LONGEST`], and in the upper half its offset - 1.
        pub(super) hash: Hash,
        /// So many numbers are from one row of `found` to the next one: small regions have them next to each other.
        stride: usize,
        /// So many are from the row of the last table to that of the first one.
        most: usize,
        /// [`MANY`] or [`FEW`]
        sizes: u32,
    }
}
const _: () = assert!(offset_of!(Rows, found) % 4096 == 0 && offset_of!(Rows, sets) % 4096 == 0);
// No vector of these lies in two lines of the cache. They don't begin where pages do: what belongs to a position would be at the same place
// of a page as in other lists, and some CPUs are slower then.
const _: () = assert!(
    offset_of!(Rows, parts) % 64 == 0 && offset_of!(Part, symbols) % 64 == 0 && offset_of!(Rows, hash) % 64 == 0
);

simd! {
    /// Adds one more byte to each string up to an end, puts those from a start on into their sets, and finds out how far away the nearest
    /// one before was. The first position has a number.
    fn look_up(cpu,
        table: &mut Table,
        bits: u32,
        hash: &mut Hash,
        start: usize,
        end: usize,
        bytes: &[u8; FRONT + REGION],
        first: u32,
        near: &mut [u16; FRONT + REGION + 16],
    ) {
        // For this, there are vectors.
        for (hash, bytes) in hash.as_chunks_mut::<8>().0.iter_mut().zip(bytes.as_chunks::<8>().0).take(end.div_ceil(8)) {
            no_unrolling();
            for i in 0..8 {
                hash[i] = hash[i].wrapping_add(bytes[i] as u32).wrapping_mul(FACTOR);
            }
        }

        let down = 27 - bits;
        let (mut i, end) = (start, end.min(FRONT + REGION));
        while i < end {
            no_unrolling();
            // Tables of up to 64 KB don't need it.
            if hidden(bits) > 7 {
                let ahead: [u32; 4] = *hash[i + SOON..].first_chunk().unwrap();
                for hash in ahead {
                    fetch(set_of(table, down, hash));
                }
            }
            *near[i..].first_chunk_mut().unwrap() = cpu.push(table, down, hash[i..].first_chunk().unwrap(), first.wrapping_add(i as u32));
            i += 4;
        }
    }
}

simd! {
    /// Finds the nearest match of all lengths for a part of a region that begins at a multiple of [`PART`], also of those without a table,
    /// and the symbols of their offsets.
    ///
    /// A match can't be nearer than that with one byte less, neither from the same position nor from the next one. If both are equally far
    /// away, it's this one. Otherwise it's the one that is farther away if one more byte is the same there, and that of the next table if
    /// not. This one often is the same.
    ///
    /// So a length needs to know that with one byte less for one more position. That's why all of this is done for 16 positions more. What
    /// comes behind them only changes their own numbers, and at the end of a region, no match goes that far.
    ///
    /// `part` says which of the [`PARTS`] gets all of it.
    pub(super) fn fill_in(cpu, rows: &mut Rows, input: &[u8], from: usize, start: usize, part: usize) {
        let Rows { bytes, parts, found, unsure, places: list, stride, most, sizes, .. } = rows;
        let Part { near, symbols } = &mut parts[part.min(PARTS - 1)];
        let at = start % REGION;
        // What a table has found for the part, so many numbers behind the row of the last table
        let table = |row: usize| -> &[u16; PART + MORE] {
            found[(WINDOW_SIZE + at).wrapping_add(row).min(size_of::<Found>() / 2 - PART - MORE)..].first_chunk().unwrap()
        };
        let mut row = *most;
        // The first length and the last one only come from their tables.
        for (k, row) in [(0, row), (LONGEST - 3, 0)] {
            no_unrolling();
            near[k][..PART + MORE].copy_from_slice(table(row));
        }
        let bytes: &[u8; PART + MORE] = bytes[FRONT + at..].first_chunk().unwrap();
        // Not farther than the input
        let count = input.len().wrapping_sub(from + start).min(PART + 16);
        for k in 1..LONGEST - 3 {
            no_unrolling();
            // The table of this length, or of the next one that has one
            let next = k + (*sizes >> 2 * k + 4).trailing_zeros() as usize / 2;
            row = row.wrapping_sub(if *sizes >> 2 * k + 2 & 3 != 0 { *stride } else { 0 });
            let table = table(row);
            for i in every(16, count) {
                no_unrolling();
                let of = |k: usize, i: usize| -> [u16; 16] { *near[k][i..].first_chunk().unwrap() };
                let (here, behind) = (of(k - 1, i), of(k - 1, i + 1));
                let more: [u16; 16] = *table[i..].first_chunk().unwrap();
                let new: [u16; 16] = core::array::from_fn(|i| if here[i] == behind[i] { here[i] } else { more[i] });
                *near[k][i..].first_chunk_mut().unwrap() = new;
                if hidden(next) != k {
                    // Without a match of one byte less, there is nothing to compare.
                    let far: [u16; 16] = core::array::from_fn(|i| here[i].max(behind[i]));
                    *super::simd::part_mut::<u8, 16>(unsure, i) =
                        core::array::from_fn(|i| if new[i] != far[i] && far[i] >> 15 == 0 { 255 } else { 0 });
                }
            }
            if next == k {
                continue;
            }
            let places = places(cpu.into(), unsure, count.div_ceil(64) * 64, 4, list);
            for &i in &list.list[..places.min(CHUNK)] {
                no_unrolling();
                let i = i as usize;
                if i >= PART + 16 {
                    break;
                }
                let (here, behind) = (near[k - 1][i], near[k - 1][i + 1]);
                let far = here.max(behind);
                // The one that is farther away has all bytes but the last one or the first one. What is behind the region doesn't matter.
                let byte = i + if here > behind { k + 2 } else { 0 };
                if let Some(old) = input.get((from + start + byte).wrapping_sub(far as usize + 1)) {
                    let to = &mut near[k][i];
                    *to = core::hint::select_unpredictable(bytes[byte] == *old, far, *to);
                }
            }
        }
        let numbers = cpu.numbers_for_symbols();
        for (half, symbols) in symbols.iter_mut().enumerate().take(hidden(count.div_ceil(ROWS))) {
            for (near, column) in near.iter().zip(symbols) {
                no_unrolling();
                let near: &[u16; ROWS] = near[half * ROWS..].first_chunk().unwrap();
                for part in 0..ROWS / S::N {
                    no_unrolling();
                    let x = [0, 1].map(|half| cpu.row_16(&near.as_chunks().0[(part * S::N + half * S::N / 2) / 16], half));
                    cpu.set_tiles(column, part, cpu.symbols(x, numbers));
                }
            }
        }
        turn(cpu.into(), CHUNK, symbols);
    }
}

const _: () = assert!(size_of::<Column>() == ROWS);

impl Rows {
    /// Finds the matches of the next region of the input, if they aren't known. The region gets into the tables in any case. If there is
    /// no other one, all tables take turns in the same place. Returns its size.
    #[allow(clippy::too_many_arguments)]
    #[inline(always)]
    pub(super) fn find<S: Simd>(
        &mut self,
        first: &mut u32,
        bits: u32,
        cpu: S,
        input: &[u8],
        from: usize,
        only: bool,
        known: bool,
    ) -> usize {
        let Rows { bytes, found, hash, sets, .. } = self;
        let rest = &input[from.min(input.len())..];
        let size = rest.len().min(REGION);
        bytes[FRONT..][..size].copy_from_slice(&rest[..size]);
        bytes[FRONT + size..][..32].fill(0);
        hash[..FRONT + size + 8].fill(0);
        let (sizes, rows) = if bits < 5 { (FEW, const { tables(FEW) }) } else { (MANY, const { tables(MANY) }) };
        let stride = (size.div_ceil(GAP) + 1) * GAP;
        (self.sizes, self.stride, self.most) = (sizes, stride, stride * (rows - 1));
        let (mut row, mut place) = (WINDOW_SIZE - FRONT + self.most, 0);
        for k in 0..TABLES {
            no_unrolling();
            let more = sizes >> 2 * k & 3;
            // It is less than 8. With this, the compiler knows that all sets are in the table, here and in `look_up`.
            let (has, bits) = (more > 0, bits % 8 + more);
            let table: &mut Table = sets[place.min(10)..].as_flattened_mut().first_chunk_mut().unwrap();
            if hidden(from) == 0 && has {
                table.as_flattened_mut()[..128 << (bits % 16)].fill(0);
            }
            let bytes = bytes[k..].first_chunk().unwrap();
            let end = FRONT + size;
            // So many strings in front of the region had too few bytes until now.
            let start = if has { FRONT - k.min(from) } else { end };
            let to = found[row.min(size_of::<Found>() / 2 - FRONT - REGION - 16)..].first_chunk_mut().unwrap();
            prof!(look_up, look_up(cpu.into(), table, bits, hash, start, end, bytes, *first, to));
            row = row.wrapping_sub(if has { stride } else { 0 });
            place += if only { 0 } else { more.saturating_sub(1) as usize };
        }
        *first = first.wrapping_add(size as u32);
        if !known {
            prof!(longs, self.long(input, from, size));
        }
        size
    }

    /// Before the next region, if this one has so many bytes, and there are so many up to its end
    #[inline(always)]
    pub(super) fn go_on(&mut self, size: usize, all: usize) {
        self.bytes.copy_within(size..size + FRONT, 0);
        let start = WINDOW_SIZE - all.min(WINDOW_SIZE);
        self.found.copy_within(start + size..WINDOW_SIZE + size, start);
    }

    /// Finds the longest match of each position, from the last one to the first one.
    #[inline(always)]
    fn long(&mut self, input: &[u8], from: usize, size: usize) {
        let Rows { bytes, found, hash: longest, .. } = self;
        let (mut len, mut offset) = (0, 0);
        for i in (0..size).rev() {
            let i = hidden(i) % REGION;
            let at = from + i;
            let far = |i: usize| found[i % (WINDOW_SIZE + REGION)] as usize + 1;
            let first = far(WINDOW_SIZE + i);
            let none = first > at.min(WINDOW_SIZE);
            longest[i] = 0;
            if none && hidden(len) == 0 {
                // That's so for most positions. Without `hidden`, the compiler would write a second loop for them.
                continue;
            }
            let most = (size - i).min(MAX_MATCH);
            // The longest one of the next position often begins here already. The nearest one can only be as long if both have all bytes
            // that a match can have.
            len = (len + 1).min(most);
            let mut left = (len == most && first != offset) as u32;
            let new = len == 1 || input.get(at.wrapping_sub(offset)) != Some(&bytes[FRONT + i]);
            if new {
                (len, left) = (0, WALK);
            }
            let mut by = first;
            while left > 0 && by <= at.min(WINDOW_SIZE) {
                no_unrolling();
                let equal = equal(input, at + most, at, by);
                if equal + !new as usize > len {
                    (offset, len) = (by, equal);
                }
                by += far(WINDOW_SIZE + i - by);
                left -= 1;
            }
            longest[i] = len as u32 | (offset as u32).wrapping_sub(1) << 16;
        }
    }
}
