//! Tests of the decompressor
use crate::util::check::{FORMATS, Tester};
use crate::util::harness::{all_cases, random_cases};
use crate::util::native::{Judge, Settings};
use crate::util::random::{self, MISTAKES};
use crate::util::rng::Rng;
use crate::util::stream::*;
use crate::util::{data, subject};
use zmash::DecompressError::{BadData, NoSpace, Truncated};
use zmash::Format;

/// Compresses with zlib in any way that it knows, or in a simple way if it isn't there.
fn compress(t: &mut Tester, format: Format, plain: &[u8]) -> Vec<u8> {
    let r = &mut t.rng;
    let (usual, level) = (r.one_in(3), r.below(10) as i32);
    let set = Settings {
        level,
        // Level 0 only stores, whatever the strategy is. Before 1.2.9, zlib then wrote too far with some strategies.
        strategy: if usual || level == 0 { 0 } else { r.below(5) as i32 },
        mem: if usual { 8 } else { r.range(1, 9) as i32 },
        window_bits: if usual { 15 } else { r.range(9, 15) as i32 },
    };
    let Some(zlib) = &t.zlib else {
        return wrap(format, simple(r, plain).finish(), plain);
    };
    // In pieces with flushes in between, which end blocks and add empty ones
    let mut pieces = vec![(plain, 0)];
    if r.one_in(4) {
        for _ in 0..r.skewed(20) {
            let last = pieces.pop().unwrap().0;
            let (a, b) = last.split_at(r.below(last.len() + 1));
            // Z_PARTIAL_FLUSH, Z_SYNC_FLUSH, Z_FULL_FLUSH, Z_BLOCK
            pieces.extend([(a, r.pick(&[1, 2, 3, 5])), (b, 0)]);
        }
    }
    zlib.compress(format, set, &pieces)
}

/// A stream of literals and runs in random blocks
fn simple(r: &mut Rng, plain: &[u8]) -> Stream {
    let mut s = Stream::new();
    let c = Codes::fixed();
    s.begin(true, 1);
    let mut i = 0;
    while i < plain.len() {
        let run = plain[i..].iter().take(258).take_while(|&&b| i > 0 && b == plain[i - 1]).count();
        if run >= 3 && !r.one_in(10) {
            s.matched(&c, Match::new(run, 1));
            i += run;
        } else {
            s.literal(&c, plain[i]);
            i += 1;
        }
    }
    s.end(&c);
    s
}

/// The same stream with every length, many sizes of the output, and every bit flipped
fn torture(t: &mut Tester, format: Format, stream: &[u8], plain: &[u8]) {
    t.check_valid(format, stream, plain);
    let size = plain.len();
    for k in 0..stream.len() {
        t.check_error(format, &stream[..k], size, Truncated);
    }
    for k in (0..size).step_by(1 + size / 64).chain(size.checked_sub(1)) {
        t.check_error(format, stream, k, NoSpace);
    }
    for more in [1, 7, 64, 300, 5000] {
        t.check(format, stream, size + more);
    }
    let mut damaged = stream.to_vec();
    for k in 0..8 * stream.len() {
        damaged[k / 8] ^= 1 << (k % 8);
        t.check(format, &damaged, size + 1000);
        damaged[k / 8] ^= 1 << (k % 8);
    }
}

/// Damages the stream, cuts it off, or gives it too little room, preferably where something begins.
fn damage(t: &mut Tester, format: Format, stream: &[u8], size: usize, marks: &[u64], times: usize) {
    let mut s = stream.to_vec();
    let bits = 8 * s.len();
    let somewhere = |r: &mut Rng| match marks.len() {
        1.. if r.one_in(2) => (r.pick(marks) as usize + r.skewed(200)).saturating_sub(r.skewed(20)).min(bits - 1),
        _ => r.below(bits),
    };
    for _ in 0..times {
        let bit = somewhere(&mut t.rng);
        s[bit / 8] ^= 1 << (bit % 8);
        let room = size + t.rng.below(2000);
        t.check(format, &s, room);
        s[bit / 8] ^= 1 << (bit % 8);

        let n = somewhere(&mut t.rng) / 8;
        t.check_error(format, &s[..n], size, Truncated);
        if size > 0 {
            let room = if t.rng.one_in(2) { t.rng.below(size) } else { size - 1 - t.rng.skewed(size) };
            t.check_error(format, &s, room, NoSpace);
            if t.rng.one_in(4) {
                t.check(format, &s[..n], room); // both at once
            }
        }
    }
}

#[test]
fn small() {
    // Every size up to 300, the small ones in all formats
    all_cases(183 + 240, |t| {
        let (n, format) = match t.case as usize {
            case @ 0..183 => (case / 3, FORMATS[case % 3]),
            case => (case - 122, t.rng.pick(&FORMATS)),
        };
        let plain = data::any(&mut t.rng, n);
        let stream = compress(t, format, &plain);
        torture(t, format, &stream, &plain);
    });
}

#[test]
fn every_alignment() {
    // Every size up to 300, and as many from each of those on that are the last ones for a buffer of the decoder's own
    all_cases(903, |t| {
        let n = t.case as usize / 3 + [0, 3769, 4096][t.case as usize % 3];
        let plain = data::any(&mut t.rng, n);
        let format = t.rng.pick(&FORMATS);
        let stream = compress(t, format, &plain);
        t.check_everywhere(format, &stream, n);
        let s = random::valid(&mut t.rng, n);
        t.check_everywhere(Format::Raw, &s.bytes, s.out.len());
    });
}

#[test]
fn zlib_streams() {
    random_cases(1000, |t| {
        let max = t.rng.pick(&[10_000, 100_000, 100_000, 100_000, 1 << 20]);
        let n = t.rng.skewed(max);
        let plain = data::any(&mut t.rng, n);
        let format = t.rng.pick(&FORMATS);
        let stream = compress(t, format, &plain);
        t.check_valid(format, &stream, &plain);
        damage(t, format, &stream, plain.len(), &[], 5);
    });
}

#[test]
fn streams_of_others() {
    // What the compressors in JUDGES make, with every level
    let count = Judge::load_all().iter().map(|r| r.levels.len()).sum::<usize>();
    if count == 0 {
        return;
    }
    random_cases(60 * count as u64, |t| {
        let kinds = t.judges.iter().enumerate().flat_map(|(i, r)| r.levels.iter().map(move |&l| (i, l)));
        let (i, level) = kinds.clone().nth(t.case as usize % kinds.count()).unwrap();
        let max = t.rng.pick(&[300, 10_000, 200_000, 1 << 20]);
        let n = t.rng.skewed(max);
        let plain = data::any(&mut t.rng, n);
        let format = t.rng.pick(&FORMATS);
        let format = if t.judges[i].supports(format) { format } else { Format::Raw };
        if let Some(stream) = t.judges[i].compress(format, level, &plain) {
            t.check_valid(format, &stream, &plain);
            damage(t, format, &stream, plain.len(), &[], 3);
        }
    });
}

#[test]
fn random_streams() {
    random_cases(500, |t| {
        let max = t.rng.pick(&[1000, 20_000, 200_000, 200_000, 1_000_000]);
        let s = random::valid(&mut t.rng, max);
        let format = t.rng.pick(&FORMATS);
        let stream = wrap(format, &s.bytes, &s.out);
        t.check_valid(format, &stream, &s.out);
        damage(t, Format::Raw, &s.bytes, s.out.len(), &s.marks, 5);
        if s.bytes.len() < 300 {
            torture(t, Format::Raw, &s.bytes, &s.out);
        }
    });
}

#[test]
fn uneven_blocks() {
    // Whoever divides the input of a block among several places, or its memory, has to notice how much is really there. That
    // rarely goes wrong, so there are many cases, and more of them where the code has fewer variants.
    let count = if cfg!(target_arch = "x86_64") { 200 } else { 300 };
    random_cases(count, |t| {
        let s = random::uneven(&mut t.rng, 1 << 20);
        t.check_valid(Format::Raw, &s.bytes, &s.out);
        damage(t, Format::Raw, &s.bytes, s.out.len(), &s.marks, 2);
    });
}

#[test]
fn long_static_blocks() {
    random_cases(100, |t| {
        let s = random::long_static(&mut t.rng, true);
        t.check_valid(Format::Raw, &s.bytes, &s.out);
        damage(t, Format::Raw, &s.bytes, s.out.len(), &s.marks, 2);
        let s = random::long_static(&mut t.rng, false);
        let v = t.check(Format::Raw, &s.bytes, 4 << 20);
        assert!(v.result == Err(BadData) && v.output == s.out, "{:?} after {} bytes", v.result, s.out.len());
    });
}

#[test]
fn long_symbols() {
    random_cases(500, |t| {
        let s = random::long_symbols(&mut t.rng);
        t.check_valid(Format::Raw, &s.bytes, &s.out);
    });
}

#[test]
fn any_order() {
    // A few streams again and again. Many begin with the same blocks or have nearly the same codes, and some are wrong. What
    // one of them leaves behind in the decompressor must not change what comes out of the next.
    random_cases(250, |t| {
        let (mut streams, mut codes) = (Vec::new(), None);
        let mut beginnings = vec![Stream::new()];
        for _ in 0..6 {
            let mut s = beginnings[t.rng.below(beginnings.len())].clone();
            for more in (0..t.rng.range(1, 3)).rev() {
                let size = t.rng.pick(&[1, 30, 300, 300, 3000, 20_000]);
                random::block(&mut t.rng, &mut s, &mut codes, more == 0, size, 100_000);
                if more > 0 {
                    beginnings.push(s.clone());
                }
            }
            s.finish();
            let room = s.out.len();
            match t.rng.below(4) {
                0 => {
                    let bit = t.rng.below(8 * s.bytes.len().min(100));
                    s.bytes[bit / 8] ^= 1 << (bit % 8);
                }
                1 => s.bytes.truncate(t.rng.below(s.bytes.len())),
                _ => (),
            }
            let v = t.judge(Format::Raw, &s.bytes, room);
            streams.push((s.bytes, room, v));
        }
        for _ in 0..30 {
            let (stream, room, v) = &streams[t.rng.below(streams.len())];
            t.check_as(Format::Raw, stream, *room, v);
        }
    });
}

#[test]
fn mistakes() {
    random_cases(2000, |t| {
        let mistake = MISTAKES[t.case as usize % MISTAKES.len()];
        let max = t.rng.pick(&[1000, 20_000, 200_000]);
        let s = random::invalid(&mut t.rng, mistake, max);
        let v = t.check(Format::Raw, &s.bytes, 4 << 20);
        assert_eq!(v.result, Err(BadData), "{mistake:?}");
        assert!(v.output == s.out, "{mistake:?}: noticed at another place");
        // Without room for what comes before, that is what counts.
        if !s.out.is_empty() {
            let room = t.rng.below(s.out.len());
            t.check(Format::Raw, &s.bytes, room);
        }
        t.check(Format::Raw, &s.bytes, s.out.len());
    });
}

#[test]
fn fake_block_ends() {
    random_cases(200, |t| {
        let fakes = t.rng.below(5);
        let s = random::fake_ends(&mut t.rng, fakes);
        t.check_valid(Format::Raw, &s.bytes, &s.out);
        damage(t, Format::Raw, &s.bytes, s.out.len(), &s.marks, 2);
    });
}

#[test]
fn gzip_headers() {
    all_cases(256, |t| {
        let flags = t.case as u8;
        let plain = data::any(&mut t.rng, 100);
        let whole = wrap(Format::Gzip, simple(&mut t.rng, &plain).finish(), &plain);
        let max = t.rng.pick(&[3, 300, 300, 300, 70_000]);
        let mut s = random::gzip_header(&mut t.rng, flags, max);
        let header = s.len();
        s.extend(&whole[10..]);
        if flags >= 32 {
            return t.check_error(Format::Gzip, &s, 100, BadData);
        }
        t.check_valid(Format::Gzip, &s, &plain);
        // Everything around the start and the end of a long header, and a bit in between
        let step = |at: usize| if at > 300 && at + 300 < header { 199 } else { 1 };
        for n in (0..s.len()).filter(|&n| n % step(n) == 0) {
            t.check_error(Format::Gzip, &s[..n], 100, Truncated);
        }
        for bit in (0..8 * header).filter(|&bit| bit % step(bit / 8) == 0) {
            s[bit / 8] ^= 1 << (bit % 8);
            t.check(Format::Gzip, &s, 1000);
            if bit < 80 {
                t.check(Format::Gzip, &s[..10], 1000);
            }
            s[bit / 8] ^= 1 << (bit % 8);
        }
    });
}

#[test]
fn zlib_headers() {
    // All pairs of bytes
    all_cases(256, |t| {
        let plain = data::any(&mut t.rng, 20);
        let whole = wrap(Format::Zlib, simple(&mut t.rng, &plain).finish(), &plain);
        for b in 0..=255 {
            let mut s = whole.clone();
            (s[0], s[1]) = (t.case as u8, b);
            t.check(Format::Zlib, &s, 20);
        }
    });
}

/// Checks one stream from a file, as the message of another test says.
#[test]
#[ignore = "needs a file"]
fn one_stream() {
    all_cases(1, |t| {
        let get = |name| std::env::var(name).unwrap_or_else(|_| panic!("{name} isn't set"));
        let stream = std::fs::read(get("STREAM")).unwrap();
        let format = FORMATS[["raw", "zlib", "gzip"].iter().position(|f| *f == get("FORMAT")).unwrap()];
        let v = t.check(format, &stream, get("ROOM").parse().unwrap());
        println!("{:?}, {} bytes of output, features {:x}", v.result, v.output.len(), subject::features());
    });
}
