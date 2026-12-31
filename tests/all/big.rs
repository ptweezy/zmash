//! More than 4 GB, where sizes and positions don't fit in 32 bits any more. Nearly all of it is the same piece of memory.
//! On 32-bit computers, it is only half a GB, which has more bits than that.
//!
//! Tests start in the order of their names. These take long, so they have one that makes them start among the first.
#![cfg(all(any(unix, windows), not(miri)))]
use crate::util::check::Tester;
use crate::util::harness::{all_cases, times};
use crate::util::memory::Guarded;
use crate::util::random::{Filler, all_symbols};
use crate::util::rng::Rng;
use crate::util::stream::*;
use crate::util::subject::{self, Compressor, Decompressor, StreamCompressor, StreamDecompressor};
use std::io::Write;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use zmash::{Decompressed, Flush, Format};

/// Pages can be as large as this.
const PAGE: usize = 1 << 16;
/// So much plain data is there again and again. It fits into the caches of small computers.
const UNIT: usize = 4 * PAGE;
const IS_64_BIT: bool = usize::BITS == 64;
/// Streams are larger than this.
const LARGE: u64 = if IS_64_BIT { 1 << 32 } else { 1 << 29 };

/// A part of a stream. The sizes on both sides are multiples of PAGE.
struct Unit {
    input: Vec<u8>,
    output: Vec<u8>,
    /// Where its last block begins, if it has several
    last: usize,
}
impl Unit {
    /// A dynamic block and many stored ones behind this header
    fn of_blocks(r: &mut Rng, header: &[u8]) -> Unit {
        let c = all_symbols(r);
        let mut s = Stream::new();
        s.bytes.extend(header);
        s.begin(false, if c.fixed { 1 } else { 2 });
        if !c.fixed {
            s.header(r, &c);
        }
        s.literal(&c, r.byte()); // Some fillers begin with a match, or never have anything else.
        // The output may not be much larger than the input, or it wouldn't fit into 32 bits, or take long.
        Filler::new(r, &c).fill(r, &mut s, 20_000, 40_000);
        // Each stored block has 5 bytes of header, and the rest of what is missing goes into them.
        let blocks = loop {
            // The checksum of a block comes after all of it, together with up to 32 KB in front of it. The same memory is there again for the next
            // unit, so nothing may have been written to it again until then.
            if s.out.len() + 258 > UNIT - PAGE {
                // It seldom takes so many matches. The next attempt gets by with fewer.
                return Unit::of_blocks(r, header);
            }
            let m = Match::new(r.range(3, 258), 1 + r.below(s.out.len().min(1000)));
            s.matched(&c, m);
            let input = (s.pos() + c.litlen.len[EOB] as u64 + 3).div_ceil(8) as usize - 1;
            let missing = (s.out.len() + input.next_multiple_of(PAGE) - input) % PAGE;
            if missing.is_multiple_of(5) && (20..200).contains(&(missing / 5)) {
                break missing / 5;
            }
        };
        s.end(&c);
        let rest = UNIT - s.out.len();
        let mut last = 0;
        for i in 0..blocks {
            let mut data = vec![0; rest / blocks + (i < rest % blocks) as usize];
            r.fill(&mut data);
            last = s.bytes.len();
            s.stored(false, 0, &data);
        }
        assert!(s.pos().is_multiple_of(8) && s.bytes.len().is_multiple_of(PAGE) && s.out.len() == UNIT);
        Unit { input: s.bytes, output: s.out, last }
    }
}

/// A file that exists only as long as it is open, preferably in memory, and its size. It has this content once or more: Apple's system
/// takes long for thousands of small mappings, and illumos doesn't let a process have more than about 65,000.
fn temporary_file(content: &[u8]) -> (std::fs::File, usize) {
    let few = cfg!(any(target_vendor = "apple", target_os = "illumos", target_os = "solaris"));
    let copies = if few { (8 << 20) / content.len() + 1 } else { 1 };
    let shared = std::path::Path::new("/dev/shm");
    let folder = if shared.is_dir() { shared.into() } else { std::env::temp_dir() };
    static COUNT: AtomicUsize = AtomicUsize::new(0);
    let path = folder.join(format!("zmash-{}-{}", std::process::id(), COUNT.fetch_add(1, Relaxed)));
    let mut options = std::fs::File::options();
    options.create_new(true).read(true).write(true);
    #[cfg(windows)]
    // Its files can't be used any more once they are deleted, so this one has to know it from the beginning.
    std::os::windows::fs::OpenOptionsExt::custom_flags(&mut options, 0x400_0000); // FILE_FLAG_DELETE_ON_CLOSE
    let mut f = options.open(&path).unwrap();
    #[cfg(not(windows))]
    std::fs::remove_file(&path).unwrap();
    f.write_all(&content.repeat(copies)).unwrap();
    (f, copies * content.len())
}

/// CRC-32 and Adler-32 of `first` and then `n` times `unit`
fn sums(t: &Tester, first: &[u8], unit: &[u8], n: usize) -> (u32, u32) {
    let (mut crc, adler) = t.sums((0, 1), first);
    // What the unit does to a CRC is linear.
    let of_0 = t.sums((0, 0), unit);
    let of_bits: Vec<u32> = (0..32).map(|i| t.sums((1 << i, 0), unit).0 ^ of_0.0).collect();
    let (mut a, mut b) = (adler as u64 & 0xffff, adler as u64 >> 16);
    for _ in 0..n {
        crc = (0..32).filter(|i| crc >> i & 1 != 0).fold(of_0.0, |c, i| c ^ of_bits[i]);
        b = (b + unit.len() as u64 * a + (of_0.1 >> 16) as u64) % 65521;
        a = (a + (of_0.1 & 0xffff) as u64) % 65521;
    }
    (crc, (b << 16 | a) as u32)
}

/// A stream whose middle part is there `n` times, and which has `n * unit.output.len()` more bytes of output than without it
struct Repeated {
    start: Unit,
    unit: Unit,
    n: usize,
    /// What comes behind that, with a bit of output of its own
    end: Unit,
}
impl Repeated {
    /// Decompresses it in one go or in pieces with these CPU features, and compares the output.
    fn check(&self, t: &Tester, format: Format, in_pieces: bool, variant: u32) {
        let Repeated { start, unit, n, end } = self;
        let from = start.output.len();
        let size = from + n * unit.output.len() + end.output.len();
        let (crc, adler) = sums(t, &start.output, &unit.output, *n);
        let (crc, adler) = t.sums((crc, adler), &end.output);
        let trailer = match format {
            Format::Raw => vec![],
            Format::Zlib => adler.to_be_bytes().to_vec(),
            Format::Gzip => [crc.to_le_bytes(), (size as u32).to_le_bytes()].concat(),
        };

        let middle = start.input.len()..start.input.len() + n * unit.input.len();
        let all = middle.end + end.input.len() + trailer.len();
        let (file, n_file) = temporary_file(&unit.input);
        // SAFETY: nobody writes to what is there more than once.
        let mut input = unsafe { Guarded::with_file(all, Some(&file), n_file, middle.clone()) };
        let input = &mut input.bytes()[..all];
        input[..middle.start].copy_from_slice(&start.input);
        input[middle.end..].copy_from_slice(&[&end.input[..], &trailer].concat());

        let (file, n_file) = temporary_file(&unit.output);
        let middle = from..from + n * unit.output.len();
        // SAFETY: a decompressor only reads the last 32 KB that it has written, and what the checksum doesn't have yet: see `of_blocks`.
        let mut output = unsafe { Guarded::with_file(size, Some(&file), n_file, middle.clone()) };
        let output = output.bytes();
        if in_pieces {
            // Nobody needs memory for all of the output here. This is only what it should be. All input is one piece.
            output[..from].copy_from_slice(&start.output);
            output[middle.end..size].copy_from_slice(&end.output);
            let Some(mut d) = StreamDecompressor::new(format) else { return };
            subject::limit_features(variant);
            let (mut rest, mut at) = (&input[..], 0);
            while let Some(chunk) = d.next_chunk(&mut rest).unwrap() {
                assert!(output[at..].starts_with(chunk), "wrong output behind byte {at}");
                at += chunk.len();
            }
            subject::limit_features(!0);
            assert_eq!((d.result(), rest.len(), at), (Ok(()), 0, size), "in pieces, {format:?}, features {variant:#x}");
            return;
        }
        subject::limit_features(variant);
        let r = Decompressor::new().decompress(format, input, &mut output[..size]);
        subject::limit_features(!0);
        assert_eq!(r, Ok(Decompressed { read: all, written: size }), "{format:?}, features {variant:#x}");
        assert!(output[..from] == start.output, "wrong output at the start");
        assert!(output[middle.end - unit.output.len()..middle.end] == unit.output, "wrong output in the middle");
        assert!(output[middle.end..size] == end.output, "wrong output at the end");
    }
}

#[test]
fn many_blocks() {
    // Raw streams have nothing that these don't have.
    all_cases(2, |t| {
        // The newest code in one go, or the oldest one in pieces
        let (format, header, variant): (_, &[u8], _) = match t.case {
            0 => (Format::Gzip, &[0x1f, 0x8b, 8, 0, 0, 0, 0, 0, 0, 255], t.variants[0]),
            _ => (Format::Zlib, &[0x78, 0x01], *t.variants.last().unwrap()),
        };
        let start = Unit::of_blocks(&mut t.rng, header);
        let unit = Unit::of_blocks(&mut t.rng, &[]);
        // The same once more, but its last block is the last one.
        let mut end = Unit { input: unit.input.clone(), output: unit.output.clone(), last: unit.last };
        end.input[end.last] |= 1;
        let n = LARGE as usize / unit.input.len() + 9;
        Repeated { start, unit, n, end }.check(t, format, t.case == 1, variant);
    });
}

#[test]
fn one_block() {
    // More than 2^32 bits of input in the same block, and as many bytes of output if it can have them. In pieces, blocks have no
    // positions of their own, so that is only for those who have more time.
    all_cases(times(1).min(2), |t| {
        let r = &mut t.rng;
        let mut s = Stream::new();
        let c = if r.one_in(2) { Codes::fixed() } else { Codes::fixed().vary(r) };
        s.begin(true, if c.fixed { 1 } else { 2 });
        if !c.fixed {
            s.header(r, &c);
        }
        let mut parts = Vec::new();
        let (mut input, mut output) = (0, 0);
        for size in [100_000, 200_000] {
            while s.out.len() < output + size {
                // Offsets stay in the same part, so that nothing depends on what is in front of it.
                let far = (s.out.len() - output).min(32768);
                let short = !IS_64_BIT || r.one_in(20);
                literals_below_144(r, &mut s, &c, if short { 30 } else { 1 });
                for _ in 0..if short { 1 } else { 10 } {
                    // Most matches have about as many bits as bytes, and many of both, so that there are few of them.
                    let m = if short { [r.skewed(100), r.skewed(far)] } else { [16 + r.below(20), r.below(far)] };
                    s.matched(&c, Match::new(3 + m[0], 1 + m[1]));
                }
            }
            fill_pages(r, &mut s, &c);
            parts.push(Unit { input: s.bytes[input..].to_vec(), output: s.out[output..].to_vec(), last: 0 });
            (input, output) = (s.bytes.len(), s.out.len());
        }
        let (unit, start) = (parts.pop().unwrap(), parts.pop().unwrap());
        s.end(&c);
        s.finish();
        let end = Unit { input: s.bytes[input..].to_vec(), output: vec![], last: 0 };
        let n = (LARGE as usize / unit.output.len()).max((1 << 29) / unit.input.len()) + 9;
        Repeated { start, unit, n, end }.check(t, Format::Raw, t.case == 1, t.variants[0]);
    });
}

#[test]
fn checksums() {
    // Everything in a single call. Each process has one variant of the code.
    const MOST: usize = 12;
    all_cases(MOST as u64, |t| {
        assert!(t.variants.len() <= MOST);
        let Some(&variant) = t.variants.get(t.case as usize) else { return };
        let mut unit = vec![0; UNIT];
        t.rng.fill(&mut unit);
        let n = LARGE as usize / UNIT + 3;
        let (file, n_file) = temporary_file(&unit);
        // SAFETY: nobody writes to it.
        let mut input = unsafe { Guarded::with_file(n * UNIT, Some(&file), n_file, 0..n * UNIT) };
        let input = input.bytes();
        // Without special instructions, a CRC-32 is a loop that takes small computers half a minute for 4 GB. It gets less.
        const FOR_CRC: u32 = if cfg!(target_arch = "aarch64") { 1 << 1 } else { 1 << 3 };
        let less = if t.case != 0 && variant & FOR_CRC == 0 { n / 16 } else { n };
        subject::limit_features(variant);
        let found = (subject::crc32(0, &input[..less * UNIT]), subject::adler32(1, input));
        subject::limit_features(!0);
        assert_eq!(found, (sums(t, &[], &unit, less).0, sums(t, &[], &unit, n).1), "features {variant:#x}");
    });
}

/// Literals that have 8 bits in a static block. The others have 9.
fn literals_below_144(r: &mut Rng, s: &mut Stream, c: &Codes, count: usize) {
    for _ in 0..count {
        let b = r.below(144) as u8;
        s.literal(c, b);
    }
}

/// Goes on until the sizes of input and output are multiples of PAGE. The codes are those of a static block.
fn fill_pages(r: &mut Rng, s: &mut Stream, c: &Codes) {
    let long = Match::new(258, 1);
    let bits = |m: Match| {
        let extra = LENGTHS[m.len_sym - 257].1 + OFFSETS[m.offset_sym].1;
        (c.litlen.len[m.len_sym] + c.offset.len[m.offset_sym] + extra) as usize
    };
    let missing = PAGE - s.out.len() % PAGE;
    // The rest of this page can be too small, but not a whole one more.
    for pages in 0..2 {
        let missing_bits = (pages + 1) * 8 * PAGE - s.pos() as usize % (8 * PAGE);
        // This many long matches, one of any length, and literals of 9 and of 8 bits. With only 300 long ones, one in 276 pairs of sizes
        // has no end.
        for k in 0..600 {
            for len in 3..=258 {
                let m = Match::new(len, 1);
                let Some(rest) = missing_bits.checked_sub(k * bits(long) + bits(m)) else { continue };
                let nine = rest % 8;
                if rest >= 9 * nine && (k * 258 + len + rest / 8).abs_diff(missing) % PAGE == 0 {
                    (0..k).for_each(|_| s.matched(c, long));
                    s.matched(c, m);
                    (0..nine).for_each(|i| s.literal(c, 200 + i as u8));
                    literals_below_144(r, s, c, rest / 8 - nine);
                    assert!(s.out.len().is_multiple_of(PAGE) && s.pos().is_multiple_of(8 * PAGE as u64));
                    return;
                }
            }
        }
    }
    panic!("no end for {missing} bytes, position {}", s.pos());
}

/// A unit that becomes much smaller, so that the output of 4 GB fits into the memory of small computers. Most of it are long
/// matches, which take little time.
fn compressible(r: &mut Rng) -> Vec<u8> {
    let mut unit = Vec::new();
    while unit.len() < UNIT {
        let few = unit.len() > UNIT / 4;
        let (n, b) = (r.skewed(if few { UNIT } else { 10_000 }), r.byte());
        unit.extend((0..n).map(|i| if few || i % 500 < 480 { b } else { i as u8 }));
        // The encoder treats long runs of literals differently.
        if r.one_in(20) {
            let mut noise = vec![0; r.below(1000)];
            r.fill(&mut noise);
            unit.extend(noise);
        }
    }
    unit.truncate(UNIT);
    unit
}

/// Decompresses what a compressor makes of the same unit again and again, and compares it.
struct Back<'a> {
    d: StreamDecompressor,
    unit: &'a [u8],
    at: u64,
    /// The last eight bytes that it got
    last: Vec<u8>,
}
impl Back<'_> {
    fn new(unit: &[u8]) -> Option<Back<'_>> {
        Some(Back { d: StreamDecompressor::new(Format::Gzip)?, unit, at: 0, last: vec![] })
    }
    fn add(&mut self, mut packed: &[u8]) {
        self.last.extend(&packed[packed.len().saturating_sub(8)..]);
        self.last.drain(..self.last.len().saturating_sub(8));
        while let Some(chunk) = self.d.next_chunk(&mut packed).unwrap() {
            let from = self.at as usize % UNIT;
            let (this, next) = chunk.split_at(chunk.len().min(UNIT - from));
            assert!(self.unit[from..].starts_with(this) && self.unit.starts_with(next), "wrong behind {}", self.at);
            self.at += chunk.len() as u64;
        }
    }
    /// That were `n` units.
    fn finish(self, t: &Tester, n: usize) {
        assert_eq!((self.d.result(), self.at), (Ok(()), n as u64 * UNIT as u64));
        let (crc, _) = sums(t, &[], self.unit, n);
        assert_eq!(self.last, [crc.to_le_bytes(), (self.at as u32).to_le_bytes()].concat(), "the end of the stream");
    }
}

fn compress_with(t: &mut Tester, level: u32) {
    let unit = compressible(&mut t.rng);
    let n = LARGE as usize / UNIT + 3;
    let size = n * UNIT;
    let (file, n_file) = temporary_file(&unit);
    // SAFETY: nobody writes to it.
    let mut input = unsafe { Guarded::with_file(size, Some(&file), n_file, 0..size) };
    let mut c = Compressor::new(level).unwrap();

    // Only level 0 needs all of the bound. What it writes comes again and again, and the same memory is enough for that.
    let bound = subject::compress_bound(Format::Gzip, size);
    let room = if level == 0 { bound } else { size / 8 };
    let large = room.next_multiple_of(UNIT);
    let repeated = if level == 0 { UNIT..large - 2 * UNIT } else { 0..0 };
    let (file, n_file) = temporary_file(&unit);
    // SAFETY: a compressor writes the output from start to end, and only reads the last few bytes of what it has written.
    let mut output = unsafe { Guarded::with_file(large, Some(&file), n_file, repeated) };
    let packed = c.compress(Format::Gzip, input.bytes(), &mut output.bytes()[..room]);
    let packed = packed.unwrap_or_else(|| panic!("level {level}: more than {room} bytes, and the bound is {bound}"));
    let packed = &output.bytes()[..packed];
    if level == 0 {
        let (crc, _) = sums(t, &[], &unit, n);
        let trailer = [crc.to_le_bytes(), (size as u32).to_le_bytes()].concat();
        assert!(packed.ends_with(&trailer), "another checksum or size at the end");
    } else if let Some(mut back) = Back::new(&unit) {
        back.add(packed);
        back.finish(t, n);
    }
}

/// The same in pieces. What comes out is decompressed at once, so nobody needs the memory for all of it.
fn compress_in_pieces(t: &mut Tester, level: u32) {
    let Some(mut c) = StreamCompressor::new(level, Format::Gzip) else { return };
    let unit = compressible(&mut t.rng);
    let (n, mut len, mut back) = ((1 << 30) / (UNIT / 4) + 3, 0, Back::new(&unit).unwrap());
    const FIRST: usize = 24;
    let mut first = 0;
    for i in 1..=n {
        let mut rest = &unit[..];
        while let Some(chunk) = c.next_chunk(&mut rest, if i == n { Flush::Finish } else { Flush::None }) {
            len += chunk.len();
            back.add(chunk);
        }
        if i == FIRST {
            first = len;
        }
    }
    back.finish(t, n);
    // The matches of all segments are as good as those of the first ones. Of these, a bit still waits for more input.
    let most = first / FIRST * n;
    assert!(len < most + most / 10, "level {level}: {len} bytes instead of {most}");
}

#[test]
fn compress_pieces() {
    all_cases(1, |t| compress_in_pieces(t, *subject::levels().start() + 1));
}
#[test]
#[ignore = "takes long"]
fn compress_pieces_all_levels() {
    all_cases(subject::levels().count() as u64 - 1, |t| compress_in_pieces(t, t.case as u32 + 1));
}

#[test]
fn compress() {
    all_cases(subject::levels().count().min(2) as u64, |t| compress_with(t, t.case as u32));
}
#[test]
#[ignore = "takes long"]
fn compress_all_levels() {
    all_cases(subject::levels().count() as u64, |t| compress_with(t, t.case as u32));
}
