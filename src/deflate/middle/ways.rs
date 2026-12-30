//! The cheapest way through many positions if all matches are known and each symbol has a price
//!
//! It goes from the last position to the first one. What each length of a match costs there is compared in one register, or in two.
use super::passes::Passes;
use super::rows::{FRONT, LONGEST, PART, PARTS, Part, REGION, Rows};
use super::simd::*;
use super::*;
use crate::deflate::counts::lengths;
use crate::deflate::table::Table;
use crate::deflate::tables::length_slot;
use crate::deflate::tokens::{LENGTHS, OFFSETS};

/// The prices are the same for so many positions.
pub(super) const GROUP: usize = 4096;
/// The costs behind a region are all the same.
pub(super) const BEHIND: usize = MAX_MATCH + 64;
pub(super) const PLACES: usize = 2 * REGION;

/// Costs are in bits here, and the lowest 4 bits say which step it is: 0 for a match with [`LONGEST`] bytes, 1 for one byte less,
/// and so on. After the shortest one come those that are longer, and literals.
const LONG: u16 = LONGEST as u16 - 2;
pub(super) const LITERAL: u16 = LONG + 1;
/// The cost of the end of a region. Only differences count, and memory with the same number in all bytes takes the least code.
pub(super) const NOTHING: u16 = 0x101 * LITERAL;
/// More than all that a way costs from the last few positions of a region on
pub(super) const FAR: u16 = NOTHING + 0x8080;
/// In registers, costs are compared to those at the end of a part, which get this one. Those of the next 17 positions can be 15 bits less
/// for each, and those of the 256 in front of it so much more. Then they still have 16 bits. If a long match ends farther behind and
/// saves more than that, its cost goes around and it isn't taken. That only happens if the positions behind its start don't know it.
const BASE: u16 = 17 * 15 << 4 | LITERAL;

/// What no length costs in addition: 1024 bits, which is more than all literals together that such a match could stand for
const NEVER: u16 = 1 << 14;

simd! {
    /// Finds the best step from each of up to [`ROWS`] positions. The ways behind them are known, and so is what the rows have for the
    /// [`PART`] with these positions. `cut` is where the best long match ends that may also end earlier. Returns the one for the positions
    /// in front of these.
    pub(super) fn find(cpu, work: &mut Passes, from: usize, to: usize, cut: usize) -> usize {
        let Passes { steps, costs, prices, rows: Rows { bytes, parts, hash: longest, .. }, .. } = work;
        let Part { near, symbols } = &parts[(from / PART).min(PARTS - 1)];
        let offsets = prices[OFFSETS..].first_chunk().unwrap();
        // Longer matches have smaller numbers, so they win if the cost is the same. The rows have no matches of the last two lengths.
        let lens: [u16; 16] = core::array::from_fn(|i| {
            let never = if i < LONGEST - 2 { 0 } else { NEVER };
            (prices[SYMBOLS + i] as u16 * 16 + never).wrapping_sub(2 + i as u16)
        });
        let lens = [0, 1].map(|half| cpu.row_16(&lens, half));
        // After the symbols of each position, those of 16 others come before those of the next one.
        let (mut cut, mut row) = (cut, (to as u8).wrapping_sub(1).rotate_left(4));
        let symbols: &[[u8; 16]; ROWS] = symbols.as_flattened()[from / ROWS % (PART / ROWS)].as_flattened().first_chunk().unwrap();
        let last: &[u16; 18] = costs[to % PLACES..].first_chunk().unwrap();
        let base = last[0].wrapping_sub(BASE);
        let [mut next, mut behind] = [last[0], last[1]].map(|cost| cost.wrapping_sub(base) as u32);
        let mut rest = [0, 1].map(|half| cpu.sub_16(cpu.row_16(last[2..].first_chunk().unwrap(), half), cpu.all_16(base)));
        for i in (from..to).rev() {
            no_unrolling();
            let i = i % REGION;
            let symbols = &symbols[row as usize];
            let (new, less) = row.overflowing_sub(16);
            row = new.wrapping_sub(less as u8);
            let mut all = cpu.prices(offsets, symbols);
            for ((x, &len), &rest) in all.iter_mut().zip(&lens).zip(&rest) {
                *x = cpu.plus_16(cpu.add_16(*x, len), rest);
            }
            let mut cost = (next + prices[bytes[FRONT + i] as usize] as u32 * 16).min(cpu.least_16(all) as u32);
            let (most, by, mut best) = (longest[i] as u16 as usize, longest[i] >> 16, 0);
            if most > LONGEST {
                // It may also end earlier. Of all these places, only one is kept: another one when it comes into reach, if it's better
                // than the last one then. As far as the nearest match goes, that's the cheapest.
                let mut least = 1 << 20;
                for (k, end) in [cut, i + LONGEST + 1, i + most].into_iter().enumerate() {
                    no_unrolling();
                    let len = end.wrapping_sub(i);
                    let price = prices[SYMBOLS + len.wrapping_sub(MIN_MATCH) % 256] as u32 * 16;
                    let cost = costs[end % PLACES].wrapping_sub(base) as u32 + price;
                    if len <= most && cost <= least {
                        (least, best) = (cost, end);
                    }
                    if k == 1 {
                        cut = best;
                    }
                }
                cost = cost.min(least + offsets[offset_symbol(by) % 32] as u32 * 16 - (LITERAL - LONG) as u32);
            }
            let step = LONGEST - cost as usize % 16;
            steps[i % GROUP] = if step == 2 {
                [best.wrapping_sub(i) as u16, by as u16]
            } else {
                [step as u16, near[step.wrapping_sub(MIN_MATCH) % 16][i % PART]]
            };
            rest = cpu.pushed_16(rest, cpu.one_16(behind as u16));
            (behind, next) = (next, cost | LITERAL as u32);
            costs[i] = (next as u16).wrapping_add(base);
        }
        cut
    }
}

/// Sets the prices for symbols that come so often, if codewords could have any length, or takes those of the static codes from their table.
#[inline(always)]
pub(super) fn set(prices: &mut [u8; 2016], counts: &[u32; 512], table: Option<&Table>) {
    lengths(&counts[..OFFSETS], &mut prices[..OFFSETS]);
    lengths(&counts[OFFSETS..SYMBOLS], &mut prices[OFFSETS..SYMBOLS]);
    for (price, extra) in prices[LENGTHS..SYMBOLS].iter_mut().zip(&EXTRA) {
        no_unrolling();
        *price = (*price).min(11) + extra;
    }
    if let Some(table) = table {
        for (price, &entry) in prices[..SYMBOLS - 2].iter_mut().zip(table) {
            no_unrolling();
            *price = entry as u8;
        }
    }
    let mut least = 1;
    for i in 0..256 {
        no_unrolling();
        prices[SYMBOLS + i] = prices[(LENGTHS + length_slot(i).0) % 512];
        // Two literals with 1 bit would leave no codewords for anything else, so only one has that price.
        prices[i] = prices[i].max(least);
        if prices[i] == 1 {
            least = 2;
        }
    }
}
