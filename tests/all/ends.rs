//! Where the input or the room for the output ends, next to what decoders do in steps
use super::pieces::check_with;
use crate::util::check::{FORMATS, Tester};
use crate::util::harness::{all_cases, random_cases};
use crate::util::pieces::Cuts;
use crate::util::random::{self, Filler, literals};
use crate::util::rng::Rng;
use crate::util::stream::*;
use crate::util::subject::{self, Decompressor};
use zmash::DecompressError::{BadData, NoSpace, Truncated};
use zmash::{Decompressed, Format};

/// Of the CPU's features, only those of the fast loops count here: all, or as few as possible.
fn few_variants(t: &mut Tester) {
    let (all, least) = (t.variants[0], *t.variants.iter().min().unwrap());
    t.variants = if all == least { vec![all] } else { vec![all, least] };
}

/// A symbol that doesn't leave a loop's usual ways: the longest, the shortest, or any other one
fn symbol(r: &mut Rng, s: &mut Stream, c: &Codes) {
    let literals: Vec<usize> = c.litlen.symbols().filter(|&s| s < EOB).collect();
    let mut lengths: Vec<usize> = c.litlen.symbols().filter(|&s| s > EOB && s < 286).collect();
    let mut offsets: Vec<usize> =
        c.offset.symbols().filter(|&o| o < 30 && OFFSETS[o].0 as usize <= s.out.len()).collect();
    if !literals.is_empty() && (r.one_in(4) || lengths.is_empty() || offsets.is_empty()) {
        s.literal(c, r.pick(&literals) as u8);
        return;
    }
    if lengths.is_empty() || offsets.is_empty() {
        return;
    }
    let kind = r.below(4);
    if kind < 2 {
        let order = |bits: u8| if kind == 0 { !bits } else { bits };
        lengths.sort_by_key(|&s| order(c.litlen.len[s] + LENGTHS[s - 257].1));
        offsets.sort_by_key(|&s| order(c.offset.len[s] + OFFSETS[s].1));
        lengths.truncate(1);
        offsets.truncate(1);
    }
    let (len_sym, offset_sym) = (r.pick(&lengths), r.pick(&offsets));
    let (first, extra) = OFFSETS[offset_sym];
    let most = (s.out.len() - first as usize).min((1 << extra) - 1);
    let offset_extra = if r.one_in(2) { most } else { r.below(most + 1) } as u32;
    let len_most = (1 << LENGTHS[len_sym - 257].1) - 1;
    let len_extra = if r.one_in(2) { len_most } else { r.range(0, len_most as usize) as u32 };
    s.matched(c, Match { len_sym, len_extra, offset_sym, offset_extra });
}

/// Something with so many bytes of output and about so many of input
fn front(r: &mut Rng, s: &mut Stream, input: usize, output: usize) {
    let mut data = vec![0; input.min(output)];
    r.fill(&mut data);
    if !data.is_empty() {
        data.chunks(65535).for_each(|d| s.stored(false, 0, d));
    }
    if s.out.len() < output {
        let c = Codes::fixed();
        s.begin(false, 1);
        while s.out.len() < output {
            let left = output - s.out.len();
            if left < 3 || s.out.is_empty() {
                let b = r.byte();
                s.literal(&c, b);
            } else {
                let most = s.out.len().min(32768);
                let offset = r.range(1, most);
                s.matched(&c, Match::new(left.min(258), offset));
            }
        }
        s.end(&c);
    }
}

/// How large what comes first is, so that the end is in all kinds of buffers
fn sizes(r: &mut Rng) -> [usize; 2] {
    let input = match r.below(6) {
        0 | 1 => 0,
        2 => r.below(1000),
        3 | 4 => r.range(900, 1100),
        _ => r.range(8000, 12_000),
    };
    let output = match r.below(6) {
        0 => 0,
        1 => r.below(2000),
        2 => r.range(1700, 2100),
        3 => r.range(2100, 9000),
        4 => r.range(32_000, 33_000),
        _ => r.range(65_000, 67_000),
    };
    [input, output.max(input)]
}

/// Decodes a stream whose input ends at each of its last bytes, or the room at each of the last bytes of its output, or both. `input` and
/// `output` say how many these are. Also in pieces that end there
fn check_ends(t: &mut Tester, format: Format, s: &Stream, [input, output]: [usize; 2]) {
    let stream = wrap(format, &s.bytes, &s.out);
    let (len, total) = (stream.len(), s.out.len());
    let output = output.min(total);
    t.check_valid(format, &stream, &s.out);
    for n in len.saturating_sub(input)..len {
        let room = total + t.rng.skewed(400);
        t.check_error(format, &stream[..n], room, Truncated);
    }
    for less in 1..=output {
        t.check_error(format, &stream, total - less, NoSpace);
    }
    let longer = [&stream[..], &[0x55; 64]].concat();
    for _ in 0..60 {
        let (n, room) = (len + 20 - t.rng.below(len.min(100)), total + 40 - t.rng.below(total.min(340) + 1));
        t.check(format, &longer[..n], room);
    }
    let v = t.judge(format, &stream, total);
    for n in len.saturating_sub(input)..=len {
        let less = t.rng.below(output + 1);
        let out = t.rng.pick(&[Cuts::Whole, Cuts::Every(1 + less), Cuts::Random(300), Cuts::Once(total - less)]);
        t.check_in_pieces(format, &stream, total, &v, [Cuts::Once(n), out]);
    }
    for less in 0..=output {
        let input = t.rng.pick(&[Cuts::Whole, Cuts::Every(1 + less / 8), Cuts::Once(len - less.min(len))]);
        t.check_in_pieces(format, &stream, total, &v, [input, Cuts::Once(total - less)]);
    }
}

/// The input ends at every byte of what the last symbols need, or the room anywhere in their output, or both.
#[test]
fn last_symbols() {
    random_cases(24, |t| {
        few_variants(t);
        let r = &mut t.rng;
        let format = if r.one_in(4) { r.pick(&FORMATS) } else { Format::Raw };
        let mut s = Stream::new();
        let [input, output] = sizes(r);
        front(r, &mut s, input, output);
        let c = if r.one_in(8) { Codes::fixed() } else { Codes::extreme(r) };
        s.begin(true, if c.fixed { 1 } else { 2 });
        if !c.fixed {
            s.header(r, &c);
        }
        let most = r.pick(&[80, 80, 1000]);
        for _ in 0..r.skewed(most) {
            symbol(r, &mut s, &c);
        }
        s.end(&c);
        s.finish();
        check_ends(t, format, &s, [70, 300]);
    });
}

/// Literals of static blocks: many with 8 bits in a row, which decoders may take several of at once, or a few with 9. And matches
fn static_symbols(r: &mut Rng, s: &mut Stream) {
    let c = Codes::fixed();
    match r.below(8) {
        0..5 => {
            let run = if r.one_in(2) { r.range(1, 10) } else { 7 * r.range(1, 4) + r.below(3) - 1 };
            for _ in 0..run {
                let b = if r.one_in(4) { r.pick(&[0, 0x0f, 0x10, 0x8f]) } else { r.below(0x90) as u8 };
                s.literal(&c, b);
            }
        }
        5 => {
            for _ in 0..r.range(1, 3) {
                let b = if r.one_in(4) { r.pick(&[0x90, 0xff]) } else { r.range(0x90, 0xff) as u8 };
                s.literal(&c, b);
            }
        }
        _ if !s.out.is_empty() => {
            let (len, most) = (r.range(3, 258), s.out.len().min(32768));
            let len = r.pick(&[3, 4, 10, 11, 18, 258, len]);
            let offset = if r.one_in(2) { r.range(1, most.min(20)) } else { r.range(1, most) };
            s.matched(&c, Match::new(len, offset));
        }
        _ => {}
    }
}

/// The same with up to three static blocks at the end, and with one wrong bit there, which mostly makes other symbols of it
#[test]
fn static_symbols_at_the_end() {
    random_cases(60, |t| {
        few_variants(t);
        let r = &mut t.rng;
        let format = if r.one_in(4) { r.pick(&FORMATS) } else { Format::Raw };
        let mut s = Stream::new();
        let [input, output] = sizes(r);
        front(r, &mut s, input, output);
        for more in (0..r.range(1, 3)).rev() {
            s.begin(more == 0, 1);
            for _ in 0..r.skewed(10) {
                static_symbols(r, &mut s);
            }
            s.end(&Codes::fixed());
        }
        s.finish();
        check_ends(t, format, &s, [45, 60]);
        let (mut stream, total) = (wrap(format, &s.bytes, &s.out), s.out.len());
        for _ in 0..30 {
            let (at, bit) = (stream.len() - 1 - t.rng.below(stream.len().min(40)), 1 << t.rng.below(8));
            let room = total + t.rng.below(300);
            stream[at] ^= bit;
            t.check(format, &stream, room);
            stream[at] ^= bit;
        }
    });
}

/// A block whose last match goes past a place where decoders may look what else there is to do, with the end of the room between
/// the two, and with more input behind the stream
#[test]
fn room_ends_in_the_last_match() {
    all_cases(4 * 12, |t| {
        let (step, format) = ([4096, 8192, 12288, 16384][t.case as usize % 4], FORMATS[t.case as usize / 4 % 3]);
        let kind = 1 + t.case as u32 / 12 % 2;
        for before in [step, step - 1, step - 2, step - 100, step - 250] {
            let r = &mut t.rng;
            let c = if kind == 1 { Codes::fixed() } else { random::all_symbols(r) };
            let mut s = Stream::new();
            s.begin(true, if c.fixed { 1 } else { 2 });
            if !c.fixed {
                s.header(r, &c);
            }
            literals(r, &mut s, &c, before);
            s.matched(&c, Match::new(258, 1 + r.below(300)));
            s.end(&c);
            s.finish();
            let mut stream = wrap(format, &s.bytes, &s.out);
            let read = stream.len();
            stream.resize(read + 20_000, 0x55);
            for i in 0..t.variants.len() {
                subject::limit_features(t.variants[i]);
                let mut d = Decompressor::new();
                let (written, some) = (s.out.len(), t.rng.range(before, s.out.len()));
                for room in [before, step - 1, step, step + 1, some, written - 1, written, written + 1] {
                    let mut out = vec![0; room];
                    let found = d.decompress(format, &stream, &mut out);
                    let right = if room < written { Err(NoSpace) } else { Ok(Decompressed { read, written }) };
                    assert_eq!(
                        found, right,
                        "room for {room} of {written} bytes, {before} in front, block of type {kind}"
                    );
                    assert!(found.is_err() || out[..written] == s.out);
                }
            }
            subject::limit_features(!0);
        }
    });
}

/// Blocks without any output, one behind the other: static, stored, or dynamic
fn empty_blocks(r: &mut Rng, s: &mut Stream, count: usize, last: bool) {
    let c = Codes::fixed();
    let kind = r.below(4);
    let other = if kind == 2 { Some(Codes::extreme(r)) } else { None };
    for i in 0..count {
        let is_last = last && i + 1 == count;
        match if kind == 3 { r.below(2) } else { kind } {
            0 => {
                s.begin(is_last, 1);
                s.end(&c);
            }
            1 => s.stored(is_last, 0, &[]),
            _ => {
                let c = other.as_ref().unwrap();
                s.begin(is_last, 2);
                s.header(r, c);
                s.end(c);
            }
        }
    }
}

/// Static blocks that end close to the place where a decoder may take other tables for the rest, with flushes and blocks of all kinds
/// around them, and the room ending exactly there
#[test]
fn static_blocks_near_8_kb() {
    random_cases(30, |t| {
        few_variants(t);
        let r = &mut t.rng;
        let mut s = Stream::new();
        let mut places = Vec::new();
        let count = r.range(1, 4);
        for i in 0..count {
            let empty = r.pick(&[0, 0, 1, 2, 30]);
            empty_blocks(r, &mut s, empty, false);
            if r.one_in(4) {
                let size = r.skewed(300);
                let mut data = vec![0; size];
                r.fill(&mut data);
                s.stored(false, 0, &data);
            }
            let c = Codes::fixed();
            let start = s.out.len();
            let is_last = i + 1 == count && r.one_in(2);
            s.begin(is_last, 1);
            let size = match r.below(4) {
                0 => r.range(8192 - 20, 8192 + 20),
                1 => r.range(8192 - 300, 8192 + 340),
                2 => r.range(2 * 8192 - 300, 2 * 8192 + 340),
                _ => r.range(8192, 30_000),
            };
            let mut f = Filler::new(r, &c);
            let less = r.pick(&[0, 1, 258, 300]);
            f.fill(r, &mut s, size, start + size.saturating_sub(less));
            while s.out.len() < start + size {
                let left = start + size - s.out.len();
                if left >= 3 && s.out.len() > 300 && r.one_in(2) {
                    let offset = r.range(1, 300);
                    s.matched(&c, Match::new(left.min(258), offset));
                } else {
                    let b = r.byte();
                    s.literal(&c, b);
                }
            }
            places.extend([start, start + 8192, s.out.len()]);
            s.end(&c);
            if is_last {
                break;
            }
            if i + 1 == count {
                let more = r.range(1, 3);
                empty_blocks(r, &mut s, more, true);
            }
        }
        s.finish();
        let format = t.rng.pick(&FORMATS);
        let stream = wrap(format, &s.bytes, &s.out);
        let total = s.out.len();
        t.check_valid(format, &stream, &s.out);
        let v = t.judge(format, &stream, total);
        let mut rooms = Vec::new();
        for place in places {
            rooms.extend((0..8).map(|_| (place + t.rng.below(330)).saturating_sub(t.rng.pick(&[0, 20, 300]))));
            rooms.extend((place.saturating_sub(3)..place + 4).filter(|&room| room <= total));
        }
        for &room in rooms.iter().filter(|&&room| room < total) {
            t.check_error(format, &stream, room, NoSpace);
            let longer = [&stream[..], &vec![0x55; 9000][..]].concat();
            t.check_error(format, &longer, room, NoSpace);
            let input = t.rng.pick(&[Cuts::Whole, Cuts::Random(3000), Cuts::Every(1000)]);
            t.check_in_pieces(format, &stream, total, &v, [input, Cuts::Once(room)]);
        }
        let marks: Vec<u64> = s.marks.clone();
        for _ in 0..30 {
            let n = (t.rng.pick(&marks) as usize / 8 + t.rng.below(12)).saturating_sub(4).min(stream.len());
            if n < stream.len() {
                t.check_error(format, &stream[..n], total, Truncated);
            }
            let room = t.rng.pick(&[Cuts::Whole, Cuts::Random(9000), Cuts::Every(8192), Cuts::Every(4096)]);
            t.check_in_pieces(format, &stream, total, &v, [Cuts::Once(n), room]);
        }
    });
}

/// Up to 3000 of them behind a bit of output, with the end of the input in any of them
#[test]
fn rows_of_empty_blocks() {
    all_cases(40, |t| {
        few_variants(t);
        let r = &mut t.rng;
        let mut s = Stream::new();
        let output = r.pick(&[0, 0, 1, 3769, 3770, 4096, 4097, 33_000]);
        front(r, &mut s, output.min(100), output);
        let count = r.skewed(3000) + 1;
        empty_blocks(r, &mut s, count, true);
        let format = r.pick(&FORMATS);
        s.finish();
        let stream = wrap(format, &s.bytes, &s.out);
        t.check_valid(format, &stream, &s.out);
        let v = t.judge(format, &stream, s.out.len());
        for _ in 0..100 {
            let n = t.rng.below(stream.len());
            t.check_error(format, &stream[..n], s.out.len(), Truncated);
            t.check_in_pieces(format, &stream, s.out.len(), &v, [Cuts::Once(n), Cuts::Whole]);
        }
        t.check_in_pieces(format, &stream, s.out.len(), &v, [Cuts::Every(1), Cuts::Every(1)]);
    });
}

/// A stored block at the start of raw data, with a mistake in any bit of its header or without, and with other data behind it: the size of
/// the input only says how long the block is if there is nothing else.
#[test]
fn stored_block_at_the_start() {
    random_cases(60, |t| {
        let r = &mut t.rng;
        let (short, long) = (r.below(300), r.below(1 << 16));
        let n = r.pick(&[0, 1, 2, 3, 4, short, long]);
        let more = r.pick(&[0, 0, 1, 4, 1 << 16, (1 << 16) - n, (1 << 17) + 5]);
        let mut stream = vec![0; 5 + n + more];
        r.fill(&mut stream);
        let (len, room) = (n as u16, r.pick(&[n, n + more, n.saturating_sub(1), 70_000]));
        stream[..3].copy_from_slice(&[1, len as u8, (len >> 8) as u8]);
        stream[3..5].copy_from_slice(&(!len).to_le_bytes());
        t.check(Format::Raw, &stream, room);
        for bit in 0..40 {
            stream[bit / 8] ^= 1 << (bit % 8);
            t.check(Format::Raw, &stream, room);
            stream[bit / 8] ^= 1 << (bit % 8);
        }
        // Without the end
        let end = t.rng.below(5 + n + 1);
        t.check(Format::Raw, &stream[..end], room);
    });
}

/// Blocks whose codes have nothing but the end: some in a row, behind a large block or at the start, and with others behind them. Judging by
/// its codes, such a block has no symbols, and those take no bits.
#[test]
fn blocks_without_symbols() {
    all_cases(24, |t| {
        few_variants(t);
        let r = &mut t.rng;
        let mut litlen = vec![0; 257];
        litlen[EOB] = 1;
        let c = Codes::dynamic(Code::new(litlen), Code::new(vec![0; 30]));
        let mut s = Stream::new();
        for _ in 0..r.below(3) {
            random::block(r, &mut s, &mut None, false, 60_000, 200_000);
        }
        for _ in 0..r.pick(&[1, 2, 200]) {
            s.begin(false, 2);
            s.header(r, &c);
            s.end(&c);
        }
        for i in 0..4 {
            random::block(r, &mut s, &mut None, i == 3, 10_000, 300_000);
        }
        let format = r.pick(&FORMATS);
        s.finish();
        let stream = wrap(format, &s.bytes, &s.out);
        t.check_valid(format, &stream, &s.out);
        let v = t.judge(format, &stream, s.out.len());
        for _ in 0..6 {
            let (input, output) = (Cuts::random(&mut t.rng, stream.len()), Cuts::random(&mut t.rng, s.out.len()));
            t.check_in_pieces(format, &stream, s.out.len(), &v, [input, output]);
        }
    });
}

/// Such blocks near the end of a large output, where a new decompressor keeps its notes behind what is finished
#[test]
fn blocks_without_symbols_in_large_outputs() {
    all_cases(8, |t| {
        few_variants(t);
        t.forget();
        let r = &mut t.rng;
        let mut litlen = vec![0; 257];
        litlen[EOB] = 1;
        let nothing = Codes::dynamic(Code::new(litlen), Code::new(vec![0; 30]));
        let mut s = Stream::new();
        front(r, &mut s, 900_000, 900_000);
        for i in 0..8 {
            // Behind such a block, another one of its size is expected.
            random::block(r, &mut s, &mut None, false, 40_000, 920_000 + 20_000 * i);
            s.begin(i == 7, 2);
            s.header(r, &nothing);
            s.end(&nothing);
        }
        s.finish();
        let format = r.pick(&FORMATS);
        t.check_valid(format, &wrap(format, &s.bytes, &s.out), &s.out);
    });
}

/// The end of the input is so far in front of a block's end that several places are decoded at once. The block ends in all parts of such
/// a round, and so do the input and the room.
#[test]
fn ends_in_lanes() {
    random_cases(12, |t| {
        few_variants(t);
        let r = &mut t.rng;
        let c = if r.one_in(6) { Codes::fixed() } else { Codes::random(r) };
        let mut s = Stream::new();
        if r.one_in(3) {
            let size = r.pick(&[500, 3000, 33_000]);
            front(r, &mut s, 300, size);
        }
        // The size of the block in front says how long the next one probably is.
        if r.one_in(2) {
            let count = r.range(3000, 30_000);
            s.begin(false, if c.fixed { 1 } else { 2 });
            if !c.fixed {
                s.header(r, &c);
            }
            Filler::new(r, &c).fill(r, &mut s, count, 300_000);
            s.end(&c);
        }
        s.begin(false, if c.fixed { 1 } else { 2 });
        if !c.fixed {
            s.header(r, &c);
        }
        let parts = 60;
        let bits = r.pick(&[1000, 5000, 9000, 14_000]);
        let mut f = Filler::new(r, &c);
        for _ in 0..parts {
            let r = &mut t.rng;
            let goal = s.pos() + r.range(bits / 2, bits) as u64;
            let mut done = usize::MAX;
            while s.pos() < goal && s.out.len() != done && s.out.len() < 900_000 {
                done = s.out.len();
                f.fill(r, &mut s, 20, 1_000_000);
            }
            let mut whole = s.clone();
            whole.end(&c);
            let last = whole.out.len();
            match r.below(4) {
                0 => empty_blocks(r, &mut whole, 1, true),
                1 => {
                    let mut data = vec![0; r.skewed(20_000)];
                    r.fill(&mut data);
                    whole.stored(true, 0, &data);
                }
                2 => {
                    let mut codes = Some(c.clone());
                    let size = r.skewed(20_000);
                    random::block(r, &mut whole, &mut codes, true, size, last + 100_000);
                }
                _ => empty_blocks(r, &mut whole, 3, true),
            }
            whole.finish();
            let (stream, out) = (&whole.bytes, &whole.out);
            t.check_valid(Format::Raw, stream, out);
            let n = t.rng.below(stream.len());
            t.check_error(Format::Raw, &stream[..n], out.len(), Truncated);
            let near = (last + 4 - t.rng.below(last.min(300) + 1)).min(out.len());
            for room in [t.rng.below(out.len() + 1), near] {
                if room < out.len() {
                    t.check_error(Format::Raw, stream, room, NoSpace);
                }
            }
        }
    });
}

/// One mistake in a long block: a symbol without a meaning, an offset that is too large, or a damaged bit
#[test]
fn mistakes_in_lanes() {
    random_cases(24, |t| {
        few_variants(t);
        let r = &mut t.rng;
        let mut c = if r.one_in(6) { Codes::fixed() } else { Codes::random(r) };
        let one_offset = r.one_in(3) && !c.fixed;
        if one_offset {
            // Only one offset has a code, of one bit. The other bit stands for nothing.
            let symbol = r.pick(&[0, 1, 3, 10]);
            c.offset = Code::new((0..30).map(|s| (s == symbol) as u8).collect());
        }
        let mut s = Stream::new();
        if r.one_in(3) {
            let size = r.pick(&[500, 3000, 33_000]);
            front(r, &mut s, 300, size);
        }
        s.begin(true, if c.fixed { 1 } else { 2 });
        if !c.fixed {
            s.header(r, &c);
        }
        let mut f = Filler::new(r, &c);
        let bits = r.pick(&[1000, 5000, 9000]);
        for _ in 0..40 {
            let r = &mut t.rng;
            let goal = s.pos() + r.range(bits / 2, bits) as u64;
            let mut done = usize::MAX;
            while s.pos() < goal && s.out.len() != done && s.out.len() < 900_000 {
                done = s.out.len();
                f.fill(r, &mut s, 20, 1_000_000);
            }
            let mut bad = s.clone();
            let mut lengths: Vec<usize> = c.litlen.symbols().filter(|&s| s > EOB && s < 286).collect();
            r.shuffle(&mut lengths);
            let far = c.offset.symbols().filter(|&o| o < 30).max_by_key(|&o| OFFSETS[o].0);
            match (lengths.first(), far) {
                (Some(&len_sym), _) if one_offset => {
                    bad.code(&c.litlen, len_sym);
                    bad.put(r.below(32) as u32, LENGTHS[len_sym - 257].1 as u32);
                    bad.put(1, 1);
                }
                (Some(&len_sym), Some(offset_sym))
                    if OFFSETS[offset_sym].0 as usize + (1 << OFFSETS[offset_sym].1) - 1 > bad.out.len() =>
                {
                    let (first, extra) = OFFSETS[offset_sym];
                    let least = (bad.out.len() + 1).saturating_sub(first as usize);
                    let offset_extra = r.range(least, (1 << extra) - 1).min(least + r.below(32)) as u32;
                    bad.match_symbols(&c, Match { len_sym, len_extra: 0, offset_sym, offset_extra });
                }
                _ if c.fixed => bad.code(&c.litlen, 286 + r.below(2)),
                _ => {
                    let at = r.below(bad.bytes.len());
                    bad.bytes[at] ^= 1 << r.below(8);
                }
            }
            // What follows is there, whatever it means.
            let more = r.pick(&[100, 3000, 20_000]);
            f.fill(r, &mut bad, more, 2_000_000);
            bad.end(&c);
            bad.finish();
            let room = bad.out.len() + 1000;
            t.check(Format::Raw, &bad.bytes, room);
            let n = t.rng.below(bad.bytes.len());
            t.check(Format::Raw, &bad.bytes[..n], room);
        }
    });
}

/// Offsets that go in front of the output by 1 to 32 bytes, in every loop, also if there is a dictionary in front of it
#[test]
fn offsets_in_front_of_the_output() {
    let mut places: Vec<usize> = (0..=130).collect();
    places.extend([255, 256, 257, 511, 512, 513, 1023, 1024, 1025, 2047, 2048, 2049, 4095, 4096, 8191, 8192, 8193]);
    places.extend([12_288, 16_383, 16_384, 24_576, 32_000, 32_735, 32_736, 32_737, 32_766, 32_767]);
    all_cases(places.len() as u64, |t| {
        few_variants(t);
        let place = places[t.case as usize];
        let mut dictionaries = Vec::new();
        for further in 1..=32 {
            let offset = place + further;
            if offset > 32768 || (2..32).contains(&further) && !t.rng.one_in(4) {
                continue;
            }
            for kind in 0..3 {
                let r = &mut t.rng;
                let c = if kind == 0 { Codes::fixed() } else { random::all_symbols(r) };
                let mut s = Stream::new();
                // Different numbers of literals are in the same block as the bad match, and more or less follows it. For the nearest
                // of these offsets, a long block begins with it.
                let is_first = further == 1 && kind == 1;
                let same = if is_first { 0 } else { r.pick(&[place, place, place.min(1), place.min(5), 0]) };
                front(r, &mut s, place - same, place - same);
                s.begin(true, if c.fixed { 1 } else { 2 });
                if !c.fixed {
                    s.header(r, &c);
                }
                literals(r, &mut s, &c, same);
                let len = r.pick(&[3, 4, 16, 17, 32, 33, 64, 65, 257, 258]);
                s.match_symbols(&c, Match::new(len, offset));
                let more = if is_first { 20_000 } else { r.pick(&[0, 1, 5, 300, 20_000]) };
                literals(r, &mut s, &c, more);
                s.end(&c);
                s.finish();
                t.check(Format::Raw, &s.bytes, 60_000);

                // The same if what is in front of the block is a preset dictionary
                let r = &mut t.rng;
                let front = s.out[..place - same].to_vec();
                for further in [0, further] {
                    let mut s = Stream::new();
                    s.out = front.clone();
                    s.begin(true, if c.fixed { 1 } else { 2 });
                    if !c.fixed {
                        s.header(r, &c);
                    }
                    literals(r, &mut s, &c, same);
                    if further == 0 && place > 0 {
                        s.matched(&c, Match::new(len, place));
                    }
                    if further != 0 {
                        s.match_symbols(&c, Match::new(len, offset));
                    }
                    literals(r, &mut s, &c, more);
                    s.end(&c);
                    s.finish();
                    let result = if further == 0 { Ok(&s.out[front.len()..]) } else { Err(BadData) };
                    dictionaries.push((front.clone(), s.bytes.clone(), result.map(|out| out.to_vec())));
                }
                for (front, stream, result) in dictionaries.drain(..) {
                    let result = result.as_ref().map(|out| &out[..]).map_err(|&e| e);
                    check_with(t, Format::Raw, Some(&front), &stream, result);
                }
            }
        }
    });
}
