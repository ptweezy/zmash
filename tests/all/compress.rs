//! Tests of the compressor
use crate::util::check::{FORMATS, Tester};
use crate::util::harness::{CHECKS, all_cases, alone, random_cases, small};
use crate::util::memory::{Buffer, Place};
use crate::util::native::Settings;
use crate::util::rng::Rng;
use crate::util::subject::{self, Compressor, Decompressor};
use crate::util::{data, flushes, random};
use std::sync::atomic::Ordering::Relaxed;
use zmash::{Decompressed, Format};

/// Compresses this with one level, also into buffers of other sizes and in pieces, and has the result decoded by everyone.
pub fn check(t: &mut Tester, format: Format, level: u32, plain: &[u8], rooms: usize) {
    let bound = subject::compress_bound(format, plain.len());
    let (mut input, mut output) = (Buffer::new(plain.len()), Buffer::new(2 * bound));
    let mut c = Compressor::new(level).unwrap();
    let mut run = |place: Place, to: Place, room: usize| {
        // With large inputs, the best level takes seconds each time. This shows that something still happens.
        CHECKS.fetch_add(1, Relaxed);
        let input = input.at(place, plain.len());
        input.copy_from_slice(plain);
        let n = c.compress(format, input, output.at(to, room));
        assert!(output.intact(), "level {level}: something was written outside of an output of {room} bytes");
        assert!(input == plain, "level {level}: the input has changed");
        n.map(|n| output.now()[..n].to_vec())
    };

    let packed = run(Place::End, Place::End, bound).expect("the bound is too small");
    let n = packed.len();
    // The best level is slow, and so are large inputs. Most of them don't go through all of this, but through one of each kind.
    let all = plain.len() < if subject::less(level) > 1 { 10 } else { 30_000 } || t.rng.one_in(8);
    // The same everywhere, whatever the compressor and the output buffer have been used for before
    let mut more = [
        (Place::Start, Place::End, n),
        (Place::Middle(1), Place::Start, bound),
        (Place::End, Place::Middle(3), n),
        (Place::End, Place::End, n + t.rng.below(bound - n + 1)),
    ];
    t.rng.shuffle(&mut more);
    for (from, to, room) in more.into_iter().take(if all { 4 } else { 1 }) {
        let again = run(from, to, room);
        assert!(again.as_ref() == Some(&packed), "level {level}: another result with {room} bytes of room");
    }
    // In smaller buffers, there is no room.
    let rooms = if all { rooms.min(n) } else { 1 };
    for k in 0..rooms {
        let room = if rooms == n || k == 0 { n - 1 - k } else { t.rng.below(n) };
        assert!(run(Place::End, Place::End, room).is_none(), "level {level}: {n} bytes fit in {room}");
    }
    let one = t.rng.below(t.variants.len());
    for &v in if all { &t.variants } else { &t.variants[one..=one] } {
        subject::limit_features(v);
        assert!(run(Place::End, Place::End, bound).as_ref() == Some(&packed), "level {level}: features {v:#x}");
    }
    subject::limit_features(!0);

    t.check_valid(format, &packed, plain);
    t.check_judges(format, &packed, plain);
    flushes::check(t, format, level, plain, &packed);
}

#[test]
fn levels() {
    let _alone = alone();
    let levels = subject::levels();
    assert!(Compressor::new(levels.end() + 1).is_none() && Compressor::new(u32::MAX).is_none());
    assert!(Compressor::new(1 << 31).is_none());
    levels.for_each(|l| assert!(Compressor::new(l).is_some()));
}

#[test]
fn headers() {
    all_cases(subject::levels().count() as u64, |t| {
        let (level, plain) = (t.case as u32, b"plain");
        let mut out = [0; 100];
        let mut c = Compressor::new(level).unwrap();
        c.compress(Format::Zlib, plain, &mut out).unwrap();
        if let Some(zlib) = &t.zlib {
            // The header says how hard the compressor has tried, in four steps.
            let set = Settings { level: level.min(9) as i32, strategy: 0, mem: 8, window_bits: 15 };
            assert_eq!(out[..2], zlib.compress(Format::Zlib, set, &[(plain, 0)])[..2], "level {level}");
        }
        c.compress(Format::Gzip, plain, &mut out).unwrap();
        // No name and no time, so that the same input always gives the same file
        assert_eq!(out[..8], [0x1f, 0x8b, 8, 0, 0, 0, 0, 0], "level {level}");
        // How hard it has tried: 2 is slowest, 4 is fastest, 0 says nothing. And an unknown system.
        assert!([0, 2, 4].contains(&out[8]) && out[9] == 255, "level {level}: {:?}", &out[8..10]);
    });
}

#[test]
fn every_size() {
    let levels = subject::levels().count() as u64;
    all_cases(301 * levels, |t| {
        let (n, level) = ((t.case / levels) as usize, (t.case % levels) as u32);
        // The best level is slow.
        let one = t.rng.pick(&FORMATS);
        for format in FORMATS.into_iter().filter(|&format| subject::less(level) == 1 || format == one) {
            let plain = data::any(&mut t.rng, n);
            check(t, format, level, &plain, if n < 30 { 1000 } else { 5 });
        }
    });
}

#[test]
fn block_types() {
    // Small inputs for which it isn't obvious whether a stored, a static or a dynamic block is the best
    let levels = subject::levels().count() as u64;
    random_cases(1000 * levels, |t| {
        let level = (t.case % levels) as u32;
        if !(t.case / levels).is_multiple_of(subject::less(level) as u64) {
            return;
        }
        let max = t.rng.pick(&[300, 1000]);
        let n = t.rng.range(1, max);
        let (plain, format) = (data::make(&mut t.rng, 16, n), t.rng.pick(&FORMATS));
        check(t, format, level, &plain, 1);
    });
}

#[test]
fn random_data() {
    let levels = subject::levels().count() as u64;
    random_cases(35 * levels, |t| {
        let level = (t.case % levels) as u32;
        let max = t.rng.pick(&[1000, 20_000, 200_000, 200_000, 1 << 20]) / subject::less(level);
        let plain = if t.rng.one_in(3) {
            // Matches and literals as nobody would choose them, with codes that are as long as possible
            random::valid(&mut t.rng, max).out
        } else {
            let n = if t.rng.one_in(2) { t.rng.skewed(max) } else { t.rng.below(max) };
            data::any(&mut t.rng, n)
        };
        let format = t.rng.pick(&FORMATS);
        check(t, format, level, &plain, 5);
    });
}

#[test]
fn around_limits() {
    // Match finders work in parts of some KB, and leave small inputs to others: so all sizes near these limits. Then there
    // are the sizes of stored blocks and of the window, and what 16 bits can count: a few near each of them.
    const LARGE: [usize; 7] = [1 << 15, 65535, 1 << 16, 2 * 65535, 1 << 17, 3 * 65535, 1 << 18];
    let levels = subject::levels().count() as u64;
    let near = |n: usize| n - 3..=n + 3;
    let some = (9..=14).flat_map(|k| [1 << k, 3 << (k - 1)]).flat_map(near).map(|n| n..=n);
    let sizes: Vec<_> = some.chain(LARGE.map(near)).collect();
    all_cases(sizes.len() as u64 * levels, |t| {
        let (sizes, level) = (&sizes[(t.case / levels) as usize], (t.case % levels) as u32);
        let mut kinds = [0, 1, 17];
        t.rng.shuffle(&mut kinds);
        for kind in kinds.into_iter().take(if subject::less(level) == 1 && *sizes.start() < 60_000 { 2 } else { 1 }) {
            let n = t.rng.range(*sizes.start(), *sizes.end());
            let (plain, format) = (data::make(&mut t.rng, kind, n), t.rng.pick(&FORMATS));
            check(t, format, level, &plain, if subject::less(level) == 1 { 3 } else { 1 });
        }
    });
}

/// The same few bytes until there are `size` more
fn add_run(r: &mut Rng, plain: &mut Vec<u8>, size: usize) {
    let (from, period) = (plain.len(), r.pick(&[1, 1, 2, 3, 7, 40, 258, 300, 32768]));
    plain.resize(from + period, 0);
    r.fill(&mut plain[from..]);
    while plain.len() < from + size {
        let n = plain.len() - from;
        plain.extend_from_within(from..from + n.min(size - n));
    }
}

/// An input that repeats a few bytes from the start on gets the same offset whatever the one before it has ended with.
#[test]
fn short_periods() {
    let _alone = alone();
    let periodic = |period: usize| -> Vec<u8> { (0..5000).map(|i| (i % period * 7) as u8).collect() };
    let mut out = [[0; 6000]; 2];
    for level in subject::levels() {
        let mut used = Compressor::new(level).unwrap();
        for before in 2..=40 {
            for period in (1..before).filter(|&period| before % period == 0) {
                let (input, [ours, new]) = (periodic(period), &mut out);
                used.compress(Format::Raw, &periodic(before), ours).unwrap();
                let n = used.compress(Format::Raw, &input, ours).unwrap();
                let wanted = Compressor::new(level).unwrap().compress(Format::Raw, &input, new).unwrap();
                assert!(
                    ours[..n] == new[..wanted],
                    "level {level}, period {period} behind {before}: {n} bytes, not {wanted}"
                );
            }
        }
    }
}

#[test]
fn long_runs() {
    // The same few bytes for megabytes, so thousands of equal matches, beside data that keeps their codes from being short
    let levels = subject::levels().count() as u64;
    random_cases(2 * levels, |t| {
        let level = (t.case % levels) as u32;
        if subject::less(level) > 1 && t.case >= levels {
            return; // It is slow.
        }
        let mut plain = Vec::new();
        for _ in 0..t.rng.range(1, 2) {
            let size = t.rng.skewed(100_000);
            plain.extend(data::any(&mut t.rng, size));
            let size = t.rng.range(1 << 20, 3 << 20) / subject::less(level);
            add_run(&mut t.rng, &mut plain, size);
        }
        plain.extend(data::any(&mut t.rng, 1000));
        let format = t.rng.pick(&FORMATS);
        check(t, format, level, &plain, 2);
    });
}

#[test]
fn longest_runs() {
    // More matches of 258 bytes than 16 bits can count, for one of the fast levels and one of the middle ones. The best level never has
    // so many in the same block.
    let least = if small() { 1 << 20 } else { (1 << 16) * 258 };
    all_cases(2, |t| {
        let mut plain = data::any(&mut t.rng, 1000);
        let (format, level) = (t.rng.pick(&FORMATS), [t.rng.range(1, 3), t.rng.range(4, 8)][t.case as usize]);
        let level = (level as u32).min(*subject::levels().end());
        let size = least + t.rng.below(1000);
        add_run(&mut t.rng, &mut plain, size);
        plain.extend(data::any(&mut t.rng, 1000));
        check(t, format, level, &plain, 1);
    });
}

#[test]
fn only_just() {
    // Noise in which some bytes are the same, just as many as it takes to make the output smaller. A block that ends there is
    // nearly as large as if it were stored. If all blocks are like that, their sum still has to stay below the bound.
    const SIZES: [usize; 8] = [10_000, 16384, 20_000, 32768, 40_000, 50_000, 65535, 100_000];
    let levels = subject::levels().count() as u64;
    random_cases(SIZES.len() as u64 * levels, |t| {
        let (level, size) = ((t.case % levels) as u32, SIZES[(t.case / levels) as usize % SIZES.len()]);
        let (mut c, mut plain) = (Compressor::new(level).unwrap(), Vec::new());
        let mut out = vec![0; subject::compress_bound(Format::Raw, 400_000)];
        for _ in 0..(100_000 / size / subject::less(level)).clamp(1, 2) {
            let mut places: Vec<usize> = (plain.len()..plain.len() + size).collect();
            plain.extend(data::make(&mut t.rng, 1, size));
            t.rng.shuffle(&mut places);
            let with = |n: usize| {
                let mut v = plain.clone();
                places[..n].iter().for_each(|&i| v[i] = 77);
                v
            };
            let mut size_with = |n: usize| c.compress(Format::Raw, &with(n), &mut out).unwrap();
            let (noise, mut too_few, mut enough) = (size_with(0), 0, size / 8);
            while enough - too_few > 1 {
                let n = (too_few + enough) / 2;
                *if size_with(n) < noise { &mut enough } else { &mut too_few } = n;
            }
            plain = with(enough);
        }
        let format = t.rng.pick(&FORMATS);
        check(t, format, level, &plain, 3);
    });
}

#[test]
fn code_limits() {
    // Data whose best codes are longer than what DEFLATE allows
    let levels = subject::levels().count() as u64;
    const KINDS: [fn(&mut Rng) -> Vec<u8>; 3] = [data::long_lengths, data::long_offsets, data::long_precode];
    all_cases(9 * levels, |t| {
        let level = (t.case % levels) as u32;
        let make = KINDS[(t.case / levels) as usize % 3];
        let (plain, format) = (make(&mut t.rng), t.rng.pick(&FORMATS));
        check(t, format, level, &plain, 3);
    });
}

/// Inputs whose compressed sizes are compared: 300,000 bytes of a kind of data, or many small pieces of it, where the
/// headers of the blocks matter more. They are the same for every seed.
fn samples(kind: usize, small: bool) -> Vec<Vec<u8>> {
    let r = &mut Rng::for_case(1, "sizes", kind as u64);
    let mut few = || 1 + (r.below(3000) >> r.below(5));
    let lens: Vec<usize> = if small { (0..200).map(|_| few()).collect() } else { vec![300_000] };
    lens.into_iter().map(|n| data::make(r, kind, n)).collect()
}
/// What every level makes of all of them together
fn sizes_of(samples: &[Vec<u8>]) -> Vec<usize> {
    let size = |level| {
        let mut c = Compressor::new(level).unwrap();
        let size = |plain: &Vec<u8>| {
            let mut output = vec![0; subject::compress_bound(Format::Raw, plain.len())];
            c.compress(Format::Raw, plain, &mut output).unwrap()
        };
        samples.iter().map(size).sum()
    };
    subject::levels().map(size).collect()
}

/// The CPU features with which each kind of match finders works, as far as this computer can run it: those for AVX2, for NEON,
/// and the ones without vectors. The levels from 4 on have the same output with AVX2 and NEON. Without vectors, levels 6 to 8 look
/// for more matches where there are no others than on x86-64, so these CPUs have their own lines. WebAssembly with SIMD has the finders
/// for NEON.
fn finders(t: &Tester) -> Vec<(&'static str, u32)> {
    const AVX2: u32 = 1 << 2;
    let (mut all, mut none) = (t.variants[0], t.variants[t.variants.len() - 1]);
    if !subject::shows_features() {
        // It has to find what this crate finds: with another finder, some sizes are larger.
        all = zmash::internals::cpu_features();
        none = all;
    }
    if cfg!(any(all(target_arch = "aarch64", target_endian = "little"), target_feature = "simd128")) {
        return vec![("neon", all)];
    }
    let mut finders = vec![];
    if cfg!(target_arch = "x86_64") && all & AVX2 != 0 {
        finders.push(("avx2", all));
    }
    if !cfg!(target_arch = "x86_64") {
        finders.push(("other", none));
    } else if none & AVX2 == 0 {
        finders.push(("plain", none));
    }
    finders
}

/// For each kind of finders, two lines for each level, with large inputs and with small ones: a size for each kind of data
const FILE: &str = include_str!("sizes.txt");
const SETS: [(&str, bool); 2] = [("large", false), ("small", true)];

fn in_file(finder: &str, level: usize, set: &str, kind: usize) -> Option<usize> {
    let line = FILE.lines().find_map(|l| l.strip_prefix(&format!("{finder} {level} {set}:")))?;
    line.split_whitespace().nth(kind).map(|n| n.parse().unwrap())
}

/// A mistake in a match finder doesn't make the output wrong, only larger. That shows if it is compared with what the same
/// level made before.
#[test]
fn sizes_before() {
    let make = |finder: u32, kind: usize, small: bool| {
        subject::limit_features(finder);
        let sizes = sizes_of(&samples(kind, small));
        subject::limit_features(!0);
        sizes
    };
    if std::env::var_os("UPDATE").is_some() {
        // Lines for finders that don't work on this computer stay.
        let mut lines: Vec<String> = FILE.lines().map(String::from).collect();
        for (name, features) in finders(&Tester::new("sizes")) {
            lines.retain(|l| !l.starts_with(name));
            let all =
                SETS.map(|(_, small)| (0..data::NUM_FIXED).map(|kind| make(features, kind, small)).collect::<Vec<_>>());
            for level in 0..subject::levels().count() {
                for ((set, _), sizes) in SETS.iter().zip(&all) {
                    let sizes: String = sizes.iter().map(|s| format!(" {}", s[level])).collect();
                    lines.push(format!("{name} {level} {set}:{sizes}"));
                }
            }
        }
        lines.sort();
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/all/sizes.txt");
        std::fs::write(path, lines.join("\n") + "\n").unwrap();
        return;
    }
    let exact = std::env::var_os("EXACT").is_some();
    all_cases(2 * data::NUM_FIXED as u64, |t| {
        let (kind, (set, small)) = (t.case as usize / 2, SETS[t.case as usize % 2]);
        for (name, features) in finders(t) {
            for (level, now) in make(features, kind, small).into_iter().enumerate() {
                let before = in_file(name, level, set, kind);
                let fine = match before {
                    // The highest level makes the same on every CPU, also with 32 bits.
                    Some(before) if exact || level + 1 == subject::levels().count() => now == before,
                    Some(before) => now <= before + before / 200 + 10,
                    None => !exact,
                };
                let again = "If that is how it should be: UPDATE=1 cargo test --release sizes_before";
                assert!(fine, "{name}: level {level} makes {now} bytes, and sizes.txt says {before:?}. {again}");
            }
        }
    });
}

#[test]
fn sizes() {
    // This compares with other libraries. Where zlib-ng stands in for zlib, its levels have other sizes.
    all_cases(2 * data::NUM_KINDS as u64, |t| {
        let Some(zlib) = t.zlib.as_ref().filter(|z| !z.version.contains("ng")) else { return };
        let (kind, (set, small)) = (t.case as usize / 2, SETS[t.case as usize % 2]);
        let samples = samples(kind, small);
        let by_zlib = [1, 9].map(|level| {
            let set = Settings { level, strategy: 0, mem: 8, window_bits: 15 };
            samples.iter().map(|plain| zlib.compress(Format::Raw, set, &[(plain, 0)]).len()).sum::<usize>()
        });
        let name = format!("data {kind:2} {}", if small { "small" } else { "large" });
        for r in &t.judges {
            let one = |level, plain: &Vec<u8>| r.compress(Format::Raw, level, plain).map_or(0, |s| s.len());
            let all = |&level: &i32| samples.iter().map(|plain| one(level, plain)).sum();
            println!("{name}, {}: {:?}", r.name, r.levels.iter().map(all).collect::<Vec<usize>>());
        }
        for (finder, features) in finders(t) {
            // `sizes_before` finds out whether what the file says is still true.
            let known = (0..subject::levels().count()).map(|level| in_file(finder, level, set, kind));
            let sizes = known.collect::<Option<Vec<usize>>>().unwrap_or_else(|| {
                subject::limit_features(features);
                let sizes = sizes_of(&samples);
                subject::limit_features(!0);
                sizes
            });
            println!("{name}, {finder}: zlib -1 and -9 {by_zlib:?}, by level {sizes:?}");
            // libdeflate and zlib-ng would pass this. With some of this data, zlib-ng's level 1 is 21% worse than zlib's, and
            // each of them has levels that make the output up to 9% larger than the level below. Where zlib's level 9 finds the
            // longest of very many matches, it is up to 2% better than the highest level here (kinds 3 and 12, large).
            // One more byte for each input is no fault.
            let (top, more) = (sizes.len() - 1, samples.len().max(100));
            for level in 1..=top {
                // The first level writes short inputs with the static codes. Where few different bytes are in use, others save much more.
                let tenths = if level == 1 && small { 17 } else { 13 };
                let limit =
                    if level == top && top > 3 { by_zlib[1] * 21 / 20 } else { by_zlib[0] * tenths / 10 } + more;
                assert!(
                    sizes[level] <= limit,
                    "{finder}, level {level} is bad: {sizes:?}, but zlib -1 and -9 make {by_zlib:?}"
                );
                let below = sizes[level - 1] * 11 / 10 + 100;
                assert!(sizes[level] <= below, "{finder}, level {level} is worse than the one before: {sizes:?}");
            }
            // The best level begins with prices of its own, not with what the others find, so it can be a bit worse than one of them.
            let least = sizes.iter().min().unwrap() * 51 / 50 + 10;
            assert!(sizes[top] <= least, "{finder}: the best level isn't the best: {sizes:?}");
        }
    });
}

#[test]
fn reuse() {
    // One compressor for all kinds of inputs, compared with new ones
    let levels = subject::levels().count() as u64;
    random_cases(10 * levels, |t| {
        let level = (t.case % levels) as u32;
        let mut old = Compressor::new(level).unwrap();
        for _ in 0..30 {
            let max = t.rng.pick(&[100, 5000, 100_000]);
            let n = t.rng.skewed(max);
            let plain = data::any(&mut t.rng, n);
            let format = t.rng.pick(&FORMATS);
            let bound = subject::compress_bound(format, n);
            let (mut a, mut b) = (vec![1; bound], vec![2; bound]);
            if t.rng.one_in(4) {
                // This one fails.
                let room = t.rng.below(n.clamp(1, 1000));
                old.compress(format, &plain, &mut a[..room]);
            }
            let (x, y) = (
                old.compress(format, &plain, &mut a),
                Compressor::new(level).unwrap().compress(format, &plain, &mut b),
            );
            assert!(
                x.is_some() && x == y && a[..x.unwrap()] == b[..x.unwrap()],
                "level {level}: another result after reuse"
            );
        }
    });
}

/// At level 10, inputs of these sizes have only full lanes, and behind the last one is what a larger input has left. A run that goes on to the end
/// must not depend on that.
#[test]
fn runs_to_the_end() {
    random_cases(200, |t| {
        let level = subject::levels().end() - (t.case % 4 == 0) as u32;
        let (mut used, mut out) = (Compressor::new(level).unwrap(), [vec![1; 60_000], vec![2; 60_000]]);
        let size = t.rng.range(17_000, 50_000);
        used.compress(Format::Raw, &data::any(&mut t.rng, size), &mut out[0]).unwrap();
        for _ in 0..8 {
            let n = 64 * t.rng.range(32, 256);
            let mut plain = data::any(&mut t.rng, n);
            let end = t.rng.below(n);
            plain[end..].fill(0);
            let n = used.compress(Format::Raw, &plain, &mut out[0]).unwrap();
            let wanted = Compressor::new(level).unwrap().compress(Format::Raw, &plain, &mut out[1]).unwrap();
            assert!(out[0][..n] == out[1][..wanted], "level {level}, {} bytes: {n} bytes, not {wanted}", plain.len());
        }
    });
}

/// What a new compressor makes of this. The output is right.
fn size(t: &mut Tester, level: u32, plain: &[u8]) -> usize {
    let mut packed = vec![0; subject::compress_bound(Format::Raw, plain.len())];
    let n = Compressor::new(level).unwrap().compress(Format::Raw, plain, &mut packed).unwrap();
    t.check_valid(Format::Raw, &packed[..n], plain);
    n
}

/// Each part of the data has only a few bytes of its own, so that there are about as many blocks as level 10 can make.
#[test]
fn many_blocks() {
    random_cases(24, |t| {
        let level = subject::levels().end() - (t.case % 4 == 0) as u32;
        let (size, part) = (t.rng.range(17_000, 150_000), t.rng.range(700, 1000));
        let mut plain = Vec::new();
        while plain.len() < size {
            let own: Vec<u8> = (0..t.rng.range(8, 24)).map(|_| t.rng.below(256) as u8).collect();
            plain.extend((0..part).map(|_| t.rng.pick(&own)));
        }
        let mut packed = vec![0; subject::compress_bound(Format::Raw, plain.len())];
        let n = Compressor::new(level).unwrap().compress(Format::Raw, &plain, &mut packed).unwrap();
        // A single block would hardly be smaller than the data.
        let most = plain.len() * if level == *subject::levels().end() { 3 } else { 4 } / 5;
        assert!(n < most, "level {level}: {n} bytes for {} in parts of {part}", plain.len());
        t.check_valid(Format::Raw, &packed[..n], &plain);
    });
}

/// Noise behind other data is stored, wherever the regions of level 10 end. That takes 5 bytes for each 65,535.
#[test]
fn noise_at_the_end() {
    random_cases(20, |t| {
        let (front, noise) = (t.rng.range(60_000, 260_000), t.rng.range(30_000, 90_000));
        let mut plain: Vec<u8> = (0..front).map(|_| t.rng.pick(b"0123456789abcdef")).collect();
        let without = size(t, *subject::levels().end(), &plain);
        plain.extend((0..noise).map(|_| t.rng.byte()));
        let with = size(t, *subject::levels().end(), &plain);
        assert!(with <= without + noise + 200, "{front} bytes take {without}, but {with} with {noise} of noise");
    });
}

/// Level 10 begins with several prices, because it can't get away from bad ones by itself. With each of these inputs, only some of them lead to
/// anything that is smaller than the output of a lower level.
#[test]
fn other_prices() {
    random_cases(60, |t| {
        let kind = t.case % 4;
        let plain: Vec<u8> = match kind {
            // Codes of four bytes in their order, here those of GB 18030
            0 => {
                let code = |i: u32| [0x81 + i / 12_600, 0x30 + i / 1260 % 10, 0x81 + i / 10 % 126, 0x30 + i % 10];
                (0..t.rng.range(4000, 50_000) as u32).flat_map(code).map(|x| x as u8).collect()
            }
            // Numbers with 64 bits, of which only a few are used
            1 => {
                let bits = t.rng.range(20, 40);
                (0..t.rng.range(4000, 20_000)).flat_map(|_| (t.rng.next64() >> (64 - bits)).to_le_bytes()).collect()
            }
            // A few pieces of different kinds
            2 => (0..t.rng.range(2, 5)).flat_map(|_| data::any(&mut t.rng, 1500)).collect(),
            // Numbers with 32 bits that go up by the same step each time
            _ => {
                let (first, step) = (t.rng.pick(&[0, 1, 1000, 65_530, 1_000_000]), t.rng.range(1, 8) as u32);
                (0..t.rng.range(150, 1200) as u32).flat_map(|i| (first + i * step).to_le_bytes()).collect()
            }
        };
        let [eight, nine, ten] = [8, 9, 10].map(|level| size(t, level, &plain));
        // Some data, such as numbers with 38 bits, has a way that no prices to begin with lead to. Without SIMD, level 9 is nearly level 10. Of
        // all tables with 32-bit numbers, the worst ones are 4 bytes below this.
        let most = eight.min(nine) + 25 + plain.len() / 80;
        assert!(ten <= most, "kind {kind}, {} bytes: {ten} at level 10, {nine} and {eight} below", plain.len());
    });
}

/// Level 10 leaves out passes that wouldn't make the output smaller, and most of the turns in the others. Each of these inputs needs something
/// that other data doesn't, and would take at least 2% more without it. Without SIMD, level 9 works in the same way.
#[test]
fn nothing_left_out() {
    all_cases(29, |t| {
        let row = |first: u8, count: usize, other: u8| [vec![first], vec![other; count]].concat();
        let once = |first: u32, count: u32| (first..first + count).map(|i| (i * 77 % 251) as u8).collect::<Vec<u8>>();
        // The bits of these numbers from 16 on are as good as random ones.
        let noise = |count: usize| {
            let next = |x: &u32| Some(x.wrapping_mul(1_103_515_245).wrapping_add(12_345));
            core::iter::successors(Some(1u32), next).skip(1).take(count).map(|x| x >> 16).collect::<Vec<u32>>()
        };
        // Hexadecimal digits, and noise among them
        let among = |count: usize, place: core::ops::Range<usize>| {
            let digit = |x: u32| b"0123456789abcdef"[x as usize % 16];
            let byte = |(i, x)| if place.contains(&i) { x as u8 } else { digit(x) };
            noise(count).into_iter().enumerate().map(byte).collect::<Vec<u8>>()
        };
        // Short reads, as they come from a sequencer
        let bases = |count: usize| noise(count).iter().map(|&x| b"ACGT"[x as usize % 4]).collect::<Vec<u8>>();
        let reads = || {
            let read = |(i, bases): (usize, &[u8])| {
                [format!("@SRR001.{i} {i}/1\n").as_bytes(), bases, b"\n+\n", &[b'I'; 36], b"\n"].concat()
            };
            bases(800 * 36).chunks(36).enumerate().flat_map(read).collect::<Vec<u8>>()
        };
        let level = if t.case < 24 { 10 } else { 9 };
        let (plain, packed): (Vec<u8>, usize) = match t.case {
            // The ways with the cheaper offsets are the only better ones.
            0 => ((0..2050u32).flat_map(|i| (1000 + 100 * i).to_le_bytes()).collect(), 3424),
            1 => {
                let (number, rest) = (|i: u32| (0xfffa + 40 * i).to_le_bytes(), [0x12, 0x34, 0x56, 0x78, 0x9a, 0xbc]);
                ((0..42).flat_map(|i| [&number(i)[..], &number(i), &rest].concat()).collect(), 161)
            }
            // The same where a block goes on from the region before
            2 => {
                let number = |i: u16| (2 * i + 1).to_be_bytes();
                ((0..15_111).flat_map(|i| [&number(i), &number(i), &number(i), &b"and"[..]].concat()).collect(), 26_872)
            }
            // Trials find much shorter ways, although everything is in long matches already.
            3 => ((0..2050u32).flat_map(|i| [(4 * i) as u8, 1, 2, 3]).collect(), 169),
            // Zeros are cheap literals, but matches with them are still better.
            4 => {
                let number = |i: u64| (1000 + 10 * i).to_le_bytes();
                ((0..83).flat_map(|i| [&number(i)[..], &number(i), &[0; 6]].concat()).collect(), 232)
            }
            // The longest matches reach nearly two lanes further.
            5 => (b"000000000 ".repeat(1000)[..8546].to_vec(), 39),
            // The nearest match is as long as the longest one, because both have 258 bytes.
            6 => (row(0, 1024, 255).repeat(64), 160),
            // The last pass joins what the lanes have at their borders.
            7 => (row(0, 384, 255).repeat(256), 340),
            // What comes only once is a block of its own: a stored one in front of its repetitions, and one with the static codes behind others.
            8 => (once(0, 64).repeat(128), 109),
            9 => ([vec![0; 8800], once(0, 32)].concat(), 61),
            // Some bytes between zeros: two neighbors wouldn't take less together, but all blocks do.
            10 => {
                let bytes: Vec<u8> = (0..5).flat_map(|i| [vec![0; 7000], once(7 * i, 40)].concat()).collect();
                ([bytes, vec![0; 7000]].concat(), 173)
            }
            // The prices of the last pass change what's behind each lane, although the steps before it were all the same.
            11 => ([once(0, 22), row(4, 9, 0).repeat(300)].concat()[..2945].to_vec(), 53),
            // The rows of a blank picture, where lanes are longer than the longest match
            12 => (row(0, 11, 231).repeat(22_528), 550),
            // The corners of triangles in a grid have many zeros, but the way that only has matches is the shortest one.
            13 => {
                let corners = |i: u32| [0, 1, 512, 512, 1, 513].map(|corner| (i + i / 511 + corner).to_le_bytes());
                ((0..1022).flat_map(|i| corners(i).concat()).collect(), 4030)
            }
            // Before it has matches, each half of a wave looks like a block of its own.
            14 => {
                let half = |x: i32| 200 - x * x * 200 / 961;
                ((0..299).flat_map(|i| (half(i % 63 - 31) * (1 - i / 63 % 2 * 2)).to_le_bytes()).collect(), 210)
            }
            // With these two counters, literals have to be dearer than in other trials.
            15 => {
                let number = |i: u32| ((81 + 4 * i) as u16).to_be_bytes();
                ((0..22_724).flat_map(|i| [&number(i)[..], &[(i % 24 * 9) as u8, 0, 0, 0]].concat()).collect(), 43_200)
            }
            // The second copy of the list isn't among the first 256 places that begin like it.
            16 => {
                let word = |x: u32| if x & 1 > 0 { &b"true,"[..] } else { b"false," };
                (noise(5450).iter().flat_map(|&x| word(x)).copied().collect::<Vec<u8>>().repeat(2), 1400)
            }
            // Noise gets stored, also in front of its own repetition, and its border moves to the right place.
            17 => (noise(560).iter().map(|&x| x as u8).collect::<Vec<u8>>().repeat(2), 576),
            18 => (among(1040, 0..540), 830),
            // The offsets of the nearest matches show that one of them, which is far away, has to get cheap.
            19 => {
                let record = |(i, x): (u32, u32)| [&(9 * i).to_le_bytes()[..], &[x as u8 % 64, 0, 0]].concat();
                ((0..).zip(noise(4000)).flat_map(record).collect(), 11_600)
            }
            // For this counter, literals have to be even dearer than for the two.
            20 => {
                let record = |i: u32| [&((127 * i) as u16).to_le_bytes()[..], &[255, 0, 0]].concat();
                ((0..4000).flat_map(record).collect(), 8200)
            }
            // The best prices for these come from those with only a few matches.
            21 => (reads(), 12_900),
            22 => ([vec![0; 280], bases(108)].concat(), 55),
            // Here, the nearest matches show it again, for only a few KB.
            23 => {
                let record = |(i, x): (u32, u32)| [&i.to_be_bytes()[..], &[x as u8 % 64, 0, 0]].concat();
                ((0..).zip(noise(800)).flat_map(record).collect(), 2090)
            }
            24 => ((0..256u32).flat_map(|i| (100_000 + i).to_le_bytes()).collect(), 405),
            25 => (row(0, 480, 231).repeat(480), 680),
            26 => (reads(), 13_000),
            // Some of these bytes come much more often than others, but hardly any match is worth it.
            27 => (noise(60_000).iter().map(|&x| (x | 1 << 15).trailing_zeros() as u8).collect(), 15_100),
            // The part that the trials look at is all noise, and the rest isn't.
            _ => (among(100_000, 40_000..60_000), 61_500),
        };
        // With AVX2 or NEON, level 9 has another way to find matches.
        let few = finders(t).into_iter().filter(|(kind, _)| ["plain", "other"].contains(kind));
        for v in if level == 9 { few.map(|(_, v)| v).collect() } else { t.variants.clone() } {
            subject::limit_features(v);
            let n = size(t, level, &plain);
            assert!(n <= packed, "level {level}, {} bytes, features {v:#x}: {n} instead of {packed}", plain.len());
        }
        subject::limit_features(!0);
    });
}

/// Words that consist of their own parts have many ways with long matches. CPUs without SIMD have to find a good one at level 9, too.
#[test]
fn long_matches() {
    all_cases(2, |t| {
        for n in [500, 1000, 2000, 4096, 17_000] {
            let mut plain = vec![b'a'];
            let mut before = 1;
            while plain.len() < n {
                let word: Vec<u8> = match t.case {
                    // Thue and Morse: behind each word is the same one with the two letters exchanged.
                    0 => plain.iter().map(|&x| x ^ 3).collect(),
                    // Fibonacci: behind each word is the one before it.
                    _ => plain[..before].to_vec(),
                };
                before = plain.len();
                plain.extend(word);
            }
            plain.truncate(n);
            let ten = size(t, 10, &plain);
            for v in t.variants.clone() {
                subject::limit_features(v);
                let nine = size(t, 9, &plain);
                assert!(nine <= ten * 5 / 4 + 3, "{n} bytes, features {v:#x}: {nine} at level 9, {ten} at level 10");
            }
            subject::limit_features(!0);
        }
    });
}

/// Noise with 128 values needs a single block, but at level 10, no block has more than 600,000 tokens.
#[test]
fn large_block() {
    all_cases(1, |t| {
        let plain: Vec<u8> = (0..700_000).map(|_| t.rng.byte() / 2).collect();
        let mut packed = vec![0; subject::compress_bound(Format::Raw, plain.len())];
        let n = Compressor::new(*subject::levels().end()).unwrap().compress(Format::Raw, &plain, &mut packed).unwrap();
        // The end of the block needs a codeword, too, so one or two of the values have 8 bits instead of 7.
        assert!(n < 614_000, "{n} bytes");
        t.check_valid(Format::Raw, &packed[..n], &plain);
    });
}

/// Some data and what a new compressor makes of them
struct Sample {
    format: Format,
    plain: Vec<u8>,
    packed: Vec<u8>,
}

fn sample(r: &mut Rng, level: u32, size: usize) -> Sample {
    let (n, format) = (r.below(size), r.pick(&FORMATS));
    let mut plain = data::any(r, n);
    if r.one_in(4) {
        // This may look like what is behind the end of another one.
        let zeros = r.below(20).min(n);
        plain[..zeros].fill(0);
        plain[n - zeros..].fill(0);
    }
    let mut packed = vec![0; subject::compress_bound(format, n)];
    let n = Compressor::new(level).unwrap().compress(format, &plain, &mut packed).unwrap();
    packed.truncate(n);
    Sample { format, plain, packed }
}

/// The fast levels have a mode for tables of numbers. They find out that this is one, whatever a piece of it begins with. (In a few
/// pieces, they don't, because two strings share a place in a small table.) The first level only has it for more than 4 KB.
#[test]
fn tables() {
    let table: Vec<u8> = (0..20_000u32).flat_map(|i| [(i * 3 + 70_000).to_be_bytes(), [0, 0, 7, 1]].concat()).collect();
    all_cases(3, |t| {
        for &v in &t.variants {
            subject::limit_features(v);
            let (mut c, mut out) = (Compressor::new(t.case as u32 + 1).unwrap(), [0; 9000]);
            let len = if t.case == 0 { 20_000 } else { 4096 };
            let pieces = (0..1000).map(|i| c.compress(Format::Raw, &table[i..][..len], &mut out).unwrap());
            let size = pieces.sum::<usize>() / 1000;
            assert!(size < len * 13 / 50, "level {}, features {v:#x}: {size} bytes for a piece", t.case + 1);
        }
        subject::limit_features(!0);
    });
}

#[test]
fn many_streams() {
    // One compressor for thousands of streams. Match finders may count positions on from one stream to the next, and
    // start again after some KB or MB. Then nothing old may look like a part of the new stream, even if it has the same
    // bytes: so these are always the same few streams, in any order.
    const SIZES: [(usize, usize); 3] = [(200, 10_000), (3000, 2500), (20_000, 500)];
    let levels = subject::levels().count() as u64;
    all_cases(2 * SIZES.len() as u64 * levels, |t| {
        let (level, i) = ((t.case % levels) as u32, (t.case / levels) as usize);
        let (size, count) = SIZES[i % SIZES.len()];
        // The newest code, and the plain one
        subject::limit_features(t.variants[if i < SIZES.len() { 0 } else { t.variants.len() - 1 }]);
        let samples: Vec<_> = (0..40).map(|_| sample(&mut t.rng, level, size)).collect();
        let (mut c, mut d) = (Compressor::new(level).unwrap(), Decompressor::new());
        let (mut out, mut back) = (vec![0; subject::compress_bound(Format::Gzip, size)], vec![0; size]);
        // The best level is slow, and it begins anew with each stream.
        let count = if subject::less(level) > 1 { count / 20 } else { count };
        for i in 0..if small() { 100 } else { count } {
            let Sample { format, plain, packed } = &samples[t.rng.below(samples.len())];
            if t.rng.one_in(10) {
                // This one stops somewhere in the middle.
                let room = t.rng.below(packed.len());
                assert_eq!(c.compress(*format, plain, &mut out[..room]), None, "level {level}, room for {room} bytes");
                continue;
            }
            let (n, back) = (c.compress(*format, plain, &mut out), &mut back[..plain.len()]);
            let same = n.is_some_and(|n| out[..n] == packed[..]);
            assert!(same, "level {level}, stream {i} with {} bytes: a new compressor makes another one", plain.len());
            let all = Decompressed { read: packed.len(), written: plain.len() };
            assert_eq!(d.decompress(*format, packed, back), Ok(all), "level {level}, stream {i}");
            assert!(back == plain, "level {level}, stream {i}: wrong output");
        }
        subject::limit_features(!0);
    });
}
