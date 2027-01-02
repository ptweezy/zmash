//! zflate. It takes whole buffers and has nothing for data in pieces, as libdeflate, which it comes from.
use crate::{sl, slm, FAIL};
use zflate::{CompressionLevel, Compressor, Decompressor};

pub struct Packer {
    compressor: Compressor,
    fmt: i32,
}
pub struct Unpacker {
    decompressor: Decompressor,
    fmt: i32,
}

fn compressor(level: i32) -> Compressor {
    Compressor::new(CompressionLevel::new(level as u8).unwrap())
}

#[no_mangle]
pub extern "C" fn zf_c_new(level: i32, fmt: i32) -> Box<Packer> {
    Box::new(Packer { compressor: compressor(level), fmt })
}
#[no_mangle]
pub extern "C" fn zf_c_free(_: Box<Packer>) {}

fn compress(c: &mut Compressor, fmt: i32, data: &[u8], out: &mut [u8]) -> usize {
    match fmt {
        0 => c.deflate_compress(data, out),
        1 => c.zlib_compress(data, out),
        _ => c.gzip_compress(data, out),
    }
    .unwrap_or(FAIL)
}
#[no_mangle]
pub unsafe extern "C" fn zf_c_run(c: &mut Packer, i: *const u8, n: usize, o: *mut u8, cap: usize) -> usize {
    compress(&mut c.compressor, c.fmt, sl(i, n), slm(o, cap))
}
#[no_mangle]
pub unsafe extern "C" fn zf_c_once(level: i32, fmt: i32, i: *const u8, n: usize, o: *mut u8, cap: usize) -> usize {
    compress(&mut compressor(level), fmt, sl(i, n), slm(o, cap))
}

#[no_mangle]
pub extern "C" fn zf_d_new(fmt: i32) -> Box<Unpacker> {
    Box::new(Unpacker { decompressor: Decompressor::new(), fmt })
}
#[no_mangle]
pub extern "C" fn zf_d_free(_: Box<Unpacker>) {}

fn decompress(d: &mut Decompressor, fmt: i32, data: &[u8], out: &mut [u8]) -> usize {
    match fmt {
        0 => d.deflate_decompress(data, out),
        1 => d.zlib_decompress(data, out),
        _ => d.gzip_decompress(data, out),
    }
    .unwrap_or(FAIL)
}
#[no_mangle]
pub unsafe extern "C" fn zf_d_run(d: &mut Unpacker, i: *const u8, n: usize, o: *mut u8, outlen: usize) -> usize {
    decompress(&mut d.decompressor, d.fmt, sl(i, n), slm(o, outlen))
}
#[no_mangle]
pub unsafe extern "C" fn zf_d_once(fmt: i32, i: *const u8, n: usize, o: *mut u8, outlen: usize) -> usize {
    decompress(&mut Decompressor::new(), fmt, sl(i, n), slm(o, outlen))
}

#[no_mangle]
pub unsafe extern "C" fn zf_crc32(crc: u32, p: *const u8, n: usize) -> u32 {
    zflate::crc32(crc, sl(p, n))
}
#[no_mangle]
pub unsafe extern "C" fn zf_adler32(adler: u32, p: *const u8, n: usize) -> u32 {
    zflate::adler32(adler, sl(p, n))
}
