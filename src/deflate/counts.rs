//! How often a block uses each symbol
use super::simd::VECTORS;
use super::table::Table;
use super::tables::*;
use super::tokens::*;
use crate::common::*;
use core::cell::Cell;
use core::hint::black_box;

/// Counts are kept in several tables, because each one of the same thing has to wait for the one before it. It's an odd
/// number, because numbers of 2 or 4 bytes, in which some bytes are nearly always the same, are common.
const TABLES: usize = 3;
/// All tables have to be cleared and added up, which isn't worth it for fewer words and literals than this.
const MANY: usize = 2048;
/// Prices come from the symbols of about so many bytes.
const MEMORY: usize = 1 << 16;

/// Two bytes are enough, but Arm's own cores write 4 bytes to a random place in half the time.
#[cfg(all(target_arch = "aarch64", not(target_vendor = "apple")))]
type Count = u32;
#[cfg(not(all(target_arch = "aarch64", not(target_vendor = "apple"))))]
type Count = u16;

/// How often each symbol of a piece comes. The numbers behind them are 0, with two exceptions: in what [`learn`] makes, the first one is
/// how many bytes the symbols are from, and at the best level, the last one is the number of tries.
pub(crate) type Counts = [u32; SYMBOLS + 8];

zeroable! {
    /// Memory for counting
    ///
    /// Between two pieces, all of it is 0.
    pub(crate) struct Counter {
        /// For each entry of the table: how many tokens it has. The literals that aren't tokens count for the same entries.
        entries: [[Count; ENTRIES]; TABLES],
    }
}

impl Counter {
    #[cfg(test)]
    pub(crate) fn is_empty(&self) -> bool {
        self.entries.as_flattened().iter().all(|&n| n == 0)
    }

    /// Counts all symbols of a piece, of which so many are `literals` that aren't tokens. Returns a bit for each row of matches in
    /// the table that is needed.
    pub(crate) fn count(&mut self, words: &[[u8; 4]], input: &[u8], literals: usize, symbols: &mut Counts) -> u32 {
        debug_assert!(words.len() + literals <= TABLES * u16::MAX as usize);
        symbols.fill(0);
        let tables = if words.len() + literals < MANY { 1 } else { TABLES };
        let entries = Cell::from_mut(&mut self.entries).as_array_of_cells();
        let entries: [&[Cell<Count>; ENTRIES]; TABLES] =
            core::array::from_fn(|i| entries[i.min(tables - 1)].as_array_of_cells());
        for (tokens, literals) in parts(words, input) {
            let add = |counts: &[Cell<Count>; ENTRIES], entry: usize| {
                counts[entry].set(counts[entry].get().wrapping_add(1));
            };
            let (groups, rest) = tokens[HEAD..].as_chunks::<TABLES>();
            for tokens in groups {
                for (token, counts) in tokens.iter().zip(entries) {
                    add(counts, index(token));
                }
            }
            for token in rest {
                no_unrolling();
                add(entries[0], index(token));
            }
            for bytes in literals.as_chunks::<TABLES>().0 {
                for (&byte, counts) in bytes.iter().zip(entries) {
                    add(counts, byte as usize);
                }
            }
        }
        // Without `black_box`, the compiler would write down the loop once for each table.
        black_box(&mut self.entries[..tables]).iter_mut().fold(0, |rows, entries| rows | collect(entries, symbols))
    }
}

/// Adds the counts of one table to those of the symbols, and clears it. Returns a bit for each row of matches that it has.
#[inline(never)]
fn collect(entries: &mut [Count; ENTRIES], symbols: &mut Counts) -> u32 {
    let (of_symbols, of_matches) = entries.split_at_mut(MATCHES);
    let (lens, offsets) = of_symbols.split_at_mut(OFFSETS);
    let offsets: &mut [Count; COLUMNS] = offsets.first_chunk_mut().unwrap();
    let of_matches: &mut [[Count; COLUMNS]; ROWS] = of_matches.as_chunks_mut().0.first_chunk_mut().unwrap();
    let mut rows = 0;
    // The columns have a loop of their own: with both sums in one, some builds work on one number after the other.
    for (len, row) in of_matches.iter().enumerate() {
        let sum: Count = row.iter().sum();
        rows |= ((sum != 0) as u32) << len;
        lens[LENGTHS + LENGTH_SLOT[len] as usize] += sum;
    }
    // As a variable, the sums of the columns are in registers. In memory, each row would wait for the one before it.
    let mut columns = *offsets;
    let mut left = rows;
    while left != 0 {
        let row = &mut of_matches[left.trailing_zeros() as usize % ROWS];
        left &= left - 1;
        for i in 0..COLUMNS {
            columns[i] += row[i];
        }
        *row = [0; COLUMNS];
    }
    *offsets = columns;
    for (all, counts) in symbols[..SYMBOLS].as_chunks_mut::<4>().0.iter_mut().zip(of_symbols.as_chunks_mut::<4>().0) {
        no_unrolling();
        for i in 0..4 {
            #[allow(clippy::unnecessary_cast)] // They have 16 bits on some CPUs.
            (all[i] += counts[i] as u32);
        }
        *counts = [0; 4];
    }
    rows
}

/// The size of all extra bits
#[inline(never)]
pub(crate) fn extra_size(counts: &Counts) -> u64 {
    // The first 8 lengths don't have any.
    bits(&counts[LENGTHS + 8..], &EXTRA[8..])
}

/// The size of a block with a table that is given, without the 3 bits that every block starts with: the lowest bits of an entry say how
/// long a codeword is, together with the extra bits.
#[inline(never)]
pub(crate) fn size_with(counts: &Counts, table: &Table) -> u64 {
    let mut size = 0;
    for (&count, &entry) in counts[..SYMBOLS].iter().zip(table) {
        no_unrolling();
        size += count as u64 * (entry & 63);
    }
    size
}

/// The sum of some counts, whose number is a multiple of 4
#[inline(never)]
pub(crate) fn sum(counts: &[u32]) -> u32 {
    let mut sums = [0u32; 4];
    for counts in counts.as_chunks::<4>().0 {
        no_unrolling();
        for i in 0..4 {
            sums[i] = sums[i].wrapping_add(counts[i]);
        }
    }
    sums.iter().fold(0, |all, sum| all.wrapping_add(*sum))
}

/// Adds some more counts.
#[inline(always)]
pub(crate) fn add_all(to: &mut [u32], counts: &[u32]) {
    for (all, counts) in to.as_chunks_mut::<8>().0.iter_mut().zip(counts.as_chunks::<8>().0) {
        no_unrolling();
        for i in 0..8 {
            all[i] += counts[i];
        }
    }
}

/// 256 times the binary logarithm of a number below 2^21, plus a constant. For 0, it's 0.
///
/// The highest bits of a float are its logarithm, with straight lines between the powers of two. Those lines are short here,
/// because the float is the fourth power of the number.
#[inline(always)]
pub(crate) fn log(x: u32) -> u32 {
    if VECTORS { log_float(x) } else { log_int(x) }
}
#[inline(always)]
fn log_float(x: u32) -> u32 {
    let square = x as i32 as f32 * x as i32 as f32;
    (square * square).to_bits() >> 17
}
#[inline(always)]
fn log_int(x: u32) -> u32 {
    if x == 0 {
        return 0;
    }
    let square = |x: u32| (x as u64 * x as u64 >> 32) as u32;
    let (a, x) = (x.leading_zeros(), square(x << x.leading_zeros()));
    let (b, x) = (x.leading_zeros(), square(x << x.leading_zeros()));
    let c = x.leading_zeros();
    64 * (253 - 4 * a - 2 * b - c) + (x << c >> 25)
}

/// About how many bits a block takes that has all symbols of both, times 256: the codewords, as short as they could be at best,
/// and the header, 2 bits for each symbol and the `price`. The extra bits, which don't depend on where a block ends, are missing.
#[inline(never)]
pub(crate) fn estimate(a: &Counts, b: &Counts, price: u32) -> u32 {
    let (mut all, mut less, mut unused) = ([0; 4], [0u32; 4], [0; 4]);
    for (a, b) in a.as_chunks::<4>().0.iter().zip(b.as_chunks::<4>().0) {
        no_unrolling();
        for i in 0..4 {
            let count = a[i] + b[i];
            all[i] += count;
            less[i] = less[i].wrapping_add(count.wrapping_mul(log(count)));
            unused[i] += (count == 0) as u32;
        }
    }
    // An unused symbol takes away the 2 bits that all of them get below.
    for i in 0..4 {
        less[i] = less[i].wrapping_add(unused[i] << 9);
    }
    let offsets = sum(&a[OFFSETS..]) + sum(&b[OFFSETS..]);
    let mut size = 256 * (2 * a.len() as u32 + price);
    for all in [offsets, sum(&all) - offsets] {
        size = size.wrapping_add(all.wrapping_mul(log(all)));
    }
    size.wrapping_sub(sum(&less))
}

/// Adds the counts of a piece with so many bytes, and forgets as many of the others that are the oldest.
#[inline(never)]
pub(crate) fn learn(recent: &mut Counts, counts: &Counts, bytes: usize) {
    let part = (bytes.min(MEMORY) / (MEMORY / 1024)) as u32;
    for (recent, counts) in recent.as_chunks_mut::<4>().0.iter_mut().zip(counts.as_chunks::<4>().0) {
        no_unrolling();
        for i in 0..4 {
            recent[i] = recent[i] - (recent[i] * part >> 10) + counts[i];
        }
    }
    recent[SYMBOLS] += bytes as u32;
}

/// How many bits each symbol of a code would take if codewords could have any length, or 0 if it isn't used. Returns the size of all
/// symbols together, and their number. At most some million bytes are known, so 32 bits are enough.
#[inline(never)]
pub(crate) fn lengths(counts: &[u32], lens: &mut [u8]) -> (u32, u32) {
    let (number, mut size) = (sum(counts), 0);
    let all = log(number) + 128;
    for (&count, to) in counts.iter().zip(lens) {
        no_unrolling();
        let len = ((all - log(count)) >> 8).clamp(1, 15) * (count != 0) as u32;
        *to = len as u8;
        size += count * len;
    }
    (size, number)
}

/// The size of all symbols together if each has so many bits
#[inline(never)]
pub(crate) fn bits(counts: &[u32], bits: &[u8]) -> u64 {
    let mut sum = 0;
    for (&count, &bits) in counts.iter().zip(bits) {
        no_unrolling();
        sum += count as u64 * bits as u64;
    }
    sum
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Both ways to calculate logarithms have the same results, and they are right.
    #[test]
    fn logarithms() {
        // Without SSE2, x86 rounds twice, and then a few are different. There, the one with floats isn't used.
        let exact = cfg!(any(not(target_arch = "x86"), target_feature = "sse2"));
        assert_eq!((log_float(0), log_int(0)), (0, 0));
        for x in (1..1 << 21).step_by(if cfg!(miri) { 12345 } else { 1 }) {
            assert!(!exact || log_float(x) == log_int(x), "{x}");
            assert!(((x as f64).log2() * 256.0 + 127.0 * 64.0 - log_int(x) as f64).abs() < 6.6, "{x}");
        }
    }
}
