//! ferroflate. Its compressor appends to a `Vec`, which this copies into the caller's buffer.
use crate::{sl, slm, FAIL};
use ferroflate::{gunzip_into, gzip, inflate, undeflate_into, unzlib_into, Deflater, Encoder, Flush};

pub struct Packer {
    deflater: Deflater,
    encoder: Option<Encoder>, // when there are pieces
    out: Vec<u8>,
    level: u8,
    fmt: i32,
}

#[no_mangle]
pub extern "C" fn fe_c_new(level: i32, fmt: i32) -> Box<Packer> {
    Box::new(Packer { deflater: Deflater::new(), encoder: None, out: Vec::new(), level: level as u8, fmt })
}
#[no_mangle]
pub extern "C" fn fe_c_free(_: Box<Packer>) {}

#[no_mangle]
pub unsafe extern "C" fn fe_c_run(c: &mut Packer, i: *const u8, n: usize, o: *mut u8, cap: usize) -> usize {
    let (data, out) = (sl(i, n), &mut c.out);
    out.clear();
    match c.fmt {
        0 => c.deflater.deflate(data, c.level, out),
        1 => c.deflater.zlib(data, c.level, out),
        _ => c.deflater.gzip(data, c.level, out),
    }
    copy(out, slm(o, cap))
}
fn copy(from: &[u8], to: &mut [u8]) -> usize {
    to.get_mut(..from.len()).map_or(FAIL, |to| {
        to.copy_from_slice(from);
        from.len()
    })
}
#[no_mangle]
pub unsafe extern "C" fn fe_c_once(level: i32, fmt: i32, i: *const u8, n: usize, o: *mut u8, cap: usize) -> usize {
    let f = [ferroflate::deflate, ferroflate::zlib, ferroflate::gzip][fmt as usize];
    copy(&f(sl(i, n), level as u8), slm(o, cap))
}

/// Where the piece ends that the byte at `at` is in. With pieces of 0 bytes, there is only one.
fn end(at: usize, piece: usize, all: usize) -> usize {
    at.checked_div(piece).map_or(all, |k| all.min((k + 1).saturating_mul(piece)))
}

#[no_mangle]
pub unsafe extern "C" fn fe_cs_run(
    c: &mut Packer,
    i: *const u8,
    n: usize,
    ic: usize,
    o: *mut u8,
    cap: usize,
    oc: usize,
) -> usize {
    let encoder = match &mut c.encoder {
        Some(e) => {
            e.reset();
            e
        }
        none => none.insert(if c.fmt == 2 { Encoder::gzip(c.level) } else { Encoder::new(c.fmt == 1, c.level) }),
    };
    let (out, mut at) = (slm(o, cap), 0);
    let mut send = |mut piece: &[u8], flush| loop {
        let room = &mut out[at..end(at, oc, cap)];
        if room.is_empty() {
            return false;
        }
        let p = encoder.compress(piece, room, flush);
        at += p.written;
        piece = &piece[p.consumed..];
        if p.done || flush != Flush::Finish && piece.is_empty() && !encoder.has_pending_output() {
            return true;
        }
    };
    let flush = if oc == 0 { Flush::Sync } else { Flush::None };
    if sl(i, n).chunks(ic).all(|piece| send(piece, flush)) && send(&[], Flush::Finish) {
        at
    } else {
        FAIL
    }
}

pub enum Unpacker {
    Plain(inflate::Inflater, bool), // whether it's in zlib's format
    Gzip(gzip::Decoder),
}
impl Unpacker {
    fn reset(&mut self) {
        match self {
            Unpacker::Plain(d, zlib) => d.reset(*zlib),
            Unpacker::Gzip(d) => d.reset(),
        }
    }
    /// Whether that was the end, and how many bytes have been read and written since the start
    fn step(&mut self, data: &[u8], out: &mut [u8]) -> Option<(bool, usize, usize)> {
        let (done, read, written) = match self {
            Unpacker::Plain(d, _) => (d.decompress(data, out), d.total_in(), d.total_out()),
            Unpacker::Gzip(d) => (d.decompress(data, out), d.total_in(), d.total_out()),
        };
        Some((done.ok()?, read as usize, written as usize))
    }
}

#[no_mangle]
pub extern "C" fn fe_d_new(fmt: i32) -> Box<Unpacker> {
    Box::new(match fmt {
        2 => Unpacker::Gzip(gzip::Decoder::new()),
        _ => Unpacker::Plain(inflate::Inflater::new(fmt == 1), fmt == 1),
    })
}
#[no_mangle]
pub extern "C" fn fe_d_free(_: Box<Unpacker>) {}

#[no_mangle]
pub unsafe extern "C" fn fe_d_run(d: &mut Unpacker, i: *const u8, n: usize, o: *mut u8, outlen: usize) -> usize {
    d.reset();
    match d.step(sl(i, n), slm(o, outlen)) {
        Some((true, _, written)) => written,
        _ => FAIL,
    }
}
#[no_mangle]
pub unsafe extern "C" fn fe_d_once(fmt: i32, i: *const u8, n: usize, o: *mut u8, outlen: usize) -> usize {
    [undeflate_into, unzlib_into, gunzip_into][fmt as usize](sl(i, n), slm(o, outlen)).unwrap_or(FAIL)
}
#[no_mangle]
pub unsafe extern "C" fn fe_ds_run(
    d: &mut Unpacker,
    i: *const u8,
    n: usize,
    ic: usize,
    o: *mut u8,
    outlen: usize,
    oc: usize,
) -> usize {
    let (data, out) = (sl(i, n), slm(o, outlen));
    let (mut read, mut written) = (0, 0);
    d.reset();
    loop {
        match d.step(&data[read..end(read, ic, n)], &mut out[written..end(written, oc, outlen)]) {
            Some((true, _, written)) => return written,
            Some((_, r, w)) if (r, w) != (read, written) => (read, written) = (r, w),
            _ => return FAIL,
        }
    }
}
