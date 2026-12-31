//! Decodes a block with one look-up for each match, for CPUs that take one symbol after the other.
use super::DecompressError::{self, NoSpace};
use super::header::Codes;
use super::input::{Input, load, position};
use super::single::{Output, PAST, careful};
use super::tables::{Rows, Small, View, double};
use crate::common::*;
use crate::cpu::hidden;
use core::hint::select_unpredictable;

/// Whether this is there at all
pub(super) const WORKS: bool =
    !NARROW && !cfg!(target_vendor = "apple") && (cfg!(not(target_arch = "x86_64")) || cfg!(zmash_joint) || cfg!(test));
/// Index bits
pub(super) const BITS: usize = if cfg!(zmash_joint12) { 12 } else { 11 };
/// The most index bits
const MOST_BITS: usize = 12;
const OFFSET_BITS: usize = 9;
/// No match goes back further.
const HISTORY: usize = WINDOW_SIZE;
/// How many bytes can be written for a step
const COPY: usize = 32;
const ROUND: usize = 4 * COPY;
/// With so much room, a match of any length can be copied, 16 bytes at a time.
const MATCH_ROOM: usize = MAX_MATCH.next_multiple_of(16);
/// Where the single bytes are in `literals`. The pairs are in front of them.
const BYTES: usize = 2 << MOST_BITS;
/// The size of what the loop for the start of the output can write to
pub(super) const START: usize = (9 << 12) + 16;

const LONG: u32 = 0;
const END: u32 = 1;
/// `extra << 8` more in the length are the bits of it that are missing.
const MATCH: u32 = 2;
const fn trap(kind: u32, bits: usize, len: u32) -> u32 {
    kind << 29 | (bits as u32) << 6 | len << 16
}

zeroable! {
    #[repr(C, align(64))]
    pub(super) struct Joint {
        /// The first 2^`bits` by the next bits of the input, and behind them those of longer codes, by the 15 bits of the code from `long` on
        entries: [u32; (1 << MOST_BITS) + 1152],
        offsets: [u32; 1 << OFFSET_BITS],
        literals: [u8; START],
        bits: usize,
        long: u32,
    }
}

impl Joint {
    #[inline(never)]
    pub(super) fn build(&mut self, codes: &Codes) {
        self.bits = BITS;
        let Joint { entries, offsets, literals, bits, long: long_start } = self;
        let (entries, long) = entries.split_at_mut(1 << (*bits & 15));
        let mask = entries.len() - 1;
        let c = &codes.constants;
        for (i, byte) in literals[BYTES..][..256].iter_mut().enumerate() {
            *byte = i as u8;
        }
        // The codes of the offsets, with their bases up to 16 from bit 16 on, and their entries, and where those of each length start
        let mut far = [[0u32; 2]; 32];
        let mut far_start = [0u8; 18];
        let mut num = 0;
        // The next code, as the highest of 16 bits
        let mut v = 0u32;
        offsets[..16].fill(0);
        for n in 1..16 {
            if n <= OFFSET_BITS {
                double(offsets, 1 << (n - 1));
            }
            for &symbol in codes.offset().of_length(n) {
                no_unrolling();
                let e = c.other(symbol);
                let (base, extra) = (e >> 16, e & 15);
                let code = (v as u16).reverse_bits() as u32;
                v += 1 << (16 - n);
                // Without extra bits, the last bit of the code counts.
                let (add, shift) =
                    if extra == 0 { ((base - 1).wrapping_sub(code >> (n - 1)), 31) } else { (base - 1, 32 - extra) };
                let entry = n as u32 + extra | shift << 6 | add << 16;
                if n <= OFFSET_BITS {
                    offsets[code as usize % (1 << OFFSET_BITS)] = entry;
                }
                far[num as usize & 31] = [code | base.min(16) << 16, entry];
                num += 1;
            }
            far_start[n + 1] = num;
        }

        // Literals: the code, from bit 16 on the byte, and in bit 31 the last bit of the code. And where those of each length start
        let mut singles = [0u32; 256];
        let mut single_start = [0u16; 18];
        // Lengths up to 31 with their extra bits: the code with these bits, and from bit 16 on the length
        let mut lengths = [0u32; 32];
        let mut length_start = [0u8; 18];
        // The codes of these lengths, and which of them have n bits with the extra bits
        let mut length_codes = [[0u32; 4]; 16];
        let mut with = [0u16; 16];
        let (mut num_singles, mut num_lengths, mut num_codes) = (0, 0, 0);
        let mut place = BYTES;
        let mut num_long = 0;
        v = 0;
        entries[..16].fill(trap(LONG, 0, 0));
        for b in 1..16 {
            if b <= *bits {
                double(entries, 1 << (b - 1));
                *long_start = 0;
            } else if num_long == 0 {
                *long_start = v >> 1;
            }
            for &symbol in codes.litlen().of_length(b) {
                no_unrolling();
                let symbol = symbol as u32;
                let code = (v as u16).reverse_bits() as u32;
                v += 1 << (16 - b);
                let e;
                if symbol < EOB as u32 {
                    let last = code >> (b - 1);
                    if b <= *bits {
                        singles[num_singles as usize & 255] = code | symbol << 16 | last << 31;
                        num_singles += 1;
                    }
                    e = b as u32 | 31 << 6 | 1 << 11 | !(BYTES as u32 + symbol + last) << 16;
                } else if symbol == EOB as u32 {
                    e = trap(END, b, 0);
                } else if symbol > 285 {
                    e = trap(LONG, 0, 0);
                } else {
                    let extra = if symbol < 265 || symbol == 285 { 0 } else { (symbol - 261) / 4 };
                    let base = if symbol == 285 {
                        258
                    } else if symbol < 265 {
                        symbol - 254
                    } else {
                        3 + ((4 + (symbol - 261) % 4) << extra)
                    };
                    if base <= 31 && b <= *bits {
                        length_codes[num_codes & 15] = [code, base, b as u32, extra];
                        with[(b + extra as usize) & 15] |= 1 << num_codes;
                        num_codes += 1;
                    }
                    e = trap(MATCH, b, base - 3 | extra << 8);
                }
                if b <= *bits {
                    entries[code as usize & mask] = e;
                } else {
                    for _ in 0..1 << (15 - b) {
                        no_unrolling();
                        if let Some(to) = long.get_mut(num_long) {
                            *to = e;
                        }
                        num_long += 1;
                    }
                }
            }
            if b > *bits {
                continue;
            }
            let mut some = with[b & 15];
            while some != 0 {
                let [code, base, n, extra] = length_codes[some.trailing_zeros() as usize & 15];
                some &= some - 1;
                for i in 0..1 << extra {
                    no_unrolling();
                    if base + i > 31 {
                        break;
                    }
                    let code = code | i << n;
                    entries[code as usize & mask] = trap(MATCH, b, base + i - 3);
                    lengths[num_lengths as usize & 31] = code | (base + i) << 16;
                    num_lengths += 1;
                }
            }
            single_start[b + 1] = num_singles;
            length_start[b + 1] = num_lengths;
            for n1 in 1..b {
                let n2 = b - n1;
                let second = &singles[single_start[n2] as usize..single_start[n2 + 1] as usize];
                for &first in &singles[single_start[n1] as usize..single_start[n1 + 1] as usize] {
                    for &second in second {
                        no_unrolling();
                        place -= 2;
                        put(literals, place, [(first >> 16) as u8, (second >> 16) as u8]);
                        entries[(first | second << n1) as usize & mask] =
                            b as u32 | 31 << 6 | 2 << 11 | !(place as u32 + (second >> 31)) << 16;
                    }
                }
                let second = &far[far_start[n2] as usize..far_start[n2 + 1] as usize];
                for &first in &lengths[length_start[n1] as usize..length_start[n1 + 1] as usize] {
                    for &[code, entry] in second {
                        no_unrolling();
                        // The match may not overlap in the first 16 bytes.
                        if code >> 16 < (first >> 16).min(16) {
                            continue;
                        }
                        entries[(first | code << n1) as usize & mask] = entry + (n1 as u32 | first >> 16 << 11);
                    }
                }
            }
        }
    }
}

/// Decodes the symbols of a block whose table is in `joint`, up to its end or as far as the input and the room for the output allow.
pub(super) fn decode(t: &Small, joint: &Joint, s: &mut Input, out: &mut Output) -> Result<(), DecompressError> {
    let view = View { litlen: &[], small: t };
    let mut near = s.near;
    loop {
        let before = (s.pos, out.at);
        (s.pos, out.at) = run(joint, &t.codes.constants.rows, part(s.data, ..near), s.pos, out);
        // Where a round begins, there have to be so many bytes.
        let need = (s.pos >> 3) as usize + 22;
        if s.pos > s.end {
            // Only what is there as a whole counts, one symbol after the other.
            ((s.pos, out.at), near) = (before, 0);
        } else if out.at > out.max + s.past {
            return Err(NoSpace);
        } else if near < need && near != 0 {
            // The end is near. From here on, the loop does one round at a time, and maybe goes past it.
            near = need;
            continue;
        }
        if careful(&view, s, out)? {
            return Ok(());
        }
    }
}

/// Decodes as long as there is so much input and room that nothing has to be checked, or up to a symbol that is left to somebody else. Returns
/// the place in the input and in the output.
#[inline(never)]
fn run(t: &Joint, rows: &Rows, data: &[u8], pos: u64, out: &mut Output) -> (u64, usize) {
    let Output { data: out, at, max, .. } = out;
    let mut at = *at;
    let nothing = (pos, at);
    let mut next = (pos >> 3) as usize;
    let Some(first) = load(data, next) else { return nothing };
    let Some(last) = data.len().checked_sub(15) else { return nothing };
    let limit = out.len().min(*max + PAST);
    let out = &mut out[..limit];
    let Some(last_from) = limit.checked_sub(HISTORY + ROUND) else { return nothing };
    let Joint { entries, offsets, literals, bits, long: long_start } = t;
    let Some((entries, long)) = entries.split_at_checked(1 << (bits & 15)) else { return nothing };
    let mask = entries.len() - 1;
    let look = |b: u64| entries[b as usize & mask];
    let mut buf = first >> (pos & 7);
    let mut left = 56 - (pos & 7) as u32;
    next += 7;
    let mut e = look(buf);

    macro_rules! refill {
        ($data:expr, $next:expr) => {
            buf |= load64($data, $next) << (left & 63);
            $next += (!left >> 3 & 7) as usize;
            left |= 56;
        };
        // The same, but the compiler doesn't know how far this goes, only the CPU does. That takes one instruction less.
        (last $data:expr, $next:expr) => {
            buf |= load64($data, $next) << (left & 63);
            let more = hidden(left | 56);
            $next += (more.wrapping_sub(left) >> 3) as usize;
            left = more;
        };
    }
    macro_rules! place {
        ($b:expr, $e:expr) => {
            ((($b as u32).rotate_right($e & 31) >> ($e >> 6 & 31)).wrapping_add(($e as i32 >> 16) as u32))
        };
    }
    'all: loop {
        'steps: {
            if at < HISTORY {
                // The start of the output could be nearer than a match goes back.
                if out.len() < START {
                    break 'all;
                }
                let last_at = (limit - ROUND).min(HISTORY - 1);
                while next <= last && at <= last_at {
                    let first: &mut [u8; START] = chunk_mut(out, 0);
                    let input: &[u8; 15] = chunk(data, next);
                    let mut used = 0;
                    macro_rules! step {
                        () => {
                            let (b, now) = (buf, e);
                            buf = b >> (now & 63);
                            e = look(buf);
                            left = left.wrapping_sub(now);
                            let n = (now >> 11 & 31) as usize;
                            if unlikely(n == 0) {
                                e = now;
                                next += used;
                                break 'steps;
                            }
                            let x = place!(b, now) as i32;
                            let i = select_unpredictable(x < 0, 0, at).wrapping_sub(x as usize).wrapping_sub(1);
                            let from = select_unpredictable(x < 0, &literals[..], &first[..]);
                            // If this bit is set, the match starts in front of the output, or else behind the first 32 KB.
                            if unlikely(i & HISTORY != 0) {
                                left = left.wrapping_add(now);
                                next += used;
                                break 'all;
                            }
                            let i = i % HISTORY;
                            let part: [u8; 16] = *chunk(from, i);
                            put(first, at, part);
                            if unlikely(now & 1 << 15 != 0) {
                                let part: [u8; 16] = *chunk(first, hidden(i as u32) as usize % HISTORY + 16);
                                put(first, at + 16, part);
                            }
                            at += n;
                        };
                    }
                    step!();
                    refill!(input, used);
                    step!();
                    step!();
                    refill!(last input, used);
                    step!();
                    next += used;
                }
                if at < HISTORY {
                    break 'all;
                }
            }
            let base = out.as_ptr().addr();
            let mut from = at - HISTORY;
            while next <= last && from <= last_from {
                let history: &mut [u8; HISTORY + ROUND] = chunk_mut(out, from);
                let input: &[u8; 15] = chunk(data, next);
                let mut used = 0;
                macro_rules! step {
                    ($history:ident) => {{
                        let (b, now) = (buf, e);
                        buf = b >> (now & 63);
                        e = look(buf);
                        left = left.wrapping_sub(now);
                        let n = (now >> 11 & 31) as usize;
                        if unlikely(n == 0) {
                            e = now;
                            at = $history.as_ptr().addr() - base + HISTORY;
                            next += used;
                            break 'steps;
                        }
                        let x = place!(b, now);
                        let i = !x as usize % HISTORY;
                        let from = select_unpredictable((x as i32) < 0, &literals[..HISTORY + 16], &$history[..HISTORY + 16]);
                        let part: [u8; 16] = *chunk(from, i);
                        put($history, HISTORY, part);
                        if unlikely(now & 1 << 15 != 0) {
                            let part: [u8; 16] = *chunk($history, hidden(i as u32) as usize % HISTORY + 16);
                            put($history, HISTORY + 16, part);
                        }
                        n
                    }};
                }
                let n = step!(history);
                let history: &mut [u8; HISTORY + ROUND - 32] = chunk_mut(history, n);
                refill!(input, used);
                let n = step!(history);
                let history: &mut [u8; HISTORY + ROUND - 64] = chunk_mut(history, n);
                let n = step!(history);
                let history: &mut [u8; HISTORY + ROUND - 96] = chunk_mut(history, n);
                refill!(last input, used);
                let n = step!(history);
                let history: &mut [u8; HISTORY + ROUND - 128] = chunk_mut(history, n);
                from = history.as_ptr().addr() - base;
                next += used;
            }
            at = from + HISTORY;
            break 'all;
        }
        // Everything else: a code that is longer than the index, or a match whose offset isn't in it, or that isn't copied in one step
        if next > last {
            break;
        }
        let input: &[u8; 15] = chunk(data, next);
        let mut used = 0;
        refill!(input, used);
        if e == trap(LONG, 0, 0) {
            next += used;
            let i = ((buf as u32).reverse_bits() >> 17).wrapping_sub(*long_start);
            e = long.get(i as usize).copied().unwrap_or_default();
            if e == trap(LONG, 0, 0) {
                break;
            }
            continue;
        }
        let (m, more) = (e >> 6 & 15, e >> 24 & 7);
        let len = (e >> 16 & 255) as usize + 3 + ((buf >> m) as usize & ((1 << more) - 1));
        let b = buf >> (m + more);
        let o = offsets[b as usize % (1 << OFFSET_BITS)];
        let offset = place!(b, o) as usize + 1;
        // The last 32 KB, or what is there of them
        let to = at.min(HISTORY);
        let window = out.get_mut(at - to..).and_then(|out| out.first_chunk_mut());
        if (e >> 29 == END) | (o == 0) | (offset > to) | window.is_none() {
            next += used;
            break;
        }
        let Some(window) = window else { break };
        left = left.wrapping_sub(m + more).wrapping_sub(o);
        buf = b >> (o & 63);
        refill!(input, used);
        next += used;
        e = look(buf);
        copy(rows, window, to, offset, len);
        at += len;
    }
    (position(next, left), at)
}

/// Copies a match that may overlap. Up to [`MATCH_ROOM`] bytes can change.
#[inline(always)]
fn copy(rows: &Rows, window: &mut [u8; HISTORY + MATCH_ROOM], to: usize, offset: usize, len: usize) {
    let from = to.wrapping_sub(offset) % HISTORY;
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
    let shift = 1 + (next & 15) as usize;
    let mut next = |i: usize| {
        let window_there: &[u8; HISTORY + MATCH_ROOM - 16] = chunk(window, shift);
        let part: [u8; 16] = *chunk(window_there, from + i - 16);
        put(window, to + i, part);
    };
    for i in [16, 32, 48] {
        next(i);
    }
    if len > 64 {
        for i in [64, 80, 96, 112] {
            next(i);
        }
        if len > 128 {
            for i in [128, 144, 160, 176, 192, 208, 224, 240, 256] {
                next(i);
            }
        }
    }
}
