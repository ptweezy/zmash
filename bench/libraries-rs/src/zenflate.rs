//! zenflate. Its levels are "efforts" from 0 to 200. It has no compressor for input in pieces.
use crate::{sl, slm, FAIL};
use std::convert::Infallible;
use zenflate::{
    CompressionLevel, Compressor, Decompressor, InputSource, StreamDecompressor, Unstoppable, DEFAULT_CAPACITY,
};

pub struct Packer {
    compressor: Compressor,
    fmt: i32,
}
pub struct Unpacker {
    decompressor: Decompressor,
    stream: Option<StreamDecompressor<Pieces>>, // when there is one
    fmt: i32,
}

#[no_mangle]
pub extern "C" fn ze_c_new(level: i32, fmt: i32) -> Box<Packer> {
    Box::new(Packer { compressor: Compressor::new(CompressionLevel::new(level as u32)), fmt })
}
#[no_mangle]
pub extern "C" fn ze_c_free(_: Box<Packer>) {}

fn compress(c: &mut Compressor, fmt: i32, data: &[u8], out: &mut [u8]) -> usize {
    match fmt {
        0 => c.deflate_compress(data, out, Unstoppable),
        1 => c.zlib_compress(data, out, Unstoppable),
        _ => c.gzip_compress(data, out, Unstoppable),
    }
    .unwrap_or(FAIL)
}
#[no_mangle]
pub unsafe extern "C" fn ze_c_run(c: &mut Packer, i: *const u8, n: usize, o: *mut u8, cap: usize) -> usize {
    compress(&mut c.compressor, c.fmt, sl(i, n), slm(o, cap))
}
#[no_mangle]
pub unsafe extern "C" fn ze_c_once(level: i32, fmt: i32, i: *const u8, n: usize, o: *mut u8, cap: usize) -> usize {
    compress(&mut Compressor::new(CompressionLevel::new(level as u32)), fmt, sl(i, n), slm(o, cap))
}

#[no_mangle]
pub extern "C" fn ze_d_new(fmt: i32) -> Box<Unpacker> {
    Box::new(Unpacker { decompressor: Decompressor::new(), stream: None, fmt })
}
#[no_mangle]
pub extern "C" fn ze_d_free(_: Box<Unpacker>) {}

fn decompress(d: &mut Decompressor, fmt: i32, data: &[u8], out: &mut [u8]) -> usize {
    let done = match fmt {
        0 => d.deflate_decompress(data, out, Unstoppable),
        1 => d.zlib_decompress(data, out, Unstoppable),
        _ => d.gzip_decompress(data, out, Unstoppable),
    };
    done.map_or(FAIL, |d| d.output_written)
}
#[no_mangle]
pub unsafe extern "C" fn ze_d_run(d: &mut Unpacker, i: *const u8, n: usize, o: *mut u8, outlen: usize) -> usize {
    decompress(&mut d.decompressor, d.fmt, sl(i, n), slm(o, outlen))
}
#[no_mangle]
pub unsafe extern "C" fn ze_d_once(fmt: i32, i: *const u8, n: usize, o: *mut u8, outlen: usize) -> usize {
    decompress(&mut Decompressor::new(), fmt, sl(i, n), slm(o, outlen))
}

/// The input, of which the decompressor sees one piece after the other
pub struct Pieces {
    at: *const u8,
    here: usize, // the bytes that are left of this piece
    left: usize, // and of all
    size: usize,
}
impl InputSource for Pieces {
    type Error = Infallible;
    fn fill_buf(&mut self) -> Result<&[u8], Infallible> {
        if self.here == 0 {
            self.here = self.left.min(self.size);
        }
        Ok(unsafe { sl(self.at, self.here) })
    }
    fn consume(&mut self, n: usize) {
        assert!(n <= self.here);
        self.at = unsafe { self.at.add(n) };
        self.here -= n;
        self.left -= n;
    }
}
#[no_mangle]
pub unsafe extern "C" fn ze_ds_run(
    d: &mut Unpacker,
    i: *const u8,
    n: usize,
    ic: usize,
    o: *mut u8,
    outlen: usize,
    oc: usize,
) -> usize {
    let input = Pieces { at: i, here: 0, left: n, size: ic };
    let s = match &mut d.stream {
        Some(s) => {
            s.reset(input);
            s
        }
        none => none.insert(match d.fmt {
            0 => StreamDecompressor::deflate(input, DEFAULT_CAPACITY),
            1 => StreamDecompressor::zlib(input, DEFAULT_CAPACITY),
            _ => StreamDecompressor::gzip(input, DEFAULT_CAPACITY),
        }),
    };
    let (out, mut at) = (slm(o, outlen), 0);
    while !s.is_done() {
        let Ok(mut output) = s.fill() else { return FAIL };
        let all = output.len();
        while !output.is_empty() {
            let n = output.len().min((at / oc * oc + oc).min(outlen) - at);
            if n == 0 {
                return FAIL;
            }
            out[at..at + n].copy_from_slice(&output[..n]);
            at += n;
            output = &output[n..];
        }
        s.advance(all);
    }
    at
}

#[no_mangle]
pub unsafe extern "C" fn ze_crc32(crc: u32, p: *const u8, n: usize) -> u32 {
    zenflate::crc32(crc, sl(p, n))
}
#[no_mangle]
pub unsafe extern "C" fn ze_adler32(adler: u32, p: *const u8, n: usize) -> u32 {
    zenflate::adler32(adler, sl(p, n))
}
