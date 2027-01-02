//! Decodes a block with one look-up for each match, for CPUs that take one symbol after the other, and for WebAssembly.
//!
//! An entry has one or two literals, or a match with its length and its offset. What it stands for is always a copy of 16 bytes: from the output
//! so far, or for literals, from a list that has them side by side. So there is no branch that a CPU has to guess, except for what is rare:
//! long codes, long matches, and those that are so near that they overlap.
use super::header::Codes;
use super::input::{Input, PAD, load, position};
use super::single::{MATCH_ROOM, Output};
use super::tables::{self, LITLEN_BITS, NO_OFFSET, OFFSET_BITS, SMALL_BITS, Small, double, extra, uses};
use crate::common::*;
use crate::cpu::hidden;
use core::cell::Cell;
use core::hint::{black_box, cold_path, select_unpredictable};

/// Whether the library uses this: only for kinds of CPUs where somebody has measured that it is faster, on a Cortex-A72 and an A76, and on an M1 with
/// WebAssembly. All of Apple's CPUs have lanes, and those for x86-64 without AVX2 are rare. RISC-V has no fast copy of 16 bytes, so there it takes
/// more instructions than the other loop. (`--cfg=zmash_joint` is for tests, see tests/README.md.)
pub(super) const WORKS: bool = !NARROW
    && cfg!(any(zmash_joint, all(target_arch = "aarch64", not(target_vendor = "apple")), target_family = "wasm"));
/// No match goes back further.
const HISTORY: usize = WINDOW_SIZE;
/// How many bytes can be written for a step, and for a round of the loop
const COPY: usize = 32;
const ROUND: usize = 2 * COPY;
/// The least room for output that this is for. The output itself can be smaller.
pub(super) const START: usize = HISTORY + MATCH_ROOM;
/// If fewer bits than this are left of the input, building the table takes longer than it saves.
pub(super) const LEAST: u64 = 16 << 10;
/// Whether that ever counts: on ARM, a block has to have more anyway, see `LARGE_MIN` in lanes.rs.
pub(super) const HAS_LEAST: bool = !cfg!(target_arch = "aarch64");

// An entry has, from bit 0 on, the number of bits of the input, from bit 6 on by how much these have to be shifted, from bit 10 on the number of
// bytes, and from bit 16 on the place where they come from: `place!` subtracts the extra bits there. If there are no bytes, it isn't for the loop:
// it's a match without its offset, and has the length in place of the place, or it's one of these two.
/// The code is longer than the index.
const LONG: u32 = 0;
/// The end of the block, or an invalid code
const END: u32 = 1 << 6;
/// The entry of a code of n bits with some extra bits. These get subtracted from the place, and with them the bits in front of them: the last one or
/// two of the code as a part of it, and the rest as less than half of it. So these bits of the code have to be added first, and a half. (Of a code
/// with one bit, nobody knows here what is in front of it.)
const fn entry(code: u32, n: u32, extra: u32, place: u32) -> u32 {
    let (shift, known) = if extra == 0 { (15, code << 1 >> (n - 1)) } else { (16 - extra, code >> (n - 1)) };
    n + extra | shift << 6 | place.wrapping_mul(2).wrapping_add(1 + known) << 15
}

/// What there is beside the entries. The loop takes this for the last 32 KB of the output if it needs a literal, so it has the same size.
///
/// The literals come first, two in a row for each entry that has any: up to 9 KB. The entries of long codes begin at the other end. Most blocks only
/// have a few of both, and then the pages between them don't get used.
pub(super) type Joint = [u8; HISTORY + 16];
/// The rows of `step_bits` that always have to be zeros are in front of the literals.
const LITERALS: usize = 2048;
/// Where the entry is for what begins with a long code, whose first 15 bits are the number `v`. These codes are the last ones, and there are up to
/// 286 of 12 bits or more, and up to 30 of 9 or more for the offsets. So all of this is in the last 19 KB.
#[inline(always)]
fn long(is_offset: bool, v: usize) -> usize {
    8 * (v % 4096) + 4 * is_offset as usize
}
/// The table: its entries, and what else there is
pub(super) type Table<'a> = (&'a mut [u32; 1 << LITLEN_BITS], &'a mut Joint);

/// How many index bits are best for this CPU: with more of them, there are fewer steps. But in the first cache of a Cortex-A72 or A53, a larger
/// table takes too much of the room that the last 32 KB of the output need. Of static codes, too few fit into fewer.
fn index_bits(codes: &Codes) -> usize {
    #[cfg(all(target_arch = "aarch64", target_endian = "little", target_feature = "neon"))]
    if codes.end_bits < 16 && !crate::cpu::has(crate::cpu::DOTPROD) {
        return 11;
    }
    let _ = codes;
    LITLEN_BITS
}

/// Whether this pays off for a block where so many of 2^16 symbols probably are literals: if there are hardly any matches, the branch for them in the
/// other loop is easy to guess. The end of the block isn't a match, either: if there are only a few literals, its code can be as short as theirs.
/// Here, there also has to be more than one offset. If one from 1 to 4 has a code of one bit, its matches aren't in the table (see [`build`]), so
/// there is a branch for them, too, and then fewer literals are enough for that. `first` is the entry of the shortest code of an offset, and only
/// these four have no extra bits.
pub(super) fn pays_off(codes: &Codes, first: u32, literals: u32) -> bool {
    let most = if first & 63 == 1 { 23 } else { 29 };
    codes.end_bits < 32
        && literals + (1 << 16 >> codes.end_bits) <= most << (16 - 5)
        && codes.offset().end(MAX_CODELEN) > 1 << 15
}
/// The same for a static block. Its codes don't say what is in it, but the `bits` of the input that its first 8 KB took do: if these are very few, most
/// matches are too long for the table, and if they are nearly as many as in the output, there are hardly any.
pub(super) fn pays_off_static(bits: u64) -> bool {
    (18 << 10..60 << 10).contains(&bits)
}

/// Builds the table. `space` can be anything, and is junk after that. The shortest litlen code has `shortest` bits.
///
/// Like in the others, the table doubles with every index bit. Then the entries that need exactly this many bits are added: single symbols, and
/// all pairs of literals, and of a length and an offset.
pub(super) fn build((table, bytes): Table, codes: &mut Codes, space: &mut [u32; 1 << SMALL_BITS], shortest: usize) {
    let bits = index_bits(codes);
    codes.joint = (1 << bits) - 1;
    let mask = codes.joint as usize % table.len();
    let c = &codes.constants;
    // What can be in a pair, by the number of its bits. The first number has its code in the lower 16 bits, and in the others the byte of a
    // literal, a length, or the smallest offset with this code, up to 16. The second number is the entry of a literal or an offset. Up to 31,
    // each length is there once for each value of its extra bits, with room for 32 of them for each number of bits.
    const LENGTHS: usize = 512;
    let space = space.as_chunks_mut::<2>().0;
    // Where those with n bits start and end: literals, offsets and lengths
    let mut lists = [[[0u16; 2]; 16]; 3];
    let mut num = 0;

    let mut place = LITERALS; // where the next ones go
    table[0] = END;
    let mut next = [0u32; 2]; // the next code of both, as the highest of 16 bits
    for n in 1..=MAX_CODELEN {
        if n <= bits {
            double(table, 1 << (n - 1));
        }
        for i in 0..2 {
            no_unrolling();
            let is_offset = i != 0;
            let (code, max) = if is_offset { (codes.offset(), OFFSET_BITS) } else { (codes.litlen(), bits) };
            let mut v = next[i];
            lists[i][n][0] = num;
            for &symbol in code.of_length(n) {
                no_unrolling();
                let code = c.reverse(v as usize) as u32;
                let mut e = c.other(symbol);
                if symbol < EOB as u16 {
                    e = entry(code, n as u32, 0, 0) + (1 << 10);
                    space[num as usize % 512] = [code | (symbol as u32) << 16, e];
                    num += 1;
                    // It is there twice, because nobody knows which bit is in front of a code of one bit.
                    put(bytes, place % HISTORY, [symbol as u8; 2]);
                    e += (place as u32 + 1) << 16;
                    place += 2;
                } else if e & NO_OFFSET != 0 {
                    e = END;
                } else {
                    let extra = e & 15;
                    let base = if is_offset { e >> 16 } else { (e >> 24) + (e >> 6 & 3) };
                    let made = entry(code, n as u32, extra, base.wrapping_neg());
                    if is_offset {
                        // A single bit is left to the way for what is rare, because it matters here what is in front of it.
                        let smallest = if n as u32 + extra == 1 { 0 } else { base.min(16) };
                        space[num as usize % 512] = [code | smallest << 16, made];
                        num += 1;
                        e += uses(n as u32);
                    } else {
                        let all = n + extra as usize;
                        for i in 0..1 << extra {
                            no_unrolling();
                            if base + i > 31 || all >= bits {
                                break;
                            }
                            let num = &mut lists[2][all % 16][1];
                            space[LENGTHS + 32 * (all % 16) + (*num % 32) as usize][0] =
                                code | i << n | (base + i) << 16;
                            *num += 1;
                        }
                        e = made;
                    }
                }
                if n > max {
                    for i in 0..1 << (MAX_CODELEN - n) {
                        no_unrolling();
                        put(bytes, long(is_offset, (v >> 1 | i) as usize), e.to_ne_bytes());
                    }
                    e = LONG;
                }
                if !is_offset {
                    table[code as usize & mask] = e;
                }
                v += 1 << (16 - n);
            }
            next[i] = v;
            lists[i][n][1] = num;
        }
        let from = (LENGTHS + 32 * n) as u16;
        let list = &mut lists[2][n];
        *list = [from, from + list[1]];
        if n > bits {
            continue;
        }
        for n1 in shortest..n {
            let n2 = n - n1;
            for i in 0..2 {
                no_unrolling();
                let list = |i: usize, n: usize| part(space, lists[i][n % 16][0] as usize..lists[i][n % 16][1] as usize);
                // two literals, or a length and an offset
                let seconds = list(i, n2);
                for &[first, _] in if seconds.is_empty() { &[] } else { list(2 * i, n1) } {
                    let value = first >> 16;
                    // A match may not overlap in its first 16 bytes. And two literals need two bytes in front of the others.
                    let (mut add, least, step) = if i == 0 {
                        let before = (first >> (n1 - 1)) & (n2 == 1) as u32;
                        (1 << 10 | before << 15 | (place as u32) << 16, 0, 2)
                    } else {
                        (value << 10, value.min(16), 0)
                    };
                    add += n1 as u32;
                    for &[second, e] in seconds.iter().rev() {
                        if second >> 16 < least {
                            break; // The offsets in front of it are even smaller.
                        }
                        // (For a match, that's junk where the next literals go.)
                        put(bytes, place % HISTORY, [value as u8, (second >> 16) as u8]);
                        table[(first | second << n1) as usize & mask] = e.wrapping_add(add);
                        place += step;
                        add += (step as u32) << 16;
                        no_unrolling();
                    }
                }
            }
        }
    }
    put(bytes, place % HISTORY, [0; 16]); // A copy takes what is behind the last ones, too.
}

/// Decodes the symbols of a block, as many as possible. The rest is for [`super::single::decode`]: the end of the block, what is wrong, and a few
/// symbols at the ends of the input and of the room.
#[inline(never)]
pub(super) fn run((entries, bytes): Table, t: &Small, s: &mut Input, out: &mut Output) {
    let bytes = &*bytes;
    let mask = t.codes.joint as usize % entries.len();
    let look = |b: u64| entries[b as usize & mask] as u64;
    // The next step has to wait for its entry. So the compiler may not put this look-up behind the copy.
    macro_rules! fence {
        () => {
            core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
        };
    }
    s.near = 0; // What is left is too short for the other loop. This tells it that the end of the input is there.
    let mut is_near = false;
    loop {
        // (This way, nothing of what follows needs a register for the next round of this loop.)
        let (s, to) = (black_box(&mut *s), black_box(&mut *out));
        // No symbol starts behind this.
        let limit = (to.max + s.past).min(to.data.len());
        let (data, out, mut at) = (s.data, &mut to.data[..], to.at);
        let mut next = (s.pos >> 3) as usize;
        let Some(first) = load(data, next) else { return };
        if out.len() < START {
            return;
        }
        let mut buf = first >> (s.pos & 7);
        let mut left = 56 - (s.pos & 7);
        next += 7;
        let mut e = look(buf);
        macro_rules! refill {
            ($input:expr) => {
                buf |= $input << (left & 63);
                // The compiler doesn't know how far this goes, only the CPU does. That takes one instruction less.
                let more = hidden(left | 56);
                next += (more.wrapping_sub(left) >> 3) as usize;
                left = more;
            };
        }
        // For literals, this is where they are in `bytes`, and for a match its offset as a negative number. Both start at bit 16.
        macro_rules! place {
            ($b:expr, $e:expr) => {
                $e.wrapping_sub(($b as u32).rotate_right($e & 31) >> ($e >> 6 & 15))
            };
        }

        // Up to these places, nothing can go past the ends: a round takes up to 50 bits, of which 28 are there already. Near them, there is only one
        // round at a time. (Without the detour, the compiler wouldn't see that this can't be undefined, and that all accesses are in their bounds.)
        let (last, last_at) = black_box(if is_near {
            (next, at)
        } else {
            (data.len().saturating_sub(PAD + 3), limit.saturating_sub(ROUND))
        });
        let last = last.min(data.len() - 8);
        let end_first = (last_at + 1).min(HISTORY);
        // The same as `last_at` behind the first 32 KB: how far the 32 KB in front of it can start
        let end_from = (last_at + 1).saturating_sub(HISTORY).min(out.len() + 1 - (HISTORY + ROUND));
        // Whether the next symbol isn't for this function, or if it is, one of the ends is near. And its entry, if its bits have been taken
        let (is_other, taken) = 'all: loop {
            let (b, mut now) = 'trap: {
                // The start of the output could be nearer than a match goes back.
                while next <= last && at < end_first {
                    let first: &mut [u8; START] = chunk_mut(out, 0);
                    let input = u64::from_le_bytes(*chunk(data, next));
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
                            let from = select_unpredictable(x < 0, &first[..], &bytes[..]);
                            // If this bit is set, the match starts in front of the output, or behind the first 32 KB: then the next pass does it.
                            if unlikely(i & HISTORY != 0) {
                                break 'all (true, now);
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
                let base = out.as_ptr().addr();
                let mut from = at.wrapping_sub(HISTORY);
                while next <= last && from < end_from {
                    let history: &mut [u8; HISTORY + ROUND] = chunk_mut(out, from);
                    // This comes so early because the second look-up waits for it.
                    let input = u64::from_le_bytes(*chunk(data, next));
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
                            let from = select_unpredictable((x as i32) < 0, &$history[..HISTORY + 16], &bytes[..]);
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
                at = from.wrapping_add(HISTORY);
                break 'all (false, 0);
            };

            // What isn't for the loop: a code that is longer than the index, or a match whose offset isn't in it, or that isn't copied in one step
            if unlikely(next > last) {
                // This one has to wait until the next round begins with it.
                break (false, now);
            }
            let entry = |is_offset: bool, b: u64| {
                u32::from_ne_bytes(*chunk(bytes, long(is_offset, t.codes.constants.reverse(b as usize) >> 1)))
            };
            // Only lengths are negative.
            if unlikely(now as i32 >= 0) {
                if now == LONG {
                    now = entry(false, b);
                }
                if now == END {
                    break (true, now);
                }
                if now >> 10 & 31 != 0 {
                    e = now as u64;
                    continue;
                }
                buf = b >> (now & 63);
                left = left.wrapping_sub(now as u64);
            }
            // The length is the place of its entry, as a negative number. Here, there are zeros in front of its first bit.
            let len = (now.wrapping_sub((b as u32) << (now.wrapping_neg() & 31) >> (now >> 6 & 15)) as i32 >> 16)
                .wrapping_neg() as u32 as usize;
            // `buf` begins with the offset. There are at least 8 bits of it.
            let mut o = t.offset[buf as u8 as usize];
            refill!(u64::from_le_bytes(*chunk(data, next)));
            if unlikely(o & tables::LONG != 0) {
                if t.codes.end_bits > 15 {
                    break (true, now); // Two codes don't exist in a static block.
                }
                o = entry(true, buf);
            }
            // This puts the offset on the stack and gets it back. If long matches follow each other too fast, a Cortex-A72 doesn't keep what it
            // writes in its cache, and later matches have to get it from the memory: with XML, that takes a quarter more time.
            let offset = black_box((o >> 16) + extra(buf, o)) as usize;
            let (Some(from), true) = (at.checked_sub(offset), at + len <= limit) else {
                break (true, now);
            };
            buf >>= o & 63;
            left = left.wrapping_sub(o as u64);
            e = look(buf);
            copy(&t.codes.constants.rows, part_mut(out, from..), offset, len);
            at += len;
            if unlikely(o & 63 > 27) {
                // These 28 bits, the 25 of another match and the index of the next entry are more than `buf` has. The next pass gets new ones.
                break (true, 0);
            }
        };
        cold_path();
        // Near the ends, a round doesn't count if it has gone past one of them.
        let pos = position(next, left as u32) - (taken & 63) as u64;
        if pos > s.end || at > limit && !is_other {
            return;
        }
        // What has stopped this pass can be right for the next one. But if this one hasn't got any further, no other one will.
        let is_last = is_other && (pos == s.pos || taken == END);
        (s.pos, to.at) = (pos, at);
        if is_last || at >= limit || at > out.len() - ROUND {
            return;
        }
        is_near |= !is_other;
    }
}

/// The matches with an offset below this overlap in the first 32 bytes, or could.
const NEAR: usize = 32;
/// Where a match goes, and up to `NEAR` bytes in front of it
type Window = [u8; NEAR + MATCH_ROOM];

/// Copies a match, which may overlap, from the start of `out` to `offset`. Up to [`MATCH_ROOM`] bytes can change.
#[inline(always)]
fn copy(rows: &tables::Rows, out: &mut [u8], offset: usize, len: usize) {
    let Some(part) = out.get_mut(..offset + NEAR + MATCH_ROOM) else {
        // The end of the output is near.
        cold_path();
        let part = Cell::from_mut(part_mut(out, ..offset + len)).as_slice_of_cells();
        for (to, from) in part.iter().skip(offset).zip(part) {
            no_unrolling();
            to.set(from.get());
        }
        return;
    };
    // The compiler sees that this is always there, and the same goes for everything below.
    let window: &mut Window = chunk_mut(part, 0);
    if offset < NEAR {
        return near(rows, window, offset, len);
    }
    macro_rules! copy {
        ($($i:literal)*) => {$(
            let bytes: [u8; 32] = *chunk(part, $i);
            put(part, offset + $i, bytes);
        )*};
    }
    copy!(0 32);
    if len > 64 {
        copy!(64 96);
        if len > 128 {
            copy!(128 160 192 224);
            let last: [u8; 16] = *chunk(part, 256);
            put(part, offset + 256, last);
        }
    }
}

/// Copies a match that may overlap. A CPU has to wait for what it has just written, so all of it comes from registers: from one with the first bytes
/// again and again, as often as they fit, or if there are 16 or more, from two in turn. (With NEON, that is short enough to be a part of the loop.)
#[cfg_attr(all(target_arch = "aarch64", target_endian = "little", target_feature = "neon"), inline(always))]
#[cfg_attr(not(all(target_arch = "aarch64", target_endian = "little", target_feature = "neon")), inline(never))]
fn near(rows: &tables::Rows, out: &mut Window, offset: usize, len: usize) {
    let first: [u8; 16] = *chunk(out, 0);
    // (With NEON, this is right for all offsets.)
    let is_simd = cfg!(all(target_arch = "aarch64", target_endian = "little", target_feature = "neon"));
    let (part, step) = if is_simd || offset < 16 { repeat(rows, first, offset) } else { (first, 0) };
    put(out, offset, part);
    // Most of them end here.
    if len <= 16 {
        return;
    }
    let (second, step, both) =
        if offset < 16 { (part, step, 2 * step) } else { (*chunk(out, offset - 16), offset - 16, offset) };
    let mut to = offset;
    while to < offset + len {
        no_unrolling();
        put(out, to, part);
        put(out, to + step, second);
        to += both;
    }
}
/// The first 1 to 15 of these bytes again and again, and how many of them are a multiple of that, 8 or more
#[cfg(all(target_arch = "aarch64", target_endian = "little", target_feature = "neon"))]
#[inline(always)]
fn repeat(rows: &tables::Rows, bytes: [u8; 16], offset: usize) -> ([u8; 16], usize) {
    use super::copy::{repeat_16, up_to_16};
    (repeat_16(crate::cpu::Neon::get(), rows, bytes, offset), up_to_16(rows, offset))
}
#[cfg(not(all(target_arch = "aarch64", target_endian = "little", target_feature = "neon")))]
#[inline(always)]
fn repeat(_: &tables::Rows, bytes: [u8; 16], offset: usize) -> ([u8; 16], usize) {
    let v = u128::from_le_bytes(bytes);
    let (mut low, mut high, bits) = (v as u64, (v >> 64) as u64, 8 * offset as u32);
    if offset < 8 {
        low &= (1 << (bits & 63)) - 1;
        let mut n = bits;
        while n < 64 {
            no_unrolling();
            low |= low << n;
            n *= 2;
        }
        // The others begin with the byte of number 8 % offset, which is in here, too. Behind the end, they go on where it is again.
        let used = 8 * (0x1230_2000u32 >> (4 * offset as u32 & 31) & 7);
        high = low >> used | low << ((bits - used) & 63);
    } else {
        high = high & ((1 << (bits & 63)) - 1) | low << (bits & 63);
    }
    // Division is slow on many CPUs. So for each offset, four bits say how much is missing.
    let step = 16 - (0x1234_5670_2410_1000u64 >> (4 * offset as u32 & 63) & 15) as usize;
    ((low as u128 | (high as u128) << 64).to_le_bytes(), step)
}

#[cfg(test)]
mod tests {
    use super::super::header::Code;
    use super::super::input::Rest;
    use super::super::single::{self, careful};
    use super::super::tables::{Large, Symbol, View};
    use super::*;
    use crate::DecompressError::{self, NoSpace};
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

    /// The tables of a block with random codes. In some of them, nothing but the end of the block has one.
    struct Tables {
        small: Box<Small>,
        entries: Box<[u32; 1 << LITLEN_BITS]>,
        joint: Box<Joint>,
        space: Box<[u32; 1 << SMALL_BITS]>,
    }
    impl Tables {
        fn new() -> Tables {
            Tables {
                small: zeroed().unwrap(),
                entries: zeroed().unwrap(),
                joint: zeroed().unwrap(),
                space: zeroed().unwrap(),
            }
        }
        /// Builds them for codes of so many bits, or for a static block, where the last block has left junk. The end of the block has one of the
        /// longest codes.
        fn build(&mut self, r: &mut Random, mut litlen: Vec<usize>, offset: Vec<usize>) {
            let Tables { small, entries, joint, space } = self;
            let last = (0..286).max_by_key(|&i| litlen[i]).unwrap();
            litlen.swap(EOB, last);
            let next: Vec<u8> = (0..100).map(|_| r.next() as u8).collect();
            let mut r1 = Random::new(r.next());
            let mut junk = junk(&mut r1, &next);
            spoil(&mut **entries, &mut junk);
            spoil(&mut **joint, &mut junk);
            spoil(&mut small.litlen, &mut junk);
            spoil(&mut small.offset, &mut junk);
            spoil(&mut **space, &mut junk);
            if r.below(10) == 0 {
                small.set_static();
            } else {
                small.codes.set(286, 316, |sym| if sym < 286 { litlen[sym] } else { offset[sym - 286] });
            }
            small.build(None); // for the offsets, and for the other loop
            let shortest = (1..16).find(|&n| small.codes.litlen().count(n) != 0).unwrap();
            let zeros = joint[..LITERALS].to_vec();
            build((entries, joint), &mut small.codes, space, shortest);
            assert!(joint[..LITERALS] == zeros, "Other blocks need the zeros there.");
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
            if r.below(10) == 0 {
                // No more bits can follow each other than those of a match whose offset has the longest code and the most extra bits, and of one with
                // as many extra bits that just fits into the index.
                let n = 1 + r.below(8);
                litlen = (0..286).map(|i| if (265 - (1 << n)..265).contains(&i) { n } else { 0 }).collect();
                let bits = |i| match i {
                    0..14 => 0,
                    28 => 15,
                    29 => 1,
                    _ => 29 - i,
                };
                offset = (0..30).map(bits).collect();
                offset.swap(29, 17 + n);
            }
            self.build(r, litlen, offset);
        }
        /// Matches of about 20 bytes, and near ones of 3 and 4, which can follow them where the first 32 KB end
        fn border(&mut self, r: &mut Random) {
            let bits = |i| match i {
                0 | 1 => 4,
                257 | 258 => 2,
                268..=270 => 3,
                _ => 0,
            };
            let offset = |i| 2 * matches!(i, 2 | 3 | 8 | 9) as usize;
            self.build(r, (0..286).map(bits).collect(), (0..30).map(offset).collect());
        }
        fn careful(&self) -> View<'_> {
            View { litlen: &[], small: &self.small }
        }
        /// An input in which each symbol is as likely as any other, up to the end of the block. In random bytes, the longest codes hardly ever
        /// come up.
        fn symbols(&self, r: &mut Random, len: usize) -> Vec<u8> {
            let codes = &self.small.codes;
            // The code of each symbol, and how many bits that has and what is behind it
            let list = |code: Code| {
                let (mut v, mut all) = (0, vec![]);
                for n in 1..=MAX_CODELEN {
                    for &symbol in code.of_length(n) {
                        let extra = if symbol <= EOB as u16 { 0 } else { codes.constants.other(symbol) & 15 };
                        all.push((symbol as usize, (v as u16).reverse_bits() as u64, n as u32, extra));
                        v += 1 << (16 - n);
                    }
                }
                all
            };
            let (mut litlen, offset) = (list(codes.litlen()), list(codes.offset()));
            let end = litlen.remove(litlen.iter().position(|x| x.0 == EOB).unwrap());
            let (mut data, mut buf, mut bits, mut next) = (vec![], 0, 0, &litlen);
            let mut num = r.size(1 << 15);
            while data.len() < len {
                let i = if num == 0 { usize::MAX } else { r.below(next.len().max(1)) };
                let &(symbol, code, n, extra) = next.get(i).unwrap_or(&end);
                num = num.saturating_sub(1);
                buf |= (code | r.next() % (1 << extra) << n) << bits;
                bits += n + extra;
                next = if (EOB + 1..286).contains(&symbol) { &offset } else { &litlen };
                while bits >= 8 {
                    data.push(buf as u8);
                    (buf, bits) = (buf >> 8, bits - 8);
                }
            }
            data
        }
    }

    /// Each entry says the same as the codes, and has as much as fits into it.
    #[test]
    fn entries_agree_with_codes() {
        let (mut r, mut t) = (Random::new(1), Tables::new());
        for _ in 0..if cfg!(miri) { 5 } else { 300 } {
            t.random(&mut r);
            let mask = t.small.codes.joint as u64;
            let bits = mask.count_ones();
            for i in (0..=mask).step_by(if cfg!(miri) { 101 } else { 1 }) {
                let b = i | r.next() << bits;
                let mut e = t.entries[i as usize];
                let Symbol { entry, len, offset, bits: all } = t.careful().symbol(b);
                let is_literal = |entry: u32| entry >> 6 & 3 == 1;
                if e == LONG {
                    assert!(entry >> 9 & 15 > bits || len == 0 && all > bits);
                    e = u32::from_ne_bytes(*chunk(
                        &t.joint[..],
                        long(false, ((b as u32).reverse_bits() >> 17) as usize),
                    ));
                }
                if e == END {
                    // This is the end of the block, or there is no such code.
                    assert!(!is_literal(entry) && entry & NO_OFFSET != 0);
                    continue;
                }
                assert!(is_literal(entry) || entry & NO_OFFSET == 0);
                let place = |bits: u32, e: u32| e.wrapping_sub(bits >> (e >> 6 & 15)) as i32 >> 16;
                let (x, n) = (place((b as u32).rotate_right(e & 31), e), e >> 10 & 31);
                if n == 0 {
                    // a length
                    let number = place((b as u32) << (e.wrapping_neg() & 31), e).wrapping_neg() as u32;
                    assert_eq!((number, e & 63), (len, entry & 63));
                    let code = t.small.offset[(b >> (e & 63)) as usize % 256];
                    let fits = (e & 63) + (code >> 9 & 15) <= bits && code & tables::LONG == 0;
                    let is_near = code >> 16 < len.min(16) || code & 63 == 1;
                    assert!(!fits || len > 31 || is_near);
                } else if x < 0 {
                    assert_eq!((e & 63, n, -x), (all, len, offset as i32));
                    assert!(offset >= len.min(16) && all - (offset.max(5) - 1).ilog2() < bits + 1);
                } else {
                    let mut used = 0;
                    for literal in &t.joint[x as usize..][..n as usize] {
                        let Symbol { entry, bits, .. } = t.careful().symbol(b >> used);
                        assert_eq!((is_literal(entry), entry >> 16 & 0xff), (true, *literal as u32));
                        used += bits;
                    }
                    assert_eq!(used, e & 63);
                    let Symbol { entry, bits: more, .. } = t.careful().symbol(b >> used);
                    assert!(n == 2 || !is_literal(entry) || used + more > bits);
                }
            }
        }
    }

    /// Matches of any length are right, also those that overlap, and near the end of the output. Not much is written behind them.
    #[test]
    fn copies() {
        let (mut r, mut small) = (Random::new(1), zeroed::<Small>().unwrap());
        small.set_static();
        for offset in 1..=2 * NEAR {
            for len in (3..=MAX_MATCH).step_by(if cfg!(miri) { 51 } else { 1 }) {
                let end = offset + len;
                for size in [end, end + 1 + r.below(MATCH_ROOM), offset + NEAR + MATCH_ROOM, end + 1000] {
                    let mut out: Vec<u8> = (0..size.max(end)).map(|_| r.next() as u8).collect();
                    let mut right = out.clone();
                    for i in offset..end {
                        right[i] = right[i - offset];
                    }
                    copy(&small.codes.constants.rows, &mut out, offset, len);
                    assert!(out[..end] == right[..end], "{len} bytes from {offset} in front of them");
                    let behind = (offset + MATCH_ROOM).min(out.len());
                    assert!(out[behind..] == right[behind..]);
                }
            }
        }
    }

    /// Some blocks are for the other loop: those with hardly any matches, those where most tokens are the same, and those with less than two offsets.
    #[test]
    fn choice_of_blocks() {
        if !WORKS {
            return;
        }
        let (mut small, mut large) = (zeroed::<Small>().unwrap(), zeroed::<Large>().unwrap());
        let mut is_for = |litlen: &[(core::ops::Range<usize>, usize)], (offsets, bits): (usize, usize)| {
            if litlen.is_empty() {
                small.set_static();
            } else {
                small.codes.set(286, 316, |sym| match litlen.iter().find(|x| x.0.contains(&sym)) {
                    Some(x) => x.1,
                    None => bits * (286..286 + offsets).contains(&sym) as usize,
                });
            }
            small.build_for(Some(&mut large), true);
            small.codes.joint != 0
        };
        // The end of the block is behind the literals, and has as many bits.
        let half = [(129..257, 8), (257..265, 4)];
        assert!(is_for(&half, (16, 4)) && is_for(&half, (2, 1)) && is_for(&[], (0, 0)));
        assert!(!is_for(&half, (1, 1)) && !is_for(&half, (0, 0)));
        assert!(!is_for(&[(132..260, 7)], (16, 4)));
        // Three quarters are literals. That is too much if the nearest offsets have codes of one bit.
        let more = [(65..257, 8), (257..261, 4)];
        assert!(is_for(&more, (16, 4)) && !is_for(&more, (2, 1)));
        assert!(is_for(&[more[0].clone(), more[1].clone(), (290..292, 1)], (0, 0)));
        // Only literals, but few of them, so that the end has as many bits as each one
        assert!(!is_for(&[(249..257, 3)], (2, 1)));
        let same = [(255..257, 2), (285..286, 1)];
        assert!(is_for(&same, (16, 4)) && !is_for(&same, (2, 1)));
    }

    /// Any input gives the same as one symbol after the other with all checks: the same bytes, the same error, and the same places where it stops.
    /// SEEDS=100000 is for more of them than usual.
    #[test]
    fn same_as_careful() {
        let more = std::env::var("SEEDS").map_or(0, |s| s.parse().unwrap());
        let (mut r, mut t) = (Random::new(1), Tables::new());
        let mut lens = [0; 4];
        for round in 0..if cfg!(miri) { 20 } else { more.max(5000) } {
            let is_border = r.below(8) == 0;
            if is_border {
                t.border(&mut r)
            } else {
                t.random(&mut r)
            }
            // Where the output starts, how much of it there may be, and whether this is a stream
            let near = r.below(300);
            let at =
                [0, near, HISTORY - near, HISTORY, HISTORY + near, 3 * HISTORY][if is_border { 2 } else { r.below(6) }];
            let is_stream = r.below(2) != 0;
            let max = (at + if is_border { HISTORY } else { r.size(1 << 17) }).max(if is_stream { 0 } else { START });
            let size = max + if is_stream { single::ROOM.max(START) } else { 0 };
            // The input. Behind its end, there can be more, or nothing.
            let len = r.size(if cfg!(miri) { 100 } else { 60_000 });
            let mut data: Vec<u8> = if r.below(2) == 0 {
                t.symbols(&mut r, len + PAD)
            } else {
                (0..len + PAD).map(|_| r.next() as u8).collect()
            };
            let rest = [Rest::Nothing, Rest::Short, Rest::Last, Rest::Unknown][r.below(2) + 2 * is_stream as usize];
            if rest == Rest::Nothing || r.below(2) == 0 {
                data[len..].fill(0);
            }
            let pos = r.below(8 * len.min(3) + 1) as u64;
            let start: Vec<u8> = (0..size).map(|i| (i ^ i >> 8) as u8).collect();
            let decode = |t: &mut Tables, way: u32| {
                let (mut s, mut found) = (Input::new(&data, pos, rest), start.clone());
                let mut out = Output::new(&mut found, at, max);
                let result = if way == 1 {
                    single::decode(&t.small, None, &mut s, &mut out)
                } else {
                    let mut most = usize::MAX;
                    if way == 2 {
                        run((&mut t.entries, &mut t.joint), &t.small, &mut s, &mut out);
                        most = 2 * ROUND; // It leaves only a few symbols.
                    }
                    loop {
                        if out.at > out.max + s.past {
                            break Err(NoSpace);
                        }
                        most = most.checked_sub(1).expect("the loop has stopped too early");
                        match careful(&t.careful(), &mut s, &mut out) {
                            Ok(false) => {}
                            result => break result.map(|_| ()),
                        }
                    }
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
                    // Not much is written behind that. (The other loop can go past the end of the input first.)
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
