//! What the documentation promises about the interface, and what programs rely on without asking: no memory, little stack,
//! several threads.
use crate::util::check::FORMATS;
use crate::util::harness::{all_cases, alone, small};
use crate::util::random;
use crate::util::rng::Rng;
use crate::util::stream::{Code, Codes, Stream, wrap};
use crate::util::{data, subject};
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::hint::black_box;
use zmash::DecompressError::{BadData, NoMemory, NoSpace, Truncated};
use zmash::{
    CompressError, Compressor, Decompressed, Decompressor, Flush, Format, MAX_LEVEL, MIN_LEVEL, Progress, Status,
    StreamCompressor, StreamDecompressor,
};

/// The memory of this program. It can run out.
struct Memory;
thread_local! {
    /// How many more allocations this thread gets
    static LEFT: Cell<usize> = const { Cell::new(usize::MAX) };
    /// Allocations that haven't been given back, and their bytes
    static IN_USE: Cell<isize> = const { Cell::new(0) };
    static BYTES: Cell<isize> = const { Cell::new(0) };
}
fn allowed(size: usize) -> bool {
    // The message of a failed test needs some, too.
    let left = if std::thread::panicking() { usize::MAX } else { LEFT.get() };
    if left != usize::MAX && left != 0 {
        LEFT.set(left - 1);
    }
    IN_USE.set(IN_USE.get() + (left != 0) as isize);
    BYTES.set(BYTES.get() + if left != 0 { size as isize } else { 0 });
    left != 0
}
// SAFETY: it does what the system's allocator does, or returns null, which is always allowed.
unsafe impl GlobalAlloc for Memory {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        // SAFETY: the caller promises the same as this needs, here and below.
        if allowed(l.size()) { unsafe { System.alloc(l) } } else { std::ptr::null_mut() }
    }
    unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 {
        // If blocks had to be at multiples of a larger number, the system's allocator would write all the zeros itself. The library asks
        // for much more than it uses, so it mustn't want that.
        let easy = l.align() <= 8;
        // SAFETY: see above
        if easy && allowed(l.size()) { unsafe { System.alloc_zeroed(l) } } else { std::ptr::null_mut() }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        IN_USE.set(IN_USE.get() - 1);
        BYTES.set(BYTES.get() - l.size() as isize);
        // SAFETY: see above
        unsafe { System.dealloc(p, l) }
    }
}
#[global_allocator]
static MEMORY: Memory = Memory;

/// Runs this with so many allocations. After those, there is no memory left.
fn with_allocations<R>(n: usize, f: impl FnOnce() -> R) -> R {
    let (mut f, mut r) = (Some(f), None);
    let mut call = || r = f.take().map(|f| f());
    LEFT.set(n);
    // The compiler may assume that an allocation changes none of our variables, so it must not know what this calls.
    black_box::<&mut dyn FnMut()>(&mut call)();
    LEFT.set(usize::MAX);
    r.unwrap()
}

#[test]
fn usual() {
    let _alone = alone();
    fn can_change_threads<T: Send + Sync>() {}
    can_change_threads::<Decompressor>();
    can_change_threads::<StreamDecompressor>();
    #[cfg(feature = "std")]
    can_change_threads::<zmash::DecompressReader<&[u8]>>();
    can_change_threads::<Compressor>();
    can_change_threads::<StreamCompressor>();
    const NEW: Decompressor = Decompressor::new();
    let plain = b"This is a test. This is only a test.";
    for format in FORMATS {
        let packed = Compressor::new(MIN_LEVEL).unwrap().compress_to_vec(format, plain);
        let mut out = [0; 36];
        let done = { NEW }.decompress(format, &packed, &mut out);
        assert_eq!(done, Ok(Decompressed { read: packed.len(), written: 36 }));
        assert_eq!(&out, plain);
        let mut d = StreamDecompressor::new(format);
        let done = d.decompress(&packed, &mut out);
        assert_eq!(done, Ok(Progress { read: packed.len(), written: 36, status: Status::Done }));
        assert_eq!(&out, plain);
        // The largest size that a slice can have
        assert!(zmash::compress_bound(format, isize::MAX as usize) > isize::MAX as usize);
        assert_eq!(zmash::compress_bound(format, usize::MAX), usize::MAX);
        assert_eq!(StreamCompressor::new(1, format).unwrap().compress_bound(usize::MAX), usize::MAX);
    }
    let r = &mut Rng::new(1);
    for level in subject::levels().step_by(if small() { 3 } else { 1 }) {
        let mut c = Compressor::new(level).unwrap();
        // Up to 96 KB, all of a stream is compressed together, which gives the same as in one go.
        for n in [0, 1, 100, if small() { 1000 } else { 90_000 }] {
            let (plain, format) = (data::any(r, n), r.pick(&FORMATS));
            let mut out = vec![0; zmash::compress_bound(format, n)];
            let size = c.compress(format, &plain, &mut out).unwrap();
            assert!(c.compress_to_vec(format, &plain) == out[..size], "level {level}, {n} bytes");
            let mut out = vec![0; 2 * out.len()];
            let mut stream = StreamCompressor::new(level, format).unwrap();
            let p = stream.compress(&plain, &mut out, Flush::Finish).unwrap();
            assert_eq!((p.read, p.written, p.status), (n, size, Status::Done), "level {level}, {n} bytes");
        }
    }
    for (a, b) in [(BadData, "invalid"), (Truncated, "too early"), (NoSpace, "too small"), (NoMemory, "memory")] {
        let error: Box<dyn std::error::Error + Send + Sync> = a.into();
        assert!(error.to_string().contains(b));
    }
    assert!(CompressError::NoSpace.to_string().contains("too small"));
    assert!(CompressError::NoMemory.to_string().contains("memory"));
    #[cfg(feature = "std")]
    {
        use std::io::{Error, ErrorKind::*};
        let kinds = [BadData, Truncated, NoSpace, NoMemory].map(|e| Error::from(e).kind());
        assert_eq!(kinds, [InvalidData, UnexpectedEof, WriteZero, OutOfMemory]);
        let kinds = [CompressError::NoSpace, CompressError::NoMemory].map(|e| Error::from(e).kind());
        assert_eq!(kinds, [WriteZero, OutOfMemory]);
    }
}

/// The bound is the largest size that is possible, and not just a safe guess: level 0 makes exactly that.
#[test]
fn bound() {
    let _alone = alone();
    for format in FORMATS {
        assert_eq!(subject::compress_bound(format, usize::MAX), usize::MAX);
    }
    let mut c = subject::Compressor::new(0).unwrap();
    let sizes: [usize; 7] = [0, 1, 65534, 65535, 65536, 2 * 65535, 2 * 65535 + 1];
    for n in sizes.into_iter().take(if small() { 2 } else { 7 }) {
        for (format, around) in FORMATS.into_iter().zip([0, 6, 18]) {
            // Every stored block can have 65535 bytes, and there is at least one of them.
            let bound = n + 5 * n.div_ceil(65535).max(1) + around;
            assert_eq!(subject::compress_bound(format, n), bound, "{format:?}, {n} bytes");
            let size = c.compress(format, &vec![0; n], &mut vec![0; bound + 100]);
            assert_eq!(size, Some(bound), "{format:?}, {n} bytes");
        }
    }
}

/// The header for C says the same as the crate.
#[test]
fn header_for_c() {
    let capi = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/capi"));
    if cfg!(miri) || !capi.exists() {
        return; // Miri can't read files, and the package of the crate has no C interface.
    }
    let header = std::fs::read_to_string(capi.join("include/zmash.h")).unwrap();
    let value = |name: &str| {
        let start = format!("#define ZMASH_{name} ");
        header.lines().find_map(|l| l.strip_prefix(&start)).unwrap_or_else(|| panic!("no {name}")).trim_matches('"')
    };
    assert_eq!(value("VERSION"), env!("CARGO_PKG_VERSION"));
    assert_eq!((value("MIN_LEVEL").parse(), value("MAX_LEVEL").parse()), (Ok(MIN_LEVEL), Ok(MAX_LEVEL)));
}

/// How many allocations `f` needs. With fewer, it has to return `None`. In both cases, nothing but what waits for the next ones is left
/// after it.
fn needs<T>(what: &str, mut f: impl FnMut() -> Option<T>) -> usize {
    zmash::free_unused_memory();
    let before = IN_USE.get();
    for n in 0.. {
        // The compiler can leave out an allocation that nobody uses.
        let enough = with_allocations(n, || black_box(f()).is_some());
        zmash::free_unused_memory();
        assert_eq!(IN_USE.get(), before, "{what} leaks memory if there are {n} allocations");
        if enough {
            return n;
        }
    }
    unreachable!()
}

/// The same for something that costs nothing when it is new, and gets its memory when it needs that.
fn needs_later<T>(what: &str, new: impl Fn() -> Option<T>, mut run: impl FnMut(&mut T) -> bool) -> usize {
    assert_eq!(needs(what, &new), 0, "{what}");
    let n = needs(what, || {
        let mut t = new()?;
        run(&mut t).then_some(t)
    });
    // It keeps what it got, and never needs more.
    zmash::free_unused_memory();
    let mut t = new().unwrap();
    let tries = (0..).find(|_| with_allocations(1, || run(&mut t)));
    assert_eq!(tries, Some(n.saturating_sub(1)), "{what}");
    assert!(with_allocations(0, || run(&mut t)), "{what}");
    n
}

/// Everything says so when there is no memory. (tests/capi.c does this for C.)
#[test]
fn no_memory() {
    if !subject::is_crate() {
        return;
    }
    // A static block with the letter a
    const TINY: [u8; 3] = [0x4b, 4, 0];
    // The tables that all contexts share come with the first one that needs them, and stay. So they don't count.
    let packed = Compressor::new(1).unwrap().compress_to_vec(Format::Raw, b"a");
    assert_eq!(packed, TINY);
    Decompressor::new().decompress(Format::Raw, &TINY, &mut [0; 1]).unwrap();
    // The largest comes first.
    const SIZES: [usize; 4] = [300_000, 1000, 0, 1];
    all_cases(1, |t| {
        let mut a = [0; 2];
        let n = needs("a tiny stream", || Decompressor::new().decompress(Format::Raw, &TINY, &mut a).ok());
        assert_eq!((n, a[0]), (1, b'a')); // for the buffers
        let mut d = Decompressor::new();
        let mut tiny = |n| with_allocations(n, || d.decompress(Format::Raw, &TINY, &mut a).map(|r| r.written));
        assert_eq!([tiny(0), tiny(1), tiny(0)], [Err(NoMemory), Ok(1), Ok(1)]);
        // This takes all there is: buffers, and tables for a block with codes of its own.
        let s = random::large_block(&mut t.rng, if small() { 500 } else { 1500 });
        let mut out = vec![0; s.out.len()];
        let mut decompress = |d: &mut Decompressor| {
            let result = d.decompress(Format::Raw, &s.bytes, &mut out);
            assert!(result == Err(NoMemory) || result.is_ok() && out == s.out);
            result.is_ok()
        };
        assert!(needs_later("a decompressor", || Some(Decompressor::new()), &mut decompress) > 0);
        let mut d = Decompressor::new();
        decompress(&mut d);
        // A large stream can be worth larger tables, several lanes, and a window for them, but doesn't need any of that.
        for i in 0..if small() { 1 } else { 16 } {
            let size = [200_000, 40_000, 6000, 1_100_000][i % 4];
            let s = random::large_block(&mut t.rng, if small() { 500 } else { size });
            let mut out = vec![0; s.out.len()];
            let n = needs("a large stream", || Decompressor::new().decompress(Format::Raw, &s.bytes, &mut out).ok());
            for more in 0..4 {
                out.fill(0);
                zmash::free_unused_memory();
                with_allocations(n + more, || Decompressor::new().decompress(Format::Raw, &s.bytes, &mut out)).unwrap();
                assert!(out == s.out);
            }
        }
        // If a stream fails, it stays like that until it is reset, even if there is memory again.
        let s = random::large_block(&mut t.rng, if small() { 500 } else { 100_000 });
        let mut buffer = vec![0; s.out.len() / 2];
        let mut decompress = |d: &mut StreamDecompressor, copies: bool| {
            // Right into a large buffer, or without one, but with a dictionary
            d.reset_with_dictionary(Format::Raw, if copies { &[] } else { &s.bytes });
            let (mut rest, mut at) = (&s.bytes[..], 0);
            let mut next = |d: &mut StreamDecompressor| {
                let chunk = if copies {
                    let p = d.decompress(rest, &mut buffer)?;
                    rest = &rest[p.read..];
                    &buffer[..p.written]
                } else {
                    d.next_chunk(&mut rest)?.unwrap_or(&[])
                };
                assert!(s.out[at..].starts_with(chunk));
                at += chunk.len();
                Ok(!chunk.is_empty())
            };
            let mut result = Ok(true);
            while result == Ok(true) {
                result = next(d);
            }
            if result.is_err() {
                assert_eq!(result, Err(NoMemory));
                assert_eq!(with_allocations(usize::MAX, || d.decompress(&[], &mut [0; 1])), Err(NoMemory));
                return false;
            }
            assert_eq!((d.result(), at), (Ok(()), s.out.len()));
            true
        };
        let new = || Some(StreamDecompressor::new(Format::Zlib));
        for copies in [false, true] {
            assert!(needs_later("a decompressor for streams", new, |d| decompress(d, copies)) > 0);
        }
        // Without the dictionary, the output could be wrong. So the next call has to fail, even if there is memory again.
        zmash::free_unused_memory();
        let mut stream = StreamDecompressor::new(Format::Raw);
        with_allocations(0, || stream.reset_with_dictionary(Format::Raw, b"a"));
        assert_eq!(stream.decompress(&TINY, &mut [0; 1]), Err(NoMemory));
        stream.reset(Format::Raw);
        assert!(stream.decompress(&TINY, &mut [0; 1]).is_ok());
        decompress(&mut stream, false);

        let sizes = if small() { &[300, 0, 1] } else { &SIZES[..] };
        let inputs: Vec<_> = sizes.iter().map(|&n| (data::any(&mut t.rng, n), t.rng.pick(&FORMATS))).collect();
        let mut packed = vec![0; zmash::compress_bound(Format::Gzip, sizes[0])];
        let mut check = |packed: &[u8], format, plain: &[u8]| {
            let mut out = vec![0; plain.len()];
            let done = d.decompress(format, packed, &mut out);
            assert_eq!(done, Ok(Decompressed { read: packed.len(), written: plain.len() }));
            assert!(out == plain);
        };
        // One level with each kind of match finder is enough for Miri.
        for level in subject::levels().step_by(if small() { 3 } else { 1 }) {
            let what = format!("level {level}");
            let mut sizes = vec![0; inputs.len()];
            let n = needs_later(
                &what,
                || Compressor::new(level),
                |c| {
                    inputs.iter().zip(&mut sizes).all(|((plain, format), size)| {
                        let result = c.compress(*format, plain, &mut packed);
                        *size = *result.as_ref().unwrap_or(&0);
                        let less = c.compress(*format, plain, &mut packed[..size.saturating_sub(1)]);
                        assert!(
                            less == result
                                || [Err(CompressError::NoSpace), Err(CompressError::NoMemory)].contains(&less)
                        );
                        assert!(result.is_ok() || result == Err(CompressError::NoMemory), "{what}: {result:?}");
                        result.is_ok()
                    })
                },
            );
            assert_eq!(n == 0, level == 0, "{what}");
            let mut c = Compressor::new(level).unwrap();
            for ((plain, format), size) in inputs.iter().zip(sizes) {
                assert_eq!(c.compress(*format, plain, &mut packed), Ok(size));
                check(&packed[..size], *format, plain);
            }

            // Streams in one go, in pieces, and with a dictionary. If one fails, it stays like that until it is reset.
            let new = || StreamCompressor::new(level, Format::Raw);
            needs_later(&format!("{what}, streams"), new, |c| {
                inputs.iter().all(|(plain, format)| {
                    c.reset_with_dictionary(*format, plain);
                    let mut run = |c: &mut StreamCompressor, input: &[u8], flush| {
                        let result = c.compress(input, &mut packed, flush);
                        assert!(result.is_ok() || result == Err(CompressError::NoMemory));
                        if result.is_err() {
                            let again = with_allocations(usize::MAX, || c.compress(&[], &mut packed, Flush::Finish));
                            assert_eq!(again, result);
                            assert_eq!(c.next_chunk(&mut &[][..], Flush::Finish), Err(CompressError::NoMemory));
                        }
                        result.is_ok()
                    };
                    let whole = run(c, plain, Flush::Finish) && {
                        c.reset(*format);
                        plain.chunks(100_000).all(|part| run(c, part, Flush::Sync)) && run(c, &[], Flush::Finish)
                    };
                    c.reset(*format);
                    let mut rest = &plain[..];
                    whole
                        && loop {
                            match c.next_chunk(&mut rest, Flush::Finish) {
                                Ok(Some(_)) => (),
                                Ok(None) => break c.is_done(),
                                Err(e) => {
                                    assert_eq!(e, CompressError::NoMemory);
                                    break false;
                                }
                            }
                        }
                })
            });
            // If only the dictionary had no memory, the next call says so.
            zmash::free_unused_memory();
            let mut c = new().unwrap();
            with_allocations(0, || c.reset_with_dictionary(Format::Raw, &TINY));
            assert_eq!(c.compress(&TINY, &mut packed, Flush::Finish), Err(CompressError::NoMemory));
            c.reset(Format::Raw);
            assert!(c.compress(&TINY, &mut packed, Flush::Finish).is_ok());
        }
        with_allocations(0, || {
            zmash::crc32(0, &inputs[0].0);
            zmash::adler32(1, &inputs[0].0);
        });
        let mut d = Decompressor::new();
        for i in 0..if small() { 2 } else { 100 } {
            let s = random::valid(&mut t.rng, if small() { 500 } else { 100_000 });
            let mut out = vec![0; s.out.len()];
            let left = if i < 20 { usize::MAX } else { 0 };
            let done = with_allocations(left, || d.decompress(Format::Raw, &s.bytes, &mut out));
            assert!(done.is_ok() && out == s.out);
            let half = &s.bytes[..s.bytes.len() / 2];
            let _ = with_allocations(left, || d.decompress(Format::Raw, half, &mut out));
            with_allocations(left, || {
                stream.reset_with_dictionary(Format::Raw, half);
                let _ = stream.decompress(half, &mut out);
                stream.reset(Format::Raw);
                let (mut rest, mut at) = (&s.bytes[..], 0);
                while let Some(chunk) = stream.next_chunk(&mut rest).unwrap() {
                    assert!(s.out[at..].starts_with(chunk));
                    at += chunk.len();
                }
                assert_eq!((stream.result(), at), (Ok(()), s.out.len()));
            });
        }
    });
}

/// The features that the library has code for, from bit 1 on: whether the CPU has it, and whether the compiler uses it anyway
#[cfg(target_arch = "x86_64")]
fn known_features() -> Vec<[bool; 2]> {
    macro_rules! all {
        ($($f:tt)*) => { [$(is_x86_feature_detected!($f))&&*, $(cfg!(target_feature = $f))&&*] };
    }
    let and = |a: [bool; 2], b: [bool; 2]| [a[0] && b[0], a[1] && b[1]];
    let bmi2 = all!("bmi1" "bmi2" "lzcnt" "popcnt");
    let avx2 = and(bmi2, all!("avx2"));
    let pclmul = all!("pclmulqdq" "sse4.1");
    let vpclmul = and(and(avx2, pclmul), all!("vpclmulqdq"));
    let avx512 = all!("avx512f" "avx512bw" "avx512dq" "avx512vl" "avx512vbmi" "avx512vbmi2" "avx512vnni");
    vec![bmi2, avx2, pclmul, vpclmul, and(vpclmul, avx512)]
}
#[cfg(target_arch = "aarch64")]
fn known_features() -> Vec<[bool; 2]> {
    macro_rules! has {
        ($f:tt $always:literal) => {{
            let always = cfg!(target_feature = $always);
            // Without the standard library, it asks the operating system. If there's none, it doesn't look any further.
            let looks = cfg!(any(feature = "std", feature = "libc"));
            [always || looks && std::arch::is_aarch64_feature_detected!($f), always]
        }};
    }
    vec![has!("crc" "crc"), has!("pmull" "aes"), has!("sha3" "sha3"), has!("dotprod" "dotprod")]
}
#[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
fn known_features() -> Vec<[bool; 2]> {
    vec![]
}

/// If a feature were overlooked, or couldn't be taken away, all other tests would pass without running some of the code.
#[test]
fn cpu_features() {
    all_cases(1, |_| {
        if !subject::shows_features() {
            return;
        }
        let known = known_features();
        let bits = |i: usize| known.iter().rev().fold(0, |bits, f| bits << 1 | f[i] as u32) << 1;
        let left = |mask: u32| {
            subject::limit_features(mask);
            subject::features() & ((2 << known.len()) - 2)
        };
        let always = if subject::is_crate() { bits(1) } else { left(0) };
        let (all, expected) = (left(!0), bits(0) & subject::allowed_features() | always);
        assert_eq!(all, expected, "the library finds {all:#x} instead of {expected:#x}");
        if subject::shows_limits() {
            for mask in (0..=known.len()).flat_map(|k| [1 << k, !(1 << k)]) {
                assert_eq!(left(mask), all & mask | always, "limited to {mask:#x}");
            }
        }
        subject::limit_features(!0);
    });
}

/// Threads can have little stack: 128 KB is usual with musl, and embedded systems have less.
const STACK: usize = 48 << 10;

#[test]
#[cfg_attr(all(target_family = "wasm", not(target_feature = "atomics")), ignore = "there are no threads")]
fn small_stack() {
    all_cases(1, |t| {
        let size = if small() { 2000 } else { 1_000_000 };
        let s = random::large_block(&mut t.rng, size);
        let plain = data::make(&mut t.rng, 3, size);
        let (mut out, mut packed) = (vec![0; s.out.len()], vec![0; 2 * size + 100]);
        for &v in &t.variants {
            subject::limit_features(v);
            let work = || {
                let mut d = subject::Decompressor::new();
                d.decompress(Format::Raw, &s.bytes, &mut out).unwrap();
                if let Some(mut d) = subject::StreamDecompressor::new(Format::Raw) {
                    let mut rest = &s.bytes[..];
                    while d.next_chunk(&mut rest).unwrap().is_some() {}
                    assert_eq!(d.result(), Ok(()));
                }
                for level in subject::levels().step_by(if small() { 3 } else { 1 }) {
                    let mut c = subject::Compressor::new(level).unwrap();
                    let n = c.compress(Format::Gzip, &plain, &mut packed).unwrap();
                    d.decompress(Format::Gzip, &packed[..n], &mut vec![0; size]).unwrap();
                    if let Some(mut c) = subject::StreamCompressor::new(level, Format::Gzip) {
                        c.reset(Format::Zlib, Some(&plain));
                        let p = c.compress(&plain, &mut packed, Flush::Finish);
                        assert_eq!((p.read, p.status), (size, Status::Done));
                    }
                }
            };
            std::thread::scope(|scope| {
                let thread = std::thread::Builder::new().stack_size(STACK).spawn_scoped(scope, work).unwrap();
                thread.join().unwrap_or_else(|_| panic!("it fails in a thread, features {v:#x}"));
            });
        }
        subject::limit_features(!0);
    });
}

/// Every thread has its own compressor and decompressor. If nothing else has run before, they also find out at the same
/// time what the CPU can do.
#[test]
#[cfg_attr(all(target_family = "wasm", not(target_feature = "atomics")), ignore = "there are no threads")]
fn threads() {
    let _alone = alone();
    let (size, count) = if small() { (300, 2) } else { (100_000, 60) };
    std::thread::scope(|scope| {
        for k in 0..if small() { 3 } else { 8 } {
            scope.spawn(move || {
                let r = &mut Rng::for_case(1, "threads", k);
                let mut d = subject::Decompressor::new();
                let mut compressors: Vec<_> = subject::levels().map(|l| subject::Compressor::new(l).unwrap()).collect();
                for _ in 0..count {
                    let format = r.pick(&FORMATS);
                    let s = random::valid(r, size);
                    let c = r.below(compressors.len());
                    let mut packed = vec![0; subject::compress_bound(format, s.out.len())];
                    let n = compressors[c].compress(format, &s.out, &mut packed).unwrap();
                    packed.truncate(n);
                    for stream in [wrap(format, &s.bytes, &s.out), packed] {
                        let mut out = vec![0; s.out.len()];
                        let done = d.decompress(format, &stream, &mut out);
                        assert_eq!(done, Ok(Decompressed { read: stream.len(), written: s.out.len() }));
                        assert!(out == s.out, "wrong output in thread {k}");
                    }
                }
            });
        }
    });
}

/// New compressors and decompressors get the memory that others have just left in other threads, while somebody gives back what waits. The
/// output is always the same.
#[test]
#[cfg_attr(all(target_family = "wasm", not(target_feature = "atomics")), ignore = "there are no threads")]
fn memory_of_other_threads() {
    let _alone = alone();
    let (size, count) = if small() { (300, 5) } else { (20_000, 100) };
    let r = &mut Rng::for_case(1, "memory_of_other_threads", 0);
    let pack = |level: u32, plain: &[u8]| {
        let mut packed = vec![0; subject::compress_bound(Format::Zlib, plain.len())];
        let n = Compressor::new(level).unwrap().compress(Format::Zlib, plain, &mut packed).unwrap();
        packed.truncate(n);
        packed
    };
    let cases: Vec<_> = (0..if small() { 6 } else { 40 })
        .map(|i| {
            let (level, n) = (i % (MAX_LEVEL + 1), r.skewed(size));
            let plain = data::any(r, n);
            let packed = pack(level, &plain);
            (level, plain, packed)
        })
        .collect();
    let work = |k: u64| {
        let r = &mut Rng::for_case(1, "memory_of_other_threads", k);
        for _ in 0..count {
            let (level, plain, packed) = &cases[r.below(cases.len())];
            let mut out = vec![0xa5; plain.len()];
            match r.below(8) {
                0 => zmash::free_unused_memory(),
                1..4 => assert!(pack(*level, plain) == *packed, "level {level} in thread {k}"),
                4 => {
                    let mut c = StreamCompressor::new(*level, Format::Raw).unwrap();
                    let mut packed = vec![0; subject::compress_bound(Format::Raw, plain.len())];
                    let done = c.compress(plain, &mut packed, Flush::Finish).unwrap();
                    assert_eq!((done.read, done.status), (plain.len(), Status::Done), "level {level} in thread {k}");
                    drop(c);
                    let done = Decompressor::new().decompress(Format::Raw, &packed[..done.written], &mut out);
                    assert!(done.unwrap().written == plain.len() && out == *plain, "level {level} in thread {k}");
                }
                5 | 6 => {
                    let done = Decompressor::new().decompress(Format::Zlib, packed, &mut out);
                    assert_eq!(done, Ok(Decompressed { read: packed.len(), written: plain.len() }), "thread {k}");
                    assert!(out == *plain, "thread {k}");
                }
                _ => {
                    let (mut d, mut rest, mut at) = (StreamDecompressor::new(Format::Zlib), &packed[..], 0);
                    while let Some(chunk) = d.next_chunk(&mut rest).unwrap() {
                        assert!(plain[at..].starts_with(chunk), "thread {k}, behind {at}");
                        at += chunk.len();
                    }
                    assert_eq!((d.result(), at), (Ok(()), plain.len()), "thread {k}");
                }
            }
        }
    };
    std::thread::scope(|scope| (1..=if small() { 3 } else { 8 }).for_each(|k| _ = scope.spawn(move || work(k))));
}

/// A small stream takes little memory, also if there is much behind it, or if it comes in pieces.
#[test]
fn little_memory() {
    let r = &mut Rng::for_case(1, "little_memory", 0);
    let one = Compressor::new(6).unwrap().compress_to_vec(Format::Zlib, &data::make(r, 3, 1000));
    // Three small blocks with codes that a long one could have
    let lens = (0..257).map(|sym| if sym < 16 { sym } else { sym / 256 * 15 }).map(|n| n as u8);
    let c = Codes::dynamic(Code::new(lens.collect()), Code::new(vec![1; 2]));
    let mut several = Stream::new();
    for k in 0..3 {
        several.begin(k == 2, 2);
        several.header(r, &c);
        (0..200).for_each(|_| several.literal(&c, 8));
        several.end(&c);
    }
    let several = several.finish();
    let needs = |format, input: &[u8], read, written| {
        zmash::free_unused_memory();
        let (mut out, mut d) = (vec![0; written], Decompressor::new());
        let before = BYTES.get();
        assert_eq!(d.decompress(format, input, &mut out), Ok(Decompressed { read, written }));
        BYTES.get() - before
    };
    let alone = [needs(Format::Zlib, &one, one.len(), 1000), needs(Format::Raw, several, several.len(), 600)];
    let mut bytes = vec![alone[0], alone[1], needs(Format::Zlib, &one.repeat(200), one.len(), 1000)];
    for size in [100, 300, one.len()] {
        zmash::free_unused_memory();
        let (before, mut d, mut n) = (BYTES.get(), StreamDecompressor::new(Format::Zlib), 0);
        for mut piece in one.chunks(size) {
            while let Some(part) = d.next_chunk(&mut piece).unwrap() {
                n += part.len();
            }
        }
        assert_eq!((n, d.result()), (1000, Ok(())));
        bytes.push(BYTES.get() - before);
    }
    assert!(
        bytes.iter().all(|&n| n <= 22 << 10),
        "{bytes:?} bytes: alone, several blocks, with others behind it, in pieces"
    );
    // Stored data needs no tables, however long it is, only room for a copy of the input's end.
    let input = data::make(r, 0, 32_000);
    let stored = Compressor::new(0).unwrap().compress_to_vec(Format::Zlib, &input);
    let bytes = needs(Format::Zlib, &stored, stored.len(), input.len());
    assert!(bytes <= 6 << 10, "{bytes} bytes for a stored block");
}

/// A decompressor that is kept for a long time sees streams of all kinds, and fails now and then.
#[test]
fn long_life() {
    all_cases(1, |t| {
        let mut d = subject::Decompressor::new();
        for _ in 0..if small() { 4 } else { 3000 } {
            let s = random::valid(&mut t.rng, if small() { 500 } else { 3000 });
            let n = if t.rng.one_in(3) { t.rng.below(s.bytes.len()) } else { s.bytes.len() };
            let mut out: Vec<u8> = s.out.iter().map(|b| !b).collect();
            let done = d.decompress(Format::Raw, &s.bytes[..n], &mut out);
            if n < s.bytes.len() {
                assert_eq!(done, Err(Truncated));
            } else {
                assert_eq!(done, Ok(Decompressed { read: n, written: s.out.len() }));
                assert!(out == s.out, "wrong output from a decompressor that isn't new");
            }
        }
    });
}
