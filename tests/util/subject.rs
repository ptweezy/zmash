//! What is tested: this crate, or, if the environment variable LIBRARY names one, a shared library with the C interface
//! of `capi/`.
use super::native::Library;
use std::ffi::{c_int, c_void};
use std::sync::OnceLock;
use zmash::{DecompressError, Decompressed, Flush, Format, Progress, Status};

type New = extern "C" fn() -> *mut c_void;
type Free = unsafe extern "C" fn(*mut c_void);
type Decompress =
    unsafe extern "C" fn(*mut c_void, c_int, *const u8, usize, *mut u8, usize, *mut usize, *mut usize) -> c_int;
type Compress = unsafe extern "C" fn(*mut c_void, c_int, *const u8, usize, *mut u8, usize) -> usize;
type Checksum = unsafe extern "C" fn(u32, *const u8, usize) -> u32;
type StreamReset = unsafe extern "C" fn(*mut c_void, c_int, *const u8, usize);
type StreamDecompress =
    unsafe extern "C" fn(*mut c_void, *const u8, usize, *mut u8, usize, *mut usize, *mut usize) -> c_int;
type StreamChunk = unsafe extern "C" fn(*mut c_void, *mut *const u8, *mut usize, *mut *const u8, *mut usize) -> c_int;
type StreamCompress =
    unsafe extern "C" fn(*mut c_void, *const u8, usize, *mut u8, usize, c_int, *mut usize, *mut usize) -> c_int;
type CompressChunk =
    unsafe extern "C" fn(*mut c_void, *mut *const u8, *mut usize, c_int, *mut *const u8, *mut usize) -> c_int;

struct Foreign {
    decompressor_new: New,
    decompressor_free: Free,
    decompress: Decompress,
    compressor_new: extern "C" fn(c_int) -> *mut c_void,
    compressor_free: Free,
    compress: Compress,
    compress_bound: extern "C" fn(c_int, usize) -> usize,
    /// `None` if the library doesn't have this
    compress_streams: Option<ForeignCompressor>,
    crc32: Checksum,
    adler32: Checksum,
    /// `None` if the library doesn't have this
    streams: Option<ForeignStreams>,
    /// The features of the CPU, and how to pretend that there are fewer
    detect: Option<extern "C" fn() -> u32>,
    limit: Option<extern "C" fn(u32)>,
}
struct ForeignCompressor {
    new: extern "C" fn(c_int, c_int) -> *mut c_void,
    free: Free,
    reset: StreamReset,
    compress: StreamCompress,
    chunk: CompressChunk,
    bound: unsafe extern "C" fn(*const c_void, usize) -> usize,
}
struct ForeignStreams {
    new: extern "C" fn(c_int) -> *mut c_void,
    free: Free,
    reset: StreamReset,
    decompress: StreamDecompress,
    chunk: StreamChunk,
}

fn foreign() -> Option<&'static Foreign> {
    static LIBRARY: OnceLock<Option<Foreign>> = OnceLock::new();
    LIBRARY.get_or_init(|| std::env::var("LIBRARY").ok().map(|path| load(&path))).as_ref()
}
fn load(path: &str) -> Foreign {
    let l = Library::open(path).unwrap_or_else(|e| panic!("{e}"));
    // SAFETY: the declarations in capi/include/zmash.h, and those of what tests/mutants.py adds
    unsafe {
        let detect: Option<extern "C" fn() -> u32> = l.get("zmash_detect_cpu");
        let limit: Option<extern "C" fn(u32)> = l.get("zmash_limit_cpu_features");
        Foreign {
            decompressor_new: l.get("zmash_decompressor_new").expect("this library isn't zmash"),
            decompressor_free: l.get("zmash_decompressor_free").unwrap(),
            decompress: l.get("zmash_decompress").unwrap(),
            compressor_new: l.get("zmash_compressor_new").unwrap(),
            compressor_free: l.get("zmash_compressor_free").unwrap(),
            compress: l.get("zmash_compress").unwrap(),
            compress_bound: l.get("zmash_compress_bound").unwrap(),
            compress_streams: l.get("zmash_stream_compressor_new").map(|new| ForeignCompressor {
                new,
                free: l.get("zmash_stream_compressor_free").unwrap(),
                reset: l.get("zmash_stream_compressor_reset").unwrap(),
                compress: l.get("zmash_stream_compress").unwrap(),
                chunk: l.get("zmash_stream_compress_chunk").unwrap(),
                bound: l.get("zmash_stream_compress_bound").unwrap(),
            }),
            crc32: l.get("zmash_crc32").unwrap(),
            adler32: l.get("zmash_adler32").unwrap(),
            streams: l.get("zmash_stream_decompressor_new").map(|new| ForeignStreams {
                new,
                free: l.get("zmash_stream_decompressor_free").unwrap(),
                reset: l.get("zmash_stream_decompressor_reset").unwrap(),
                decompress: l.get("zmash_stream_decompress").unwrap(),
                chunk: l.get("zmash_stream_decompress_chunk").unwrap(),
            }),
            detect,
            limit,
        }
    }
}

/// Whether it is this crate
pub fn is_crate() -> bool {
    foreign().is_none()
}

/// Whether [`features`] knows them. The C interface has no function for that; `tests/mutants.py` adds one.
pub fn shows_features() -> bool {
    foreign().is_none_or(|f| f.detect.is_some())
}
/// Whether [`limit_features`] works, so that [`features`] says what it has left
pub fn shows_limits() -> bool {
    foreign().is_none_or(|f| f.limit.is_some())
}

/// The CPU's features. Bit 0 has no meaning.
pub fn features() -> u32 {
    match foreign() {
        None => zmash::internals::cpu_features(),
        Some(f) => f.detect.map_or(1, |detect| detect()),
    }
}
/// `CPU_FEATURES=30` takes all others away from every test, as on a CPU without them. src/cpu.rs has the numbers.
pub fn allowed_features() -> u32 {
    static ALLOWED: OnceLock<u32> = OnceLock::new();
    let read = || std::env::var("CPU_FEATURES").map_or(!0, |v| v.parse().expect("CPU_FEATURES isn't a number"));
    *ALLOWED.get_or_init(read)
}
/// Makes the library believe that the CPU has only those of its features that are in `mask`.
pub fn limit_features(mask: u32) {
    let mask = mask & allowed_features();
    match foreign() {
        None => zmash::internals::limit_cpu_features(mask),
        Some(f) => {
            if let Some(limit) = f.limit {
                limit(mask)
            }
        }
    }
}

/// The sets of features that make a difference, with all of them first and none at the end: the best one is taken away
/// first, then the next. There are a few more that some CPU has.
pub fn variants() -> Vec<u32> {
    // Without being told anything, the library uses all that the CPU has.
    static FIRST: OnceLock<u32> = OnceLock::new();
    let first = *FIRST.get_or_init(features);
    limit_features(!0);
    assert!(allowed_features() != !0 || features() == first, "the features that are detected at the first use");
    let all = first & allowed_features() & !1;
    let mut order: Vec<u32> = (1..32).rev().collect();
    if cfg!(target_arch = "x86_64") {
        // AVX-512. The features with higher numbers are for CPUs that don't have it.
        order.sort_by_key(|&bit| bit != 5);
    }
    let without = |f: &mut u32, bit: u32| {
        *f &= !(1 << bit);
        Some(*f)
    };
    let mut sets = vec![all];
    sets.extend(order.into_iter().scan(all, without));
    // PCLMULQDQ without BMI2 or AVX2 on x86. On ARM, the CRC instructions alone, or everything but them.
    let more = if cfg!(target_arch = "x86_64") { [1 << 3, all] } else { [1 << 1, all & !(1 << 1)] };
    if foreign().is_none() {
        sets.extend(more.map(|f| f & all));
    }
    if cfg!(miri) {
        sets = vec![0]; // It can't find out what the CPU has.
    }
    let mut distinct = Vec::new();
    for f in sets {
        // Those that the compiler uses anyway can't be taken away.
        limit_features(f);
        let f = if foreign().is_none() { zmash::internals::cpu_features() & !1 } else { f };
        if !distinct.contains(&f) {
            distinct.push(f);
        }
    }
    limit_features(!0);
    distinct
}

pub enum Decompressor {
    Crate(zmash::Decompressor),
    Foreign(*mut c_void),
}
impl Decompressor {
    pub fn new() -> Decompressor {
        match foreign() {
            None => Decompressor::Crate(zmash::Decompressor::new()),
            Some(f) => Decompressor::Foreign((f.decompressor_new)()),
        }
    }
    pub fn decompress(
        &mut self,
        format: Format,
        input: &[u8],
        output: &mut [u8],
    ) -> Result<Decompressed, DecompressError> {
        let (n, m) = (input.len(), output.len());
        let done = match self {
            Decompressor::Crate(d) => d.decompress(format, input, output),
            Decompressor::Foreign(d) => {
                let (mut read, mut written) = (usize::MAX, usize::MAX);
                // Null pointers are fine for nothing.
                let input = if n == 0 { std::ptr::null() } else { input.as_ptr() };
                let output = if m == 0 { std::ptr::null_mut() } else { output.as_mut_ptr() };
                let f = foreign().unwrap();
                // SAFETY: the pointers and sizes belong together.
                let status =
                    unsafe { (f.decompress)(*d, format as c_int, input, n, output, m, &mut read, &mut written) };
                result(status).map(|()| Decompressed { read, written })
            }
        };
        if let Ok(done) = done {
            assert!(done.read <= n && done.written <= m, "{done:?} with {n} bytes and room for {m}");
        }
        done
    }
}
impl Drop for Decompressor {
    fn drop(&mut self) {
        if let Decompressor::Foreign(d) = self {
            // SAFETY: it came from zmash_decompressor_new().
            unsafe { (foreign().unwrap().decompressor_free)(*d) }
        }
    }
}

/// What a function of the C interface has returned
fn result(status: c_int) -> Result<(), DecompressError> {
    match status {
        0 => Ok(()),
        1 => Err(DecompressError::BadData),
        2 => Err(DecompressError::Truncated),
        3 => Err(DecompressError::NoSpace),
        4 => Err(DecompressError::NoMemory),
        e => panic!("the status {e} doesn't exist"),
    }
}

/// Decompression in pieces
pub enum StreamDecompressor {
    Crate(Box<zmash::StreamDecompressor>),
    Foreign(*mut c_void),
}
impl StreamDecompressor {
    /// `None` if the library can't do that
    pub fn new(format: Format) -> Option<StreamDecompressor> {
        match foreign() {
            None => Some(StreamDecompressor::Crate(Box::new(zmash::StreamDecompressor::new(format)))),
            Some(f) => Some(StreamDecompressor::Foreign((f.streams.as_ref()?.new)(format as c_int))),
        }
    }
    fn functions() -> &'static ForeignStreams {
        foreign().unwrap().streams.as_ref().unwrap()
    }
    pub fn reset(&mut self, format: Format, dictionary: Option<&[u8]>) {
        match (self, dictionary) {
            (StreamDecompressor::Crate(d), None) => d.reset(format),
            (StreamDecompressor::Crate(d), Some(dictionary)) => d.reset_with_dictionary(format, dictionary),
            (StreamDecompressor::Foreign(d), _) => {
                let (p, n) = dictionary.map_or((std::ptr::null(), 0), |d| (d.as_ptr(), d.len()));
                // SAFETY: the pointer and the size belong together.
                unsafe { (Self::functions().reset)(*d, format as c_int, p, n) }
            }
        }
    }
    pub fn decompress(&mut self, input: &[u8], output: &mut [u8]) -> Result<Progress, DecompressError> {
        let (n, m) = (input.len(), output.len());
        let p = match self {
            StreamDecompressor::Crate(d) => d.decompress(input, output)?,
            StreamDecompressor::Foreign(d) => {
                let (mut read, mut written) = (usize::MAX, usize::MAX);
                let input = if n == 0 { std::ptr::null() } else { input.as_ptr() };
                let output = if m == 0 { std::ptr::null_mut() } else { output.as_mut_ptr() };
                let f = Self::functions().decompress;
                // SAFETY: the pointers and sizes belong together.
                let status = unsafe { f(*d, input, n, output, m, &mut read, &mut written) };
                let status = match result(status) {
                    Ok(()) => Status::Done,
                    Err(DecompressError::Truncated) => Status::NeedsInput,
                    Err(DecompressError::NoSpace) => Status::NeedsOutput,
                    Err(e) => {
                        assert_eq!((read, written), (0, 0), "what a call with an error says that it has done");
                        return Err(e);
                    }
                };
                Progress { read, written, status }
            }
        };
        assert!(p.read <= n && p.written <= m, "{p:?} with {n} bytes and room for {m}");
        Ok(p)
    }
    pub fn next_chunk(&mut self, input: &mut &[u8]) -> Result<Option<&[u8]>, DecompressError> {
        let d = match self {
            StreamDecompressor::Crate(d) => return d.next_chunk(input),
            StreamDecompressor::Foreign(d) => *d,
        };
        let (mut p, mut n) = (input.as_ptr(), input.len());
        let (mut chunk, mut size) = (std::ptr::null(), 0);
        // SAFETY: the pointers and sizes belong together.
        let status = result(unsafe { (Self::functions().chunk)(d, &mut p, &mut n, &mut chunk, &mut size) });
        assert_eq!(p, input[input.len() - n..].as_ptr(), "the input and its size don't fit");
        *input = &input[input.len() - n..];
        match status {
            // SAFETY: it is valid until the next call.
            Err(DecompressError::NoSpace) => Ok(Some(unsafe { std::slice::from_raw_parts(chunk, size) })),
            Err(DecompressError::BadData) => Err(DecompressError::BadData),
            _ => Ok(None),
        }
    }
    pub fn result(&self) -> Result<(), DecompressError> {
        match self {
            StreamDecompressor::Crate(d) => d.result(),
            // In C, there is no function for that, because this says the same.
            StreamDecompressor::Foreign(d) => {
                let (from, to, none) = (std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut());
                // SAFETY: null pointers are allowed for nothing.
                result(unsafe { (Self::functions().decompress)(*d, from, 0, to, 0, none, none) })
            }
        }
    }
}
impl Drop for StreamDecompressor {
    fn drop(&mut self) {
        if let StreamDecompressor::Foreign(d) = self {
            // SAFETY: it came from zmash_stream_decompressor_new().
            unsafe { (Self::functions().free)(*d) }
        }
    }
}

pub enum Compressor {
    Crate(zmash::Compressor),
    Foreign(*mut c_void),
}
impl Compressor {
    pub fn new(level: u32) -> Option<Compressor> {
        match foreign() {
            None => zmash::Compressor::new(level).map(Compressor::Crate),
            Some(f) => {
                let c = (f.compressor_new)(level as c_int);
                (!c.is_null()).then_some(Compressor::Foreign(c))
            }
        }
    }
    /// The compressed size, or `None` if `output` is too small
    pub fn compress(&mut self, format: Format, input: &[u8], output: &mut [u8]) -> Option<usize> {
        let c = match self {
            Compressor::Crate(c) => return c.compress(format, input, output).ok(),
            Compressor::Foreign(c) => *c,
        };
        let f = foreign().unwrap();
        // SAFETY: the pointers and sizes belong together.
        let n =
            unsafe { (f.compress)(c, format as c_int, input.as_ptr(), input.len(), output.as_mut_ptr(), output.len()) };
        (n != 0).then_some(n)
    }
}
impl Drop for Compressor {
    fn drop(&mut self) {
        if let Compressor::Foreign(c) = self {
            // SAFETY: it came from zmash_compressor_new().
            unsafe { (foreign().unwrap().compressor_free)(*c) }
        }
    }
}

/// Compression in pieces
pub enum StreamCompressor {
    Crate(Box<zmash::StreamCompressor>),
    Foreign(*mut c_void),
}
impl StreamCompressor {
    /// `None` if there is no such level, or if the library can't do that at all
    pub fn new(level: u32, format: Format) -> Option<StreamCompressor> {
        match foreign() {
            None => zmash::StreamCompressor::new(level, format).map(|c| StreamCompressor::Crate(Box::new(c))),
            Some(f) => {
                let c = (f.compress_streams.as_ref()?.new)(level as c_int, format as c_int);
                (!c.is_null()).then_some(StreamCompressor::Foreign(c))
            }
        }
    }
    fn functions() -> &'static ForeignCompressor {
        foreign().unwrap().compress_streams.as_ref().unwrap()
    }
    pub fn reset(&mut self, format: Format, dictionary: Option<&[u8]>) {
        match (self, dictionary) {
            (StreamCompressor::Crate(c), None) => c.reset(format),
            (StreamCompressor::Crate(c), Some(dictionary)) => c.reset_with_dictionary(format, dictionary),
            (StreamCompressor::Foreign(c), _) => {
                let (p, n) = dictionary.map_or((std::ptr::null(), 0), |d| (d.as_ptr(), d.len()));
                // SAFETY: the pointer and the size belong together.
                unsafe { (Self::functions().reset)(*c, format as c_int, p, n) }
            }
        }
    }
    pub fn compress(&mut self, input: &[u8], output: &mut [u8], flush: Flush) -> Progress {
        let c = match self {
            StreamCompressor::Crate(c) => return c.compress(input, output, flush).unwrap(),
            StreamCompressor::Foreign(c) => *c,
        };
        let (mut read, mut written) = (usize::MAX, usize::MAX);
        let (n, m) = (input.len(), output.len());
        // Null pointers are fine for nothing.
        let input = if n == 0 { std::ptr::null() } else { input.as_ptr() };
        let output = if m == 0 { std::ptr::null_mut() } else { output.as_mut_ptr() };
        let f = Self::functions().compress;
        // SAFETY: the pointers and sizes belong together.
        let status = match unsafe { f(c, input, n, output, m, number(flush), &mut read, &mut written) } {
            0 => Status::Done,
            2 => Status::NeedsInput,
            3 => Status::NeedsOutput,
            e => panic!("zmash_stream_compress returned {e}"),
        };
        Progress { read, written, status }
    }
    pub fn next_chunk(&mut self, input: &mut &[u8], flush: Flush) -> Option<&[u8]> {
        let c = match self {
            StreamCompressor::Crate(c) => return c.next_chunk(input, flush).unwrap(),
            StreamCompressor::Foreign(c) => *c,
        };
        let (mut p, mut n, mut chunk, mut size) = (input.as_ptr(), input.len(), std::ptr::null(), 0);
        // SAFETY: the pointers and sizes belong together, and the chunk is there until the next call.
        unsafe {
            let status = (Self::functions().chunk)(c, &mut p, &mut n, number(flush), &mut chunk, &mut size);
            assert!(n <= input.len() && p == input.as_ptr().add(input.len() - n));
            *input = &input[input.len() - n..];
            match status {
                3 => Some(std::slice::from_raw_parts(chunk, size)),
                0 | 2 => {
                    // The other function also knows whether this is the end.
                    let end = self.compress(&[], &mut [], Flush::None).status == Status::Done;
                    assert_eq!(status == 0, end, "the status of zmash_stream_compress_chunk is wrong");
                    None
                }
                e => panic!("zmash_stream_compress_chunk returned {e}"),
            }
        }
    }
    pub fn compress_bound(&self, len: usize) -> usize {
        match self {
            StreamCompressor::Crate(c) => c.compress_bound(len),
            // SAFETY: it only reads what is in there.
            StreamCompressor::Foreign(c) => unsafe { (Self::functions().bound)(*c, len) },
        }
    }
}
impl Drop for StreamCompressor {
    fn drop(&mut self) {
        if let StreamCompressor::Foreign(c) = self {
            // SAFETY: it came from zmash_stream_compressor_new().
            unsafe { (Self::functions().free)(*c) }
        }
    }
}
/// The numbers that C uses for this
fn number(flush: Flush) -> c_int {
    match flush {
        Flush::None => 0,
        Flush::Sync => 2,
        Flush::Full => 3,
        Flush::Finish => 4,
    }
}

/// All levels. In Miri, the best one takes more than a minute for anything, so it only has a few unit tests there. Without SIMD, the one
/// below it does the same.
pub fn levels() -> std::ops::RangeInclusive<u32> {
    match foreign() {
        None => zmash::MIN_LEVEL..=zmash::MAX_LEVEL - if cfg!(miri) { 2 } else { 0 },
        Some(_) => 0..=(0..100).take_while(|&l| Compressor::new(l).is_some()).last().unwrap(),
    }
}
/// Large inputs are smaller by this factor, because the best level is slow, above all with debug assertions.
pub fn less(level: u32) -> usize {
    if level <= 9 {
        1
    } else if cfg!(debug_assertions) {
        16
    } else {
        4
    }
}
pub fn compress_bound(format: Format, len: usize) -> usize {
    match foreign() {
        None => zmash::compress_bound(format, len),
        Some(f) => (f.compress_bound)(format as c_int, len),
    }
}
pub fn crc32(crc: u32, data: &[u8]) -> u32 {
    match foreign() {
        None => zmash::crc32(crc, data),
        // SAFETY: a pointer and its size
        Some(f) => unsafe { (f.crc32)(crc, data.as_ptr(), data.len()) },
    }
}
pub fn adler32(adler: u32, data: &[u8]) -> u32 {
    match foreign() {
        None => zmash::adler32(adler, data),
        // SAFETY: a pointer and its size
        Some(f) => unsafe { (f.adler32)(adler, data.as_ptr(), data.len()) },
    }
}
