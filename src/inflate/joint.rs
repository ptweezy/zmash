//! Decodes a block with one look-up for each match, for CPUs that take one symbol after the other, and for WebAssembly.
//!
//! An entry has one or two literals, or a match with its length and its offset. What it stands for is always a copy of 16 bytes: from the output
//! so far, or for literals, from a table that has them side by side. So there is no branch that a CPU has to guess, except for what is rare:
//! long codes, long matches, and those that are so near that they overlap.
use super::DecompressError::{self, NoSpace};
use super::header::Codes;
use super::input::{Input, PAD, load, position};
use super::single::{Output, careful};
use super::tables::{LITLEN_BITS, NO_OFFSET, Rows, Small, View, double};
use crate::common::*;
use crate::cpu::hidden;
use crate::mem::seen_as;
use core::hint::{black_box, select_unpredictable};

/// Whether the library uses this. All of Apple's CPUs have lanes, and those for x86-64 without AVX2 are rare. (`--cfg=zmash_joint` is for tests, see
/// tests/README.md.)
pub(super) const WORKS: bool =
    !NARROW && (cfg!(zmash_joint) || !cfg!(any(target_arch = "x86_64", target_vendor = "apple")));
/// The most index bits
const MOST_BITS: usize = LITLEN_BITS;
const OFFSET_BITS: usize = 9;
/// No match goes back further.
const HISTORY: usize = WINDOW_SIZE;
/// How many bytes can be written for a step, and for a round of the loop
const COPY: usize = 32;
const ROUND: usize = 2 * COPY;
/// How many bytes a match can write, however long it is. That is more than a round needs, so nearer to an end, there is only one step at a time.
const MATCH_ROOM: usize = MAX_MATCH.next_multiple_of(16);
/// The size of the smallest output that this is for: the loop for its start can write so far.
pub(super) const START: usize = (9 << 12) + 16;

// An entry has, from bit 0 on, the number of bits of the input, from bit 6 on by how much these have to be shifted, from bit 10 on the number of
// bytes, and from bit 16 on the place where they come from: `place!` subtracts the extra bits there. If there are no bytes, it isn't for the loop:
// it's a match without its offset, and has the length in place of the place, or it's this one.
/// The index doesn't tell enough, or this is the end of the block or an invalid code.
const LONG: u32 = 0;
/// An offset that is too far from anywhere, whatever gets subtracted
const NOWHERE: u32 = 0x4000 << 16 | 15 << 6;
/// The entry of a code of n bits with some extra bits. These get subtracted from the place, and with them the bits in front of them: the last one or
/// two of the code as a part of it, and the rest as less than half of it. So these bits of the code have to be added first, and a half. (Of a code
/// with one bit, nobody knows here what is in front of it.)
const fn entry(code: u32, n: u32, extra: u32, place: u32) -> u32 {
    let (shift, known) = if extra == 0 { (15, code << 1 >> (n - 1)) } else { (16 - extra, code >> (n - 1)) };
    n + extra | shift << 6 | place.wrapping_mul(2).wrapping_add(1 + known) << 15
}

/// Where the pairs of literals start in `literals`, and behind them the single ones. The rows of `step_bits` that always have to be zeros are
/// in front of them.
const PAIRS: usize = 2048;
const SINGLES: usize = PAIRS + (2 << MOST_BITS);
/// Where the entries of the offsets are, and those of long codes
const OFFSETS: usize = SINGLES + 512 + 16;
const LONGS: usize = OFFSETS + (4 << OFFSET_BITS) + 12;
/// The last symbol for lengths that can be in an entry: 31 to 34
const MOST_IN_STEP: u16 = 272;
/// So many can there be: 286 codes with 3 bits less than the longest ones.
const MOST_LONGS: usize = 286 << 3;
zeroable! {
    /// What there is beside the entries
    #[repr(C)]
    #[derive(Clone, Copy)]
    pub(super) struct Joint {
        literals: [u8; OFFSETS],
        offsets: [u32; 1 << OFFSET_BITS],
        /// Index bits
        bits: u32,
        /// The first of the codes that are longer, as a number of 15 bits, and how many such numbers these take
        first_long: u32,
        num_longs: u32,
        /// The entry for each of these numbers. Mostly, there are far fewer, and then nothing behind them is ever in use.
        longs: [u32; MOST_LONGS],
        /// Nobody uses this. But an index of the output's last 32 KB has to be right for the literals, too.
        rest: [u32; (size_of::<Bytes>() - LONGS) / 4 - MOST_LONGS],
    }
}
plain_struct! { Joint {
    literals: [u8; OFFSETS],
    offsets: [u32; 1 << OFFSET_BITS],
    bits: u32,
    first_long: u32,
    num_longs: u32,
    longs: [u32; MOST_LONGS],
    rest: [u32; (size_of::<Bytes>() - LONGS) / 4 - MOST_LONGS],
} }
/// What the loop takes a [`Joint`] for
type Bytes = [u8; HISTORY + 16];
/// The table: its entries, and what else there is
pub(super) type Table<'a> = (&'a mut [u32; 1 << LITLEN_BITS], &'a mut Joint);

/// How many index bits are best for this CPU: with more of them, there are fewer steps. But in the first cache of a Cortex-A72 or A53, a larger
/// table takes too much of the room that the last 32 KB of the output need.
pub(super) fn index_bits() -> u32 {
    #[cfg(all(target_arch = "aarch64", target_endian = "little", target_feature = "neon"))]
    if !crate::cpu::has(crate::cpu::DOTPROD) {
        return 11;
    }
    12
}

/// Whether this pays off for a block. If nearly half of all symbols are matches of more than 34 bytes, most of the work is copying, which the other
/// loop does with fewer steps in between.
pub(super) fn pays_off(codes: &Codes) -> bool {
    let mut long_matches = 0;
    for n in 1..=MAX_CODELEN {
        // The longest matches have the last symbols.
        for _ in codes.litlen().of_length(n).iter().rev().take_while(|&&symbol| symbol > MOST_IN_STEP) {
            no_unrolling();
            long_matches += 1 << (MAX_CODELEN - n);
        }
    }
    long_matches <= 7 << (MAX_CODELEN - 4)
}

/// Builds the table with so many index bits.
#[inline(never)]
pub(super) fn build((entries, joint): Table, codes: &Codes, bits: u32) {
    joint.bits = bits;
    let bits = bits as usize;
    let Joint { literals, offsets, longs, first_long, num_longs, .. } = joint;
    let table = &mut entries[..1 << (bits & 15)];
    let mask = table.len() - 1;
    let c = &codes.constants;
    // Each byte twice, because nobody knows which bit is in front of a code of one bit. What is behind the last one gets copied, too.
    let mut bytes = 0x0303_0202_0101_0000u64;
    for part in literals[SINGLES..].as_chunks_mut().0 {
        no_unrolling();
        *part = bytes.to_le_bytes();
        bytes = bytes.wrapping_add(0x0404_0404_0404_0404);
    }

    // Codes longer than the index come last. Until then, `longs` has the other ones, for the entries with two symbols. All of these have their code
    // in the lower 16 bits. Lengths up to 31 come first, once for each value of their extra bits: a list of up to 32 for each number of bits, with
    // the length from bit 16 on. Behind them are the literals, with the byte there, and the offsets.
    const LITERALS: usize = 16 * 32;
    const FAR: usize = LITERALS + 256;
    let mut num_lengths = [0u8; 16];
    let mut single_start = [0u16; 18];
    let mut far_start = [0u8; 18];
    let (mut num_singles, mut num_far) = (0, 0);

    // The entries of the offsets. Those among the lists have the smallest offset with their code, up to 16, and then their entry. A single bit is
    // left to the way for what is rare, because it matters here what is in front of it.
    let mut v = 0u32; // the next code, as the highest of 16 bits
    offsets[..16].fill(NOWHERE);
    for n in 1..=MAX_CODELEN {
        if n <= OFFSET_BITS {
            double(offsets, 1 << (n - 1));
        }
        for &symbol in codes.offset().of_length(n) {
            no_unrolling();
            let e = c.other(symbol);
            let (base, extra) = (e >> 16, e & 15);
            let code = (v as u16).reverse_bits() as u32;
            v += 1 << (16 - n);
            let entry = entry(code, n as u32, extra, base.wrapping_neg());
            if n <= OFFSET_BITS {
                offsets[code as usize % (1 << OFFSET_BITS)] = entry;
            }
            let smallest = if n + extra as usize == 1 { 0 } else { base.min(16) };
            *chunk_mut(longs, FAR + 2 * (num_far & 31)) = [code | smallest << 16, entry];
            num_far += 1;
        }
        far_start[n + 1] = num_far as u8;
    }

    let mut place = SINGLES;
    let mut long = 0;
    v = 0;
    table[..16].fill(LONG);
    for b in 1..=MAX_CODELEN {
        if b <= bits {
            double(table, 1 << (b - 1));
        } else if long == 0 {
            *first_long = v >> 1;
        }
        for &symbol in codes.litlen().of_length(b) {
            no_unrolling();
            let code = (v as u16).reverse_bits() as u32;
            v += 1 << (16 - b);
            let mut e = LONG;
            if symbol < EOB as u16 {
                let symbol = symbol as u32;
                if b <= bits {
                    longs[LITERALS + (num_singles & 255)] = code | symbol << 16;
                    num_singles += 1;
                }
                e = entry(code, b as u32, 0, SINGLES as u32 + 2 * symbol + 1) + (1 << 10);
            } else {
                let other = c.other(symbol);
                if other & NO_OFFSET == 0 {
                    let (base, extra) = ((other >> 24) + (other >> 6 & 3), other & 15);
                    e = entry(code, b as u32, extra, base.wrapping_neg());
                    let all = b + extra as usize;
                    for i in 0..1 << extra {
                        no_unrolling();
                        if base + i > 31 || all > bits {
                            break;
                        }
                        let num = &mut num_lengths[all & 15];
                        longs[32 * (all & 15) + (*num & 31) as usize] = code | i << b | (base + i) << 16;
                        *num += 1;
                    }
                }
            }
            if b <= bits {
                table[code as usize & mask] = e;
                continue;
            }
            for _ in 0..1 << (15 - b) {
                no_unrolling();
                if let Some(to) = longs.get_mut(long) {
                    *to = e;
                }
                long += 1;
            }
        }
        if b > bits {
            continue;
        }
        single_start[b + 1] = num_singles as u16;
        for n1 in 1..b {
            let n2 = b - n1;
            let singles =
                |n: usize| part(longs, LITERALS + single_start[n] as usize..LITERALS + single_start[n + 1] as usize);
            for &first in singles(n1) {
                for &second in singles(n2) {
                    no_unrolling();
                    place -= 2;
                    put(literals, place, [(first >> 16) as u8, (second >> 16) as u8]);
                    let index = (first | second << n1) as usize & mask;
                    table[index] = entry(index as u32, b as u32, 0, place as u32) + (2 << 10);
                }
            }
            let offsets = part(longs, FAR + 2 * far_start[n2] as usize..FAR + 2 * far_start[n2 + 1] as usize);
            for &first in part(longs, 32 * n1..32 * n1 + num_lengths[n1] as usize) {
                for &[code, entry] in offsets.as_chunks().0 {
                    no_unrolling();
                    // The match may not overlap in the first 16 bytes.
                    if code >> 16 < (first >> 16).min(16) {
                        continue;
                    }
                    table[(first | code << n1) as usize & mask] = entry + (n1 as u32 | first >> 16 << 10);
                }
            }
        }
    }
    *num_longs = long as u32;
}

/// Decodes the symbols of a block. This does the same as [`super::single::decode`].
pub(super) fn decode(
    t: &Small,
    (entries, joint): Table,
    s: &mut Input,
    out: &mut Output,
) -> Result<(), DecompressError> {
    let view = View { litlen: &[], small: t };
    loop {
        (s.pos, out.at) = run((entries, joint), &t.codes.constants.rows, s, out);
        if out.at > out.max + s.past {
            return Err(NoSpace);
        }
        // This also finds the end of the block, and what is wrong.
        if careful(&view, s, out)? {
            return Ok(());
        }
    }
}

/// Decodes up to the end of the block, of the input or of the room, or up to a symbol that is left to [`careful`]. Returns where that is in the
/// input and in the output.
#[inline(never)]
fn run((entries, joint): Table, rows: &Rows, s: &Input, out: &mut Output) -> (u64, usize) {
    // No symbol starts behind this.
    let limit = (out.max + s.past).min(out.data.len());
    let Output { data: out, at, .. } = out;
    let (data, out) = (s.data, &mut out[..]);
    let mut at = *at;
    let nothing = (s.pos, at);
    let mut next = (s.pos >> 3) as usize;
    let Some(first) = load(data, next) else { return nothing };
    // Up to here, a round doesn't go past the end of the input.
    let Some(last) = data.len().checked_sub(PAD + 14) else { return nothing };
    if out.len() < START || limit < MATCH_ROOM {
        return nothing; // It never is.
    }
    // Up to here, there is room for any match, and for a round.
    let last_match = limit - MATCH_ROOM;
    // The same for a round that starts in the first 32 KB, and for the others, how far their last 32 KB can start
    let last_at = last_match.min(HISTORY - 1);
    let end_from = (limit + 1).saturating_sub(HISTORY + MATCH_ROOM).min(out.len() + 1 - (HISTORY + MATCH_ROOM));
    let &mut Joint { bits, first_long, num_longs, .. } = joint;
    let literals: &Bytes = seen_as(joint);
    let Some(entries) = entries.get(..1 << (bits & 15)) else { return nothing };
    let mask = entries.len() - 1;
    let look = |b: u64| entries[b as usize & mask] as u64;
    let mut buf = first >> (s.pos & 7);
    let mut left = 56 - (s.pos & 7);
    next += 7;
    let mut e = look(buf);
    let mut back = 0; // so many bits of a symbol have been taken that is left to `careful`

    // The next step has to wait for its entry. So the compiler may not put this look-up behind the copy.
    macro_rules! fence {
        () => {
            core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
        };
    }
    macro_rules! refill {
        ($input:expr) => {
            buf |= u64::from_le_bytes(*chunk($input, 0)) << (left & 63);
            // The compiler doesn't know how far this goes, only the CPU does. That takes one instruction less.
            let more = hidden(left | 56);
            next += (more.wrapping_sub(left) >> 3) as usize;
            left = more;
        };
    }
    // For literals, this is where they are in `literals`, and for a match its offset as a negative number. Both start at bit 16.
    macro_rules! place {
        ($b:expr, $e:expr) => {
            $e.wrapping_sub(($b as u32).rotate_right($e & 31) >> ($e >> 6 & 15))
        };
    }
    // The offset or the length that an entry stands for. Here, there are zeros in front of its first bit. For `NOWHERE`, this is a huge number.
    macro_rules! number {
        ($b:expr, $e:expr) => {
            ($e.wrapping_sub(($b as u32) << ($e.wrapping_neg() & 31) >> ($e >> 6 & 15)) as i32 >> 16).wrapping_neg() as u32 as usize
        };
    }
    'all: loop {
        let (b, mut now) = 'trap: {
            'ends: {
                if at < HISTORY {
                    // The start of the output could be nearer than a match goes back.
                    while next <= last && at <= last_at {
                        let first: &mut [u8; START] = chunk_mut(out, 0);
                        let input: &[u8; 15] = chunk(data, next);
                        macro_rules! step {
                            () => {
                                let (b, now) = (buf, e);
                                buf = b >> (now & 63);
                                e = look(buf);
                                fence!();
                                left = left.wrapping_sub(now);
                                let now = now as u32;
                                let n = (now >> 10 & 31) as usize;
                                if unlikely(n == 0) {
                                    break 'trap (b, now);
                                }
                                let x = place!(b, now) as i32;
                                let i = select_unpredictable(x < 0, at, 0).wrapping_add((x >> 16) as usize);
                                let from = select_unpredictable(x < 0, &first[..], &literals[..]);
                                // If this bit is set, the match starts in front of the output, or else behind the first 32 KB.
                                if unlikely(i & HISTORY != 0) {
                                    back = now & 63;
                                    break 'all;
                                }
                                let i = i % HISTORY;
                                let part: [u8; 16] = *chunk(from, i);
                                put(first, at, part);
                                if unlikely(now & 1 << 14 != 0) {
                                    let part: [u8; 16] = *chunk(first, hidden(i as u32) as usize % HISTORY + 16);
                                    put(first, at + 16, part);
                                }
                                at += n;
                            };
                        }
                        step!();
                        refill!(input);
                        step!();
                    }
                    if at < HISTORY {
                        break 'ends;
                    }
                }
                let base = out.as_ptr().addr();
                let mut from = at - HISTORY;
                while next <= last && from < end_from {
                    let history: &mut [u8; HISTORY + ROUND] = chunk_mut(out, from);
                    let input: &[u8; 15] = chunk(data, next);
                    macro_rules! step {
                        ($history:ident) => {{
                            let (b, now) = (buf, e);
                            buf = b >> (now & 63);
                            e = look(buf);
                            fence!();
                            left = left.wrapping_sub(now);
                            let now = now as u32;
                            let n = (now >> 10 & 31) as usize;
                            if unlikely(n == 0) {
                                at = $history.as_ptr().addr() - base + HISTORY;
                                break 'trap (b, now);
                            }
                            let x = place!(b, now);
                            let i = (x >> 16) as usize % HISTORY;
                            let from = select_unpredictable(
                                (x as i32) < 0,
                                &$history[..HISTORY + 16],
                                &literals[..HISTORY + 16],
                            );
                            let part: [u8; 16] = *chunk(from, i);
                            put($history, HISTORY, part);
                            if unlikely(now & 1 << 14 != 0) {
                                let part: [u8; 16] = *chunk($history, hidden(i as u32) as usize % HISTORY + 16);
                                put($history, HISTORY + 16, part);
                            }
                            n
                        }};
                    }
                    let n = step!(history);
                    let history: &mut [u8; HISTORY + COPY] = chunk_mut(history, n);
                    refill!(input);
                    let n = step!(history);
                    let history: &mut [u8; HISTORY] = chunk_mut(history, n);
                    from = history.as_ptr().addr() - base;
                }
                at = from + HISTORY;
            }

            // One of the ends is near. So this is a single entry with all checks, if it has bytes, and not more than 16.
            let Some(input) = data.get(next..).and_then(|data| data.first_chunk::<8>()) else { break 'all };
            refill!(input);
            let now = e as u32;
            let (x, n) = (place!(buf, now) as i32 >> 16, (now >> 10 & 31) as usize);
            let is_literal = x >= 0;
            let i = if is_literal { 0 } else { at }.wrapping_add(x as usize);
            let from = if is_literal { &literals[..] } else { &*out };
            // If a match starts in front of the output, it doesn't start anywhere.
            let Some(&part) = from.get(i..).and_then(|from| from.first_chunk::<16>()) else { break 'all };
            let after = left.wrapping_sub(e);
            if (n.wrapping_sub(1) >= 16)
                | (at + 16 > limit)
                | (position(next, after as u32) > 8 * (data.len() - PAD) as u64)
            {
                break 'all;
            }
            put(out, at, part);
            at += n;
            left = after;
            buf >>= e & 63;
            e = look(buf);
            continue 'all;
        };

        // What isn't for the loop: a code that is longer than the index, or a match whose offset isn't in it, or that isn't copied in one step
        if now == LONG {
            let i = ((b as u32).reverse_bits() >> 17).wrapping_sub(first_long);
            if i < num_longs.min(MOST_LONGS as u32) {
                now = u32::from_ne_bytes(*chunk(literals, LONGS + 4 * i as usize));
            }
            if now >> 10 & 31 != 0 {
                e = now as u64;
                continue;
            }
            if now == LONG {
                break;
            }
            buf = b >> (now & 63);
            left = left.wrapping_sub(now as u64);
        }
        // `buf` begins with the offset. There have been at least 39 bits in it before, of which a length takes up to 20.
        let o = u32::from_ne_bytes(*chunk(literals, OFFSETS + 4 * (buf as usize % (1 << OFFSET_BITS))));
        back = now & 63;
        // The last 32 KB, or what is there of them
        let to = at.min(HISTORY);
        let window = out.get_mut(at - to..).and_then(|out| out.first_chunk_mut());
        if (next > last) | (at > last_match) | window.is_none() {
            break;
        }
        let Some(window) = window else { break };
        let input: &[u8; 15] = chunk(data, next);
        refill!(input);
        // This puts the offset on the stack and gets it back. If long matches follow each other too fast, a Cortex-A72 doesn't keep what it writes
        // in its cache, and later matches have to get it from the memory: with XML, that takes a quarter more time.
        let offset = black_box(number!(buf, o));
        if offset > to {
            break;
        }
        back = 0;
        // This takes up to 22 bits. So there are enough for the first step of a round.
        buf >>= o & 63;
        left = left.wrapping_sub(o as u64);
        e = look(buf);
        let len = number!(b, now);
        copy(rows, window, to, offset, len);
        at += len;
    }
    (position(next, left as u32) - back as u64, at)
}

/// Copies a match that may overlap. Up to [`MATCH_ROOM`] bytes can change.
#[inline(always)]
fn copy(rows: &Rows, window: &mut [u8; HISTORY + MATCH_ROOM], to: usize, offset: usize, len: usize) {
    let from = to.wrapping_sub(offset) % HISTORY;
    if offset >= 32 {
        macro_rules! copy {
            ($($i:literal)*) => {$(
                let part: [u8; 32] = *chunk(window, from + $i);
                put(window, to + $i, part);
            )*};
        }
        copy!(0 32);
        if len > 64 {
            copy!(64 96);
            if len > 128 {
                copy!(128 160 192 224);
                let last: [u8; 16] = *chunk(window, from + 256);
                put(window, to + 256, last);
            }
        }
        return;
    }
    let part: [u8; 16] = *chunk(window, from);
    #[cfg(all(target_arch = "aarch64", target_endian = "little", target_feature = "neon"))]
    let (part, next) = (super::copy::repeat_16(crate::cpu::Neon::get(), rows, part, offset), rows[offset.min(16)][15]);
    #[cfg(not(all(target_arch = "aarch64", target_endian = "little", target_feature = "neon")))]
    let (part, next) = {
        let _ = rows;
        let mut part = part;
        let mut next = 15;
        if offset < 16 {
            for i in offset..16 {
                part[i] = part[i - offset];
            }
            next = 15 % offset as u8;
        }
        (part, next)
    };
    put(window, to, part);
    // From here on, the bytes come from the last place with the same ones that is at least 16 in front.
    let from = from + 1 + (next & 15) as usize;
    for i in 0..(len.saturating_sub(1) / 16).min(16) {
        no_unrolling();
        let part: [u8; 16] = *chunk(window, from + 16 * i);
        put(window, to + 16 * (i + 1), part);
    }
}

#[cfg(test)]
mod tests {
    use super::super::input::Rest;
    use super::super::single;
    use super::super::tables::{LONG as UNKNOWN, Symbol};
    use super::*;
    use crate::deflate::tests::{Random, junk};
    use crate::mem::{spoil, zeroed};
    use alloc::boxed::Box;
    use alloc::vec;
    use alloc::vec::Vec;

    /// A complete code for `used` random symbols: how many bits each of them has
    fn code(r: &mut Random, symbols: usize, used: usize, longest: usize) -> Vec<usize> {
        let (mut leaves, is_skewed) = (vec![1, 1], r.below(3) == 0);
        while leaves.len() < used {
            // The last ones are the longest: if only those are split, the codes get long.
            let i = if is_skewed { leaves.len() - 1 - r.below(leaves.len().min(4)) } else { r.below(leaves.len()) };
            if leaves[i] < longest {
                leaves[i] += 1;
                leaves.push(leaves[i]);
            } else {
                leaves.sort_by(|a, b| b.cmp(a));
            }
        }
        leaves.resize(symbols, 0);
        for i in 1..symbols {
            leaves.swap(i, r.below(i + 1));
        }
        leaves
    }

    /// The tables of a block with random codes, some of them with codewords that nothing stands for
    struct Tables {
        small: Box<Small>,
        entries: Box<[u32; 1 << LITLEN_BITS]>,
        joint: Box<Joint>,
    }
    impl Tables {
        fn new() -> Tables {
            Tables { small: zeroed().unwrap(), entries: zeroed().unwrap(), joint: zeroed().unwrap() }
        }
        /// Builds them for codes of so many bits, where the last block has left junk. The end of the block has one of the longest codes.
        fn build(&mut self, r: &mut Random, mut litlen: Vec<usize>, offset: Vec<usize>) {
            let Tables { small, entries, joint } = self;
            let last = (0..286).max_by_key(|&i| litlen[i]).unwrap();
            litlen.swap(EOB, last);
            let next: Vec<u8> = (0..100).map(|_| r.next() as u8).collect();
            let (mut r1, bits) = (Random::new(r.next()), 11 + r.below(2) as u32);
            let mut junk = junk(&mut r1, &next);
            spoil(&mut **entries, &mut junk);
            spoil(&mut **joint, &mut junk);
            spoil(&mut small.litlen, &mut junk);
            spoil(&mut small.offset, &mut junk);
            small.codes.set(286, 316, |sym| if sym < 286 { litlen[sym] } else { offset[sym - 286] });
            small.build(None); // for the offsets, and for today's loop
            build((entries, joint), &small.codes, bits);
        }
        fn random(&mut self, r: &mut Random) {
            let most = [4, 40, 285][r.below(3)];
            let (used, longest) = (2 + r.below(most), 9 + r.below(7));
            let mut litlen = code(r, 286, used, longest);
            if r.below(50) == 0 {
                // Only the end of the block, with one bit. The other one stands for nothing.
                litlen.fill(0);
                litlen[EOB] = 1;
            }
            // Many matches are near ones, or else most streams would end soon.
            let symbols = [3, 10, 30][r.below(3)];
            let used = 2 + r.below(symbols - 1);
            let mut offset = code(r, symbols, used, 15);
            offset.resize(30, 0);
            match r.below(20) {
                0 => offset.fill(0),
                1 => {
                    offset.fill(0);
                    offset[r.below(30)] = 1;
                }
                _ => {}
            }
            self.build(r, litlen, offset);
        }
        fn careful(&self) -> View<'_> {
            View { litlen: &[], small: &self.small }
        }
    }

    /// Each entry says the same as the codes.
    #[test]
    fn entries_agree_with_codes() {
        let (mut r, mut t) = (Random::new(1), Tables::new());
        for _ in 0..if cfg!(miri) { 5 } else { 300 } {
            t.random(&mut r);
            let Joint { literals, offsets, longs, bits, first_long, num_longs, .. } = *t.joint;
            for i in (0..1u64 << bits).step_by(if cfg!(miri) { 101 } else { 1 }) {
                let b = i | r.next() << bits;
                let mut e = t.entries[i as usize];
                let Symbol { entry, len, offset, bits: all } = t.careful().symbol(b);
                // (or the end of the block)
                let is_known = entry & UNKNOWN == 0 && (len != 0 || entry >> 6 & 3 == 1);
                let code = if len == 0 || !is_known { all } else { entry >> 9 & 15 };
                if e == LONG {
                    assert!(code > bits || !is_known);
                    let i = ((b as u32).reverse_bits() >> 17).wrapping_sub(first_long);
                    e = if i < num_longs { longs[i as usize] } else { LONG };
                    assert_eq!(e == LONG, !is_known);
                } else {
                    assert!(is_known && code <= bits);
                }
                if e == LONG {
                    continue;
                }
                let place = |bits: u32, e: u32| e.wrapping_sub(bits >> (e >> 6 & 15)) as i32 >> 16;
                let number = |b: u64, e: u32| place((b as u32) << (e.wrapping_neg() & 31), e).wrapping_neg() as u32;
                let (x, n) = (place((b as u32).rotate_right(e & 31), e), e >> 10 & 31);
                if n == 0 {
                    assert_eq!((number(b, e), e & 63), (len, entry & 63));
                    let b = b >> (e & 63);
                    let o = offsets[b as usize % (1 << OFFSET_BITS)];
                    if o != NOWHERE {
                        assert_eq!(((o & 63) + (e & 63), number(b, o)), (all, offset));
                        assert!(o & 63 <= OFFSET_BITS as u32 + 13);
                    } else {
                        assert!(
                            number(b, o) as usize > HISTORY && (offset == 0 || all - (e & 63) > OFFSET_BITS as u32)
                        );
                    }
                } else if x < 0 {
                    assert_eq!((e & 63, n, -x), (all, len, offset as i32));
                    assert!(offset >= len.min(16) && all - (offset.max(5) - 1).ilog2() < bits + 1);
                } else {
                    let mut used = 0;
                    for literal in &literals[x as usize..][..n as usize] {
                        let Symbol { entry, len, bits, .. } = t.careful().symbol(b >> used);
                        assert_eq!((entry >> 6 & 3, len, entry >> 16 & 0xff), (1, 0, *literal as u32));
                        used += bits;
                    }
                    assert_eq!(used, e & 63);
                }
            }
        }
    }

    /// Any input gives the same as one symbol after the other with all checks: the same bytes, the same error, and the same places where it stops.
    #[test]
    fn same_as_careful() {
        let (mut r, mut t) = (Random::new(1), Tables::new());
        let mut lens = [0; 4];
        for round in 0..if cfg!(miri) { 20 } else { 3000 } {
            t.random(&mut r);
            // Where the output starts, how much of it there may be, and whether this is a stream
            let near = r.below(300);
            let at = [0, near, HISTORY - near, HISTORY, HISTORY + near, 3 * HISTORY][r.below(6)];
            let is_stream = r.below(2) != 0;
            let max = (at + r.size(1 << 17)).max(if is_stream { 0 } else { START });
            let size = max + if is_stream { single::ROOM.max(START) } else { 0 };
            // The input. Behind its end, there can be more, or nothing.
            let len = r.size(if cfg!(miri) { 100 } else { 60_000 });
            let mut data: Vec<u8> = (0..len + PAD).map(|_| r.next() as u8).collect();
            let rest = [Rest::Nothing, Rest::Short, Rest::Last, Rest::Unknown][r.below(2) + 2 * is_stream as usize];
            if rest == Rest::Nothing || r.below(2) == 0 {
                data[len..].fill(0);
            }
            let pos = r.below(8 * len.min(3) + 1) as u64;
            let start: Vec<u8> = (0..size).map(|i| (i ^ i >> 8) as u8).collect();
            let decode = |t: &mut Tables, way: u32| {
                let (mut s, mut found) = (Input::new(&data, pos, rest), start.clone());
                let mut out = Output::new(&mut found, at, max);
                let result = match way {
                    0 => loop {
                        if out.at > out.max + s.past {
                            break Err(NoSpace);
                        }
                        match careful(&t.careful(), &mut s, &mut out) {
                            Ok(false) => {}
                            result => break result.map(|_| ()),
                        }
                    },
                    1 => single::decode(&t.small, None, &mut s, &mut out),
                    _ => decode(&t.small, (&mut t.entries, &mut t.joint), &mut s, &mut out),
                };
                let (at, pos) = (out.at, s.pos);
                (result, pos, at, found)
            };
            let right = decode(&mut t, 0);
            for way in [1, 2] {
                let found = decode(&mut t, way);
                assert_eq!(found.0, right.0, "round {round}, way {way}");
                // If the output doesn't fit into the caller's buffer, nobody needs to know more.
                if right.0 != Err(NoSpace) || is_stream {
                    assert_eq!((found.1, found.2), (right.1, right.2), "round {round}, way {way}");
                    assert!(found.3[..right.2] == right.3[..right.2], "round {round}, way {way}");
                    // Not much is written behind that. (Today's loop can go past the end of the input first.)
                    let end = (right.2 + MATCH_ROOM).min(size);
                    assert!(way == 1 || found.3[end..] == start[end..], "round {round}");
                }
            }
            lens[match right.0 {
                Ok(()) => 0,
                Err(NoSpace) => 1,
                Err(DecompressError::Truncated) => 2,
                _ => 3,
            }] += right.2 - at;
        }
        assert!(cfg!(miri) || lens.iter().zip([500, 500, 200, 5]).all(|(&len, least)| len > 1000 * least), "{lens:?}");
    }
}
