//! Compares what the library does with what it should do.
use super::memory::{Buffer, Place};
use super::native::{self, Answer, Judge, Zlib};
use super::pieces::{self, Cuts};
use super::reference::{self, Verdict};
use super::rng::Rng;
use super::stream::Stream;
use super::subject::{self, Decompressor, StreamDecompressor};
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use zmash::DecompressError::{BadData, NoSpace};
use zmash::{DecompressError, Decompressed, Format};

pub const FORMATS: [Format; 3] = [Format::Raw, Format::Zlib, Format::Gzip];
/// The largest input and output of a normal test
const MAX: usize = 40 << 20;

/// What a test needs for one case after the other
pub struct Tester {
    /// The random numbers of this case
    pub rng: Rng,
    pub case: u64,
    pub zlib: Option<Zlib>,
    pub judges: Vec<Judge>,
    pub variants: Vec<u32>,
    /// The compressor's tests only need the decompressor to see whether a stream is right, and the judges say that, too. So one
    /// variant is enough for each stream.
    few: bool,
    /// One for each variant, so that none finds tables that another one has built for the same stream
    decompressors: Vec<Decompressor>,
    /// The same for decompression in pieces
    streams: Vec<StreamDecompressor>,
    input: Buffer,
    output: Buffer,
    from_judge: Vec<u8>,
    places: Rng,
}

impl Tester {
    pub fn new(name: &'static str) -> Tester {
        *NAME.lock().unwrap() = name;
        let variants = subject::variants();
        Tester {
            rng: Rng::new(0),
            case: 0,
            zlib: if cfg!(miri) { None } else { Zlib::load() },
            judges: if cfg!(miri) { Vec::new() } else { Judge::load_all() },
            decompressors: variants.iter().map(|_| Decompressor::new()).collect(),
            streams: variants.iter().filter_map(|_| StreamDecompressor::new(Format::Raw)).collect(),
            variants,
            few: ["compress::", "flushes::"].iter().any(|module| name.starts_with(module)),
            input: Buffer::new(MAX),
            output: Buffer::new(MAX),
            from_judge: Vec::new(),
            places: Rng::new(0),
        }
    }
    pub fn begin(&mut self, case: u64, rng: Rng) {
        CURRENT.case.store(case as usize, Relaxed);
        CURRENT.stream.store(0, Relaxed);
        self.case = case;
        self.places = Rng::new(case);
        self.rng = rng;
        if self.places.one_in(8) {
            // Most of the time, the decompressors have been through a lot.
            self.forget();
            self.forget_streams();
        }
    }
    /// Starts with new decompressors.
    pub fn forget(&mut self) {
        self.decompressors.iter_mut().for_each(|d| *d = Decompressor::new());
    }
    /// The same with those for streams
    pub fn forget_streams(&mut self) {
        self.streams.iter_mut().for_each(|d| *d = StreamDecompressor::new(Format::Raw).unwrap());
    }
    /// From now on, this decides where the buffers are, and how streams are cut in pieces.
    pub fn choose_places(&mut self, script: &[u8]) {
        self.places = Rng::scripted(script);
    }
    pub fn finish(&mut self) {
        super::harness::CHECKS.fetch_add(1, Relaxed);
    }

    /// Works out what the result has to be. All judges have to agree.
    pub fn judge(&mut self, format: Format, stream: &[u8], room: usize) -> Verdict {
        set_current(format, stream, room);
        let v = reference::decompress(format, stream, room);
        if let Some(zlib) = &mut self.zlib {
            if self.from_judge.len() < room {
                self.from_judge.resize(room, 0);
            }
            let answer = zlib.decompress(format, stream, &mut self.from_judge[..room]);
            let same = match (answer, v.result) {
                (Answer::Valid { read, written }, Ok(r)) => {
                    (read, written) == (r.read, r.written) && self.from_judge[..written] == v.output
                }
                (Answer::Valid { .. }, _) | (_, Ok(_)) => false,
                // zlib doesn't always agree about the kind of error: it looks at the parts of a header one by one, so it can
                // find something wrong where the input also ends too early. But these are certain.
                (Answer::Invalid, Err(NoSpace)) => false,
                // Here, it can have stopped before. If a header has no code for the code lengths at all, zlib only notices
                // that after it has read all of them, as up to 316 zeros of one bit.
                (Answer::More, Err(BadData)) => room < v.output.len() + 258 || v.left < 316 + 8,
                _ => true,
            };
            assert!(same, "the judges disagree: zlib says {answer:?}, the reference decoder {:?}", v.result);
        }
        v
    }

    /// Continues a CRC-32 and an Adler-32 without the library that is tested.
    pub fn sums(&self, from: (u32, u32), data: &[u8]) -> (u32, u32) {
        match &self.zlib {
            Some(z) => (z.crc32(from.0, data), z.adler32(from.1, data)),
            None => (reference::crc32_from(from.0, data), reference::adler32_from(from.1, data)),
        }
    }

    /// Decompresses with all variants of the code, and compares the result with the judges'.
    pub fn check(&mut self, format: Format, stream: &[u8], room: usize) -> Verdict {
        let v = self.judge(format, stream, room);
        self.check_as(format, stream, room, &v);
        v
    }
    /// Compares with a result that is known already.
    pub fn check_as(&mut self, format: Format, stream: &[u8], room: usize, v: &Verdict) {
        set_current(format, stream, room);
        let one = self.places.below(self.variants.len());
        for i in if self.few { one..one + 1 } else { 0..self.variants.len() } {
            let mut place = |usual: usize| match self.places.below(usual + 3) {
                0 => Place::Start,
                1 | 2 => Place::Middle(self.places.below(64)),
                _ => Place::End,
            };
            let (from, to) = (place(4), place(2));
            self.run(i, format, stream, room, v, from, to);
            let cuts = [stream.len(), room].map(|n| Cuts::random(&mut self.places, n));
            self.run_in_pieces(i, format, stream, room, v, cuts);
        }
        subject::limit_features(!0);
        no_current();
    }
    /// The same with the buffers at every kind of place and at every alignment
    pub fn check_everywhere(&mut self, format: Format, stream: &[u8], room: usize) -> Verdict {
        let v = self.judge(format, stream, room);
        for i in 0..self.variants.len() {
            for from in [Place::End, Place::Start] {
                for to in [Place::End, Place::Start] {
                    self.run(i, format, stream, room, &v, from, to);
                }
            }
            let shift = self.places.below(64);
            for k in 0..64 {
                self.run(i, format, stream, room, &v, Place::Middle(k), Place::Middle((k * 5 + shift) % 64));
            }
        }
        subject::limit_features(!0);
        no_current();
        v
    }

    /// The same in pieces of these sizes
    pub fn check_in_pieces(&mut self, format: Format, stream: &[u8], room: usize, v: &Verdict, cuts: [Cuts; 2]) {
        set_current(format, stream, room);
        for i in 0..self.variants.len() {
            self.run_in_pieces(i, format, stream, room, v, cuts);
        }
        subject::limit_features(!0);
        no_current();
    }

    #[allow(clippy::too_many_arguments)]
    fn run(&mut self, i: usize, format: Format, stream: &[u8], room: usize, v: &Verdict, from: Place, to: Place) {
        let input = self.input.at(from, stream.len());
        input.copy_from_slice(stream);
        let output = self.output.at(to, room);
        if v.result.is_ok() {
            let n = room.min(v.wrong.len());
            output[..n].copy_from_slice(&v.wrong[..n]);
        }
        set_run(self.variants[i], from, to);
        subject::limit_features(self.variants[i]);
        if stream.len() < 300 && self.places.one_in(3) {
            // The first call does something else with a few bytes.
            self.decompressors[i] = Decompressor::new();
        }
        let r = self.decompressors[i].decompress(format, input, output);
        super::harness::CHECKS.fetch_add(1, Relaxed);
        let allowed = r == v.result || v.or.is_some_and(|e| r == Err(e));
        assert!(allowed, "{r:?} instead of {:?}{}", v.result, v.or.map_or(String::new(), |e| format!(" or {e:?}")));
        if r.is_ok() {
            let wrong = reference::difference(output, &v.output);
            assert_eq!(wrong, None, "the first wrong byte of {} bytes of output", v.output.len());
        }
        assert!(self.output.intact(), "something was written outside of the output");
        assert!(self.input.intact() && self.input.now() == stream, "the input has changed");
    }

    fn run_in_pieces(&mut self, i: usize, format: Format, stream: &[u8], room: usize, v: &Verdict, cuts: [Cuts; 2]) {
        let Some(d) = self.streams.get_mut(i) else { return };
        set_run(self.variants[i], Place::End, Place::End);
        set_cuts(Some(cuts));
        subject::limit_features(self.variants[i]);
        d.reset(format, None);
        if v.result != Err(NoSpace) && self.places.one_in(4) {
            pieces::check_chunks(d, &mut self.places, &mut self.input, cuts[0], stream, v);
        } else {
            pieces::check(d, &mut self.places, [&mut self.input, &mut self.output], cuts, stream, room, v);
        }
        super::harness::CHECKS.fetch_add(1, Relaxed);
        set_cuts(None);
    }

    /// The stream has to be valid from start to end, and to stand for `plain`. That is checked with just enough memory on
    /// both sides, and with more, where fast code has to notice the end by itself.
    pub fn check_valid(&mut self, format: Format, stream: &[u8], plain: &[u8]) {
        let v = self.check(format, stream, plain.len());
        set_current(format, stream, plain.len());
        let maker = "Whoever made this stream is wrong: the compressor, or the test";
        assert_eq!(v.result, Ok(Decompressed { read: stream.len(), written: plain.len() }), "{maker}");
        assert!(v.output == plain, "{maker}. It stands for something else");
        let mut longer = stream.to_vec();
        if self.places.one_in(4) && 2 * stream.len() <= MAX {
            longer.extend(stream); // like in files of several streams
        } else {
            longer.resize(stream.len() + 1 + self.places.skewed(2000), 0);
            self.places.fill(&mut longer[stream.len()..]);
        }
        let more = if self.places.one_in(10) { 8 << 20 } else { 2000 };
        let room = plain.len() + self.places.skewed(more);
        self.check_as(format, &longer, room, &v);
    }
    /// Finishes this stream and checks what comes out of it.
    pub fn check_stream(&mut self, s: &mut Stream) {
        s.finish();
        self.check_valid(Format::Raw, &s.bytes, &s.out);
    }
    /// This error is certain. The judges are slow, so they only have a look at some of these.
    pub fn check_error(&mut self, format: Format, stream: &[u8], room: usize, e: DecompressError) {
        let mut v =
            Verdict { result: Err(e), or: None, output: Vec::new(), wrong: Vec::new(), only_error: true, left: 0 };
        if self.places.one_in(16) {
            v = self.judge(format, stream, room);
            assert_eq!(v.result, Err(e), "the test is wrong");
        }
        self.check_as(format, stream, room, &v);
    }

    /// All judges have to decode it. (Some don't accept everything that is valid, so this is for our own streams.)
    pub fn check_judges(&mut self, format: Format, stream: &[u8], plain: &[u8]) {
        set_current(format, stream, plain.len());
        let mut out = vec![0; plain.len()];
        for r in self.judges.iter().filter(|r| r.decodes() && r.supports(format)) {
            out.iter_mut().zip(plain).for_each(|(o, p)| *o = !p);
            assert!(r.decompress(format, stream, &mut out) && out == plain, "{} can't decode this", r.name);
        }
        no_current();
    }
}

/// What is being checked right now, for reports of crashes
struct Current {
    case: AtomicUsize,
    format: AtomicUsize,
    stream: AtomicUsize,
    len: AtomicUsize,
    room: AtomicUsize,
    variant: AtomicUsize,
    places: [AtomicUsize; 2],
}
static NAME: Mutex<&str> = Mutex::new("");
static CUTS: Mutex<Option<[Cuts; 2]>> = Mutex::new(None);
static CURRENT: Current = Current {
    case: AtomicUsize::new(0),
    format: AtomicUsize::new(0),
    stream: AtomicUsize::new(0),
    len: AtomicUsize::new(0),
    room: AtomicUsize::new(0),
    variant: AtomicUsize::new(0),
    places: [const { AtomicUsize::new(0) }; 2],
};
const NO_VARIANT: usize = usize::MAX;

/// The stream has to stay where it is until the next call, or that of no_current().
fn set_current(format: Format, stream: &[u8], room: usize) {
    CURRENT.format.store(format as usize, Relaxed);
    CURRENT.stream.store(stream.as_ptr() as usize, Relaxed);
    CURRENT.len.store(stream.len(), Relaxed);
    CURRENT.room.store(room, Relaxed);
    CURRENT.variant.store(NO_VARIANT, Relaxed);
}
fn no_current() {
    CURRENT.stream.store(0, Relaxed);
}
fn set_run(variant: u32, from: Place, to: Place) {
    CURRENT.variant.store(variant as usize, Relaxed);
    for (p, place) in CURRENT.places.iter().zip([from, to]) {
        p.store(
            match place {
                Place::End => 100,
                Place::Start => 101,
                Place::Middle(n) => n,
            },
            Relaxed,
        );
    }
}

/// The library gets the stream in these pieces, or as a whole.
fn set_cuts(cuts: Option<[Cuts; 2]>) {
    *CUTS.lock().unwrap() = cuts;
}

/// Says what was being checked, and how to repeat it.
fn describe() {
    let name = *NAME.lock().unwrap();
    if name.is_empty() {
        return;
    }
    let (seed, case) = (super::harness::seed(), CURRENT.case.load(Relaxed));
    let target = "cargo test --release --test all";
    eprintln!("in {name}, case {case}. Again: SEED={seed} CASE={case} {target} {name} -- --exact --include-ignored");
    if let Some(other) = native::running() {
        eprintln!("This is a mistake of {other}, which one of the tests uses, and not of zmash.");
    }
    if let Ok(part) = std::env::var("ZMASH_PART") {
        eprintln!("If that passes, it takes the cases before it, too: ZMASH_PART={part} instead of CASE={case}");
    }
    let (stream, len) = (CURRENT.stream.load(Relaxed), CURRENT.len.load(Relaxed));
    if stream == 0 || cfg!(miri) {
        return;
    }
    // SAFETY: whoever set it is still there: this runs while it is in use.
    let stream = unsafe { std::slice::from_raw_parts(stream as *const u8, len) };
    let format = ["raw", "zlib", "gzip"][CURRENT.format.load(Relaxed)];
    let room = CURRENT.room.load(Relaxed);
    let variant = CURRENT.variant.load(Relaxed);
    if variant != NO_VARIANT {
        let place = |p: &AtomicUsize| match p.load(Relaxed) {
            100 => "at the end of memory".into(),
            101 => "at the start of memory".into(),
            n => format!("in the middle (+{n})"),
        };
        let [from, to] = [&CURRENT.places[0], &CURRENT.places[1]].map(place);
        let how = match CUTS.try_lock().ok().and_then(|cuts| *cuts) {
            Some([from, to]) => format!("in pieces: input {from:?}, output {to:?}"),
            None => format!("input {from}, output {to}"),
        };
        eprintln!("with the CPU features {variant:#x} of {:#x}, {how}", subject::features());
    }
    // Cargo's folder, unless the tests were built on another computer
    let folder = option_env!("CARGO_TARGET_TMPDIR").map(PathBuf::from).filter(|p| p.is_dir());
    let folder = folder.unwrap_or_else(std::env::temp_dir);
    let path = folder.join(format!("{}-{seed}-{case}.{format}", name.replace("::", "-")));
    match std::fs::write(&path, stream) {
        Ok(()) => eprintln!(
            "The stream ({len} bytes): STREAM={} FORMAT={format} ROOM={room} {target} one_stream -- --include-ignored",
            path.display()
        ),
        Err(e) => eprintln!("The stream has {len} bytes, but {}: {e}", path.display()),
    }
}

/// Ends the process after a crash.
pub fn crashed(what: &str) -> ! {
    eprint!("\n{what} ");
    describe();
    unsafe extern "C" {
        fn _exit(code: i32) -> !;
    }
    // SAFETY: always allowed
    unsafe { _exit(101) }
}

/// From now on, panics and crashes say what was being checked.
pub fn report_crashes() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        let usual = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            usual(info);
            describe();
        }));
        #[cfg(all(unix, not(miri)))]
        {
            use std::ffi::c_int;
            unsafe extern "C" {
                fn signal(number: c_int, handler: extern "C" fn(c_int)) -> usize;
            }
            extern "C" fn handler(number: c_int) {
                crashed(&format!("signal {number}"));
            }
            let like_bsd = cfg!(any(
                target_arch = "mips",
                target_arch = "mips64",
                target_arch = "mips32r6",
                target_arch = "mips64r6",
                target_arch = "sparc64"
            ));
            let bus = if cfg!(target_os = "haiku") {
                30
            } else if cfg!(any(target_os = "linux", target_os = "android")) && !like_bsd {
                7
            } else {
                10
            };
            // SEGV, BUS, ILL, FPE, ABRT, TRAP
            for s in [11, bus, 4, 8, 6, 5] {
                // SAFETY: the handler doesn't return. What it does isn't allowed everywhere, but the process ends anyway.
                unsafe { signal(s, handler) };
            }
        }
        #[cfg(all(windows, not(miri)))]
        super::windows::report_crashes();
    });
}
