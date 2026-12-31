//! Tests of decompression in pieces, where it matters how they are cut. All other tests of the decompressor also do that, but
//! with random cuts.
use crate::util::check::{FORMATS, Tester};
use crate::util::data;
use crate::util::harness::{all_cases, random_cases, small};
use crate::util::native::Settings;
use crate::util::pieces::Cuts;
use crate::util::random::{self, Filler};
use crate::util::reference::adler32;
use crate::util::rng::Rng;
use crate::util::stream::*;
use crate::util::subject::{self, Decompressor, StreamDecompressor};
use zmash::DecompressError::{BadData, Truncated};
use zmash::{DecompressError, Format, Progress, Status};

/// A stream of all kinds of blocks, with not much more than so many bytes. Gzip headers have all optional fields.
fn short(r: &mut Rng, format: Format, max: usize) -> (Vec<u8>, Vec<u8>) {
    let s = loop {
        let s = random::valid(r, 3 * max);
        if s.bytes.len() <= max {
            break s;
        }
    };
    let mut stream = wrap(format, &s.bytes, &s.out);
    if format == Format::Gzip {
        let header = random::gzip_header(r, 31, 60);
        stream.splice(..10, header);
    }
    (stream, s.out)
}

#[test]
fn every_cut() {
    // Two pieces of input or of output, with all possible sizes
    all_cases(if small() { 3 } else { 75 }, |t| {
        let format = FORMATS[t.case as usize % 3];
        let max = if small() { 20 } else { t.rng.pick(&[30, 100, 300, 1000]) };
        let (stream, out) = short(&mut t.rng, format, max);
        let v = t.judge(format, &stream, out.len());
        assert!(v.output == out, "the test is wrong");
        for cut in 0..=stream.len() {
            let room = t.rng.pick(&[Cuts::Whole, Cuts::Every(1), Cuts::Random(300)]);
            t.check_in_pieces(format, &stream, out.len(), &v, [Cuts::Once(cut), room]);
        }
        for cut in 0..=out.len() {
            let input = t.rng.pick(&[Cuts::Whole, Cuts::Every(1), Cuts::Random(300)]);
            t.check_in_pieces(format, &stream, out.len(), &v, [input, Cuts::Once(cut)]);
        }
        for (n, m) in [(1, 1), (1, usize::MAX), (usize::MAX, 1), (2, 3), (3, 2)] {
            t.check_in_pieces(format, &stream, out.len(), &v, [n, m].map(Cuts::Every));
        }
    });
}

#[test]
fn everything_at_once() {
    // Whatever the input allows comes out right away: the same as if the input ended there.
    all_cases(if small() { 3 } else { 60 }, |t| {
        let format = FORMATS[t.case as usize % 3];
        let max = if small() { 40 } else { t.rng.pick(&[400, 400, 400, 1500]) };
        let (stream, out) = short(&mut t.rng, format, max);
        for n in 0..stream.len() {
            let v = t.judge(format, &stream[..n], out.len());
            assert_eq!(v.result, Err(Truncated), "the test is wrong");
            // Also if there is only just enough room for it
            for room in [out.len(), v.output.len()] {
                t.check_in_pieces(format, &stream[..n], room, &v, [Cuts::Whole; 2]);
            }
            t.check_in_pieces(format, &stream[..n], out.len(), &v, [Cuts::Random(20), Cuts::Whole]);
        }
    });
}

#[test]
fn large_streams() {
    // Much more than the window, with pieces that are smaller or larger than that. In Miri, it's a single block with a little more.
    const SIZES: [usize; 7] = [64, 1000, 4096, 32768, 65536, 100_000, 1 << 20];
    let (least, sizes, step) = if small() { (33_000, &SIZES[1..], 4) } else { (300_000, &SIZES[..], 1) };
    random_cases(if small() { 1 } else { 30 }, |t| {
        let format = t.rng.pick(&FORMATS);
        let s = loop {
            let r = &mut t.rng;
            let s = if small() { random::large_block(r, 36_000) } else { random::valid(r, 3_000_000) };
            if s.out.len() > least {
                break s;
            }
        };
        let stream = wrap(format, &s.bytes, &s.out);
        let v = t.judge(format, &stream, s.out.len());
        t.forget_streams(); // Their first windows are smaller.
        for &n in sizes.iter().step_by(step) {
            let m = t.rng.pick(sizes);
            t.check_in_pieces(format, &stream, s.out.len(), &v, [n, m].map(Cuts::Every));
            if cfg!(miri) {
                break; // More of it would take too long there.
            }
            t.check_in_pieces(format, &stream, s.out.len(), &v, [n, m].map(Cuts::Random));
        }
    });
}

/// Decompresses this with every variant. If there is an error, it has to come at the end, behind all of the output.
pub fn check_with(
    t: &mut Tester,
    format: Format,
    dictionary: Option<&[u8]>,
    stream: &[u8],
    result: Result<&[u8], DecompressError>,
) {
    let Some(mut d) = StreamDecompressor::new(format) else { return };
    for i in 0..t.variants.len() {
        subject::limit_features(t.variants[i]);
        d.reset(format, dictionary);
        let (mut at, mut out) = (0, Vec::<u8>::new());
        let end = loop {
            let (n, mut room) = (t.rng.skewed(stream.len() - at + 1), vec![0; t.rng.skewed(100_000)]);
            match d.decompress(&stream[at..at + n], &mut room) {
                Ok(p) => {
                    at += p.read;
                    out.extend(&room[..p.written]);
                    if p.status == Status::Done {
                        break Ok(());
                    }
                    if p.status == Status::NeedsInput && at == stream.len() {
                        break Err(Truncated);
                    }
                }
                Err(e) => break Err(e),
            }
        };
        assert_eq!(end, result.map(|_| ()), "{format:?}, {} bytes of dictionary", dictionary.map_or(0, |d| d.len()));
        if let Ok(expected) = result {
            assert!(out == expected && at == stream.len());
        }
    }
    subject::limit_features(!0);
}

const SIZES: [usize; 12] = [0, 1, 2, 3, 100, 3000, 32767, 32768, 32769, 40_000, 65_536, 200_000];

/// Puts a header that names this dictionary in front of a zlib stream, instead of the one that it has.
fn name_dictionary(stream: &mut Vec<u8>, dictionary: &[u8]) {
    let mut header = [0x78, 0x20, 0, 0, 0, 0];
    header[1] += (31 - u16::from_be_bytes([0x78, 0x20]) % 31) as u8;
    header[2..].copy_from_slice(&adler32(dictionary).to_be_bytes());
    stream.splice(..2, header);
}

#[test]
fn dictionaries() {
    all_cases(if small() { 9 } else { 20 * SIZES.len() as u64 }, |t| {
        let size = SIZES[t.case as usize % SIZES.len()];
        let dictionary = data::any(&mut t.rng, size);
        let r = &mut t.rng;
        // Matches can go back into the dictionary, up to its first byte.
        let mut s = Stream::new();
        s.out = dictionary.clone();
        let c = random::all_symbols(r);
        s.begin(true, if c.fixed { 1 } else { 2 });
        if !c.fixed {
            s.header(r, &c);
        }
        let far = size.min(32768);
        let goes_back = size != 0 && !r.one_in(4);
        if goes_back {
            s.matched(&c, Match::new(r.range(3, 258), far));
            let count = r.skewed(3000);
            Filler::new(r, &c).fill(r, &mut s, count, size + 100_000);
        } else {
            let count = r.skewed(3000);
            random::literals(r, &mut s, &c, count);
        }
        // One that goes back too far
        let mut wrong = s.clone();
        let is_too_far = s.out.len() < 32768;
        if is_too_far {
            wrong.match_symbols(&c, Match::new(3, s.out.len() + 1));
        }
        wrong.end(&c);
        wrong.finish();
        wrong.bytes.extend([0; 4]);
        s.end(&c);
        s.finish();
        let plain = &s.out[size..];

        let d = Some(&dictionary[..]);
        let without = if goes_back { Err(BadData) } else { Ok(plain) };
        check_with(t, Format::Raw, d, &s.bytes, Ok(plain));
        check_with(t, Format::Raw, None, &s.bytes, without);
        if is_too_far {
            check_with(t, Format::Raw, d, &wrong.bytes, Err(BadData));
        }
        // Only what comes before the first byte is missing, but nobody asks for it.
        let end = &dictionary[size - far..];
        check_with(t, Format::Raw, Some(end), &s.bytes, Ok(plain));

        // A zlib stream says which one it needs. If it doesn't, it can't use any. Neither can gzip.
        let mut stream = wrap(Format::Zlib, &s.bytes, plain);
        check_with(t, Format::Zlib, d, &stream, without);
        check_with(t, Format::Zlib, None, &stream, without);
        check_with(t, Format::Gzip, d, &wrap(Format::Gzip, &s.bytes, plain), without);
        name_dictionary(&mut stream, &dictionary);
        check_with(t, Format::Zlib, None, &stream, Err(BadData));
        if size == 0 {
            check_with(t, Format::Zlib, d, &stream, Err(BadData)); // An empty one is none.
            return;
        }
        check_with(t, Format::Zlib, d, &stream, Ok(plain));
        let mut other = dictionary.clone();
        other[0] ^= 1;
        check_with(t, Format::Zlib, Some(&other), &stream, Err(BadData));
        let n = t.rng.below(stream.len());
        check_with(t, Format::Zlib, d, &stream[..n], Err(Truncated));
    });
}

#[test]
fn dictionaries_of_zlib() {
    all_cases(10 * SIZES.len() as u64, |t| {
        let Some(zlib) = &t.zlib else { return };
        let r = &mut t.rng;
        let size = SIZES[t.case as usize % SIZES.len()];
        let dictionary = data::any(r, size);
        // Something that has a lot in common with the dictionary
        let mut plain = Vec::new();
        for _ in 0..r.range(1, 10) {
            let from = r.below(size + 1);
            let n = r.skewed(size - from + 1);
            plain.extend(&dictionary[from..from + n]);
            let n = r.skewed(300);
            plain.extend(data::any(r, n));
        }
        let format = r.pick(&[Format::Raw, Format::Zlib]);
        let set = Settings { level: r.below(10) as i32, strategy: 0, mem: 8, window_bits: 15 };
        let stream = zlib.compress_with(format, set, Some(&dictionary), &[(&plain, 0)]);
        check_with(t, format, Some(&dictionary), &stream, Ok(&plain));
    });
}

#[test]
fn one_after_the_other() {
    // The members of a gzip file come one behind the other, and a piece can have the end of one and the start of the next.
    // Other formats do that, too. Sometimes, somebody gives up in the middle of one.
    random_cases(200, |t| {
        let Some(mut d) = StreamDecompressor::new(Format::Raw) else { return };
        let (mut file, mut members) = (Vec::new(), Vec::new());
        for _ in 0..if small() { 3 } else { 10 } {
            let format = t.rng.pick(&FORMATS);
            let (large, max) = if small() { (500, 1000) } else { (3000, 100_000) };
            let max = t.rng.pick(&[0, 10, 300, large, max]);
            let s = random::valid(&mut t.rng, max);
            file.extend(wrap(format, &s.bytes, &s.out));
            members.push((format, s.out, file.len()));
        }
        let (mut at, piece) = (0, 1 + t.rng.skewed(100_000));
        let mut out = vec![0; piece];
        for (format, plain, end) in &members {
            d.reset(*format, None);
            if t.rng.one_in(3) {
                let n = t.rng.skewed(end - at);
                let p = d.decompress(&file[at..at + n], &mut out).unwrap();
                assert_ne!(p.status, Status::Done);
                d.reset(*format, None);
            }
            let mut done = 0;
            loop {
                let n = t.rng.skewed(file.len().min(at + piece) - at + 1);
                let p = d.decompress(&file[at..at + n], &mut out).unwrap();
                at += p.read;
                assert!(plain[done..].starts_with(&out[..p.written]), "wrong output");
                done += p.written;
                if p.status == Status::Done {
                    break;
                }
            }
            assert_eq!((at, done), (*end, plain.len()));
        }
    });
}

/// Two streams with the same structure, but no byte of their output is the same.
fn twins(r: &mut Rng, most: usize) -> [Stream; 2] {
    // All literals from 144 on have codes of 9 bits. In a dynamic block, there can be codes like that, too.
    let (fixed, mut twins) = (Codes::fixed(), [Stream::new(), Stream::new()]);
    let dynamic = fixed.vary(r);
    let mut left = 1 + r.skewed(most);
    while left != 0 {
        let n = left.min(1 + r.skewed(65535));
        let part: Vec<u8> = (0..n).map(|_| r.range(144, 255) as u8).collect();
        left -= n;
        let (kind, seed) = (r.below(3), r.next64());
        for (i, s) in twins.iter_mut().enumerate() {
            let part: Vec<u8> = part.iter().map(|&b| if i == 0 { b } else { 144 + (255 - b) }).collect();
            if kind == 0 {
                s.stored(left == 0, 0, &part);
                continue;
            }
            let c = if kind == 1 { &fixed } else { &dynamic };
            s.begin(left == 0, kind as u32);
            if kind == 2 {
                s.header(&mut Rng::new(seed), c);
            }
            part.iter().for_each(|&b| s.literal(c, b));
            s.end(c);
        }
    }
    twins.iter_mut().for_each(|s| s.align(0));
    twins
}

#[test]
fn nothing_of_other_streams() {
    // In one go, more bytes can change behind the output. But a program can use a decompressor for one client after the other, and none of
    // them must get to see what belongs to another one. So nothing may depend on the bytes of the streams before: here, two
    // decompressors get different ones, and then the same stream.
    all_cases(if small() { 3 } else { 200 }, |t| {
        let new = || StreamDecompressor::new(Format::Raw);
        let (Some(a), Some(b)) = (new(), new()) else { return };
        let (mut both, mut whole, r) = ([a, b], [(); 2].map(|()| Decompressor::new()), &mut t.rng);
        subject::limit_features(r.pick(&t.variants));
        for _ in 0..if small() { 2 } else { 4 } {
            let most = if small() { 1000 } else { r.pick(&[100, 2000, 3000, 30_000, 200_000]) };
            let [a, b] = &twins(r, most);
            let most = if small() { 3000 } else { r.pick(&[300, 3000, 3000, 30_000, 200_000]) };
            let mut same = random::valid(r, most);
            for _ in 0..if r.one_in(3) { r.skewed(5) } else { 0 } {
                let at = r.below(same.bytes.len());
                same.bytes[at] ^= 1 << r.below(8);
            }
            for (streams, is_same) in [([a, b], false), ([&same, &same], true)] {
                let check = |r: &mut Rng, m: usize, run: &mut dyn FnMut(usize, &mut [u8]) -> Result<Progress, _>| {
                    let mut outputs = [vec![0; m], vec![0; m]];
                    let [a, b] = [0, 1].map(|i| run(i, &mut outputs[i]));
                    // How far a step of the decoder gets can depend on what is in the stream itself.
                    assert!(!is_same || a == b, "it depends on the streams before: {a:?}, {b:?}");
                    assert!(!is_same || outputs[0] == outputs[1], "bytes of another stream behind the output");
                    // Sometimes, somebody gives up.
                    let p = [a.ok()?, b.ok()?];
                    (p.iter().all(|p| p.status != Status::Done) && !r.one_in(100)).then_some(p)
                };
                // Sometimes, one of them is new, or had a very short stream last, and the other one didn't.
                let kind = r.below(4);
                if is_same && kind < 2 {
                    let d = &mut both[r.below(2)];
                    if kind == 0 {
                        *d = new().unwrap();
                    } else {
                        d.reset(Format::Raw, None);
                        assert_eq!(d.decompress(&[3, 0], &mut []).unwrap().status, Status::Done);
                    }
                }
                both.iter_mut().for_each(|d| d.reset(Format::Raw, None));
                let (mut at, size) = ([0; 2], streams[0].bytes.len());
                loop {
                    let (n, m) = (1 + r.skewed(size - at[0]), r.skewed(100_000));
                    let p = check(r, m, &mut |i, out| {
                        both[i].decompress(&streams[i].bytes[at[i]..size.min(at[i] + n)], out)
                    });
                    let Some(p) = p else { break };
                    (0..2).for_each(|i| at[i] += p[i].read);
                    if (0..2).any(|i| p[i].status == Status::NeedsInput && at[i] == size) {
                        break;
                    }
                }
                // The same in one go. If the end is missing, a decoder may go past it before it knows that.
                let m = if r.one_in(3) { r.skewed(300_000) } else { streams[0].out.len() + r.skewed(3000) };
                let to = size - if r.one_in(2) { r.skewed(size) } else { 0 };
                check(r, m, &mut |i, out| {
                    let done = whole[i].decompress(Format::Raw, &streams[i].bytes[..to], out)?;
                    Ok(Progress { read: done.read, written: done.written, status: Status::Done })
                });
            }
            // Usual data with something behind the stream, as in an archive. If there is much more room than needed, the decoder writes all
            // of the output right there.
            for _ in 0..if small() { 0 } else { 10 } {
                let before = twins(r, 40_000);
                let (level, n) = (r.pick(&[1, 6]), r.range(2000, 30_000));
                let plain = data::any(r, n);
                let mut stream = zmash::Compressor::new(level).unwrap().compress_to_vec(Format::Raw, &plain);
                stream.extend([0x55; 300]);
                let outputs = [0, 1].map(|i| {
                    let d = &mut whole[i];
                    assert!(d.decompress(Format::Raw, &before[i].bytes, &mut vec![0; before[i].out.len()]).is_ok());
                    let mut out = vec![0; 100_000];
                    assert_eq!(d.decompress(Format::Raw, &stream, &mut out).unwrap().written, n);
                    out
                });
                assert!(outputs[0] == outputs[1], "bytes of another stream behind the output");
                assert!(outputs[0].starts_with(&plain));
            }
        }
        // At the end of a large buffer, there can also be what the decoder's lanes have found (`LARGE` in src/inflate/lanes.rs). One of the
        // decompressors may already have other memory for that, from an output between these sizes.
        if !small() {
            let (before, n) = (twins(r, 6000), r.range(500_000, 1_100_000));
            let plain = data::make(r, 3, n);
            let stream = zmash::Compressor::new(1).unwrap().compress_to_vec(Format::Raw, &plain);
            let mut both = [(); 2].map(|()| Decompressor::new());
            if r.one_in(2) {
                let between = zmash::Compressor::new(1).unwrap().compress_to_vec(Format::Raw, &plain[..100_000]);
                assert!(both[0].decompress(Format::Raw, &between, &mut vec![0; 100_000]).is_ok());
            }
            let outputs = [0, 1].map(|i| {
                let mut out = vec![0; 1_100_000];
                assert!(both[i].decompress(Format::Raw, &before[i].bytes, &mut out[..before[i].out.len()]).is_ok());
                out.fill(0);
                assert_eq!(both[i].decompress(Format::Raw, &stream, &mut out).unwrap().written, n);
                out
            });
            assert!(outputs[0] == outputs[1], "bytes of another stream behind a large output");
            assert!(outputs[0].starts_with(&plain));
        }
        subject::limit_features(!0);
    });
}
