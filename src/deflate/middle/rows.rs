//! For the level above these: the nearest match of many lengths for each position, and the longest one.
//!
//! Each of these lengths has a table with the last four places of each string. A hash value says where in the table a string belongs.
//! An entry has the lower bits of that value, with the position added to them, so its difference to an entry from before is the
//! distance if both strings are the same. If they aren't, it's a much larger number, except for one string of 2^17. So whoever takes
//! a match has to compare its bytes.
use super::find::List;
use super::path::{Column, Turned, turn};
use super::simd::*;
use super::*;
use crate::cpu::hidden;
use crate::deflate::batches::equal;
use crate::mem::fetch;
use core::mem::offset_of;

/// The lengths from 3 on have tables, up to this one.
pub(super) const LONGEST: usize = 16;
const TABLES: usize = LONGEST;
/// These tables, and behind them the longest matches, have columns with symbols.
pub(super) const COLUMNS: usize = TABLES - (MIN_MATCH - 1) + 1;
/// Each table has 64 sets of four entries, or up to 2^9 times as many.
pub(super) const SETS: u32 = 9;
/// How large the tables of the lengths are, two bits for each length - 1: 0 without a table, and each larger number has twice as many
/// sets. All but 12 and 14 have one, and in short inputs, only 3, 4, 5, 7, 10, 13 and 16. The shortest strings are worth the most room.
/// Those with 13 and 15 bytes are there for binary tables, where so many bytes of a record often come again, while one with 16 begins
/// with a counter.
const MANY: u32 = 0b10_01_00_01_00_10_10_10_10_10_10_10_11_11_00_00;
const FEW: u32 = 0b10_00_00_10_00_00_10_00_00_10_00_10_10_10_00_00;
/// The most positions of a region. All lists together take 55 bytes for each of them.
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
/// Symbols for so many positions are made at once.
const BOTH: usize = 2 * ROWS;

pub(super) type Table = [[u32; 4]; 64 << SETS];
/// Something about each position of a region, behind those that are in front of it. A place modulo [`NEAR`] is always one of them. Behind
/// it, there is room for a whole [`List`] from any part of the region on. In each of these, the region begins where a page of memory
/// does, so a small one takes few pages.
type Near = [u16; NEAR + 8192];
const NEAR: usize = WINDOW_SIZE + REGION;

zeroable! {
    #[repr(C)]
    pub(super) struct Rows {
        /// The bytes of the region, behind [`FRONT`] others
        pub(super) bytes: [u8; REGION + 4096],
        /// The symbols of some offsets, a column for each of these [`COLUMNS`]. There is one more, which stays 0.
        list: Turned,
        /// The hash values of the strings that begin there
        hash: [u32; REGION + 1024],
        /// The length of the longest match of each position, which only counts if it has more bytes than [`LONGEST`]
        pub(super) long: [u16; REGION],
        /// The symbols of all offsets below, those of each position together: see [`symbols_at`](Rows::symbols_at)
        symbols: [[u8; 16]; REGION],
        /// How far away the nearest match with each length is for each position - 1, or a larger number if there is none.
        /// That of the last table also has those of the positions in front of the region. Behind it are the longest matches.
        pub(super) near: [Near; TABLES + 1],
        tables: [Table; TABLES],
    }
}
const _: () = assert!(offset_of!(Rows, near) % 4096 == 0 && offset_of!(Rows, tables) % 4096 == 0);

simd! {
    /// Adds one more byte to each string up to an end, puts those from a start on into their sets, and finds out how far away the nearest
    /// one before was. The first position has a number.
    fn look_up(cpu,
        table: &mut Table,
        bits: u32,
        hash: &mut [u32; REGION + 1024],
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
            let ahead: [u32; 4] = *hash[i + SOON..].first_chunk().unwrap();
            for hash in ahead {
                fetch(set_of(table, down, hash));
            }
            *near[i..].first_chunk_mut().unwrap() = cpu.push(table, down, hash[i..].first_chunk().unwrap(), first.wrapping_add(i as u32));
            i += 4;
        }
    }
}

/// Improves the lists of all lengths but the first and the last one, and fills in those without a table. If the nearest match with one
/// byte less is equally far away for a position and for the next one, it's this one. Otherwise, this takes the nearest one of the next
/// table.
#[inline(always)]
fn fill_in(near: &mut [Near; TABLES + 1], sizes: u32, size: usize) {
    for k in MIN_MATCH..TABLES - 1 {
        no_unrolling();
        let next = k + (sizes >> 2 * k).trailing_zeros() as usize / 2;
        for i in (0..size).step_by(16) {
            no_unrolling();
            let list = |k: usize, i: usize| -> [u16; 16] {
                *near[k % TABLES][WINDOW_SIZE + i % REGION..].first_chunk().unwrap()
            };
            let (here, behind, more) = (list(k - 1, i), list(k - 1, i + 1), list(next, i));
            let new: [u16; 16] = core::array::from_fn(|i| if here[i] == behind[i] { here[i] } else { more[i] });
            *near[k][WINDOW_SIZE + i % REGION..].first_chunk_mut().unwrap() = new;
        }
    }
}

/// Puts the symbols of all offsets together that belong to a position.
#[inline(always)]
fn symbols<S: Simd>(cpu: S, near: &[Near; TABLES + 1], size: usize, list: &mut Turned, to: &mut [[u8; 16]; REGION]) {
    let to = to.as_chunks_mut::<16>().0.as_chunks_mut::<16>().0.as_chunks_mut::<2>().0;
    for i in 0..size.div_ceil(BOTH) {
        no_unrolling();
        for k in 0..2 * COLUMNS {
            no_unrolling();
            let near: &List<u16> = near[k / 2 + 2][WINDOW_SIZE + i * BOTH + k % 2 * ROWS..].first_chunk().unwrap();
            let column = &mut list[k % 2][k / 2];
            for part in 0..ROWS / S::N {
                no_unrolling();
                cpu.set_tiles(column, part, cpu.symbols(cpu.load_16(near, part * S::N)));
            }
        }
        turn(cpu.into(), CHUNK, list, &mut to[i % (REGION / BOTH)]);
    }
}

const _: () = assert!(size_of::<Column>() == ROWS);

impl Rows {
    /// There is never any junk in what nobody writes.
    #[cfg(test)]
    pub(super) fn after_junk(&mut self) {
        self.list.iter_mut().for_each(|columns| columns[COLUMNS..].fill([[0; 16]; ROWS / 16]));
    }

    /// The symbols of a position, for all lengths from 3 on, and then that of the longest match. The two halves of its lowest byte change
    /// places.
    #[inline(always)]
    pub(super) fn symbols_at(&self, at: usize) -> &[u8; 16] {
        &self.symbols[at & (REGION - 256) | (at as u8).rotate_left(4) as usize]
    }

    /// Finds the matches of the next region of the input, if they aren't known. The region gets into the tables in any case. Returns its
    /// size.
    #[inline(always)]
    pub(super) fn find<S: Simd>(
        &mut self,
        first: &mut u32,
        bits: u32,
        cpu: S,
        input: &[u8],
        from: usize,
        known: bool,
    ) -> usize {
        let Rows { bytes, hash, tables, near, .. } = self;
        let rest = &input[from.min(input.len())..];
        let size = rest.len().min(REGION);
        bytes[FRONT..][..size].copy_from_slice(&rest[..size]);
        bytes[FRONT + size..][..32].fill(0);
        hash[..FRONT + size + 8].fill(0);
        let sizes = if bits < 5 { FEW } else { MANY };
        for (k, (table, near)) in tables.iter_mut().zip(near.iter_mut()).enumerate() {
            no_unrolling();
            let more = sizes >> 2 * k & 3;
            // It is less than 8. With this, the compiler knows that all sets are in the table, here and in `look_up`.
            let (has, bits) = (more > 0, bits % 8 + more);
            if from == 0 && has {
                table.as_flattened_mut()[..128 << (bits % 16)].fill(0);
            }
            let bytes = bytes[k..].first_chunk().unwrap();
            let end = FRONT + size;
            // So many strings in front of the region had too few bytes until now.
            let start = if has { FRONT - k.min(from) } else { end };
            let to = near[WINDOW_SIZE - FRONT..].first_chunk_mut().unwrap();
            prof!(look_up, look_up(cpu.into(), table, bits, hash, start, end, bytes, *first, to));
        }
        *first = first.wrapping_add(size as u32);
        if !known {
            fill_in(&mut self.near, sizes, size);
            prof!(longs, self.long(input, from, size));
            prof!(offsets, symbols(cpu, &self.near, size, &mut self.list, &mut self.symbols));
        }
        size
    }

    /// Before the next region, if this one has so many bytes
    #[inline(always)]
    pub(super) fn go_on(&mut self, size: usize) {
        self.bytes.copy_within(size..size + FRONT, 0);
        self.near[TABLES - 1].copy_within(size..size + WINDOW_SIZE, 0);
    }

    /// Finds the longest match of each position, from the last one to the first one.
    #[inline(always)]
    fn long(&mut self, input: &[u8], from: usize, size: usize) {
        let Rows { bytes, near, long, .. } = self;
        let [.., near, offsets] = near;
        let (mut len, mut offset) = (0, 0);
        for i in (0..size).rev() {
            let i = hidden(i) % REGION;
            let at = from + i;
            let far = |i: usize| near[i % NEAR] as usize + 1;
            let first = far(WINDOW_SIZE + i);
            let none = first > at.min(WINDOW_SIZE);
            long[i] = 0;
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
            long[i] = len as u16;
            offsets[WINDOW_SIZE + i] = offset.wrapping_sub(1) as u16;
        }
    }
}
