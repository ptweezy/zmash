//! The C interface, see include/zmash.h. This crate only turns C's pointers into slices, and needs unsafe code for that.
//! Like in every C library, it is up to the caller that the pointers and sizes are right.
#![no_std]
#![deny(asm_sub_register)] // like the library
#![allow(clippy::missing_safety_doc)]

extern crate alloc;
use alloc::boxed::Box;
use core::alloc::{GlobalAlloc, Layout};
use core::ffi::{c_int, c_void};
use core::mem::transmute;
use core::ptr;
use zmash_rs::{DecompressError, Flush, Format, MAX_LEVEL, StreamCompressor, StreamDecompressor};

#[cfg_attr(unix, link(name = "c"))]
// "static", so that they aren't declared as functions of a DLL, which doesn't suit programs with the static C runtime (/MT)
#[cfg_attr(all(windows, target_env = "msvc"), link(name = "msvcrt", kind = "static", modifiers = "-bundle"))]
unsafe extern "C" {
    fn calloc(number: usize, size: usize) -> *mut c_void;
    fn free(p: *mut c_void);
    fn abort() -> !;
    #[cfg(debug_assertions)]
    #[cfg_attr(all(windows, target_env = "msvc"), link_name = "_write")]
    fn write(file: c_int, p: *const c_void, n: usize) -> isize;
}

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    #[cfg(debug_assertions)]
    {
        struct Stderr;
        impl core::fmt::Write for Stderr {
            fn write_str(&mut self, s: &str) -> core::fmt::Result {
                unsafe { write(2, s.as_ptr().cast(), s.len()) };
                Ok(())
            }
        }
        let _ = core::fmt::Write::write_fmt(&mut Stderr, format_args!("{_info}\n"));
    }
    unsafe { abort() }
}

// Rust's precompiled crates refer to the function `rust_eh_personality`, which only the standard library has. Optimization removes
// that, but not from Rust's own fmod(), fma(), 128-bit division and so on. They are in every static library, and a program that takes one
// of them from there needs this name, too. Here it only says that nothing has to be done when the stack is unwound, as in C. It can't
// be seen from outside of a shared library, and if another library in Rust has the real function, that one takes its place.
cfg_select! {
    all(
        feature = "precompiled",
        any(target_os = "linux", target_os = "android", target_os = "freebsd", target_os = "openbsd"),
        any(target_arch = "x86_64", target_arch = "x86", target_arch = "aarch64")
    ) => {
        // The address 0 means that there is no such function. On 32-bit ARM, for example, linkers refuse it.
        core::arch::global_asm!(".hidden rust_eh_personality", ".weak rust_eh_personality", ".set rust_eh_personality, 0");
    }
    all(feature = "precompiled", target_os = "macos", any(target_arch = "x86_64", target_arch = "aarch64")) => {
        // Apple's linker wants a real one. The result 8 lets the unwinding go on (_URC_CONTINUE_UNWIND).
        core::arch::global_asm!(
            ".private_extern _rust_eh_personality",
            ".weak_definition _rust_eh_personality",
            ".p2align 2",
            "_rust_eh_personality:",
            #[cfg(target_arch = "x86_64")]
            "mov eax, 8",
            #[cfg(target_arch = "aarch64")]
            "mov w0, #8",
            "ret"
        );
    }
    debug_assertions => {
        #[unsafe(no_mangle)]
        extern "C" fn rust_eh_personality() {}
    }
    _ => {}
}

/// calloc() with any alignment: if it's more than that of a pointer, the block's real start is stored right in front of it. Nearly
/// all memory has to be zeros, and when it comes from the system, calloc() knows that it is.
struct Calloc;
const WORD: usize = size_of::<*mut c_void>();
unsafe impl GlobalAlloc for Calloc {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let align = l.align();
        if align <= WORD {
            return unsafe { calloc(1, l.size()) }.cast();
        }
        unsafe {
            let p = calloc(1, l.size() + align + WORD).cast::<u8>();
            if p.is_null() {
                return p;
            }
            // Unlike `align_offset`, this doesn't check that it's a power of two, which it always is.
            let q = p.map_addr(|p| (p + WORD + align - 1) & !(align - 1));
            q.cast::<*mut u8>().sub(1).write(p);
            q
        }
    }
    unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 {
        unsafe { self.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { free(if l.align() <= WORD { p.cast() } else { p.cast::<*mut c_void>().sub(1).read() }) }
    }
}
#[global_allocator]
static CALLOC: Calloc = Calloc;

/// Without a `match`, because each branch would be there again in every function that needs this.
fn format(f: c_int) -> Format {
    const { assert!(Format::Raw as u8 == 0 && Format::Zlib as u8 == 1 && Format::Gzip as u8 == 2) }
    // SAFETY: these are the numbers of the formats.
    unsafe { transmute::<u8, Format>((f as u32).min(2) as u8) }
}
/// C allows a null pointer for no bytes, slices don't. With 32 bits, a buffer can have more bytes than a slice. Then this is `None`, so
/// that nothing gets lost without an error.
unsafe fn bytes<'a>(p: *const c_void, n: usize) -> Option<&'a [u8]> {
    if size_of::<usize>() < 8 && n > isize::MAX as usize {
        return None;
    }
    Some(if n == 0 { &[] } else { unsafe { core::slice::from_raw_parts(p.cast(), n) } })
}
/// A slice can't have more than `isize::MAX` bytes. No buffer does, but if the size is wrong, then at least the slice isn't.
///
/// The caller may never have written to this memory, but the bytes of a slice need to have values. As the compiler has to assume that
/// this gives them some, it can't make anything of the fact that they had none.
unsafe fn space<'a>(p: *mut c_void, n: usize) -> &'a mut [u8] {
    #[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
    unsafe {
        core::arch::asm!("/* {0:x} */", in(reg) p, options(nostack, preserves_flags))
    };
    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
    let p = core::hint::black_box(p);
    let n = n.min(isize::MAX as usize);
    if n == 0 { &mut [] } else { unsafe { core::slice::from_raw_parts_mut(p.cast(), n) } }
}

/// Stores this if the caller wants to know it.
unsafe fn tell<T>(to: *mut T, value: T) {
    if !to.is_null() {
        unsafe { to.write(value) };
    }
}

/// Makes this in memory of its own, for [`Box::from_raw`]. `Box::new` would end the program if there is none left.
fn to_heap<T>(make: impl FnOnce() -> T) -> *mut T {
    const { assert!(size_of::<T>() > 0) }
    // SAFETY: the size isn't 0.
    let p = unsafe { alloc::alloc::alloc(Layout::new::<T>()) }.cast::<T>();
    if !p.is_null() {
        // SAFETY: this is memory for a `T`.
        unsafe { p.write(make()) };
    }
    p
}

/// `zmash_compressor` and `zmash_decompressor` are the same types as those for streams, of which they only use a part. So one function
/// makes them, and another one gives them back.
#[unsafe(no_mangle)]
pub extern "C" fn zmash_compressor_new(level: c_int) -> *mut StreamCompressor {
    zmash_stream_compressor_new(level, 0)
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn zmash_compressor_free(c: *mut StreamCompressor) {
    unsafe { zmash_stream_compressor_free(c) }
}
#[unsafe(no_mangle)]
pub extern "C" fn zmash_free_unused_memory() {
    zmash_rs::free_unused_memory()
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn zmash_compress(
    c: *mut StreamCompressor,
    f: c_int,
    input: *const c_void,
    in_size: usize,
    out: *mut c_void,
    out_size: usize,
) -> usize {
    unsafe {
        let input = bytes(input, in_size);
        input.and_then(|input| (*c).whole().compress(format(f), input, space(out, out_size)).ok()).unwrap_or(0)
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn zmash_compress_bound(f: c_int, in_size: usize) -> usize {
    zmash_rs::compress_bound(format(f), in_size)
}

/// `zmash_status`, together with the numbers of [`Status`](zmash_rs::Status)
const NO_MEMORY: c_int = 4;
fn error(e: DecompressError) -> c_int {
    match e {
        DecompressError::BadData => 1,
        DecompressError::Truncated => 2,
        DecompressError::NoSpace => 3,
        DecompressError::NoMemory => NO_MEMORY,
    }
}

/// The numbers are those of zlib. Whoever passes another one of them wants to have the output, too.
fn flush(f: c_int) -> Flush {
    const { assert!(Flush::None as u8 == 0 && Flush::Sync as u8 == 2 && Flush::Full as u8 == 3 && Flush::Finish as u8 == 4) }
    let f = if f as u32 <= 4 { f as u8 } else { Flush::Sync as u8 };
    // SAFETY: 0, 2, 3 or 4
    unsafe { transmute::<u8, Flush>(f + (f == 1) as u8) }
}
#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn zmash_stream_compressor_new(level: c_int, f: c_int) -> *mut StreamCompressor {
    let level = level as u32; // Negative numbers are none of the levels, either.
    if level > MAX_LEVEL { ptr::null_mut() } else { to_heap(|| StreamCompressor::new(level, format(f)).unwrap()) }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn zmash_stream_compressor_free(c: *mut StreamCompressor) {
    if !c.is_null() {
        drop(unsafe { Box::from_raw(c) });
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn zmash_stream_compressor_reset(
    c: *mut StreamCompressor,
    f: c_int,
    dictionary: *const c_void,
    size: usize,
) {
    unsafe { (*c).reset_with_dictionary(format(f), bytes(dictionary, size).unwrap_or_default()) }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn zmash_stream_compress(
    c: *mut StreamCompressor,
    input: *const c_void,
    in_size: usize,
    out: *mut c_void,
    out_size: usize,
    f: c_int,
    in_used: *mut usize,
    out_used: *mut usize,
) -> c_int {
    unsafe { stream_compress(c, input, in_size, out, out_size, f, in_used, out_used) }
}
#[inline(never)]
unsafe extern "C" fn stream_compress(
    c: *mut StreamCompressor,
    input: *const c_void,
    in_size: usize,
    out: *mut c_void,
    out_size: usize,
    f: c_int,
    in_used: *mut usize,
    out_used: *mut usize,
) -> c_int {
    unsafe {
        let result = bytes(input, in_size).and_then(|input| (*c).compress(input, space(out, out_size), flush(f)).ok());
        let (read, written, status) = result.map_or((0, 0, NO_MEMORY), |p| (p.read, p.written, p.status as c_int));
        tell(in_used, read);
        tell(out_used, written);
        status
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn zmash_stream_compress_chunk(
    c: *mut StreamCompressor,
    input: *mut *const c_void,
    in_size: *mut usize,
    f: c_int,
    out: *mut *const c_void,
    out_size: *mut usize,
) -> c_int {
    unsafe { chunk(c.cast(), input, in_size, f, out, out_size, true) }
}
/// Goes on with a stream, without room for output, so that all of it waits, and hands that out. It is a compressor or a decompressor.
#[inline(never)]
unsafe fn chunk(
    stream: *mut c_void,
    input: *mut *const c_void,
    in_size: *mut usize,
    f: c_int,
    out: *mut *const c_void,
    out_size: *mut usize,
    is_compressor: bool,
) -> c_int {
    unsafe {
        let (mut read, no_room, nobody) = (0, ptr::null_mut(), ptr::null_mut());
        let (status, chunk) = if is_compressor {
            let c = stream.cast::<StreamCompressor>();
            let status = stream_compress(c, *input, *in_size, no_room, 0, f, &mut read, nobody);
            (status, (*c).take_chunk())
        } else {
            let d = stream.cast::<StreamDecompressor>();
            let status = stream_decompress(d, *input, *in_size, no_room, 0, &mut read, nobody);
            (status, (*d).take_chunk())
        };
        *input = (*input).byte_add(read);
        *in_size -= read;
        (*out, *out_size) = (chunk.as_ptr().cast(), chunk.len());
        status
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn zmash_stream_compress_bound(c: *const StreamCompressor, in_size: usize) -> usize {
    unsafe { (*c).compress_bound(in_size) }
}

#[unsafe(no_mangle)]
pub extern "C" fn zmash_decompressor_new() -> *mut StreamDecompressor {
    zmash_stream_decompressor_new(0)
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn zmash_decompressor_free(d: *mut StreamDecompressor) {
    unsafe { zmash_stream_decompressor_free(d) }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn zmash_decompress(
    d: *mut StreamDecompressor,
    f: c_int,
    input: *const c_void,
    in_size: usize,
    out: *mut c_void,
    out_size: usize,
    in_used: *mut usize,
    out_used: *mut usize,
) -> c_int {
    unsafe {
        let input = bytes(input, in_size).ok_or(DecompressError::NoMemory);
        match input.and_then(|input| (*d).whole().decompress(format(f), input, space(out, out_size))) {
            Ok(done) => {
                tell(in_used, done.read);
                tell(out_used, done.written);
                0
            }
            Err(e) => error(e),
        }
    }
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn zmash_stream_decompressor_new(f: c_int) -> *mut StreamDecompressor {
    to_heap(|| StreamDecompressor::new(format(f)))
}
#[inline(never)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn zmash_stream_decompressor_free(d: *mut StreamDecompressor) {
    if !d.is_null() {
        drop(unsafe { Box::from_raw(d) });
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn zmash_stream_decompressor_reset(
    d: *mut StreamDecompressor,
    f: c_int,
    dictionary: *const c_void,
    size: usize,
) {
    unsafe { (*d).reset_with_dictionary(format(f), bytes(dictionary, size).unwrap_or_default()) }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn zmash_stream_decompress(
    d: *mut StreamDecompressor,
    input: *const c_void,
    in_size: usize,
    out: *mut c_void,
    out_size: usize,
    in_used: *mut usize,
    out_used: *mut usize,
) -> c_int {
    unsafe { stream_decompress(d, input, in_size, out, out_size, in_used, out_used) }
}
#[inline(never)]
unsafe extern "C" fn stream_decompress(
    d: *mut StreamDecompressor,
    input: *const c_void,
    in_size: usize,
    out: *mut c_void,
    out_size: usize,
    in_used: *mut usize,
    out_used: *mut usize,
) -> c_int {
    unsafe {
        let input = bytes(input, in_size).ok_or(DecompressError::NoMemory);
        let done = input.and_then(|input| (*d).decompress(input, space(out, out_size)));
        let (read, written, result) =
            done.map_or_else(|e| (0, 0, error(e)), |p| (p.read, p.written, p.status as c_int));
        tell(in_used, read);
        tell(out_used, written);
        result
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn zmash_stream_decompress_chunk(
    d: *mut StreamDecompressor,
    input: *mut *const c_void,
    in_size: *mut usize,
    out: *mut *const c_void,
    out_size: *mut usize,
) -> c_int {
    unsafe { chunk(d.cast(), input, in_size, 0, out, out_size, false) }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn zmash_crc32(crc: u32, p: *const c_void, n: usize) -> u32 {
    zmash_rs::crc32(crc, unsafe { bytes(p, n) }.unwrap_or_default())
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn zmash_adler32(adler: u32, p: *const c_void, n: usize) -> u32 {
    zmash_rs::adler32(adler, unsafe { bytes(p, n) }.unwrap_or_default())
}
