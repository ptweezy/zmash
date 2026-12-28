//! Tests of compression in pieces, where it matters how they are cut and where the flushes are. All other tests of the
//! compressor also do that, but with random ones.
use crate::util::check::{FORMATS, Tester};
use crate::util::data;
use crate::util::flushes::{Cuts, Packed, check_flushes, compress, cut};
use crate::util::harness::{all_cases, random_cases};
use crate::util::reference::{self, adler32};
use crate::util::stream::Stream;
use crate::util::subject::{self, Compressor, StreamCompressor};
use zmash::{Flush, Format, Status};

fn levels() -> u64 {
    subject::levels().count() as u64
}
/// One level after the other
fn new(t: &Tester, format: Format) -> Option<StreamCompressor> {
    StreamCompressor::new((t.case % levels()) as u32, format)
}
/// The whole stream with one call. There is always enough room.
fn at_once(c: &mut StreamCompressor, plain: &[u8]) -> Vec<u8> {
    let mut packed = vec![0; c.compress_bound(plain.len())];
    let p = c.compress(plain, &mut packed, Flush::Finish);
    assert_eq!((p.read, p.status), (plain.len(), Status::Done));
    packed.truncate(p.written);
    packed
}

#[test]
fn every_cut() {
    // Two pieces of input or of output, with all possible sizes, and all flushes between them
    all_cases(12 * levels(), |t| {
        let format = t.rng.pick(&FORMATS);
        let Some(mut c) = new(t, format) else { return };
        let n = t.rng.pick(&[0, 1, 5, 70, 300]);
        let plain = data::any(&mut t.rng, n);
        let whole = at_once(&mut c, &plain);
        for cut in 0..=plain.len() {
            for flush in [Flush::None, Flush::Sync, Flush::Full] {
                c.reset(format, None);
                let mut bytes = vec![0; c.compress_bound(cut)];
                let p = c.compress(&plain[..cut], &mut bytes, flush);
                assert_eq!((p.read, p.status), (cut, Status::NeedsInput));
                bytes.truncate(p.written);
                let mut packed = Packed { bytes, flushes: vec![] };
                if flush != Flush::None {
                    packed.flushes.push((flush, cut, p.written));
                }
                packed.bytes.extend(at_once(&mut c, &plain[cut..]));
                let v = reference::decompress(format, &packed.bytes, plain.len());
                check_flushes(t, format, &plain, &packed, &v, &format!("{flush:?} at {cut}"));
                assert!(flush != Flush::None || packed.bytes == whole, "a cut at {cut} makes a difference");
            }
        }
        for cut in 0..=whole.len() {
            c.reset(format, None);
            let mut bytes = vec![0; whole.len()];
            let (a, b) = bytes.split_at_mut(cut);
            let p = c.compress(&plain, a, Flush::Finish);
            assert_eq!(p.written, cut);
            assert_eq!(p.status, if cut == whole.len() { Status::Done } else { Status::NeedsOutput });
            let q = c.compress(&plain[p.read..], b, Flush::Finish);
            assert_eq!((p.read + q.read, q.written, q.status), (n, whole.len() - cut, Status::Done));
            assert!(bytes == whole, "a cut at {cut} of the output makes a difference");
        }
    });
}

/// Where there is nothing to compress, the output is as short as possible: for the end, that's a block without anything in it, also
/// behind a flush, and for a flush, it's only the marker.
#[test]
fn nothing_left() {
    all_cases(levels(), |t| {
        let level = t.case as u32;
        let end: &[u8] = if level == 0 { &[1, 0, 0, 0xff, 0xff] } else { &[3, 0] };
        let mut out = [0; 200];
        let n = Compressor::new(level).unwrap().compress(Format::Raw, b"", &mut out).unwrap();
        assert_eq!(&out[..n], end, "level {level}, an empty input");
        let Some(mut c) = new(t, Format::Raw) else { return };
        assert_eq!(at_once(&mut c, b""), end, "level {level}, an empty stream");
        for flush in [Flush::Sync, Flush::Full] {
            c.reset(Format::Raw, None);
            let p = c.compress(b"", &mut out, flush);
            assert_eq!(out[..p.written], [0, 0, 0, 0xff, 0xff], "level {level}, {flush:?}");
            let _ = c.compress(b"a message", &mut out, flush);
            assert_eq!(at_once(&mut c, b""), end, "level {level}, the end behind {flush:?}");
        }
    });
}

#[test]
fn large_streams() {
    // Much more than what is compressed together, with pieces that are smaller or larger than that
    const SIZES: [usize; 8] = [1, 64, 1000, 4096, 32768, 65536, 100_000, 1 << 20];
    random_cases(5 * levels(), |t| {
        let format = t.rng.pick(&FORMATS);
        let Some(mut c) = new(t, format) else { return };
        let less = subject::less((t.case % levels()) as u32);
        let n = (100_000 + t.rng.skewed(3_000_000)) / less;
        let plain = data::any(&mut t.rng, n);
        let mut before: Option<Vec<u8>> = None;
        for flush in [0, 0, 1 + t.rng.skewed(100)] {
            // A flush behind each few bytes takes the best level very long.
            let least = if n > 400_000 || flush != 0 && less > 1 { 2 } else { 0 };
            // If all of the input comes with one call, then that's the same as compression in one go.
            let input = SIZES[t.rng.range(least, if flush == 0 { 5 } else { 7 })];
            let output = SIZES[t.rng.range(least, 7)];
            let cuts = Cuts { input, output, flush };
            c.reset(format, None);
            let packed = compress(&mut c, &mut t.rng, cuts, &plain);
            let v = t.check(format, &packed.bytes, n);
            check_flushes(t, format, &plain, &packed, &v, &format!("{cuts:?}"));
            if flush == 0 {
                assert!(before.is_none_or(|b| b == packed.bytes), "{cuts:?}: the cuts make a difference");
                before = Some(packed.bytes);
            } else {
                before = None;
            }
        }
    });
}

/// Short messages behind long matches. There is another match finder for those, and it may hand the messages over to the encoder in
/// several parts, or not be the right one for them. If enough of them are very short, others take over.
#[test]
fn short_after_long() {
    all_cases(FORMATS.len() as u64 * levels(), |t| {
        let format = FORMATS[(t.case / levels()) as usize];
        let Some(mut c) = new(t, format) else { return };
        for round in 0..(20 / subject::less((t.case % levels()) as u32)).max(1) {
            // Records that hardly differ
            let mut record = vec![0; t.rng.pick(&[300, 1000, 2000])];
            t.rng.fill(&mut record);
            let mut plain = Vec::new();
            let size = t.rng.range(60_000, 200_000);
            while plain.len() < size {
                let at = t.rng.below(record.len());
                record[at] = t.rng.byte();
                plain.extend(&record);
            }
            let mut ends = vec![plain.len()];
            let (many, few) =
                ([1, 40, 100, 200, 256, 257], [1, 100, 600, 1500, 2500, 3000, 3500, 4000, 4096, 4097, 6000]);
            let (count, sizes) = if t.rng.one_in(3) { (30, &many[..]) } else { (6, &few[..]) };
            for _ in 0..t.rng.range(1, count) {
                // And then the same words again and again, or whatever else there is
                let mut words = vec![vec![0; 10]; t.rng.pick(&[5, 20, 60])];
                for word in &mut words {
                    word.truncate(t.rng.range(5, 10));
                    t.rng.fill(word);
                }
                let end = plain.len() + t.rng.pick(sizes);
                if t.rng.one_in(5) {
                    let n = end - plain.len();
                    plain.extend(data::any(&mut t.rng, n));
                }
                while plain.len() < end {
                    plain.extend(&words[t.rng.below(words.len())]);
                }
                plain.truncate(end);
                ends.push(end);
            }
            c.reset(format, None);
            let (mut packed, mut from) = (Packed { bytes: vec![], flushes: vec![] }, 0);
            for &end in &ends {
                let last = end == plain.len();
                // A full flush makes it forget what the data is like.
                let flush = if t.rng.one_in(8) { Flush::Full } else { Flush::Sync };
                let flush = if last { Flush::Finish } else { flush };
                let mut out = vec![0; c.compress_bound(end - from)];
                let p = c.compress(&plain[from..end], &mut out, flush);
                assert_eq!((p.read, p.status), (end - from, if last { Status::Done } else { Status::NeedsInput }));
                packed.bytes.extend(&out[..p.written]);
                if !last {
                    packed.flushes.push((flush, end, packed.bytes.len()));
                }
                from = end;
            }
            let v = t.check(format, &packed.bytes, plain.len());
            let what = format!("{format:?}, round {round}, segments up to {ends:?}");
            check_flushes(t, format, &plain, &packed, &v, &what);
        }
    });
}

/// Messages behind a table take as much room as without it, because they don't stay with the match finder for long matches. From level 4
/// on, that one finds less than the usual one. At the first three levels, its output would be smaller, but it takes several times as long.
#[test]
fn messages_behind_a_table() {
    all_cases(levels(), |t| {
        let Some(mut c) = new(t, Format::Raw) else { return };
        // Some messages take so little room that a few bytes more are already over the limit. So several tables count together.
        let [mut without, mut with] = [0; 2];
        for _ in 0..3 {
            let mut record = vec![0; 1000];
            t.rng.fill(&mut record);
            let mut table = Vec::new();
            for _ in 0..60 {
                let at = t.rng.below(record.len());
                record[at] = t.rng.byte();
                table.extend(&record);
            }
            // JSON or text, whichever makes more of a difference
            let kind = if t.case < 4 { 12 } else { 3 };
            let messages = data::make(&mut t.rng, kind, 1000 * (100 / subject::less(t.case as u32)));
            for (total, first) in [(&mut without, &[][..]), (&mut with, &table)] {
                c.reset(Format::Raw, None);
                let mut size_of = |plain: &[u8]| {
                    let mut out = vec![0; c.compress_bound(plain.len())];
                    let p = c.compress(plain, &mut out, Flush::Sync);
                    assert_eq!((p.read, p.status), (plain.len(), Status::NeedsInput));
                    p.written
                };
                size_of(first);
                *total += messages.chunks(1000).map(size_of).sum::<usize>();
            }
        }
        assert!(with.abs_diff(without) <= without * 3 / 100, "level {}: {with} bytes instead of {without}", t.case);
    });
}

#[test]
fn is_done() {
    // This is only there in Rust.
    all_cases(levels(), |t| {
        let mut c = zmash::StreamCompressor::new(t.case as u32, Format::Raw).unwrap();
        for flush in [Flush::None, Flush::Sync, Flush::Full, Flush::Finish] {
            let end = flush == Flush::Finish;
            assert!(!c.is_done(), "before {flush:?}");
            let p = c.compress(&[7; 100], &mut [0; 1], flush).unwrap();
            assert_eq!(p.status == Status::NeedsOutput, flush != Flush::None);
            assert!(!c.is_done(), "one byte of the output has been handed out after {flush:?}");
            while c.next_chunk(&mut &[][..], flush).unwrap().is_some() {}
            assert_eq!(c.is_done(), end, "after {flush:?}");
        }
        c.reset(Format::Raw);
        assert!(!c.is_done(), "after a reset");
    });
    assert_eq!([Flush::None, Flush::Sync, Flush::Full, Flush::Finish].map(|f| f as u8), [0, 2, 3, 4], "zlib's numbers");
}

#[test]
fn messages() {
    // Short pieces with a flush behind each, which come out at once
    random_cases(25 * levels(), |t| {
        // Without SIMD, there are other match finders.
        subject::limit_features(t.rng.pick(&[!0, 0]));
        let format = t.rng.pick(&FORMATS);
        let Some(mut c) = new(t, format) else { return subject::limit_features(!0) };
        let max = t.rng.pick(&[20, 100, 1000, 10_000, 100_000]);
        let mut plain = data::any(&mut t.rng, 300_000);
        let ends = cut(&mut t.rng, &mut plain, 0, max, 500 / subject::less((t.case % levels()) as u32));
        let mut packed = Packed { bytes: vec![], flushes: vec![] };
        let mut at = 0;
        for end in ends {
            let message = &plain[at..end];
            let flush = if t.rng.one_in(20) { Flush::Full } else { Flush::Sync };
            let mut out = vec![0; c.compress_bound(message.len())];
            let p = c.compress(message, &mut out, flush);
            assert_eq!((p.read, p.status), (message.len(), Status::NeedsInput));
            packed.bytes.extend(&out[..p.written]);
            at += message.len();
            packed.flushes.push((flush, at, packed.bytes.len()));
        }
        packed.bytes.extend(at_once(&mut c, &[]));
        subject::limit_features(!0);
        let v = t.check(format, &packed.bytes, at);
        check_flushes(t, format, &plain[..at], &packed, &v, "messages");
    });
}

#[test]
fn dictionaries() {
    const SIZES: [usize; 12] = [0, 1, 2, 3, 100, 3000, 32767, 32768, 32769, 40_000, 65_536, 200_000];
    all_cases(3 * SIZES.len() as u64 * levels(), |t| {
        let (level, size) = ((t.case % levels()) as u32, SIZES[(t.case / levels()) as usize % SIZES.len()]);
        let format = t.rng.pick(&FORMATS);
        let Some(mut c) = new(t, format) else { return };
        let dictionary = data::any(&mut t.rng, size);
        // Something else, parts of the dictionary, or the start of it, which is too far away if it is large
        let n = t.rng.skewed(100_000);
        let mut plain = data::any(&mut t.rng, n);
        for _ in 0..t.rng.below(5) {
            let from = t.rng.below(size + 1);
            plain.extend(&dictionary[from..][..t.rng.skewed(size - from + 1).min(20_000)]);
        }
        if t.rng.one_in(2) {
            // The compressor has seen something else before.
            let other = data::any(&mut t.rng, 1000);
            let _ = c.compress(&other, &mut [0; 100], t.rng.pick(&[Flush::None, Flush::Sync]));
        }
        c.reset(format, Some(&dictionary));
        let cuts = Cuts::random(&mut t.rng, plain.len());
        let packed = compress(&mut c, &mut t.rng, cuts, &plain);
        let what = format!("level {level}, {format:?}, a dictionary of {size} bytes, {cuts:?}");
        // The dictionary in stored blocks, and behind that what refers to it
        let used = if format == Format::Gzip { &[] } else { &dictionary[size.saturating_sub(32768)..] };
        let mut whole = Stream::new();
        whole.stored(false, 0, used);
        let mut bytes = &packed.bytes[..];
        if format == Format::Zlib && size > 0 {
            let (header, rest) = bytes.split_at(6);
            assert!(header[0] == 0x78 && header[1] & 0x20 != 0, "{what}: the header doesn't say that there is one");
            assert_eq!(u16::from_be_bytes([header[0], header[1]]) % 31, 0, "{what}: header");
            assert_eq!(header[2..], adler32(&dictionary).to_be_bytes(), "{what}: which dictionary?");
            bytes = rest;
        } else if format == Format::Zlib {
            bytes = &bytes[2..];
        } else if format == Format::Gzip {
            bytes = &bytes[10..];
        }
        whole.bytes.extend(bytes);
        let v = reference::decompress(Format::Raw, &whole.bytes, used.len() + plain.len());
        let done = v.result.unwrap_or_else(|e| panic!("{what}: {e:?}"));
        assert!(v.output[used.len()..] == plain, "{what}: wrong output");
        t.check(Format::Raw, &whole.bytes[..done.read], done.written);
        let trailer = match format {
            Format::Raw => vec![],
            Format::Zlib => adler32(&plain).to_be_bytes().to_vec(),
            Format::Gzip => [reference::crc32(&plain).to_le_bytes(), (plain.len() as u32).to_le_bytes()].concat(),
        };
        assert_eq!(whole.bytes[done.read..], trailer, "{what}: trailer");
    });
}

#[test]
fn window_borders() {
    // Runs that go on across every multiple of 64 KB, each to another place, so the bytes from 64 KB before would make them
    // longer. The compressor begins again somewhere, and most often shortly before a multiple of 8 KB.
    random_cases(20 * levels(), |t| {
        let format = t.rng.pick(&FORMATS);
        let Some(mut c) = new(t, format) else { return };
        let mut plain = vec![0; 200_000];
        t.rng.fill(&mut plain);
        let byte = t.rng.pick(&[0, b' ', 255]);
        for border in (0..plain.len()).step_by(1 << 16) {
            let from = border.saturating_sub(t.rng.below(600));
            plain[from..border + t.rng.below(600)].fill(byte);
        }
        let before = t.rng.pick(&[300, 300, 8192]);
        let first = 8192 * t.rng.range(1, 17) - t.rng.below(before);
        let (dictionary, rest) = plain.split_at(first);
        let mut packed = Packed { bytes: vec![0; c.compress_bound(first)], flushes: vec![] };
        let p = c.compress(dictionary, &mut packed.bytes, Flush::Sync);
        assert_eq!((p.read, p.status), (first, Status::NeedsInput));
        packed.bytes.truncate(p.written);
        packed.flushes.push((Flush::Sync, first, p.written));
        packed.bytes.extend(at_once(&mut c, rest));
        let v = t.check(format, &packed.bytes, plain.len());
        check_flushes(t, format, &plain, &packed, &v, &format!("level {}, a flush at {first}", t.case % levels()));
        // The same with a dictionary in front of it instead of a flush
        c.reset(Format::Raw, Some(dictionary));
        let mut whole = Stream::new();
        for part in dictionary.chunks(65535) {
            whole.stored(false, 0, part);
        }
        whole.bytes.extend(at_once(&mut c, rest));
        t.check_valid(Format::Raw, &whole.bytes, &plain);
    });
}

#[test]
fn used_or_new() {
    // What a compressor has done before must not make a difference, although its memory is full of that.
    random_cases(15 * levels(), |t| {
        // Without SIMD, there are other match finders.
        subject::limit_features(t.rng.pick(&[!0, 0]));
        let Some(mut used) = new(t, Format::Raw) else { return subject::limit_features(!0) };
        let less = subject::less((t.case % levels()) as u32);
        let most = if less > 1 { 60 } else { 1000 };
        for round in 0..4 {
            let n = (t.rng.pick(&[300, 5000, 70_000, 250_000]) / less).max(100);
            let max = t.rng.pick(&[40, 1000, 70_000, 200_000]);
            let mut plain = data::any(&mut t.rng, n);
            let from = if t.rng.one_in(2) { t.rng.below(n.min(40_000)) } else { 0 };
            // After so many messages, the last one has all the rest.
            let mut ends = cut(&mut t.rng, &mut plain, from, max, most - 1);
            ends.push(n);
            let (dictionary, plain) = plain.split_at(from);
            let mut new = new(t, Format::Raw).unwrap();
            let mut at = 0;
            for c in [&mut used, &mut new] {
                c.reset(Format::Raw, Some(dictionary).filter(|d| !d.is_empty()));
            }
            for end in ends {
                let message = &plain[at..end - from];
                let is_last = at + message.len() == plain.len();
                let flush = if is_last { Flush::Finish } else { t.rng.pick(&[Flush::Sync, Flush::Sync, Flush::Full]) };
                let [a, b] = [&mut used, &mut new].map(|c| {
                    let mut packed = vec![0; c.compress_bound(message.len())];
                    let p = c.compress(message, &mut packed, flush);
                    packed.truncate(p.written);
                    packed
                });
                assert!(a == b, "round {round}: {} or {} bytes for {} at {at}", a.len(), b.len(), message.len());
                at += message.len();
                if is_last {
                    break;
                }
            }
        }
        subject::limit_features(!0);
    });
}

#[test]
fn dictionaries_help() {
    // A small piece of it costs next to nothing.
    all_cases(20 * levels(), |t| {
        let Some(mut c) = new(t, Format::Raw).filter(|_| !t.case.is_multiple_of(levels())) else { return };
        let mut dictionary = vec![0; t.rng.range(500, 32_768)];
        t.rng.fill(&mut dictionary);
        let from = t.rng.below(dictionary.len() - 400);
        c.reset(Format::Raw, Some(&dictionary));
        let n = at_once(&mut c, &dictionary[from..from + 400]).len();
        assert!(n < 100, "level {}: {n} bytes", t.case % levels());
    });
}

#[test]
fn after_the_end() {
    all_cases(10 * levels(), |t| {
        let format = t.rng.pick(&FORMATS);
        let level = (t.case % levels()) as u32;
        let Some(mut c) = new(t, format) else { return };
        for _ in 0..10 {
            // The same as from a new one, whatever happened before, and also if the last stream wasn't finished. Up to 96 KB are
            // compressed together, which gives the same as in one go.
            let n = t.rng.skewed(90_000);
            let plain = data::any(&mut t.rng, n);
            let mut one_go = vec![0; subject::compress_bound(format, n)];
            let size = Compressor::new(level).unwrap().compress(format, &plain, &mut one_go).unwrap();
            assert!(at_once(&mut c, &plain) == one_go[..size], "level {level}: not the same as in one go");
            for flush in [Flush::None, Flush::Sync, Flush::Full, Flush::Finish] {
                let (n, mut out) = (t.rng.skewed(100), [0; 100]);
                let p = c.compress(&plain[..n.min(plain.len())], &mut out[..n], flush);
                assert_eq!((p.read, p.written, p.status), (0, 0, Status::Done));
                let mut rest = &plain[..];
                assert!(c.next_chunk(&mut rest, flush).is_none() && rest.len() == plain.len());
            }
            c.reset(format, None);
            if t.rng.one_in(2) {
                let _ = c.compress(&plain, &mut out_of(n / 3), t.rng.pick(&[Flush::None, Flush::Full, Flush::Finish]));
                c.reset(format, None);
            }
        }
    });
}
fn out_of(n: usize) -> Vec<u8> {
    vec![0; n]
}

#[cfg(feature = "std")]
mod writers {
    use super::levels;
    use crate::util::check::FORMATS;
    use crate::util::data;
    use crate::util::harness::random_cases;
    use crate::util::reference;
    use crate::util::rng::Rng;
    use std::cell::RefCell;
    use std::io::{ErrorKind, Result, Write};
    use std::rc::Rc;
    use zmash::CompressWriter;

    /// A writer that takes a few bytes at a time, and sometimes none, with or without an error
    struct Slow {
        bytes: Rc<RefCell<Vec<u8>>>,
        most: usize,
        rng: Rng,
    }
    impl Write for Slow {
        fn write(&mut self, data: &[u8]) -> Result<usize> {
            match self.rng.below(10) {
                0 => return Err(ErrorKind::Interrupted.into()),
                1 => return Err(ErrorKind::WouldBlock.into()),
                2 => return Ok(0),
                _ => {}
            }
            let n = data.len().min(self.rng.skewed(self.most) + 1);
            self.bytes.borrow_mut().extend(&data[..n]);
            Ok(n)
        }
        fn flush(&mut self) -> Result<()> {
            Ok(())
        }
    }

    /// What has been read counts as written, even if the other writer fails then. The next call returns the error.
    #[test]
    fn an_error_waits_for_the_next_call() {
        let (data, mut no_room) = (vec![0; 1 << 20], [0; 0]);
        let mut w = CompressWriter::new(0, FORMATS[0], &mut no_room[..]).unwrap();
        assert!((1..data.len()).contains(&w.write(&data).unwrap()));
        assert_eq!(w.write(&data).unwrap_err().kind(), ErrorKind::WriteZero);
    }

    #[test]
    fn writers() {
        random_cases(20 * levels(), |t| {
            let (level, format) = ((t.case % levels()) as u32, t.rng.pick(&FORMATS));
            let bytes = Rc::new(RefCell::new(Vec::new()));
            let slow = |rng: &mut Rng| {
                let most = rng.pick(&[1, 100, 1 << 20]);
                Slow { bytes: bytes.clone(), most, rng: Rng::new(rng.next64()) }
            };
            // The only error is that the other writer takes nothing. Then it goes on later, and nothing is lost.
            let ready =
                |e: std::io::Error| assert!([ErrorKind::WouldBlock, ErrorKind::WriteZero].contains(&e.kind()), "{e}");
            let mut w = CompressWriter::new(level, format, slow(&mut t.rng)).unwrap();
            for _ in 0..3 {
                let most = t.rng.pick(&[3000, 3000, 300_000]);
                let n = t.rng.skewed(most);
                let (plain, max) = (data::any(&mut t.rng, n), t.rng.skewed(n + 1) + 1);
                let (mut at, mut flushes) = (0, 0);
                while at < n {
                    let piece = &plain[at..][..t.rng.below(max + 1).min(n - at)];
                    match w.write(piece) {
                        Ok(taken) => {
                            assert!(taken <= piece.len() && (taken > 0 || piece.is_empty()));
                            at += taken;
                        }
                        Err(e) => ready(e),
                    }
                    if t.rng.one_in(10) && flushes < 5 {
                        while let Err(e) = w.flush() {
                            ready(e);
                        }
                        let v = reference::decompress(format, &bytes.borrow(), n);
                        assert!(
                            v.output == plain[..at],
                            "level {level}, {format:?}: not everything is there after a flush"
                        );
                        flushes += 1;
                    }
                }
                while let Err(e) = w.finish() {
                    ready(e);
                }
                assert_eq!(w.write(b"more").unwrap(), 0, "it takes more after the end");
                let packed = bytes.take();
                assert!(t.check(format, &packed, n).output == plain, "level {level}, {format:?}: wrong output");
                drop(w.replace(slow(&mut t.rng)));
            }
            drop(w.into_inner());
            assert!(bytes.take().is_empty());
        });
    }
}
