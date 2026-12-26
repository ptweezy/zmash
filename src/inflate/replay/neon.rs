//! The replay for NEON, with groups of 8 records, which stay in registers
use super::groups::*;
use super::*;
use crate::cpu::hidden;
use crate::mem::*;
use core::arch::aarch64::*;

const G: usize = 8;
/// Multiplying by this adds up numbers that are in one register. (There is no carry: all sums are below 2^16.)
const EACH: u64 = 0x0001_0001_0001_0001;
/// The highest bit of the byte that each record has
const ONE_BIT: u64 = 0x8080_8080_8080_8080;
/// From how many on, `Large::matches` of more than 16 bytes, and of more than 32, are many
const OFTEN: [u32; 2] = [(1 << 16) / 24, (1 << 16) / 16];

/// What a group does, without knowing where it starts: 16 bits per record
#[derive(Clone, Copy)]
struct Group {
    /// How many bytes of output there are, and how many of them are literals
    size: uint16x8_t,
    literals: uint16x8_t,
    /// How far back the bytes to copy are. For records without a match, that is some place that can be read.
    offset: uint16x8_t,
    /// The match's offset, or 0 if there is none, or if it is too large
    reach: uint16x8_t,
    /// The literals: 32 bits per record
    text: [uint16x8_t; 2],
    /// One byte for each record, whose highest bit is set if it needs more than the usual copy, or if it is something else
    special: u64,
}

/// Where the output of the records goes, and where it comes from: 16 bits for each, in two registers. (With one number for each
/// register, the compiler does the sums for both at once, in a vector. Moving them there and back costs 5% of the time.)
#[derive(Clone, Copy)]
struct Places {
    start: u128,
    to: u128,
    from: u128,
}

/// Number k of eight (a shift of all 128 bits would take more instructions if k isn't a constant)
#[inline(always)]
fn pick(v: u128, k: usize) -> usize {
    (if k < 4 { v as u64 } else { (v >> 64) as u64 } >> (16 * (k % 4))) as u16 as usize
}

#[target_feature(enable = "neon")]
#[inline]
fn halves(v: uint16x8_t) -> [u64; 2] {
    let v = vreinterpretq_u64_u16(v);
    [vgetq_lane_u64::<0>(v), vgetq_lane_u64::<1>(v)]
}
#[inline(always)]
fn whole(v: [u64; 2]) -> u128 {
    v[0] as u128 | (v[1] as u128) << 64
}
#[target_feature(enable = "neon")]
#[inline]
fn vector(v: u128) -> uint16x8_t {
    vreinterpretq_u16_u64(vcombine_u64(vcreate_u64(v as u64), vcreate_u64((v >> 64) as u64)))
}
#[target_feature(enable = "neon")]
#[inline]
fn set(v: u32) -> uint16x8_t {
    vdupq_n_u16(v as u16)
}
/// [`hidden`] for these
#[target_feature(enable = "neon")]
#[inline]
fn hide(v: uint16x8_t) -> uint16x8_t {
    vreinterpretq_u16_u8(hidden(vreinterpretq_u8_u16(v)))
}
/// Which matches are longer than what is copied, or repeat what they have written themselves: one byte for each. The same goes for
/// records that are neither literals nor a match: they have a size, but nothing else.
#[target_feature(enable = "neon")]
#[inline]
fn too_long(size: uint16x8_t, literals: uint16x8_t, reach: uint16x8_t, copied: uint16x8_t) -> u64 {
    bytes(vcgtq_u16(size, vaddq_u16(literals, vminq_u16(reach, copied))))
}
/// How far copies in steps of 32 bytes can be right
#[target_feature(enable = "neon")]
#[inline]
fn in_steps(reach: uint16x8_t) -> uint16x8_t {
    vqaddq_u16(reach, vbicq_u16(reach, set(31)))
}
#[target_feature(enable = "neon")]
#[inline]
fn bytes(v: uint16x8_t) -> u64 {
    vget_lane_u64::<0>(vreinterpret_u64_u8(vmovn_u16(v)))
}

/// `copied` is how many bytes every record gets at first.
#[target_feature(enable = "neon")]
#[inline]
fn prepare(e: &[u32; G], c: &[u32; G], x: &[u32; G], copied: uint16x8_t) -> Group {
    let load = |v: &[u32; 8]| {
        let v = v.as_chunks::<4>().0;
        (load128_32(&v[0]), load128_32(&v[1]))
    };
    let low = |a, b| vuzp1q_u16(vreinterpretq_u16_u32(a), vreinterpretq_u16_u32(b));
    let high = |a, b| vuzp2q_u16(vreinterpretq_u16_u32(a), vreinterpretq_u16_u32(b));
    let ((e0, e1), (c0, c1), (x0, x1)) = (load(e), load(c), load(x));
    let (el, eh, xh) = (low(e0, e1), high(e0, e1), high(x0, x1));

    // The offsets (see `offset_x`)
    let extra = |c, x| {
        let c = vshlq_u32(c, vreinterpretq_s32_u32(vsubq_u32(vdupq_n_u32(32), x)));
        vshlq_u32(c, vreinterpretq_s32_u32(vshrq_n_u32::<8>(x)))
    };
    let offset = vaddq_u16(low(extra(c0, x0), extra(c1, x1)), xh);

    // The number of literals and the length. For a long match, they are 3 and the length - 3. Without a match, there may be another
    // literal: `x` has the bit for that in the same place as the entry has NO_OFFSET.
    let none = vtstq_u16(el, set(NO_OFFSET));
    let num_first = vshlq_n_u16::<8>(el); // in the two highest bits
    let num = vshrq_n_u16::<14>(num_first);
    let is_long = vceqq_u16(num, set(3));
    let num = vsraq_n_u16::<8>(num, vandq_u16(vandq_u16(el, xh), set(NO_OFFSET)));
    let size = vsraq_n_u16::<8>(num, vbicq_u16(eh, none));
    let literals = vbicq_u16(num, is_long);
    // That one goes behind the one or two of the entry. (What is behind the last one doesn't matter.)
    let two = vbslq_u16(vcltzq_s16(vreinterpretq_s16_u16(num_first)), eh, vsliq_n_u16::<8>(eh, xh));
    let text = [vzip1q_u16(two, xh), vzip2q_u16(two, xh)];
    let reach = vbicq_u16(offset, none);
    // One byte for each record: its highest bit is that of `too_long`, and bit 5 says whether the entry is `OPEN`. (Hidden, or else the
    // compiler makes four instructions and a constant of these two.)
    let special = vcgtq_u16(size, vaddq_u16(literals, vminq_u16(reach, copied)));
    let special = vshrn_n_u16::<8>(hide(vsriq_n_u16::<1>(special, el)));
    let special = vget_lane_u64::<0>(vreinterpret_u64_u8(special));
    Group { size, literals, offset, reach, text, special }
}

/// Finds offsets that may be too large in a group that starts at `begin`. (Without a match, the offset is one that may be too large
/// for this place, too.)
#[target_feature(enable = "neon")]
#[inline]
fn at_the_start(g: Group, begin: u64) -> Group {
    let begin = set(begin as u32);
    let bad = vcgtq_u16(g.reach, begin);
    Group { offset: vminq_u16(g.offset, begin), reach: vbicq_u16(g.reach, bad), special: g.special | bytes(bad), ..g }
}

/// Writes the output of a group, and copies SIZE bytes for every record. All arguments are in registers. Returns how many records
/// are done.
#[target_feature(enable = "neon")]
#[inline]
fn write<const SIZE: usize>(w: &mut Window, [mut text, text2]: [uint16x8_t; 2], p: Places) -> Option<usize> {
    let split = |v: u128| [v as u64, (v >> 64) as u64];
    let ([mut start, start2], [mut to, to2], [mut from, from2]) = (split(p.start), split(p.to), split(p.from));
    if SIZE < 64 {
        write_half::<SIZE>(w, text, start, to, from)?;
        write_half::<SIZE>(w, text2, start2, to2, from2)?;
        return Some(G);
    }
    // With so many copies, a loop is as fast, and shorter. An XOR with what differs turns one half into the other one: if the compiler saw
    // which one comes when, it would write down both rounds.
    let (a, b, c, d) = (start ^ start2, to ^ to2, from ^ from2, veorq_u16(text, text2));
    for _ in 0..hidden(2u32) {
        write_half::<SIZE>(w, text, start, to, from)?;
        (start, to, from, text) = (start ^ a, to ^ b, from ^ c, veorq_u16(text, d));
    }
    Some(G)
}

/// The same for the four records of one half
#[target_feature(enable = "neon")]
#[inline]
fn write_half<const SIZE: usize>(w: &mut Window, text: uint16x8_t, start: u64, to: u64, from: u64) -> Option<()> {
    macro_rules! write {
        ($($k:literal)*) => {$(
            let part = |v: u64| (v >> (16 * $k)) as u16 as usize;
            *room(w, part(start))? = vgetq_lane_u32::<$k>(vreinterpretq_u32_u16(text)).to_le_bytes();
            if SIZE == 16 {
                let bytes = read::<16>(w, part(from))?;
                *room(w, part(to))? = bytes;
            } else {
                let bytes = read::<32>(w, part(from))?;
                *room(w, part(to))? = bytes;
            }
            if SIZE == 64 {
                let bytes = read::<32>(w, part(from) + 32)?;
                *room(w, part(to) + 32)? = bytes;
            }
        )*};
    }
    write!(0 1 2 3);
    Some(())
}

/// Copies what is behind the first 64 bytes of the matches in `long` (one byte for each record). Then the usual copies can follow:
/// those of the records in front of a long match don't reach that far, and those behind it overwrite what this writes too much.
/// Returns `None` if that isn't possible, because a match needs what the group writes itself, or a record is something else. The group
/// starts at `begin`.
#[target_feature(enable = "neon")]
#[inline]
fn ends(w: &mut Window, g: Group, p: Places, begin: u64, mut long: u64) -> Option<()> {
    let len = vsubq_u16(g.size, g.literals);
    let end = vaddq_u16(vector(p.from), len);
    if long & bytes(vorrq_u16(vcgtq_u16(end, set(begin as u32)), vceqzq_u16(g.reach))) != 0 {
        return None;
    }
    long &= ONE_BIT;
    while long != 0 {
        let k = long.trailing_zeros() as usize / 8;
        copy_rest(w, pick(p.to, k), pick(p.from, k));
        long &= long - 1;
    }
    Some(())
}

/// Writes the output of a group for which that isn't possible. Returns how many records are done.
#[target_feature(enable = "neon")]
#[cold]
#[inline(never)]
fn special(rows: &Rows, w: &mut Window, g: &Group, p: &Places) -> usize {
    let len = vsubq_u16(g.size, g.literals);
    // The first matches of the output can come from their own group, so what counts is where each one is.
    let reach = vbicq_u16(g.reach, vcgtq_u16(g.reach, vector(p.to)));
    let other = bytes(vandq_u16(vceqzq_u16(reach), vtstq_u16(len, len)));
    let mut l = List::<G>::NEW;
    for (to, v) in l.text.as_chunks_mut::<4>().0.iter_mut().zip(g.text) {
        store128_32(to, vreinterpretq_u32_u16(v));
    }
    // (`p.from` isn't right for those: see `at_the_start`.)
    let from = vsubq_u16(vector(p.to), g.offset);
    let all = [vector(p.start), vector(p.to), from, len, reach];
    for (to, v) in [&mut l.start, &mut l.to, &mut l.from, &mut l.len, &mut l.offset].into_iter().zip(all) {
        store128_16(to, v);
    }
    one_by_one(rows, w, &l, |k| k, other.trailing_zeros() as usize / 8, false).unwrap_or(0)
}

/// See [`drive`]. The records of a group get copies of 16 bytes if no match among them is longer than `short[0]`, or of 32 if none is
/// longer than `short[1]`, or else of 64.
#[target_feature(enable = "neon")]
fn work(
    t: &Large,
    rows: &Rows,
    short: [u32; 2],
    w: &mut Window,
    limit: usize,
    records: &mut Records,
    at: &mut usize,
) -> bool {
    let short = short.map(|n| set(n));
    let mut begin = *at as u64;
    // A group that does nothing in front of the first one. (If its records copied what they have just written, it would take long.)
    let nothing = set(0);
    let offset = set(DUMMY_OFFSET as u32);
    let mut group = Group { size: nothing, literals: nothing, offset, reach: nothing, text: [nothing; 2], special: 0 };
    let mut i = records.from;
    loop {
        // The next group is looked at before this one's output is written. So it will be known in time how much that one has to
        // copy, and the CPU loses little time if it has guessed wrong.
        let mut next = group;
        let is_last = i >= records.to;
        if !is_last {
            // Whether it has to be completed is found out together with the rest: a look of its own at the entries takes longer.
            let [e, c, x] = records.group(i);
            loop {
                next = prepare(e, c, x, short[0]);
                if next.special & (ONE_BIT >> 2) == 0 {
                    break;
                }
                complete(t, [e, c, x]);
            }
        }
        let mut g = group;
        // (Hidden, or else the compiler replaces the shifts below by multiplications with one more constant.)
        let sums = halves(g.size).map(|size| hidden(size.wrapping_mul(EACH)));
        let middle = begin + (sums[0] >> 48);
        let end = middle + (sums[1] >> 48);
        if end > limit as u64 {
            break;
        }
        let start = whole([
            (sums[0] << 16).wrapping_add(begin.wrapping_mul(EACH)),
            (sums[1] << 16).wrapping_add(middle.wrapping_mul(EACH)),
        ]);
        let to = start.wrapping_add(whole(halves(g.literals)));
        if begin < WINDOW_SIZE as u64 {
            g = at_the_start(g, begin);
        }
        let from = to.wrapping_sub(whole(halves(g.offset)));
        let places = Places { start, to, from };
        let done = if g.special & ONE_BIT == 0 {
            write::<16>(w, g.text, places)
        } else if too_long(g.size, g.literals, g.reach, short[1]) == 0 {
            write::<32>(w, g.text, places)
        } else {
            // (Hidden, so that this number isn't in a register all the time.)
            let long = too_long(g.size, g.literals, in_steps(g.reach), hide(set(64)));
            if long == 0 || ends(w, g, places, begin, long).is_some() {
                write::<64>(w, g.text, places)
            } else {
                Some(special(rows, w, &{ group }, &{ places }))
            }
        };
        let done = done.unwrap_or(0);
        // (The group begins G records in front of the next one.)
        records.from = i + done - G;
        if done != G {
            *at = pick(start, done);
            return false;
        }
        begin = end;
        if is_last {
            break;
        }
        group = next;
        i += G;
    }
    *at = begin as usize;
    true
}

simd_fn! { Neon = "neon"; pub(super) fn replay(t: &Large, rows: &Rows, records: Records, out: &mut Output) -> usize {
    // If there are many longer matches, the CPU can't guess which groups have some. Then all of them get the longer copies.
    let [_, more, most] = t.matches;
    let short = [if more + most > OFTEN[0] { 0 } else { 16 }, if most > OFTEN[1] { 0 } else { 32 }];
    drive(records, out, |w, limit, records, at| work(t, rows, short, w, limit, records, at))
} }
