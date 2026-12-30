//! What each symbol costs, as numbers that the shortest path needs
use super::*;
use core::hint::select_unpredictable as choose;

/// In so many ways are prices rounded, which take turns: so the price of several steps in a row is nearly what it would be without rounding.
pub(super) const WAYS: usize = 8;
/// Prices have so many 512ths of a bit, but costs are half bits.
pub(super) const UNIT: u32 = 256;

/// What each symbol costs with its extra bits, in 512ths of a bit. Behind them is the least price of all offsets that are farther away than those of
/// a symbol.
pub(super) type Bits = [u16; SYMBOLS + 32];

zeroable! {
    /// The same in half bits, rounded in each way
    pub(super) struct Prices {
        pub(super) ways: [[u8; SYMBOLS]; WAYS],
        /// What all offsets cost together with each length up to 16. The last way is for the search after cheaper offsets: with it, each offset costs
        /// what the cheapest one does that is farther away.
        pub(super) both: [[[u8; 32]; 16]; WAYS + 1],
    }
}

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
        let all = super::part(counts, i - size..i).iter().fold(0, |all, count| {
            no_unrolling();
            all + count
        });
        let all = log(all + (all < 2) as u32);
        loop {
            no_unrolling();
            i = hidden(i.wrapping_sub(1));
            let Some(&count) = counts[..SYMBOLS].get(i) else { break 'all };
            // Those of the two offsets that no block has are cut, so that all sums of prices fit.
            let extra = 256 * (if i > EOB { EXTRA[i - EOB - 1] } else { 0 } & 95) as i32;
            // Unused symbols cost 16 bits, but not with the static codes, which have codewords for all.
            let mut price = 4096;
            if count > 0 || part == 0 {
                let (mut ideal, mut part) = ((all - log(count)) as i32, part as i32);
                // With only a few symbols, it matters which ones get the shorter codewords.
                if ideal < 640 {
                    no_unrolling();
                    (ideal, part) = (ideal.max(77), part.min(16));
                }
                let coded = 256 * (table[i] as i32 & 63) - extra;
                price = coded + ((ideal - coded) * part >> 6);
            }
            let price = 2 * (price + extra) as u16;
            to[i] = price;
            if i >= OFFSETS {
                to[i + 32] = least;
                least = least.min(price);
            }
            if hidden(i) == OFFSETS {
                break;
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
        for way in &mut self.ways {
            for (to, bits) in way.as_chunks_mut::<8>().0.iter_mut().zip(bits.as_chunks::<8>().0) {
                no_unrolling();
                for i in 0..8 {
                    to[i] =
                        (bits[i].wrapping_add(up.wrapping_add(158u8.wrapping_mul(i as u8)) as u16) / UNIT as u16) as u8;
                }
                up = up.wrapping_sub(16);
            }
            up = up.wrapping_add(32);
            // No match with more than 16 bytes has this symbol, so here it says that there is none.
            way[LENGTHS] = 255;
        }
        for (n, to) in self.both.as_flattened_mut().as_flattened_mut().as_chunks_mut::<16>().0.iter_mut().enumerate() {
            no_unrolling();
            let len = n / 2 % 16;
            let up = choose(n < 32 * WAYS, (154 * (n / 2) + 4 * len + 16) as u8, 128);
            let more = bits[LENGTHS + LENGTH_SLOT[len] as usize].wrapping_add(up as u16);
            let from: &[u16; 16] = chunk(bits, OFFSETS + n / (32 * WAYS) * 32 + n % 2 * 16);
            for i in 0..16 {
                to[i] = (from[i].wrapping_add(more) / UNIT as u16) as u8;
            }
        }
    }
}
