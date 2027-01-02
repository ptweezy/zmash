//! Whole streams of all kinds, which the tests in `tests` make
#[path = "../../tests/util/data.rs"]
#[allow(dead_code)]
mod data;
#[path = "../../tests/util/random.rs"]
#[allow(dead_code)]
mod random;
#[path = "../../tests/util/reference.rs"]
#[allow(dead_code)]
mod reference;
#[path = "../../tests/util/rng.rs"]
#[allow(dead_code)]
mod rng;
#[path = "../../tests/util/stream.rs"]
#[allow(dead_code)]
mod stream;
mod harness {
    pub fn small() -> bool {
        cfg!(miri)
    }
}

use super::*;
use crate::Compressor;
use crate::deflate::tests::{Random, junk};
use crate::mem::{Junk, spoil, zeroed};
use rng::Rng;
use std::format;
use std::vec;

impl Engine {
    /// Gets all memory that there can be, and puts junk into what earlier streams may have changed.
    pub(super) fn spoil(&mut self, junk: &mut Junk) {
        let EngineParts { tables, pairs, less, lanes } = &mut self.parts;
        let small = Reused::get(tables).unwrap();
        spoil(small, junk);
        // These were made when they were needed for the first time.
        small.codes.constants = *zeroed().unwrap();
        small.codes.constants.make();
        let large = Reused::get(pairs).unwrap();
        spoil(large, junk);
        large.step_bits.spoil(junk);
        spoil::<Less>(Reused::get(less).unwrap(), junk);
        spoil::<Lanes>(Reused::get(lanes).unwrap(), junk);
    }
}
impl Buffers {
    pub(super) fn spoil(&mut self, junk: &mut Junk) {
        let Buffers { few, many } = self;
        spoil::<Few>(Reused::get(few).unwrap(), junk);
        spoil::<Many>(Reused::get(many).unwrap(), junk);
    }
}
impl Decompressor {
    pub(super) fn spoil(&mut self, junk: &mut Junk) {
        self.engine.spoil(junk);
        self.buffers.spoil(junk);
    }
}

/// The documentation of [`crate::free_unused_memory`], of the decompressors and the header for C say how much memory they get.
#[test]
fn memory() {
    let small = size_of::<Few>() + size_of::<Small>();
    // Nobody gets this where there are no lanes, as on 32-bit CPUs.
    let lanes = if lanes::are_there() { size_of::<Lanes>() } else { 0 };
    // This one is for small outputs and for the end of large ones, and only on x86-64.
    let less = if lanes > 0 && !tables::HAS_X { size_of::<Less>() } else { 0 };
    let all = small + size_of::<Large>() + lanes + less + size_of::<Many>();
    std::println!("{small}, and {all} bytes");
    let most = match (cfg!(target_arch = "aarch64"), cfg!(target_vendor = "apple")) {
        (true, true) => 510_000,
        (true, false) => 404_000,
        _ => 402_000,
    };
    assert!(small <= 22_000 && all <= most);
}

/// The window doesn't fit into what glibc's heap has left when it has grown: up to 128 KB and a page. There, even the smallest output would
/// use all of it.
#[cfg(target_os = "linux")]
#[test]
fn window_in_new_pages() {
    let page = if cfg!(target_arch = "aarch64") { 16 << 10 } else { 4 << 10 };
    assert!(size_of::<Many>() >= (128 << 10) + page);
}

/// The lanes need more memory than everything else: for records, and for a window if the output is too small for them. Nobody asks for that
/// if a stream has no lanes.
#[test]
fn memory_for_lanes() {
    let mut r = Rng::new(1);
    // (Half of it are short matches, because ARM servers have no lanes for blocks with hardly any.)
    let data: Vec<_> = (0..40_000).map(|i| if i % 16 < 8 { 1 } else { (r.below(256) & r.below(256)) as u8 }).collect();
    let pack = |level| Compressor::new(level).unwrap().compress_to_vec(Format::Zlib, &data);
    // Lanes would never fall into step where nearly all symbols have codes of the same length.
    let lengths = [vec![7; 127], vec![8], vec![0; 128], vec![8]].concat();
    let codes = stream::Codes::dynamic(stream::Code::new(lengths), stream::Code::new(vec![1, 1]));
    let mut even = stream::Stream::new();
    even.begin(true, 2);
    even.header(&mut r, &codes);
    (0..data.len()).for_each(|_| even.literal(&codes, r.below(128) as u8));
    even.end(&codes);
    even.finish();
    let (mut short, codes) = (stream::Stream::new(), stream::Codes::fixed());
    short.begin(true, 1);
    short.literal(&codes, 7);
    (0..700).for_each(|_| short.matched(&codes, stream::Match::new(10, 1)));
    short.end(&codes);
    short.finish();
    for (format, stream, data, has_tables, has_lanes) in [
        (Format::Zlib, pack(0), &data, false, false),
        (Format::Raw, short.bytes, &short.out, false, false),
        (Format::Raw, even.bytes, &even.out, true, false),
        (Format::Zlib, pack(1), &data, true, lanes::are_there()),
    ] {
        let (mut d, mut out) = (Decompressor::new(), vec![0; data.len()]);
        d.decompress(format, &stream, &mut out).unwrap();
        assert!(out == *data);
        let EngineParts { tables, less, lanes, .. } = &d.engine.parts;
        let has_window = d.buffers.many.is_some();
        assert_eq!((tables.is_some(), has_window), (has_tables, has_lanes));
        assert_eq!(less.is_some() || lanes.is_some(), has_lanes);
    }
}

/// The first 8 KB of a static block say whether the table of joint.rs pays off: not for literals alone, and not for long matches.
#[test]
fn table_for_static_blocks() {
    crate::cpu::limit_cpu_features(0);
    if joint::WORKS && lanes::no_lanes() {
        let (mut r, codes) = (Rng::new(4), stream::Codes::fixed());
        let mut has_table = |len| {
            let mut s = stream::Stream::new();
            s.begin(true, 1);
            while s.out.len() < joint::START {
                (0..100).for_each(|_| s.literal(&codes, r.below(144) as u8));
                (0..if len == 0 { 0 } else { 100 }).for_each(|_| s.matched(&codes, stream::Match::new(len, 50)));
            }
            s.end(&codes);
            s.finish();
            let (mut d, mut out) = (Decompressor::new(), vec![0; s.out.len()]);
            d.decompress(Format::Raw, &s.bytes, &mut out).unwrap();
            assert!(out == s.out);
            d.engine.parts.tables.as_ref().is_some_and(|t| t.codes.joint != 0)
        };
        assert_eq!([0, 3, 5, 258].map(&mut has_table), [false, true, true, false]);
    }
    crate::cpu::limit_cpu_features(!0);
}

/// Behind a stream with more than 1 KB, the next one is decoded at once, and not in two parts.
#[test]
fn short_streams_at_once() {
    let mut r = Rng::new(2);
    let words: Vec<Vec<u8>> =
        (0..300).map(|_| (0..2 + r.below(8)).map(|_| b'a' + r.below(26) as u8).collect()).collect();
    let mut text = Vec::new();
    while text.len() < 3000 {
        text.extend(&words[r.below(words.len()).min(r.below(words.len()))]);
        text.push(b' ');
    }
    let packed = Compressor::new(6).unwrap().compress_to_vec(Format::Zlib, &text);
    assert!((1025..1500).contains(&packed.len()), "{} bytes", packed.len());
    let (mut d, mut out) = (StreamDecompressor::new(Format::Zlib), [0; 4096]);
    for i in 0..3 {
        d.reset(Format::Zlib);
        let done = d.decompress(&packed, &mut out).unwrap();
        assert!(done.status == Status::Done && done.read == packed.len() && out[..done.written] == text);
        assert_eq!(d.last_part(), packed.len(), "stream {i}");
    }
}

/// How much of the input a call takes, and how much output there is at once, depends on the stream, but not on those before it or on the memory
/// that they have left. A short one in front changes how the next one is decoded, and only a long one leaves the larger window.
#[test]
fn same_steps() {
    let mut r = Rng::new(4);
    let pack = |data: &[u8]| Compressor::new(6).unwrap().compress_to_vec(Format::Raw, data);
    let data: Vec<u8> = (0..5000).map(|_| (r.below(256) & r.below(256)) as u8).collect();
    // The second one has few bytes, but its output doesn't fit into the smaller window.
    let (short, long, repeats) = (pack(&data[..100]), pack(&data), pack(&data[..100].repeat(200)));
    assert!(long.len() > 3 * TAIL && repeats.len() < TAIL);
    let mut streams = vec![long.clone(), repeats];
    // The output of these doesn't fit into the larger one, either. The loop takes four literals a round, and where it begins says which ones.
    let lengths = [vec![5; 31], vec![6], vec![0; 224], vec![6]].concat();
    let codes = stream::Codes::dynamic(stream::Code::new(lengths), stream::Code::new(vec![1, 1]));
    for i in 0..if cfg!(miri) { 0 } else { 8 } {
        let mut s = stream::Stream::new();
        s.stored(false, 0, &data[..i]);
        s.begin(true, 2);
        s.header(&mut r, &codes);
        (0..150_000).for_each(|_| s.literal(&codes, r.below(32) as u8));
        s.end(&codes);
        s.finish();
        streams.push(s.bytes);
    }
    for stream in &streams {
        let steps = [&[][..], &[&short], &[&long], &[&long, &short]].map(|before: &[&Vec<u8>]| {
            let mut d = StreamDecompressor::new(Format::Raw);
            for one in before {
                assert_eq!(d.decompress(one, &mut [0; 5000]).unwrap().status, Status::Done);
                d.reset(Format::Raw);
            }
            let first = d.decompress(stream, &mut [0; 10]).unwrap();
            let mut rest = &stream[first.read..];
            let chunk = d.next_chunk(&mut rest).unwrap().unwrap().len();
            (first, chunk, rest.len())
        });
        assert!(steps.iter().all(|step| *step == steps[0]), "{steps:?}");
    }
}

/// Whoever only takes the start of a small stream doesn't wait for the output of all of it, and doesn't need memory for that.
#[test]
fn start_of_a_stream() {
    let packed = Compressor::new(6).unwrap().compress_to_vec(Format::Zlib, &[7; 60_000]);
    let start = |room| {
        let mut d = StreamDecompressor::new(Format::Zlib);
        let done = d.decompress(&packed, &mut vec![0; room]).unwrap();
        assert_eq!((done.written, done.status), (room, Status::NeedsOutput));
        d.has_large_window()
    };
    assert_eq!([0, 1, 100, 3000, 5000].map(start), [false, false, false, false, true]);
}

/// Only a raw stream can be nothing but a stored block.
#[test]
fn stored_block_without_header() {
    let stream = [&[1, 20, 0, 235, 255][..], &[7; 20]].concat();
    for (format, right) in [
        (Format::Raw, Ok(Decompressed { read: 25, written: 20 })),
        (Format::Zlib, Err(BadData)),
        (Format::Gzip, Err(BadData)),
    ] {
        assert_eq!(Decompressor::new().decompress(format, &stream, &mut [0; 99]), right);
    }
}

/// If a buffer is much larger than what comes out, nothing gets written far behind that. So the system doesn't have to find memory for the rest
/// of a new one.
#[test]
#[cfg(not(miri))]
fn large_buffers() {
    let mut r = Rng::new(1);
    // (Lanes need literals with codes of different lengths, and ARM servers also want some matches.)
    let data: Vec<_> = (0..100_000).map(|i| if i % 16 < 8 { 1 } else { (r.below(256) & r.below(256)) as u8 }).collect();
    let packed = Compressor::new(1).unwrap().compress_to_vec(Format::Raw, &data);
    let (mut d, mut out) = (Decompressor::new(), vec![0xa5; 1 << 21]);
    let done = d.decompress(Format::Raw, &packed, &mut out);
    assert_eq!(done, Ok(Decompressed { read: packed.len(), written: data.len() }));
    assert_eq!(d.engine.parts.lanes.is_some(), lanes::are_there(), "the records have memory of their own");
    assert!(out[..data.len()] == data);
    assert!(out[data.len() + 4096..].iter().all(|&byte| byte == 0xa5));
}

/// What a decompressor has done before doesn't change what it does next, whether the stream is right or wrong, and neither does what
/// the one has left whose memory it gets. SEEDS=100000 is for more of them than usual.
#[test]
fn old_memory() {
    let seeds = std::env::var("SEEDS").map_or(if cfg!(miri) { 4 } else { 3000 }, |s| s.parse().unwrap());
    let threads = if cfg!(miri) { 1 } else { 8 };
    std::thread::scope(|scope| {
        for first in 0..threads {
            scope.spawn(move || old_memory_for((first..seeds).step_by(threads as usize), (5, 18)));
        }
    });
}

/// The same with outputs that are large enough for having the lanes' records behind them
#[test]
#[cfg(not(miri))]
fn large_outputs() {
    let num = std::env::var("SEEDS").map_or(96, |s| s.parse().unwrap());
    let sizes = std::thread::scope(|scope| {
        let threads: Vec<_> =
            (0..8).map(|first| scope.spawn(move || old_memory_for((first..num).step_by(8), (20, 21)))).collect();
        threads.into_iter().flat_map(|thread| thread.join().unwrap()).collect::<Vec<_>>()
    });
    let large = sizes.iter().filter(|&&(size, _)| size >= 1000 << 10).count();
    assert!(4 * large >= sizes.len(), "only {large} of them are large");
    // The records only go there if the input is long enough for so much output.
    let full = sizes.iter().filter(|&&(size, stream)| size >= 1000 << 10 && size <= 32 * stream).count();
    assert!(8 * full >= sizes.len(), "only {full} of them have so much input");
}

/// Returns the sizes of the outputs and of their streams. Most outputs have up to 2 to the power of a number from this range.
fn old_memory_for(seeds: impl Iterator<Item = u64>, (from, to): (usize, usize)) -> Vec<(usize, usize)> {
    let mut sizes = Vec::new();
    let (mut old, mut old_pieces) = (Decompressor::new(), StreamDecompressor::new(Format::Raw));
    for seed in seeds {
        let mut r = Rng::new(seed);
        let most = if cfg!(miri) { 300 } else { 1 << r.range(from, to) };
        let s = match r.below(5) {
            0 => {
                let mistake = r.pick(&random::MISTAKES);
                random::invalid(&mut r, mistake, most)
            }
            1 if !cfg!(miri) => random::large_block(&mut r, most),
            2 if !cfg!(miri) => random::uneven(&mut r, most),
            _ => random::valid(&mut r, most),
        };
        let (mut stream, mut room) = (s.bytes, s.out.len());
        sizes.push((room, stream.len()));
        match r.below(8) {
            0 if !stream.is_empty() => stream.truncate(r.below(stream.len())),
            1 if !stream.is_empty() => {
                let at = r.below(stream.len());
                stream[at] ^= 1 << r.below(8);
            }
            2 => room = r.below(room + 1),
            3 => room += r.skewed(1000),
            _ => {}
        }
        let mut new = Decompressor::new();
        let mut out = vec![0; room];
        let result = new.decompress(Format::Raw, &stream, &mut out);
        let mut again = vec![0; room];
        let mut random = Random::new(seed);
        let mut junk = junk(&mut random, &s.out);
        old.spoil(&mut junk);
        junk(&mut again);
        if r.one_in(2) {
            old = Decompressor::new(); // It gets the memory of the other one, or that of another thread.
        }
        let what = format!("seed {seed}, {} bytes, room for {room}", stream.len());
        assert_eq!(old.decompress(Format::Raw, &stream, &mut again), result, "{what}");
        let written = result.map_or(0, |done| done.written);
        assert!(out[..written] == again[..written], "{what}: another output");

        // The same in pieces
        old_pieces.spoil(&mut junk);
        if r.one_in(2) {
            old_pieces = StreamDecompressor::new(Format::Raw);
        } else {
            old_pieces.reset(Format::Raw);
        }
        junk(&mut again);
        let (mut read, mut written, most) = (0, 0, 1 << r.below(17));
        let found = loop {
            let input = &stream[read..stream.len().min(read + r.below(most + 1))];
            let output = r.below(most + 1).min(room - written);
            match old_pieces.decompress(input, &mut again[written..][..output]) {
                Ok(p) => {
                    (read, written) = (read + p.read, written + p.written);
                    let is_over = match p.status {
                        Status::Done => true,
                        Status::NeedsInput => read == stream.len(),
                        Status::NeedsOutput => written == room,
                    };
                    if is_over {
                        break old_pieces.result().map(|()| Decompressed { read, written });
                    }
                }
                Err(e) => break Err(e),
            }
        };
        // If there is more than one thing wrong, the order can be another one.
        assert_eq!(found.is_ok(), result.is_ok(), "{what}, in pieces: {found:?} instead of {result:?}");
        if found.is_ok() {
            assert_eq!(found, result, "{what}, in pieces");
            assert!(out[..written] == again[..written], "{what}, in pieces: another output");
        }
    }
    sizes
}
