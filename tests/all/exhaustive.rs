//! Tests that go through all cases of something: copies, the edges of the window, stored blocks, headers, CPU features
use crate::util::check::{FORMATS, Tester};
use crate::util::harness::all_cases;
use crate::util::memory::{Buffer, Place};
use crate::util::random::{self, Filler, all_symbols, block, literals, start};
use crate::util::rng::Rng;
use crate::util::stream::*;
use crate::util::subject::Decompressor;
use crate::util::{data, subject};
use crate::{checksum, compress};
use zmash::DecompressError::{BadData, NoSpace, Truncated};
use zmash::{Decompressed, Format};

/// Up to so many bytes of output go through a buffer of the decoder's own (`SMALL_OUTPUT` in src/inflate/mod.rs), and so do
/// the last bytes of the input (`END` in the same file, and `TAIL` for a stream).
const OWN_OUTPUT: usize = if cfg!(target_arch = "aarch64") { 4096 } else { 3769 };
const OWN_INPUT: usize = if cfg!(target_arch = "aarch64") { 960 } else { 1024 };

/// Small offsets, and the first and the last one of every symbol
fn offsets() -> Vec<usize> {
    let mut v: Vec<usize> = (1..=136).collect();
    v.extend(OFFSETS.iter().flat_map(|&(base, extra)| [base as usize, base as usize + (1 << extra) - 1]));
    v.extend([191, 192, 255, 256, 257, 319, 320, 321, 511, 512, 513, 1023, 1024, 4096, 32766, 32767, 32768]);
    v.sort();
    v.dedup();
    v
}

#[test]
fn copies() {
    // Every length with each of these offsets, behind different numbers of literals
    let offsets = offsets();
    all_cases(3 * offsets.len() as u64, |t| {
        let (offset, r) = (offsets[t.case as usize / 3], &mut t.rng);
        let more = r.skewed(1000);
        let (mut s, c) = start(r, offset + more);
        let max = r.pick(&[1, 3, 9, 40, 70]);
        let mut lens: Vec<usize> = (3..=258).collect();
        r.shuffle(&mut lens);
        for len in lens {
            let count = r.below(max);
            literals(r, &mut s, &c, count);
            s.matched(&c, Match::new(len, offset));
        }
        if c.litlen.has(284) {
            // the other way to write 258
            s.matched(&c, Match { len_sym: 284, len_extra: 31, ..Match::new(258, offset) });
        }
        let count = r.pick(&[0, 1, 1000]);
        literals(r, &mut s, &c, count);
        s.end(&c);
        t.check_stream(&mut s);
    });
}

#[test]
fn copies_at_the_end() {
    // The output ends at every distance behind a copy, and everywhere in it. A small one goes through a buffer of the
    // decoder's own, and a large one right into the caller's.
    let offsets: Vec<usize> = offsets().into_iter().filter(|&o| o < 600).collect();
    all_cases(2 * offsets.len() as u64, |t| {
        let (offset, more) = (offsets[t.case as usize / 2], t.case as usize % 2 * OWN_OUTPUT);
        let lens = (3..=40)
            .chain([47, 48, 49, 63, 64, 65, 66, 95, 96, 97, 127, 128, 129, 130, 191, 192, 193, 255, 256, 257, 258]);
        // Each pair of them only gets one of the two outputs, or this would be the longest of all tests.
        for len in lens.skip((t.case.div_ceil(2) % 2) as usize).step_by(2) {
            let r = &mut t.rng;
            let before = more + offset + r.skewed(100);
            let behind = if r.one_in(8) { r.below(500) } else { r.below(70) };
            let (mut s, c) = start(r, before);
            s.matched(&c, Match::new(len, offset));
            literals(r, &mut s, &c, behind);
            s.end(&c);
            t.check_stream(&mut s);
            for _ in 0..6 {
                let room = before + t.rng.below(len + 1);
                if room < s.out.len() {
                    t.check_error(Format::Raw, &s.bytes, room, NoSpace);
                }
            }
        }
    });
}

#[test]
fn around_own_buffers() {
    // Streams with exactly so many bytes of output or of input that a buffer of the decoder's own is just large enough for
    // them, and a few more or fewer
    all_cases(40 * 17, |t| {
        let (near, r) = (t.case as usize % 17, &mut t.rng);
        let (size, c) = (OWN_OUTPUT - 8 + near, all_symbols(r));
        let mut s = Stream::new();
        s.begin(true, if c.fixed { 1 } else { 2 });
        if !c.fixed {
            s.header(r, &c);
        }
        Filler::new(r, &c).fill(r, &mut s, size, size);
        let missing = size - s.out.len();
        literals(r, &mut s, &c, missing);
        s.end(&c);
        t.check_stream(&mut s);

        // A stored block in front makes up for what is missing. That changes a bit what comes behind it, so it takes several
        // steps.
        let (size, format) = (t.rng.pick(&[OWN_INPUT, 1024]) - 8 + near, t.rng.pick(&FORMATS));
        let (seed, max, mut front) = (t.rng.next64(), t.rng.range(300, 6000), vec![0; 2 * OWN_INPUT]);
        t.rng.fill(&mut front);
        let mut before = 0;
        for _ in 0..20 {
            let r = &mut Rng::new(seed);
            let c = all_symbols(r);
            let mut s = Stream::new();
            s.stored(false, 0, &front[..before]);
            s.begin(true, if c.fixed { 1 } else { 2 });
            if !c.fixed {
                s.header(r, &c);
            }
            Filler::new(r, &c).fill(r, &mut s, 300, max);
            s.end(&c);
            s.finish();
            let stream = wrap(format, &s.bytes, &s.out);
            if stream.len() == size {
                t.check_valid(format, &stream, &s.out);
                break;
            }
            before = (before + size).saturating_sub(stream.len()).min(front.len());
        }
    });
}

#[test]
fn every_prefix_and_room() {
    all_cases(20, |t| {
        let max = 300 + t.rng.below(4000);
        let mut s = random::valid(&mut t.rng, max);
        while !(200..6000).contains(&s.bytes.len()) {
            s = random::valid(&mut t.rng, max);
        }
        t.check_valid(Format::Raw, &s.bytes, &s.out);
        for n in 0..s.bytes.len() {
            t.check_error(Format::Raw, &s.bytes[..n], s.out.len(), Truncated);
        }
        for room in 0..s.out.len() {
            t.check_error(Format::Raw, &s.bytes, room, NoSpace);
        }
        for more in 1..600 {
            t.check(Format::Raw, &s.bytes, s.out.len() + more);
        }
    });
}

#[test]
fn block_sizes() {
    // All of them up to 5000 symbols, so that whatever is done in steps, batches or rounds ends everywhere in them
    all_cases(200, |t| {
        for count in (t.case as usize..5000).step_by(200) {
            let r = &mut t.rng;
            let c = if r.one_in(5) { Codes::fixed() } else { Codes::random(r) };
            let mut s = Stream::new();
            let last = r.one_in(3);
            s.begin(last, if c.fixed { 1 } else { 2 });
            if !c.fixed {
                s.header(r, &c);
            }
            Filler::new(r, &c).fill(r, &mut s, count, 40_000);
            s.end(&c);
            if !last {
                let size = r.skewed(3000);
                block(r, &mut s, &mut Some(c), true, size, 60_000);
            }
            t.check_stream(&mut s);
        }
    });
}

#[test]
fn edges_of_the_window() {
    // Matches that go back as far as possible, or a bit too far, close to where a decoder's buffers may end
    let mut places: Vec<usize> = (32768 - 3..=32768 + 2).collect();
    for n in [65536, 65536 + 32768, 1 << 17, 1 << 18] {
        places.extend([n - 258, n - 3, n - 1, n, n + 1]);
    }
    all_cases(2 * places.len() as u64, |t| {
        let place = places[t.case as usize / 2];
        for offset in [32768, 32767, 32766, 32768 - 258, 24577, 24576, 16385, place.min(32768), (place + 1).min(32768)]
        {
            let r = &mut t.rng;
            let (mut s, c) = start(r, place);
            let good = offset <= place;
            for i in 0..if good { 20 } else { 1 } {
                let m = Match::new(r.pick(&[3, 4, 31, 32, 33, 64, 257, 258]), offset);
                if good {
                    s.matched(&c, m)
                } else {
                    s.match_symbols(&c, m)
                }
                let count = if i % 4 == 0 { r.skewed(40) } else { 0 };
                literals(r, &mut s, &c, count);
            }
            s.end(&c);
            if good {
                t.check_stream(&mut s);
            } else {
                s.finish();
                t.check_error(Format::Raw, &s.bytes, 1 << 20, BadData);
            }
        }
    });
}

#[test]
fn stored_blocks() {
    let mut sizes: Vec<usize> = (0..=140).collect();
    sizes.extend([255, 256, 257, 32767, 32768, 65534, 65535]);
    // They start at every bit of a byte.
    all_cases(8 * sizes.len() as u64, |t| {
        let (bit, size) = (t.case % 8, sizes[t.case as usize / 8]);
        let r = &mut t.rng;
        let mut data = vec![0; size];
        r.fill(&mut data);
        let mut s = Stream::new();
        let c = Codes::fixed();
        // The end has 7 bits, and these literals have 9 each.
        s.begin(false, 1);
        let more = r.skewed(100);
        for i in 0..8 * more + (bit as usize + 14) % 8 {
            s.literal(&c, 144 + (i % 100) as u8);
        }
        s.end(&c);
        assert_eq!(s.pos() % 8, bit);
        s.stored(false, r.pick(&[0, 127, 0x55, 0x2a]), &data);
        let last = r.one_in(2);
        let count = r.skewed(100);
        s.stored(last, 0, &data[..size.min(count)]);
        if !last {
            s.begin(true, 1);
            literals(r, &mut s, &c, count);
            s.end(&c);
        }
        t.check_stream(&mut s);
        let mut damaged = s.bytes.clone();
        for &mark in &s.marks {
            // Bits in the header and in both sizes: all of them for small blocks, and every fourth one for the others
            let step = if size <= 40 { 1 } else { 4 };
            for bit in (mark + t.rng.below(step) as u64..(mark + 45).min(8 * damaged.len() as u64)).step_by(step) {
                damaged[bit as usize / 8] ^= 1 << (bit % 8);
                t.check(Format::Raw, &damaged, s.out.len() + 100);
                damaged[bit as usize / 8] ^= 1 << (bit % 8);
            }
        }
    });
}

#[test]
fn header_counts() {
    // All combinations of the three counts in front of a dynamic block
    all_cases(1024, |t| {
        let (litlens, offsets) = (257 + t.case as usize % 32, 1 + t.case as usize / 32);
        for precodes in 4..20 {
            let r = &mut t.rng;
            // 256 symbols with 8 bits: all but the first byte. There are no offsets.
            let mut s = Stream::new();
            s.begin(true, 2);
            s.put(litlens as u32 - 257, 5);
            s.put(offsets as u32 - 1, 5);
            s.put(precodes - 4, 4);
            // The length codes of 16, 17, 18, 0 and 8 come first.
            let pre = Code::random(r, 19, &[0, 8, 16, 17, 18], Shape::Any, 7);
            for i in 0..precodes as usize {
                s.put([16, 17, 18, 0, 8].get(i).map_or(0, |&sym: &usize| pre.len[sym]) as u32, 3);
            }
            s.code(&pre, 0);
            s.code(&pre, 8);
            for _ in 0..42 {
                s.code(&pre, 16);
                s.put(3, 2);
            }
            (0..3).for_each(|_| s.code(&pre, 8));
            let zeros = litlens + offsets - 257;
            if zeros >= 11 {
                s.code(&pre, 18);
                s.put(zeros as u32 - 11, 7);
            } else {
                (0..zeros).for_each(|_| s.code(&pre, 0));
            }
            let c = Codes::dynamic(
                Code::new((0..257).map(|sym| if sym == 0 { 0 } else { 8 }).collect()),
                Code::new(vec![]),
            );
            for _ in 0..10 {
                s.literal(&c, 1 + r.below(255) as u8);
            }
            s.end(&c);
            s.align(0);
            s.bytes.extend([0, 0]);
            let v = t.check(Format::Raw, &s.bytes, 100);
            assert_eq!(v.result.is_ok(), litlens <= 286 && offsets <= 30 && precodes >= 5, "the test is wrong");
        }
    });
}

/// A first call with up to 1 KB of input only has the smaller buffers (`TAIL` in src/inflate/mod.rs). The header here is
/// 260 bytes long, and the input ends everywhere in it.
#[test]
fn long_header_in_a_first_call() {
    all_cases(1, |t| {
        // The code lengths are 8 and 9, and each of them takes 7 bits.
        let mut pre = vec![0; 19];
        for (sym, len) in [(0, 1), (16, 2), (17, 3), (18, 4), (1, 5), (2, 6), (8, 7), (9, 7)] {
            pre[sym] = len;
        }
        let (pre, litlen) = (Code::new(pre), Code::new((0..286).map(|sym| if sym < 226 { 8 } else { 9 }).collect()));
        let mut s = Stream::new();
        s.begin(true, 2);
        s.put(286 - 257 | (19 - 4) << 10, 14);
        for sym in [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15] {
            s.put(pre.len[sym] as u32, 3);
        }
        litlen.len.iter().for_each(|&len| s.code(&pre, len as usize));
        s.code(&pre, 0); // There are no offsets.
        s.end(&Codes::dynamic(litlen, Code::new(vec![])));
        let size = s.finish().len();
        assert_eq!(size, 261, "the test is wrong");
        t.check_valid(Format::Raw, &s.bytes, &[]);
        for n in 0..=size {
            let result = Decompressor::new().decompress(Format::Raw, &s.bytes[..n], &mut [0; 10]);
            let whole = Decompressed { read: size, written: 0 };
            assert_eq!(result, if n < size { Err(Truncated) } else { Ok(whole) }, "{n} bytes");
        }
    });
}

/// The longest header has 287 bytes, with the bits in front of it. It is cut everywhere, and so much follows that the decoder doesn't take all
/// of that to where the first part waits, but only as much as a header can have (`HEADER` in src/inflate/stream.rs). With less, it would never
/// get on. There is some output in front of it, because more can wait at the start of a stream.
#[test]
fn long_header_in_two_pieces() {
    all_cases(1, |_| {
        // The code lengths are 4, 5, 8 and 9, and each of them takes 7 bits.
        let mut pre = vec![0; 19];
        [0, 16, 17, 18].iter().zip(1..).for_each(|(&sym, len)| pre[sym] = len);
        pre[4..12].fill(7);
        let pre = Code::new(pre);
        let litlen = Code::new((0..286).map(|sym| if sym < 226 { 8 } else { 9 }).collect());
        let offset = Code::new((0..30).map(|sym| if sym < 2 { 4 } else { 5 }).collect());
        let mut s = Stream::new();
        s.stored(false, 0, &[7; 5]);
        for _ in 0..3 {
            s.begin(false, 1);
            s.put(0, 7);
        }
        s.begin(false, 2);
        s.put(286 - 257 | (30 - 1) << 5 | (19 - 4) << 10, 14);
        for sym in [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15] {
            s.put(pre.len[sym] as u32, 3);
        }
        litlen.len.iter().chain(&offset.len).for_each(|&len| s.code(&pre, len as usize));
        assert_eq!(s.bytes.len(), 13 + 286, "the test is wrong");
        s.end(&Codes::dynamic(litlen, offset));
        s.stored(true, 0, &[7; 10_000]);
        for cut in 0..310 {
            let Some(mut d) = subject::StreamDecompressor::new(Format::Raw) else { return };
            let (mut out, mut at) = (vec![0; s.out.len()], 0);
            for piece in [&s.bytes[..cut], &s.bytes[cut..]] {
                at += d.decompress(piece, &mut out[at..]).unwrap().written;
            }
            assert!(d.result() == Ok(()) && out == s.out, "the first piece has {cut} bytes");
        }
    });
}

#[test]
fn sets_of_features() {
    // The other tests take away one feature after the other, but a virtual machine can hide any of them.
    const MOST: u32 = 7;
    all_cases(1 << MOST, |t| {
        let all = t.variants[0];
        let bits: Vec<u32> = (0..32).filter(|bit| all >> bit & 1 != 0).collect();
        assert!(bits.len() <= MOST as usize);
        if t.case >> bits.len() != 0 {
            return;
        }
        let set = bits.iter().enumerate().map(|(i, bit)| (t.case as u32 >> i & 1) << bit).sum();
        let usual = std::mem::replace(&mut t.variants, vec![set]);
        let mut b = Buffer::new(70_000);
        for n in (0..300).chain([500, 1000, 2000, 5552, 10_000, 70_000]) {
            let (crc, adler) = checksum::starts(t);
            let (mut data, place) = (vec![255; n], Place::Middle(t.rng.below(64)));
            if t.rng.one_in(2) {
                t.rng.fill(&mut data);
            }
            checksum::check(t, &mut b, crc, adler, &data, &[place]);
        }
        for i in 0..20 {
            let make = if i < 5 { random::large_block } else { random::valid };
            let mut s = make(&mut t.rng, 50_000);
            t.check_stream(&mut s);
        }
        for level in subject::levels() {
            for kind in (t.rng.below(subject::less(level))..data::NUM_KINDS).step_by(subject::less(level)) {
                let (n, format) = (t.rng.skewed(50_000), t.rng.pick(&FORMATS));
                let plain = data::make(&mut t.rng, kind, n);
                compress::check(t, format, level, &plain, 1);
            }
        }
        t.variants = usual;
    });
}

#[test]
fn garbage() {
    all_cases(500, |t: &mut Tester| {
        for _ in 0..100 {
            let mut s = vec![0; t.rng.skewed(200)];
            t.rng.fill(&mut s);
            if t.rng.one_in(3) && !s.is_empty() {
                s[0] = s[0] & !6 | t.rng.pick(&[2, 4]);
            }
            let format = t.rng.pick(&[Format::Raw, Format::Raw, Format::Raw, Format::Zlib, Format::Gzip]);
            if format == Format::Zlib && s.len() > 2 {
                (s[0], s[1]) = (0x78, 0x9c);
            }
            if format == Format::Gzip && s.len() > 4 {
                s[..3].copy_from_slice(&[0x1f, 0x8b, 8]);
                s[3] &= 31;
            }
            let room = t.rng.skewed(1000);
            t.check(format, &s, room);
        }
    });
}
