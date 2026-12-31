//! Decodes a block with one look-up for each match, for CPUs that take one symbol after the other.
use super::header::Codes;
use super::input::{Input, load, position};
#[cfg(not(all(target_arch = "aarch64", target_endian = "little", target_feature = "neon")))]
use super::single::copy_plain;
use super::DecompressError;
use super::single::{Output, PAST, careful};
use super::tables::{Rows, Small, View, double};
use crate::common::*;
use crate::cpu::hidden;
use core::hint::select_unpredictable;

/// Whether this is there at all
pub(super) const WORKS: bool = !NARROW && !cfg!(target_vendor = "apple") && (cfg!(not(target_arch = "x86_64")) || cfg!(zmash_joint) || cfg!(test));
/// Index bits
pub(super) const BITS: usize = if cfg!(zmash_joint12) { 12 } else { 11 };
const MASK: usize = (1 << BITS) - 1;
const OFFSET_BITS: usize = 9;
/// No match goes back further.
const HISTORY: usize = WINDOW_SIZE;
/// How many bytes can be written for a step
const COPY: usize = 32;
const ROUND: usize = 4 * COPY;
/// With so much room, a match of any length can be copied, 32 bytes at a time.
const TRAP_ROOM: usize = 512 + 32;
/// Where the single bytes are in `literals`. The pairs are in front of them.
const BYTES: usize = 2 << BITS;

const LONG: u32 = 0;
const END: u32 = 1;
/// `extra << 8` more in the length are the bits of it that are missing.
const MATCH: u32 = 2;
/// The size of what the loop for the start of the output can write to
pub(super) const START: usize = (9 << 12) + 16;
const fn trap(kind: u32, bits: usize, len: usize) -> u32 {
    kind << 29 | (bits as u32) << 6 | (len as u32) << 16
}

zeroable! {
    #[repr(C, align(64))]
    pub(super) struct Joint {
        entries: [u32; 1 << BITS],
        offsets: [u32; 1 << OFFSET_BITS],
        literals: [u8; START],
    }
}

/// The code v (highest of 16 bits first), as it is in the input
#[inline(always)]
fn reversed(v: u32) -> usize {
    (v as u16).reverse_bits() as usize
}

impl Joint {
    #[inline(never)]
    pub(super) fn build(&mut self, codes: &Codes) {
        let Joint { entries, offsets, literals } = self;
        let c = &codes.constants;
        for i in 0..256 {
            literals[BYTES + i] = i as u8;
        }
        // For each offset, its code and its base, and its entry
        let mut seconds = [[0u32; 2]; 32];
        let mut offset_start = [0usize; 17];
        let (mut v, mut num) = (0, 0);
        offsets[..16].fill(0);
        for n in 1..16 {
            offset_start[n] = num;
            if n <= OFFSET_BITS {
                double(offsets, 1 << (n - 1));
            }
            for &symbol in codes.offset().of_length(n) {
                let e = c.other(symbol);
                let (base, extra) = (e >> 16, e & 15);
                let code = reversed(v);
                v += 1 << (16 - n);
                let (add, shift) =
                    if extra == 0 { ((base - 1).wrapping_sub((code >> (n - 1)) as u32), 31) } else { (base - 1, 32 - extra) };
                let entry = n as u32 + extra | shift << 6 | add << 16;
                if n <= OFFSET_BITS {
                    offsets[code & ((1 << OFFSET_BITS) - 1)] = entry;
                }
                seconds[num & 31] = [code as u32 | base << 16, entry];
                num += 1;
            }
        }
        offset_start[16] = num;

        let (mut literal_start, mut length_start) = ([0usize; 17], [0usize; 17]);
        let (mut num_literals, mut num_lengths, mut num_codes, mut v) = (0, 0, 0, 0);
        let mut singles = [[0u16; 2]; 256];
        let mut lengths = [[0u16; 2]; 512];
        // The codes of lengths, and which of them have n bits with the extra bits
        let mut length_codes = [[0u32; 2]; 32];
        let mut with = [0u32; 32];
        let mut place = BYTES;
        entries[..16].fill(trap(LONG, 0, 0));
        for bits in 1..=BITS {
            double(entries, 1 << (bits - 1));
            literal_start[bits] = num_literals;
            length_start[bits] = num_lengths;
            for &symbol in codes.litlen().of_length(bits) {
                let code = reversed(v);
                v += 1 << (16 - bits);
                if symbol < EOB as u16 {
                    let at = BYTES + symbol as usize + (code >> (bits - 1));
                    entries[code & MASK] = bits as u32 | 31 << 6 | 1 << 11 | !(at as u32) << 16;
                    singles[num_literals & 255] = [code as u16, symbol];
                    num_literals += 1;
                } else if symbol == EOB as u16 {
                    entries[code & MASK] = trap(END, bits, 0);
                } else if symbol > 285 {
                    entries[code & MASK] = trap(LONG, 0, 0);
                } else {
                    // base << 24 | extra bits. (special ones are 3 less)
                    let extra = if symbol < 265 || symbol == 285 { 0 } else { (symbol as u32 - 261) / 4 };
                    let base = if symbol == 285 { 258 } else if symbol < 265 { symbol as u32 - 254 } else { 3 + ((4 + (symbol as u32 - 261) % 4) << extra) };
                    entries[code & MASK] = trap(MATCH, bits, (base - 3 | extra << 8) as usize);
                    length_codes[num_codes & 31] = [code as u32 | (bits as u32) << 16, base | extra << 16];
                    with[(bits + extra as usize) & 31] |= 1 << num_codes;
                    num_codes += 1;
                }
            }
            let mut some = with[bits];
            while some != 0 {
                let [code, length] = length_codes[some.trailing_zeros() as usize & 31];
                some &= some - 1;
                let (n, extra, base) = (code >> 16, length >> 16, length & 0xffff);
                for i in 0..1u32 << extra {
                    let at = code & 0xffff | i << n;
                    let len = base + i;
                    entries[at as usize & MASK] = trap(MATCH, bits, len as usize - 3);
                    lengths[num_lengths & 511] = [at as u16, len as u16];
                    num_lengths += 1;
                }
            }
            literal_start[bits + 1] = num_literals;
            length_start[bits + 1] = num_lengths;
            for n1 in 1..bits {
                let n2 = bits - n1;
                let second = &singles[literal_start[n2]..literal_start[n2 + 1]];
                for &[code1, literal1] in &singles[literal_start[n1]..literal_start[n1 + 1]] {
                    for &[code2, literal2] in second {
                        let at = (code1 as usize | (code2 as usize) << n1) & MASK;
                        place -= 2;
                        put(literals, place, (literal1 | literal2 << 8).to_le_bytes());
                        entries[at] = bits as u32 | 31 << 6 | 2 << 11 | !(place as u32 + (at >> (bits - 1)) as u32) << 16;
                    }
                }
                let second = &seconds[offset_start[n2]..offset_start[n2 + 1]];
                for &[code, len] in &lengths[length_start[n1]..length_start[n1 + 1]] {
                    let special = trap(MATCH, n1, len as usize - 3);
                    let near = if len > 31 { 0xffff } else { len.min(16) as u32 };
                    let mine = n1 as u32 | (len as u32) << 11;
                    for &[other, e] in second {
                        let at = (code as usize | (other as u16 as usize) << n1) & MASK;
                        entries[at] = select_unpredictable(other >> 16 < near, special, e.wrapping_add(mine));
                    }
                }
            }
        }
    }
}

/// Decodes the symbols of a block whose table is in `joint`, up to its end or until something is left to `single::decode`: what is too near to
/// the end of the input or of the room for the output.
pub(super) fn decode(t: &mut Small, joint: &Joint, s: &mut Input, out: &mut Output) -> Option<Result<(), DecompressError>> {
    let view = View { litlen: &[], small: t };
    loop {
        let is_symbol;
        (s.pos, out.at, is_symbol) = run(joint, &t.codes.constants.rows, s, out);
        if out.at > out.max + s.past {
            return Some(Err(DecompressError::NoSpace));
        }
        if !is_symbol {
            break;
        }
        match careful(&view, s, out) {
            Ok(false) => {}
            result => return Some(result.map(|_| ())),
        }
    }
    t.build_small();
    None
}

/// Decodes as long as there is so much input and room that nothing has to be checked, or up to a symbol that is left to somebody else. Returns
/// the place in the input and in the output, and which of both it was.
#[inline(never)]
pub(super) fn run(t: &Joint, rows: &Rows, s: &Input, out: &mut Output) -> (u64, usize, bool) {
    let Output { data: out, at, max, .. } = out;
    let mut at = *at;
    let nothing = (s.pos, at, false);
    let Some(data) = s.data.get(..s.near) else { return nothing };
    let mut next = (s.pos >> 3) as usize;
    let Some(first) = load(data, next) else { return nothing };
    let Some(last) = data.len().checked_sub(15) else { return nothing };
    let limit = out.len().min(*max + PAST);
    let Some(last_at) = limit.checked_sub(TRAP_ROOM) else { return nothing };
    let Joint { entries, offsets, literals } = t;
    let look = |b: u64| entries[b as usize & MASK];
    let mut buf = first >> (s.pos & 7);
    let mut left = 56 - (s.pos & 7) as u32;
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
    // A match whose offset isn't in the index, or that isn't copied in one step
    macro_rules! trap {
        ($all:lifetime, $out:ident, $whole:expr, $to:expr, $source:expr, $at:expr) => {{
            if next > last || $at > last_at {
                break $all false;
            }
            let m = e >> 6 & 15;
            let more = e >> 24 & 7;
            let len = (e >> 16 & 255) as usize + 3 + ((buf >> m) as usize & ((1 << more) - 1));
            let b = buf >> (m + more);
            let o = offsets[b as usize % (1 << OFFSET_BITS)];
            let used = m + more + (o & 31);
            let x = place!(b, o);
            let offset = x as usize + 1;
            if e >> 29 != MATCH || o == 0 || offset > $at {
                break $all true;
            }
            if left & 63 < used {
                refill!(data, next);
                continue;
            }
            left = (left & 63) - used;
            buf = b >> (o & 63);
            refill!(data, next);
            e = look(buf);
            if likely(offset >= 16) {
                let whole = $whole;
                let (to, i) = ($to, $source(x));
                let mut j = 0;
                loop {
                    no_unrolling();
                    let part: [u8; 16] = *chunk(whole, i + j);
                    put(whole, to + j, part);
                    let part: [u8; 16] = *chunk(whole, i + j + 16);
                    put(whole, to + j + 16, part);
                    j += 32;
                    if j >= len {
                        break;
                    }
                }
            } else {
                copy(rows, $out, $at, offset, len);
            }
            $at += len;
        }};
    }
    if at < HISTORY {
        // The start of the output could be nearer than a match goes back.
        if out.len() < START {
            return nothing;
        }
        let last_at_here = (limit - ROUND).min(HISTORY - 1);
        let is_symbol = 'all: loop {
            if next > last || at > last_at_here {
                break false;
            }
            let first: &mut [u8; START] = chunk_mut(out, 0);
            let input: &[u8; 15] = chunk(data, next);
            let mut used = 0;
            'steps: {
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
                        if unlikely(i > START - 16) {
                            left = left.wrapping_add(now);
                            next += used;
                            break 'all true;
                        }
                        let part: [u8; 16] = *chunk(from, i);
                        put(first, at, part);
                        if unlikely(now & 1 << 15 != 0) {
                            let part: [u8; 16] = *chunk(first, core::hint::black_box(i) % HISTORY + 16);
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
                continue 'all;
            }
            trap!('all, out, chunk_mut::<START, _>(out, 0), at, |x: u32| at - 1 - x as usize, at);
        };
        if is_symbol || at < HISTORY {
            return (position(next, left), at, is_symbol);
        }
    }
    let out = &mut out[..limit];
    let base = out.as_ptr().addr();
    let Some(last_from) = out.len().checked_sub(HISTORY + ROUND) else { return (position(next, left), at, false) };
    let mut from = at - HISTORY;
    let is_symbol = 'all: loop {
        if next > last || from > last_from {
            break false;
        }
        let history: &mut [u8; HISTORY + ROUND] = chunk_mut(out, from);
        let input: &[u8; 15] = chunk(data, next);
        let mut used = 0;
        'steps: {
            macro_rules! step {
                ($history:ident) => {{
                    let (b, now) = (buf, e);
                    buf = b >> (now & 63);
                    e = look(buf);
                    left = left.wrapping_sub(now);
                    let n = (now >> 11 & 31) as usize;
                    if unlikely(n == 0) {
                        e = now;
                        from = $history.as_ptr().addr() - base;
                        next += used;
                        break 'steps;
                    }
                    let x = place!(b, now);
                    let i = !x as usize % HISTORY;
                    let from = select_unpredictable((x as i32) < 0, &literals[..HISTORY + 16], &$history[..HISTORY + 16]);
                    let part: [u8; 16] = *chunk(from, i);
                    put($history, HISTORY, part);
                    if unlikely(now & 1 << 15 != 0) {
                        let part: [u8; 16] = *chunk($history, core::hint::black_box(i) % HISTORY + 16);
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
            continue 'all;
        }
        at = from + HISTORY;
        trap!('all, out, chunk_mut::<{ HISTORY + TRAP_ROOM }, _>(out, from), HISTORY, |x: u32| !x as usize % HISTORY, at);
        from = at - HISTORY;
    };
    (position(next, left), from + HISTORY, is_symbol)
}

/// Copies a match that may overlap.
#[inline(always)]
fn copy(_rows: &Rows, out: &mut [u8], to: usize, offset: usize, len: usize) {
    #[cfg(all(target_arch = "aarch64", target_endian = "little", target_feature = "neon"))]
    super::copy::near_match_lanes(crate::cpu::Neon::get(), _rows, out, to, offset, len);
    #[cfg(not(all(target_arch = "aarch64", target_endian = "little", target_feature = "neon")))]
    copy_plain(out, to, offset, len);
}
