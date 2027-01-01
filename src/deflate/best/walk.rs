//! What the best steps lead to: how often each symbol comes, and cheaper offsets where they matter
use super::borders::ALL;
use super::path::*;
use super::segment::*;
use super::*;
use core::hint::select_unpredictable as choose;

/// How often each symbol comes on the way through a lane. The end of a block comes as often as literals, which nobody looks at.
pub(super) type Group = [u16; SYMBOLS];
impl Segment {
    /// Looks for cheaper offsets where they would matter. Returns 0 if there are none.
    #[inline(always)]
    pub(super) fn pick(&mut self, source: &Source, bits: &Bits, wanted: &[Row; ROWS + 1]) -> u8 {
        let mut change = 0;
        let wanted = wanted.as_flattened();
        // From the last place to the first one, 8 of them at a time where nothing is wanted
        let mut at = (self.part + 1) * LANES;
        while at > LANES {
            let word = load64(wanted, at - 8);
            if word == 0 {
                at -= 8;
                continue;
            }
            at -= word.leading_zeros() as usize / 8 + 1;
            let (row, lane) = (at / LANES, at % LANES);
            let entry = wanted[at] as usize + 1;
            let place = self.at(row, lane);
            let symbol = &mut there(self.rows[row].get_mut(entry))[lane];
            let offset = source.cheapest(place, entry, bits, *symbol as usize, 4);
            let new = offset_symbol(offset.wrapping_sub(1) as u32) as u8;
            change |= *symbol ^ new;
            *symbol = new;
        }
        change
    }

    /// A step from a place, which is the number of a row times [`LANES`] plus the lane: its symbols, and how many bytes it has. For a literal, the
    /// second symbol is the end of the block, as nobody looks at how often that comes.
    #[inline(always)]
    pub(super) fn step(&self, bits: &Bits, at: usize) -> ([usize; 2], usize) {
        let step = *there(self.steps.as_flattened().get(at)) as usize;
        let first = self.rows[at / LANES][step.min(LONG + 1)][at % LANES] as usize;
        let (len, slot) = if step < LONG { (step, SLOT[step] as usize) } else { self.resolve(bits, at, step) };
        ([choose(slot == 0, first, OFFSETS + first % 32), EOB + slot % 64], len)
    }

    /// The length of a step with more than 16 bytes, and its symbol minus 256
    #[inline(always)]
    fn resolve(&self, bits: &Bits, at: usize, step: usize) -> (usize, usize) {
        let mut len = there(self.rows.get(at / LANES))[LENS[(step > LONG) as usize]][at % LANES] as usize;
        let least = choose(step == LONG + 1, 14, (len - shorter(len)).max(len.wrapping_sub(3)));
        // Costs are numbers modulo 256, but those of two rows next to each other are never far apart. So these are relative to the first one.
        let mut place = at + (REACH - 4 - len) * LANES;
        let (mut old, mut cost, mut best) = (0u8, 0, (i32::MAX, 0, 0));
        loop {
            no_unrolling();
            let slot = if VECTORS {
                // The highest bits of a float are the symbol of a length.
                ((len + (len > 254) as usize) as i32 as f32).to_bits() / (1 << 21) % 32
            } else {
                length_slot(len).0 as u32
            };
            // The best one of all lengths with this symbol. The longest match has its own.
            let end = choose(len > 254, len, (len - shorter(len)).max(least));
            let mut cheapest = (i32::MAX, 0);
            loop {
                no_unrolling();
                let new = *there(self.cost.as_flattened().get(place));
                cost += new.wrapping_sub(old) as i8 as i32;
                old = new;
                if cost < cheapest.0 {
                    cheapest = (cost, len);
                }
                place += LANES;
                len = len.wrapping_sub(1);
                if (len as isize) < end as isize {
                    break;
                }
            }
            let price = cheapest.0 * UNIT as i32 + bits[LENGTHS + slot as usize] as i32;
            if price < best.0 {
                best = (price, cheapest.1, slot);
            }
            if end <= least {
                return (best.1 + 3, best.2 as usize + 1);
            }
        }
    }

    /// Follows the best steps through a lane, and counts their symbols. The way begins `over` bytes behind the start of the lane, or of the rows that
    /// take part. Returns how many bytes it goes on behind the end of it.
    #[inline(never)]
    pub(super) fn walk(
        &self,
        source: &Source,
        bits: &Bits,
        lane: usize,
        over: u32,
        group: &mut Group,
        mut way: Option<&mut Way>,
    ) -> u32 {
        *group = [0; SYMBOLS];
        let part = self.part;
        // Behind the end of the input are no symbols.
        let end = (((lane + 1) * part).saturating_sub(self.len) * LANES + lane) as isize;
        let mut at = (self.few as isize - over as isize) * LANES as isize + lane as isize;
        while at > end {
            let (symbols, len) = self.step(bits, at as usize);
            if let Some(way) = &mut way {
                debug_assert_eq!(way.at, self.at(at as usize / LANES, lane));
                Way::push(source, way, len, bits, symbols);
            }
            for symbol in symbols {
                group[symbol] += 1;
            }
            // The sums for [`Borders`], which are negative numbers
            group[ALL] = group[ALL].wrapping_sub(1);
            at -= (len * LANES) as isize;
        }
        group[ALL + 1] = core::mem::take(&mut group[EOB]).wrapping_add(group[ALL]);
        ((end - at) as usize / LANES) as u32
    }
}

/// For each step with up to 16 bytes: its second symbol minus 256
static SLOT: [u8; LONG] = {
    let (mut slots, mut len) = ([0; LONG], 3);
    while len < LONG {
        slots[len] = length_slot(len - 3).0 as u8 + 1;
        len += 1;
    }
    slots
};
