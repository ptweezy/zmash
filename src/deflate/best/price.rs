//! What each symbol costs, as numbers that the shortest path needs
use super::*;

/// In so many ways are prices rounded, which take turns: so the price of several steps in a row is nearly what it would be without rounding.
pub(super) const WAYS: usize = 8;
/// Prices have so many 512ths of a bit, but costs are half bits.
pub(super) const UNIT: u32 = 256;

/// What each symbol costs with its extra bits, in 512ths of a bit. Behind them is the least price of all offsets that are farther away than those of
/// a symbol.
pub(super) type Bits = [u16; SYMBOLS + 32];

zeroable! {
    /// The same in half bits, rounded in each way. The last way is for the search after cheaper offsets: with it, each offset costs what the
    /// cheapest one does that is farther away.
    pub(super) struct Prices {
        /// First what all offsets cost together with each length up to 16, and from number [`SINGLE`] on what each symbol costs. In the last way,
        /// nobody ever writes the latter, so literals cost nothing there.
        pub(super) ways: [[u8; WAY]; WAYS + 1],
    }
}
/// There is room for one more length than [`path`](path()) needs. So the tables that [`plain`](plain()) needs for the entries of a row are 32
/// bytes apart, modulo 512, and the one for literals is the first.
pub(super) const SINGLE: usize = 15 * 32;
pub(super) const WAY: usize = SINGLE + SYMBOLS;

/// What symbols cost that don't exist. The sum of two prices still fits.
const MOST_BITS: u32 = 200 * UNIT;

/// Prices between those with the codewords of a table and the best possible ones for these counts, with so many 64ths of the latter
#[inline(never)]
pub(super) fn mix(counts: &Counts, table: &Table, part: u32, to: &mut Bits) {
    let mut least = MOST_BITS as u16;
    // First come the offsets, then lengths and literals, both from the last symbol to the first.
    let (mut i, mut size) = (SYMBOLS, SYMBOLS - OFFSETS);
    'all: loop {
        no_unrolling();
        let all = super::part(counts, i - size..i).iter().fold(0u32, |all, count| {
            no_unrolling();
            all.wrapping_add(*count)
        });
        let all = log(all + (all < 2) as u32) as i32;
        // An unused symbol costs as much as if it came once, 3 bits more for the header, and at most 16. An offset costs no more than 9 at first:
        // many of them can still get used, and they are cheaper together. A literal costs at least 10: in a block with only a few symbols, a new one
        // makes the others dearer, too.
        let most = if i > OFFSETS && part >= 32 { 9 } else { 16 };
        let new = (all - 127 * 64 + 768).min(256 * most);
        loop {
            no_unrolling();
            i = hidden(i.wrapping_sub(1));
            if i >= SYMBOLS {
                break 'all;
            }
            // Those of the two offsets that no block has are cut, so that all sums of prices fit.
            let extra = 256 * (if i > EOB { EXTRA[i - EOB - 1] } else { 0 } & 95) as i32;
            let (ideal, mut part) = (all - log(counts[i]) as i32, part as i32);
            let mut price = extra + if i < EOB { new.max(256 * 10) } else { new };
            // The static codes have codewords for all.
            if counts[i] > 0 || part == 0 {
                let ideal = ideal.max(77);
                // With only a few symbols, it matters which ones get the shorter codewords.
                if ideal < 640 {
                    part = part.min(16);
                }
                // The table has the extra bits, too.
                price = 256 * (table[i] as i32 & 63);
                price += (ideal + extra - price) * part >> 6;
            }
            let price = 2 * price as u16;
            to[i] = price;
            if i >= OFFSETS {
                to[i + 32] = least;
                least = least.min(price);
                if hidden(i) == OFFSETS {
                    break;
                }
            }
        }
        size = i;
    }
    // Literals have this as their second symbol.
    to[EOB] = 0;
}

impl Prices {
    /// Takes prices. Before they are rounded down, something is added to them, and from one symbol to the next, and from one way to the next, that
    /// moves by about the golden ratio.
    #[inline(never)]
    pub(super) fn set(&mut self, bits: &Bits) {
        let mut up = 16u8;
        for (n, way) in self.ways.iter_mut().enumerate() {
            no_unrolling();
            let (both, single) = way.split_at_mut(SINGLE);
            let offsets: &[u16; 32] = chunk(bits, OFFSETS + n / WAYS * 32);
            for (k, to) in both.as_chunks_mut::<16>().0.iter_mut().enumerate() {
                no_unrolling();
                let len = k / 2;
                let up = if n == WAYS { 128 } else { up.wrapping_add(158u8.wrapping_mul(len as u8)) };
                let more = bits[LENGTHS + LENGTH_SLOT[len] as usize].wrapping_add(up as u16);
                let from: &[u16; 16] = chunk(offsets, k % 2 * 16);
                for i in 0..16 {
                    to[i] = (from[i].wrapping_add(more) / UNIT as u16) as u8;
                }
            }
            if n == WAYS {
                break;
            }
            for (to, bits) in single.as_chunks_mut::<8>().0.iter_mut().zip(bits.as_chunks::<8>().0) {
                no_unrolling();
                for i in 0..8 {
                    to[i] =
                        (bits[i].wrapping_add(up.wrapping_add(158u8.wrapping_mul(i as u8)) as u16) / UNIT as u16) as u8;
                }
                up = up.wrapping_sub(16);
            }
            up = up.wrapping_add(32);
        }
    }
}
