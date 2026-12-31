//! Sizes around 2^29, 2^31 and 2^32, where numbers of 32 bits end: those that count bits, those with a sign, and those without.
//! A 32-bit system allows nearly 2^31 bytes in one piece.
//!
//! The other tests with more than 4 GB decompress into the same piece of memory again and again, so that they can run anywhere.
//! A wrong byte in the middle is gone when the next piece comes. Here, all of the output is in memory, and all of it is
//! compared. So these tests need up to 6 GB, and run one after the other:
//! `JOBS=0 cargo test --release --test all limits:: -- --ignored --test-threads=1`
use super::disk::deadline;
use crate::util::check::{FORMATS, Tester};
use crate::util::harness::{all_cases, seed};
use crate::util::memory::{Buffer, Place};
use crate::util::rng::Rng;
use crate::util::stream::Stream;
use crate::util::subject::{self, Compressor, Decompressor, StreamCompressor};
use crate::util::{data, random};
use std::cell::Cell;
use std::time::Instant;
use zmash::DecompressError::{NoSpace, Truncated};
use zmash::{Decompressed, Flush, Format};

/// The size of the data that repeats. This many bytes away from a power of two, it looks different.
const UNIT: usize = 1_100_000;

fn borders() -> Vec<usize> {
    // A slice can't be larger than isize::MAX, and a buffer has a bit more than what is asked for.
    let largest = isize::MAX as u64 - (1 << 18);
    let mut all = [1 << 29, 1 << 31, 1 << 32].map(|n: u64| n.min(largest) as usize).to_vec();
    all.dedup();
    all
}

/// A buffer with `size` bytes: `unit` again and again
fn repeated(unit: &[u8], size: usize) -> Buffer {
    let mut buffer = Buffer::new(size);
    for part in buffer.at(Place::End, size).chunks_mut(unit.len()) {
        part.copy_from_slice(&unit[..part.len()]);
    }
    buffer
}

/// Where `data` isn't the same as in [`repeated`]
fn difference(unit: &[u8], data: &[u8]) -> Option<usize> {
    let (i, part) = data.chunks(unit.len()).enumerate().find(|(_, part)| *part != &unit[..part.len()])?;
    Some(i * unit.len() + part.iter().zip(unit).position(|(a, b)| a != b).unwrap())
}

/// Data that is easy for a compressor, but not the same everywhere
fn easy(r: &mut Rng) -> Vec<u8> {
    let mut unit = Vec::new();
    while unit.len() < UNIT {
        if r.one_in(20) {
            let n = r.skewed(20_000);
            unit.extend(data::any(r, n));
        } else {
            let (n, from) = (3 + r.skewed(3000), 1 + r.skewed(unit.len().clamp(1, 32768)));
            (0..n).for_each(|_| unit.push(if from <= unit.len() { unit[unit.len() - from] } else { 7 }));
        }
    }
    unit.truncate(UNIT);
    unit
}

/// When to stop with a test that has this part of the `MINUTES`
fn stop(part: f64) -> Instant {
    let now = Instant::now();
    now + deadline().duration_since(now).mul_f64(part)
}

/// Whether a level can compress so much until then. Some take minutes for each GB.
fn has_time(level: u32, unit: &[u8], size: u64, end: Instant) -> bool {
    let (mut packed, start) = (vec![0; subject::compress_bound(Format::Raw, unit.len())], Instant::now());
    Compressor::new(level).unwrap().compress(Format::Raw, unit, &mut packed).unwrap();
    start + start.elapsed().mul_f64(1.2 * size as f64 / unit.len() as f64) < end
}

/// Compresses and decompresses so much with every level that there is time for. What comes first depends on the seed.
#[test]
#[ignore = "needs 6 GB of memory"]
fn round_trips() {
    let mut todo: Vec<(u32, usize)> =
        subject::levels().flat_map(|level| borders().into_iter().map(move |b| (level, b))).collect();
    // Level 0 needs the same amount of memory again for its output.
    let most = if usize::BITS == 32 { 1 << 29 } else { 1 << 31 };
    todo.retain(|&(level, border)| level > 0 || border <= most);
    Rng::new(seed()).shuffle(&mut todo);
    let (end, done) = (stop(0.5), Cell::new(0));
    all_cases(todo.len() as u64, |t| {
        let (level, border) = todo[t.case as usize];
        let (size, unit) = (border + t.rng.below(3) - 1, easy(&mut t.rng));
        if !has_time(level, &unit, size as u64, end) {
            return;
        }
        done.set(done.get() + 1);
        let bound = subject::compress_bound(Format::Gzip, size);
        let room = if level == 0 { bound } else { size / 2 };
        let variant = t.rng.pick(&t.variants);
        subject::limit_features(variant);
        let (what, start) = (format!("level {level}, {size} bytes, features {variant:#x}"), Instant::now());

        let mut input = repeated(&unit, size);
        let mut packed = Buffer::new(room);
        let mut c = Compressor::new(level).unwrap();
        let n = c.compress(Format::Gzip, input.now(), packed.at(Place::End, room));
        let n = n.unwrap_or_else(|| panic!("{what}: it doesn't fit in {room} bytes"));
        assert!(packed.intact(), "{what}: the compressor has written outside of its output");
        drop(input);
        let packed = &packed.now()[..n];
        assert!(n <= bound && packed.ends_with(&(size as u32).to_le_bytes()), "{what}: {n} bytes, bound {bound}");

        let mut output = Buffer::new(size);
        let short = Decompressor::new().decompress(Format::Gzip, packed, output.at(Place::End, size - 1));
        assert_eq!(short, Err(NoSpace), "{what}, one byte too little");
        assert!(output.intact(), "{what}: the decompressor has written outside of its output");
        let all = output.at(Place::End, size);
        all[size / 2..].fill(0xee);
        let done = Decompressor::new().decompress(Format::Gzip, packed, all);
        subject::limit_features(!0);
        assert_eq!(done, Ok(Decompressed { read: n, written: size }), "{what}");
        assert_eq!(difference(&unit, all), None, "{what}: the position of a wrong byte");
        assert!(output.intact(), "{what}: the decompressor has written outside of its output");
        println!("{what}: {n} bytes compressed, {:.0} s", start.elapsed().as_secs_f64());
    });
    println!("\nDid: {} of {} combinations of a level and a size in one piece", done.get(), todo.len());
}

/// More than 4 GB in pieces, also on 32-bit systems, whose memory has no room for that. The data repeats, so what comes out for
/// one piece is nearly always the same as for the piece before it. If it isn't, that part is decompressed.
#[test]
#[ignore = "takes long"]
fn pieces() {
    let count = (1u64 << 32).div_ceil(UNIT as u64) + 1;
    let mut levels: Vec<u32> = subject::levels().collect();
    Rng::new(seed()).shuffle(&mut levels);
    let (end, done) = (stop(0.25), Cell::new(0));
    all_cases(levels.len() as u64, |t| {
        let (level, unit) = (levels[t.case as usize], easy(&mut t.rng));
        if !has_time(level, &unit, count * UNIT as u64, end) {
            return;
        }
        done.set(done.get() + 1);
        let (mut c, start) = (StreamCompressor::new(level, Format::Gzip).unwrap(), Instant::now());
        let variant = t.rng.pick(&t.variants);
        subject::limit_features(variant);
        let mut compress = |mut input: &[u8], flush| {
            let mut packed = Vec::new();
            while let Some(chunk) = c.next_chunk(&mut input, flush) {
                packed.extend(chunk);
            }
            packed
        };
        // The first piece has nothing in front of it, except for the header.
        let mut stream = Stream::new();
        stream.bytes = compress(&unit, Flush::Sync).split_off(10);
        // How large a piece gets can depend on where it begins in the memory of the compressor, at level 1 on ARM by more than 2%.
        // So the usual size is the largest of the first 110 MB, before any number of 32 bits ends.
        let (mut usual, mut before) = (0, Vec::new());
        let (mut sums, mut others) = ((0, 1), 0);
        for i in 0..count {
            sums = t.sums(sums, &unit);
            if i > 0 {
                let packed = compress(&unit, Flush::Sync);
                if packed == before {
                    continue;
                }
                stream = Stream::new();
                stream.stored(false, 0, &unit[UNIT - 32768..]);
                stream.bytes.extend(&packed);
                if i <= 100 {
                    usual = usual.max(packed.len());
                }
                assert!(
                    packed.len() <= usual + usual / 50,
                    "level {level}, piece {i}: {} bytes instead of {usual}",
                    packed.len()
                );
                before = packed;
            }
            others += 1;
            subject::limit_features(!0);
            stream.bytes.extend([3, 0]); // an empty block as the last one
            stream.out.extend(&unit);
            t.check_valid(Format::Raw, &stream.bytes, &stream.out);
            subject::limit_features(variant);
        }
        let last = compress(&[], Flush::Finish);
        subject::limit_features(!0);
        let size = count * UNIT as u64;
        let trailer = [sums.0.to_le_bytes(), (size as u32).to_le_bytes()].concat();
        let what = format!("level {level}, {size} bytes in pieces, features {variant:#x}");
        assert!(last.ends_with(&trailer), "{what}: the checksum or the size at the end is wrong");
        println!("{what}: {others} of them checked, {:.1} s", start.elapsed().as_secs_f64());
    });
    println!("\nDid: {} of {} levels with more than 4 GB in pieces", done.get(), levels.len());
}

/// Input of such a size for the decompressor. It consists of empty blocks, so there is only a bit of output at the end.
#[test]
#[ignore = "takes long"]
fn long_input() {
    let borders = borders();
    all_cases(borders.len() as u64, |t| {
        let size = borders[t.case as usize] + t.rng.below(3) - 1;
        // The last block has whatever is missing to exactly this size, up to 65535 bytes.
        let mut content = vec![0; 60_000 + (size - 60_005) % 5];
        t.rng.fill(&mut content);
        let end = [&[1][..], &(content.len() as u16).to_le_bytes(), &(!content.len() as u16).to_le_bytes(), &content]
            .concat();
        let mut input = repeated(&[0, 0, 0, 0xff, 0xff].repeat(UNIT), size);
        let input = input.now();
        input[size - end.len()..].copy_from_slice(&end);
        let mut output = vec![0; content.len()];
        for &variant in &t.variants {
            subject::limit_features(variant);
            let done = Decompressor::new().decompress(Format::Raw, input, &mut output);
            let what = format!("{size} bytes of input, features {variant:#x}");
            assert_eq!(done, Ok(Decompressed { read: size, written: content.len() }), "{what}");
            assert!(output == content, "{what}: wrong output");
            output.fill(0);
            let short = Decompressor::new().decompress(Format::Raw, &input[..size - 1], &mut output);
            assert_eq!(short, Err(Truncated), "{what}, one byte too little");
        }
        subject::limit_features(!0);
    });
}

#[test]
#[ignore = "takes long"]
fn checksums() {
    let borders = borders();
    all_cases(2 * borders.len() as u64, |t| {
        let size = borders[t.case as usize / 2] + t.rng.below(3) - 1;
        // The largest bytes make the sums of an Adler-32 as large as possible.
        let unit = if t.case % 2 == 0 { vec![0xff; UNIT] } else { easy(&mut t.rng) };
        let mut input = repeated(&unit, size);
        let input = &*input.now();
        let expected = input.chunks(UNIT).fold((0, 1), |sums, part| t.sums(sums, part));
        for &variant in &t.variants {
            subject::limit_features(variant);
            let sums = (subject::crc32(0, input), subject::adler32(1, input));
            assert_eq!(sums, expected, "{size} bytes, features {variant:#x}");
        }
        subject::limit_features(!0);
    });
}

/// Smaller powers of two
#[test]
#[ignore = "takes long"]
fn powers_of_two() {
    let mut todo: Vec<(u32, u32)> =
        subject::levels().flat_map(|level| (19..=24).map(move |power| (level, power))).collect();
    Rng::new(seed()).shuffle(&mut todo);
    let (end, done) = (stop(0.25), Cell::new(0));
    all_cases(todo.len() as u64, |t: &mut Tester| {
        if Instant::now() > end {
            return;
        }
        done.set(done.get() + 1);
        let (level, power) = todo[t.case as usize];
        let size = (1 << power) + t.rng.below(5) - 2;
        let mut plain = if t.rng.one_in(2) { easy(&mut t.rng) } else { random::valid(&mut t.rng, size).out };
        while plain.len() < size {
            let more = data::any(&mut t.rng, (size - plain.len()).min(300_000));
            let again = t.rng.below(plain.len() + 1);
            plain.extend_from_within(again..(again + size).min(plain.len()));
            plain.extend(more);
        }
        plain.truncate(size);
        let format = t.rng.pick(&FORMATS);
        super::compress::check(t, format, level, &plain, 1);
    });
    println!("\nDid: {} of {} combinations of a level and a power of two", done.get(), todo.len());
}
