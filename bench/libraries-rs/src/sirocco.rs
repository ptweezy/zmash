//! sirocco. Its encoder and decoder work in a buffer of the caller, where the last 32 KB have to stay. With a whole file, that is
//! the file itself. With pieces, this does what its `Writer` and its `Reader` do, but it keeps encoder, decoder and buffer for the
//! next stream, which those can't.
use crate::{sl, slm, FAIL};
use sirocco::deflate::{Encoder, Flush, Level};
use sirocco::{inflate::Decoder, Format};

/// For pieces: what its `Writer` and `Reader` have, and what its documentation recommends
const BUFFER: usize = 256 << 10;

pub struct Compressor {
    encoder: Encoder,
    buffer: Vec<u8>, // empty until there are pieces
}
pub struct Decompressor {
    decoder: Decoder,
    buffer: Vec<u8>,
}

fn format(fmt: i32) -> Format {
    [Format::Deflate, Format::Zlib, Format::Gzip][fmt as usize]
}
fn encoder(level: i32, fmt: i32) -> Encoder {
    Encoder::new(format(fmt), Level::new(level as u8))
}

#[no_mangle]
pub extern "C" fn si_c_new(level: i32, fmt: i32) -> Box<Compressor> {
    Box::new(Compressor { encoder: encoder(level, fmt), buffer: Vec::new() })
}
#[no_mangle]
pub extern "C" fn si_c_free(_: Box<Compressor>) {}

fn compress(encoder: &mut Encoder, data: &[u8], out: &mut [u8]) -> usize {
    let p = encoder.compress(data, out, Flush::Finish);
    let size = if p.done { p.output.len() } else { FAIL };
    if size == FAIL {
        encoder.reset();
    }
    size
}
#[no_mangle]
pub unsafe extern "C" fn si_c_run(c: &mut Compressor, i: *const u8, n: usize, o: *mut u8, cap: usize) -> usize {
    compress(&mut c.encoder, sl(i, n), slm(o, cap))
}
#[no_mangle]
pub unsafe extern "C" fn si_c_once(level: i32, fmt: i32, i: *const u8, n: usize, o: *mut u8, cap: usize) -> usize {
    compress(&mut encoder(level, fmt), sl(i, n), slm(o, cap))
}

/// The room for the output: all of it, or what is left of the current piece
struct Room<'a> {
    out: &'a mut [u8],
    at: usize,
    piece: usize,
}
impl Room<'_> {
    fn left(&mut self) -> &mut [u8] {
        let end = if self.piece == 0 { usize::MAX } else { self.at / self.piece * self.piece + self.piece };
        let end = end.min(self.out.len());
        &mut self.out[self.at..end]
    }
    /// Compresses what is new in the buffer. Returns false if there isn't enough room.
    fn run(&mut self, encoder: &mut Encoder, buffer: &[u8], flush: Flush) -> bool {
        loop {
            let left = self.left();
            let none = left.is_empty();
            let p = encoder.compress(buffer, left, flush);
            let more = p.full;
            self.at += p.output.len();
            if !more || none {
                return !more;
            }
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn si_cs_run(
    c: &mut Compressor,
    i: *const u8,
    n: usize,
    ic: usize,
    o: *mut u8,
    cap: usize,
    oc: usize,
) -> usize {
    let Compressor { encoder, buffer } = c;
    buffer.resize(BUFFER, 0);
    let (mut room, mut filled) = (Room { out: slm(o, cap), at: 0, piece: oc }, 0);
    let mut all = || {
        for mut piece in sl(i, n).chunks(ic) {
            while !piece.is_empty() {
                if filled == BUFFER {
                    if !room.run(encoder, buffer, Flush::None) {
                        return false;
                    }
                    filled -= encoder.make_room(buffer);
                }
                let (now, later) = piece.split_at(piece.len().min(BUFFER - filled));
                buffer[filled..][..now.len()].copy_from_slice(now);
                filled += now.len();
                piece = later;
            }
            if oc == 0 && !room.run(encoder, &buffer[..filled], Flush::Sync) {
                return false;
            }
        }
        room.run(encoder, &buffer[..filled], Flush::Finish)
    };
    if all() {
        room.at
    } else {
        encoder.reset();
        FAIL
    }
}

#[no_mangle]
pub extern "C" fn si_d_new(fmt: i32) -> Box<Decompressor> {
    Box::new(Decompressor { decoder: Decoder::new(format(fmt)), buffer: Vec::new() })
}
#[no_mangle]
pub extern "C" fn si_d_free(_: Box<Decompressor>) {}

fn decompress(decoder: &mut Decoder, data: &[u8], out: &mut [u8]) -> usize {
    let size = match decoder.decompress(data, out, true) {
        Ok(p) if p.done => p.output.len(),
        _ => FAIL,
    };
    if size == FAIL {
        decoder.reset();
    }
    size
}
#[no_mangle]
pub unsafe extern "C" fn si_d_run(d: &mut Decompressor, i: *const u8, n: usize, o: *mut u8, outlen: usize) -> usize {
    decompress(&mut d.decoder, sl(i, n), slm(o, outlen))
}
#[no_mangle]
pub unsafe extern "C" fn si_d_once(fmt: i32, i: *const u8, n: usize, o: *mut u8, outlen: usize) -> usize {
    decompress(&mut Decoder::new(format(fmt)), sl(i, n), slm(o, outlen))
}
#[no_mangle]
pub unsafe extern "C" fn si_ds_run(
    d: &mut Decompressor,
    i: *const u8,
    n: usize,
    ic: usize,
    o: *mut u8,
    outlen: usize,
    oc: usize,
) -> usize {
    let Decompressor { decoder, buffer } = d;
    buffer.resize(BUFFER, 0);
    let mut room = Room { out: slm(o, outlen), at: 0, piece: oc };
    let mut full = false;
    decoder.reset();
    // An empty piece is the end of the input.
    for mut piece in sl(i, n).chunks(ic).chain([&[][..]]) {
        let end = piece.is_empty();
        loop {
            if full {
                decoder.make_room(buffer);
            }
            let Ok(p) = decoder.decompress(piece, buffer, end) else { return FAIL };
            let mut output = p.output;
            while !output.is_empty() {
                let left = room.left();
                let (now, later) = output.split_at(output.len().min(left.len()));
                if now.is_empty() {
                    return FAIL;
                }
                left[..now.len()].copy_from_slice(now);
                room.at += now.len();
                output = later;
            }
            if p.done {
                return room.at;
            }
            piece = &piece[p.consumed..];
            full = p.full;
            if !full {
                break;
            }
        }
    }
    FAIL
}
