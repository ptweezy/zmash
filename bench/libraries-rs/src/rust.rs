//! The libraries that build_libraries.sh builds together as "rust"
use crate::{sl, slm, FAIL};
use core::ffi::c_void;

// ---- miniz_oxide ----
use miniz_oxide::deflate::core::{compress, create_comp_flags_from_zip_params, CompressorOxide, TDEFLFlush, TDEFLStatus};
use miniz_oxide::inflate::core::{decompress, inflate_flags as fl, DecompressorOxide};
use miniz_oxide::inflate::{stream as istream, TINFLStatus};
use miniz_oxide::{DataFormat, MZFlush, MZStatus};
#[no_mangle]
pub extern "C" fn mzo_c_new(level: i32, fmt: i32) -> *mut c_void {
    let flags = create_comp_flags_from_zip_params(level, if fmt == 0 { -15 } else { 15 }, 0);
    Box::into_raw(Box::new(CompressorOxide::new(flags))) as *mut c_void
}
#[no_mangle]
pub unsafe extern "C" fn mzo_c_free(c: *mut c_void) { drop(Box::from_raw(c as *mut CompressorOxide)); }
#[no_mangle]
pub unsafe extern "C" fn mzo_c_run(c: *mut c_void, i: *const u8, n: usize, o: *mut u8, cap: usize) -> usize {
    let c = &mut *(c as *mut CompressorOxide);
    c.reset();
    let (st, _, w) = compress(c, sl(i, n), slm(o, cap), TDEFLFlush::Finish);
    if st == TDEFLStatus::Done { w } else { FAIL }
}
#[no_mangle]
pub unsafe extern "C" fn mzo_cs_run(c: *mut c_void, i: *const u8, n: usize, ic: usize, o: *mut u8, cap: usize, oc: usize) -> usize {
    let c = &mut *(c as *mut CompressorOxide);
    c.reset();
    let (inp, out) = (sl(i, n), slm(o, cap));
    let (mut ip, mut op) = (0usize, 0usize);
    if oc == 0 { // messages, and then the end of the stream
        for (m, flush) in inp.chunks(ic).map(|m| (m, MZFlush::Sync)).chain([(&inp[n..], MZFlush::Finish)]) {
            let r = miniz_oxide::deflate::stream::deflate(c, m, &mut out[op..], flush);
            op += r.bytes_written;
            match r.status { Ok(MZStatus::StreamEnd) => return op, Ok(_) if r.bytes_consumed == m.len() => {} _ => return FAIL }
        }
        return FAIL;
    }
    loop {
        let ie = (ip / ic * ic + ic).min(n);
        let oe = (op / oc * oc + oc).min(cap);
        let fin = ie == n;
        let r = miniz_oxide::deflate::stream::deflate(c, &inp[ip..ie], &mut out[op..oe], if fin { MZFlush::Finish } else { MZFlush::None });
        ip += r.bytes_consumed;
        op += r.bytes_written;
        match r.status { Ok(MZStatus::StreamEnd) => return op, Ok(_) | Err(miniz_oxide::MZError::Buf) => {} _ => return FAIL }
    }
}
#[no_mangle]
pub unsafe extern "C" fn mzo_c_once(level: i32, fmt: i32, i: *const u8, n: usize, o: *mut u8, cap: usize) -> usize {
    let mut c = CompressorOxide::new(create_comp_flags_from_zip_params(level, if fmt == 0 { -15 } else { 15 }, 0));
    let (st, _, w) = compress(&mut c, sl(i, n), slm(o, cap), TDEFLFlush::Finish);
    if st == TDEFLStatus::Done { w } else { FAIL }
}
type MzD = (DecompressorOxide, Option<Box<istream::InflateState>>); // the second one is for streams, when there is one
#[no_mangle]
pub extern "C" fn mzo_d_new() -> *mut c_void { Box::into_raw(Box::new((DecompressorOxide::new(), None)) as Box<MzD>) as *mut c_void }
#[no_mangle]
pub unsafe extern "C" fn mzo_d_free(d: *mut c_void) { drop(Box::from_raw(d as *mut MzD)); }
#[no_mangle]
pub unsafe extern "C" fn mzo_d_run(d: *mut c_void, fmt: i32, i: *const u8, n: usize, o: *mut u8, outlen: usize) -> usize {
    let d = &mut (*(d as *mut MzD)).0;
    d.init();
    let f = fl::TINFL_FLAG_USING_NON_WRAPPING_OUTPUT_BUF | if fmt == 1 { fl::TINFL_FLAG_PARSE_ZLIB_HEADER } else { 0 };
    let (st, _, w) = decompress(d, sl(i, n), slm(o, outlen), 0, f);
    if st == TINFLStatus::Done { w } else { FAIL }
}
#[no_mangle]
pub unsafe extern "C" fn mzo_d_once(fmt: i32, i: *const u8, n: usize, o: *mut u8, outlen: usize) -> usize {
    miniz_oxide::inflate::decompress_slice_iter_to_slice(slm(o, outlen), std::iter::once(sl(i, n)), fmt == 1, false).unwrap_or(FAIL)
}
#[no_mangle]
pub unsafe extern "C" fn mzo_ds_run(d: *mut c_void, fmt: i32, i: *const u8, n: usize, ic: usize, o: *mut u8, outlen: usize, oc: usize) -> usize {
    let s = (*(d as *mut MzD)).1.get_or_insert_with(|| istream::InflateState::new_boxed(DataFormat::Raw));
    s.reset(if fmt == 1 { DataFormat::Zlib } else { DataFormat::Raw });
    let (inp, out) = (sl(i, n), slm(o, outlen));
    let (mut ip, mut op) = (0usize, 0usize);
    loop {
        let ie = (ip / ic * ic + ic).min(n);
        let oe = (op / oc * oc + oc).min(outlen);
        let r = istream::inflate(s, &inp[ip..ie], &mut out[op..oe], MZFlush::None);
        ip += r.bytes_consumed;
        op += r.bytes_written;
        match r.status { Ok(MZStatus::StreamEnd) => return op, Ok(_) => {} Err(_) => return FAIL }
    }
}

// ---- fdeflate ----
#[no_mangle]
pub unsafe extern "C" fn fd_c_run(level: i32, fmt: i32, i: *const u8, n: usize, o: *mut u8, cap: usize) -> usize {
    let mut out = slm(o, cap);
    let r = (|| -> std::io::Result<usize> {
        let mut c = fdeflate::Compressor::new(&mut out, level as u8, fmt == 1)?;
        c.write_data(sl(i, n))?;
        Ok(c.finish()?.len())
    })();
    match r { Ok(left) => cap - left, Err(_) => FAIL }
}
#[no_mangle]
pub unsafe extern "C" fn fd_d_run(i: *const u8, n: usize, o: *mut u8, outlen: usize) -> usize {
    let mut d = fdeflate::Decompressor::new();
    let (inp, out) = (sl(i, n), slm(o, outlen));
    let (mut ip, mut op) = (0, 0);
    while !d.is_done() {
        match d.read(&inp[ip..], out, op) { Ok((a, b)) => { ip += a; op += b; if a == 0 && b == 0 { return FAIL } } Err(_) => return FAIL }
    }
    op
}

// ---- zune-inflate ---- (returns a Vec, so its result is copied out)
#[no_mangle]
pub unsafe extern "C" fn zu_d_run(fmt: i32, i: *const u8, n: usize, o: *mut u8, outlen: usize) -> usize {
    let opt = zune_inflate::DeflateOptions::default().set_size_hint(outlen + 512).set_limit(usize::MAX / 4);
    let mut d = zune_inflate::DeflateDecoder::new_with_options(sl(i, n), opt);
    let r = match fmt { 0 => d.decode_deflate(), 1 => d.decode_zlib(), _ => d.decode_gzip() };
    match r { Ok(v) if v.len() <= outlen => { slm(o, v.len()).copy_from_slice(&v); v.len() } _ => FAIL }
}

// ---- checksum crates ----
#[no_mangle]
pub unsafe extern "C" fn rs_crc32fast(c: u32, p: *const u8, n: usize) -> u32 { let mut h = crc32fast::Hasher::new_with_initial(c); h.update(sl(p, n)); h.finalize() }
#[no_mangle]
pub unsafe extern "C" fn rs_crcfast(_c: u32, p: *const u8, n: usize) -> u32 { crc_fast::crc32_iso_hdlc(sl(p, n)) }
#[no_mangle]
pub unsafe extern "C" fn rs_simdadler(a: u32, p: *const u8, n: usize) -> u32 { let mut h = simd_adler32::Adler32::from_checksum(a); h.write(sl(p, n)); h.finish() }
