//! A bit of everything, small enough for Miri: that finds undefined behavior, and it runs the code for other kinds of
//! CPUs, also big-endian ones. See tests/miri.sh.
use crate::util::check::FORMATS;
use crate::util::flushes::{Cuts, check_flushes, compress};
use crate::util::harness::{all_cases, alone, small};
use crate::util::memory::{Buffer, Place};
use crate::util::random::{self, MISTAKES, literals, start};
use crate::util::rng::Rng;
use crate::util::stream::{Match, Stream, wrap};
use crate::util::subject;
use crate::util::{data, reference};
use zmash::DecompressError::{BadData, NoSpace, Truncated};
use zmash::{Compressor, Decompressor, Format, MIN_LEVEL};

#[test]
fn streams() {
    all_cases(if small() { 3 } else { 12 }, |t| {
        let s = random::valid(&mut t.rng, 1000);
        let format = FORMATS[t.case as usize % 3];
        let stream = wrap(format, &s.bytes, &s.out);
        t.check_valid(format, &stream, &s.out);
        for _ in 0..if small() { 1 } else { 3 } {
            let (n, mut damaged) = (t.rng.below(stream.len()), stream.clone());
            t.check_error(format, &stream[..n], s.out.len(), Truncated);
            if !s.out.is_empty() {
                let room = t.rng.below(s.out.len());
                t.check_error(format, &stream, room, NoSpace);
            }
            let bit = t.rng.below(8 * stream.len());
            damaged[bit / 8] ^= 1 << (bit % 8);
            t.check(format, &damaged, 1100);
        }
    });
}

#[test]
fn members() {
    // gzip files can have several streams, one behind the other.
    all_cases(2, |t| {
        let plain: Vec<Vec<u8>> = (0..4).map(|_| data::any(&mut t.rng, 200)).collect();
        let pack = |p: &Vec<u8>| Compressor::new(MIN_LEVEL).unwrap().compress_to_vec(Format::Gzip, p);
        let file: Vec<u8> = plain.iter().flat_map(pack).collect();
        let (mut d, mut at, mut out) = (Decompressor::new(), 0, [0; 300]);
        for p in &plain {
            let done = d.decompress(Format::Gzip, &file[at..], &mut out).unwrap();
            assert!(out[..done.written] == *p);
            at += done.read;
        }
        assert_eq!(at, file.len());
        assert_eq!(d.decompress(Format::Gzip, &file[at..], &mut out), Err(Truncated));
    });
}

#[test]
fn large_block() {
    all_cases(if small() { 1 } else { 2 }, |t| {
        let s = random::large_block(&mut t.rng, if small() { 8000 } else { 25_000 });
        t.check_valid(Format::Raw, &s.bytes, &s.out);
        let mut damaged = s.bytes.clone();
        let bit = t.rng.below(8 * damaged.len());
        damaged[bit / 8] ^= 1 << (bit % 8);
        t.check(Format::Raw, &damaged, 40_000);
    });
}

#[test]
fn mistakes() {
    all_cases(if small() { 1 } else { 2 } * MISTAKES.len() as u64, |t| {
        let s = random::invalid(&mut t.rng, MISTAKES[t.case as usize % MISTAKES.len()], 300);
        t.check_error(Format::Raw, &s.bytes, 3000, BadData);
    });
}

#[test]
fn copies() {
    all_cases(if small() { 3 } else { 10 }, |t| {
        let more = t.rng.below(5);
        let (mut s, c) = start(&mut t.rng, 70 + more);
        for offset in 1..70 {
            let (len, count) = (3 + t.rng.skewed(256), t.rng.skewed(20));
            s.matched(&c, Match::new(len, offset));
            literals(&mut t.rng, &mut s, &c, count);
        }
        s.end(&c);
        t.check_stream(&mut s);
    });
}

#[test]
fn checksums() {
    all_cases(1, |t| {
        for n in (0..70).chain([100, 127, 128, 129, 255, 256, 300, 1000, 6000]) {
            let data = data::any(&mut t.rng, n);
            let sums = (reference::crc32(&data), reference::adler32(&data));
            for &v in &t.variants {
                subject::limit_features(v);
                assert_eq!((subject::crc32(0, &data), subject::adler32(1, &data)), sums, "{n} bytes, features {v:#x}");
            }
        }
    });
}

#[test]
fn compression() {
    let levels = subject::levels().count() as u64;
    all_cases(levels, |t| {
        if small() && !t.case.is_multiple_of(3) {
            return; // This leaves one level with each kind of match finder.
        }
        let mut c = subject::Compressor::new(t.case as u32).unwrap();
        for n in [0, 1, 2, 3, 10, 300, if small() { 2000 } else { 66_000 }] {
            let (plain, format) = (data::any(&mut t.rng, n), t.rng.pick(&FORMATS));
            let bound = subject::compress_bound(format, n);
            let mut output = Buffer::new(bound);
            let size = c.compress(format, &plain, output.at(Place::End, bound)).expect("the bound is too small");
            t.check_valid(format, &output.now()[..size], &plain);
            assert_eq!(c.compress(format, &plain, output.at(Place::End, size - 1)), None);
        }
    });
}

/// Compression in pieces, with flushes between them and behind a preset dictionary
#[test]
fn pieces() {
    all_cases(2 * subject::levels().count() as u64, |t| {
        if small() && !t.case.is_multiple_of(6) {
            return; // as in `compression`
        }
        let format = t.rng.pick(&FORMATS);
        let Some(mut c) = subject::StreamCompressor::new((t.case / 2) as u32, format) else { return };
        let (plain, dictionary) = (data::any(&mut t.rng, if small() { 500 } else { 1000 }), data::any(&mut t.rng, 300));
        let cuts = Cuts { input: 400, output: 300, flush: 3 };
        let packed = compress(&mut c, &mut t.rng, cuts, &plain);
        let v = t.check(format, &packed.bytes, plain.len());
        check_flushes(t, format, &plain, &packed, &v, "pieces");

        c.reset(Format::Raw, Some(&dictionary));
        let plain = [&dictionary[100..], &plain[..200]].concat();
        // For a decoder, the dictionary is in a stored block in front of the stream.
        let mut whole = Stream::new();
        whole.stored(false, 0, &dictionary);
        whole.bytes.extend(compress(&mut c, &mut t.rng, cuts, &plain).bytes);
        t.check_valid(Format::Raw, &whole.bytes, &[dictionary, plain].concat());
    });
}

/// The same data gives the same stream on every computer with the same kind of match finders. They depend on the CPU: those for
/// AVX2 and for NEON have the same output from level 4 on, and there are others without SIMD. Those find more on CPUs that have
/// nothing else than on x86-64.
#[test]
fn fingerprints() {
    let _alone = alone();
    let mut numbers = Vec::new();
    for level in subject::levels().step_by(if small() { 3 } else { 1 }) {
        let mut c = subject::Compressor::new(level).unwrap();
        for size in [400, if small() { 0 } else { 70_000 }] {
            let sum = (0..data::NUM_FIXED).fold(0, |sum, kind| {
                let plain = data::make(&mut Rng::for_case(1, "fingerprints", kind as u64), kind, size);
                let mut packed = vec![0; subject::compress_bound(Format::Raw, size)];
                let n = c.compress(Format::Raw, &plain, &mut packed).unwrap();
                reference::crc32_from(sum, &packed[..n])
            });
            numbers.push(format!("level {level}, {size} bytes: {sum:08x}"));
        }
    }
    println!("fingerprints: {}", numbers.join("; "));
}
