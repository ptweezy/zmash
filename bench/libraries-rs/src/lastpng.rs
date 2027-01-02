//! lastpng-deflate, the compressor of a PNG library. It only writes zlib streams. For raw DEFLATE, this leaves out the 2 bytes
//! before the data and the checksum behind it. The time for the checksum stays in the result: 2% at level 1 on a Zen 5, and less
//! at the others. In zlib's format (-f zlib), all libraries have to compute one. This one can't flush, so there are no messages,
//! and it has no context that can be used again.
use crate::{sl, slm, FAIL};
use lastpng_deflate::{Compressor, Level, Options};
use std::io::{self, Write};

fn level(n: i32) -> Level {
    [Level::Ultrafast, Level::Fast, Level::Balance, Level::High, Level::Extra, Level::MaxEffort][n as usize - 1]
}

/// The caller's room for the output, in pieces, and how many bytes of the stream are left out before it
struct Room<'a> {
    out: &'a mut [u8],
    at: usize,
    piece: usize,
    skip: usize,
}
impl Write for Room<'_> {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        let skip = self.skip.min(data.len());
        self.skip -= skip;
        let end = (self.at / self.piece + 1).saturating_mul(self.piece).min(self.out.len());
        let n = (data.len() - skip).min(end - self.at);
        self.out[self.at..self.at + n].copy_from_slice(&data[skip..skip + n]);
        self.at += n;
        Ok(skip + n)
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[no_mangle]
pub unsafe extern "C" fn lp_cs_run(
    l: i32,
    fmt: i32,
    i: *const u8,
    n: usize,
    ic: usize,
    o: *mut u8,
    cap: usize,
    oc: usize,
) -> usize {
    let (head, foot) = if fmt == 0 { (2, 4) } else { (0, 0) };
    let room = Room { out: slm(o, cap), at: 0, piece: oc, skip: head };
    let mut c = Compressor::new(room, level(l), Options::default());
    for piece in sl(i, n).chunks(ic) {
        if c.write(piece).is_err() {
            return FAIL;
        }
    }
    c.finish().map_or(FAIL, |room| room.at - foot)
}
#[no_mangle]
pub unsafe extern "C" fn lp_c_run(l: i32, fmt: i32, i: *const u8, n: usize, o: *mut u8, cap: usize) -> usize {
    // Not with its function for data in one piece, because that makes a Vec, which would have to be copied
    lp_cs_run(l, fmt, i, n, n.max(1), o, cap, usize::MAX)
}
