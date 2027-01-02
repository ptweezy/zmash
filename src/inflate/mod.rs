//! Decompression: the formats around the compressed data, and the blocks in it
//!
//! The decoder can stop wherever the input or the room for the output ends, and go on from there later: in front of a
//! stream's header, a block's header, a symbol or the trailer, or inside of a stored block. [`Place`] is what it has to
//! remember then, together with the tables. Decompression in one go ([`Decompressor`]) and in pieces
//! ([`StreamDecompressor`]) use the same code. The first one only has everything in view, so that the end of the input or of
//! the output is an error instead of a reason to wait.
use crate::checksum::{adler32, crc32};
use crate::common::*;
use crate::cpu::hidden;
pub(crate) use crate::deflate::{Buffers, EngineParts};
use crate::mem::{Own, Reused, own};
use crate::{Format, Progress, Status};
use DecompressError::{BadData, NoMemory, NoSpace, Truncated};
use core::mem::{offset_of, replace};
use input::{Input, PAD, Rest, padded};
use lanes::Parallel;
use single::Output;
use tables::STATIC;

/// `lanes_fn! { fn name(...) { ... } }` defines a function for the CPUs that the lanes work on. In front of its parameters, it
/// has another one: `cpu` of the loop.
#[cfg(all(target_arch = "x86_64", target_feature = "sse2"))]
macro_rules! lanes_fn {
    ($($f:tt)*) => { simd_fn! { Avx2 = "avx2,bmi1,bmi2,lzcnt,popcnt"; $($f)* } };
}
#[cfg(all(target_arch = "aarch64", target_endian = "little", target_feature = "neon"))]
macro_rules! lanes_fn {
    ($($f:tt)*) => { simd_fn! { Neon = "neon"; $($f)* } };
}
#[cfg(not(any(
    all(target_arch = "x86_64", target_feature = "sse2"),
    all(target_arch = "aarch64", target_endian = "little", target_feature = "neon")
)))]
macro_rules! lanes_fn {
    ($(#[$m:meta])* $v:vis fn $name:ident($($a:ident: $t:ty),* $(,)?) $(-> $r:ty)? $body:block) => {
        $(#[$m])*
        $v fn $name(_: crate::inflate::lanes_plain::AnyCpu, $($a: $t),*) $(-> $r)? $body
    };
}

/// The functions in `features! { ... }` can only be called by others that need the same features of the CPU, such as those of `lanes_fn!`.
#[cfg(any(
    all(target_arch = "x86_64", target_feature = "sse2"),
    all(target_arch = "aarch64", target_endian = "little", target_feature = "neon")
))]
macro_rules! features {
    ($($f:item)*) => {$(
        #[cfg_attr(target_arch = "x86_64", target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt"))]
        #[cfg_attr(target_arch = "aarch64", target_feature(enable = "neon"))]
        $f
    )*};
}

#[cfg(any(
    all(target_arch = "x86_64", target_feature = "sse2"),
    all(target_arch = "aarch64", target_endian = "little", target_feature = "neon")
))]
mod copy;
mod header;
mod input;
mod joint;
mod lanes;
#[cfg(not(all(target_arch = "x86_64", target_feature = "sse2")))]
mod lanes_plain;
#[cfg(all(target_arch = "x86_64", target_feature = "sse2"))]
#[allow(unsafe_code)] // the loop in assembly
mod lanes_x86;
mod narrow;
#[cfg(feature = "std")]
mod reader;
mod replay;
mod scan;
mod single;
mod step_bits;
mod store;
mod stream;
mod tables;
#[cfg(test)]
mod tests;

#[cfg(feature = "std")]
pub use reader::DecompressReader;
pub use stream::StreamDecompressor;

pub(crate) use lanes::{Lanes, Less};
pub(crate) use tables::{Large, Small};

/// Why decompression failed
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DecompressError {
    /// The input is invalid, its checksum is wrong, or it needs a preset dictionary that it didn't get.
    BadData,
    /// The input ends before the stream does. This is also what comes out if the last few bits are already wrong, or a header or
    /// trailer that isn't complete: more input would show that.
    Truncated,
    /// The output buffer is too small.
    NoSpace,
    /// There isn't enough memory. A [`Decompressor`] and a [`StreamDecompressor`] get what they need when they first need it.
    NoMemory,
}

impl core::fmt::Display for DecompressError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            DecompressError::BadData => "the compressed data is invalid",
            DecompressError::Truncated => "the compressed data ends too early",
            DecompressError::NoSpace => "the output buffer is too small",
            DecompressError::NoMemory => "there isn't enough memory",
        })
    }
}
impl core::error::Error for DecompressError {}

#[cfg(feature = "std")]
impl From<DecompressError> for std::io::Error {
    fn from(e: DecompressError) -> std::io::Error {
        use std::io::ErrorKind::*;
        let kind = match e {
            DecompressError::BadData => InvalidData,
            DecompressError::Truncated => UnexpectedEof,
            DecompressError::NoSpace => WriteZero,
            DecompressError::NoMemory => return OutOfMemory.into(), // with no more memory for this
        };
        std::io::Error::new(kind, e)
    }
}

/// What [`Decompressor::decompress`] has done
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Decompressed {
    /// Bytes of the input that belong to the stream. There can be more behind it.
    pub read: usize,
    /// Bytes of output
    pub written: usize,
}

/// Decompresses any number of buffers.
///
/// A new one is small and costs next to nothing. It gets its memory when it first needs it, and keeps it for the next buffers: up to 22 KB
/// for inputs below 1 KB, and up to 0.4 MB for others (0.5 MB on Apple's systems). When it is gone, that memory waits for the next one,
/// until [`free_unused_memory`](crate::free_unused_memory) gives it back.
#[derive(Default)]
#[repr(C)]
pub struct Decompressor {
    /// For the end of the input, and for small outputs: there, it doesn't matter if a copy goes past the end, and the lanes need an output of
    /// a certain size.
    buffers: Buffers,
    engine: Engine,
}
/// The end of the input that is copied: a block's header that isn't complete has up to 287 bytes, and nothing else that has to be there as
/// a whole is longer.
const TAIL: usize = 1024;
/// Outputs of up to so many bytes are made in the smaller buffer: at the very end of the caller's, each symbol takes much longer. On 64-bit
/// ARM, where the loop doesn't go on up to that end (see `STAYS` in single.rs), those of 4 KB are, too.
const SMALL_OUTPUT: usize = if cfg!(target_arch = "aarch64") { stream::SMALL } else { WITHOUT_LANES };
/// Up to so many never get lanes.
const WITHOUT_LANES: usize = stream::SMALL - single::ROOM;
/// Whether the other small ones can be worth them
const SMALL_LANES: bool = SMALL_OUTPUT > WITHOUT_LANES && lanes::INPUT_MIN < 8 * SMALL_OUTPUT as u64;
/// So much of that buffer is for the end of the input. Behind the largest small output, the rest has 64 bytes or more: a round of the loop
/// needs [`ROUND`](single::ROUND), and the fast way to copy a match 63.
const END: usize = size_of::<End>() - (SMALL_OUTPUT + 64).saturating_sub(stream::SMALL);

impl Decompressor {
    /// Where the two structs with parts are
    pub(crate) const PARTS: [usize; 2] =
        [offset_of!(Decompressor, buffers), offset_of!(Decompressor, engine) + offset_of!(Engine, parts)];

    /// This doesn't allocate anything yet.
    pub const fn new() -> Decompressor {
        Decompressor { engine: Engine::new(), buffers: Buffers::new() }
    }

    /// Decompresses one stream (for gzip: one member) from the start of `input`. What is in `output` behind the bytes that
    /// it says are written can change, too, and after an error, all of it.
    pub fn decompress(
        &mut self,
        format: Format,
        input: &[u8],
        output: &mut [u8],
    ) -> Result<Decompressed, DecompressError> {
        let (from, to, read, written) = if let Some(([1, sizes @ ..], from)) = input.split_first_chunk::<5>()
            && let written = from.len()
            && let len = written as u64 // If this has more than 16 bits, it can't be what the header says.
            && (u32::from_le_bytes(*sizes) as u64 == len | (len ^ 0xffff) << 16)
                & (format as u32 == 0)
                & (written <= output.len())
        {
            // Nothing but one stored block: many short messages can't get any smaller.
            (from, output, input.len(), written)
        } else {
            let max = output.len();
            let Buffers { few, many } = &mut self.buffers;
            let (tail, small) =
                Reused::get(few).and_then(|few| few.all.split_first_chunk_mut::<END>()).ok_or(NoMemory)?;
            let mut out = if max <= SMALL_OUTPUT {
                let window = if SMALL_LANES && max > WITHOUT_LANES { Some(&mut **many) } else { None };
                Output { to: Some(output), window, ..Output::new(small, 0, max) }
            } else {
                Output { window: Some(many), ..Output::new(output, 0, max) }
            };
            let mut place = Place::new(format);
            // All but the last bytes are decoded where they are, and those from a copy with something behind it.
            let mut read = 0;
            loop {
                no_unrolling();
                let left = part(input, read..);
                let (data, rest) = match padded(tail, 0, left) {
                    Some(copy) => (copy, Rest::Nothing),
                    None => (left, Rest::Short),
                };
                let result = self.engine.run(&mut place, data, rest, &mut out);
                read += (place.pos >> 3) as usize;
                place.pos &= 7;
                if (rest == Rest::Nothing) | (result != Err(Truncated)) {
                    result?;
                    break;
                }
            }
            (&*out.data, out.to.unwrap_or_default(), read, out.at)
        };
        if let (Some(to), Some(from)) = (to.get_mut(..written), from.get(..written)) {
            to.copy_from_slice(from);
        }
        Ok(Decompressed { read, written })
    }
}

/// What comes next in a stream
#[derive(Clone, Copy, PartialEq)]
enum Stage {
    /// Its header, or the optional fields of a gzip header that are left
    Header,
    /// The header of a block, or what is behind the last one
    Block,
    /// The rest of a stored block
    Stored,
    /// The rest of a static block
    Static,
    /// The first symbol of a dynamic block, or of the rest of a long static one: its codes are there, but not its tables.
    Codes,
    /// The rest of such a block
    Symbols,
}

/// Where in a stream the decoder is, and what it has to know there about the part before
struct Place {
    /// The next bit of the input that the decoder gets next
    pos: u64,
    format: Format,
    stage: Stage,
    /// This block is the last one, or the one in front of this place was.
    is_last: bool,
    /// What is still to come of a gzip header, with the bits of its flags, but in this order: the extra field, name, comment, and 32 for the CRC
    fields: u8,
    /// Bytes that are left of a stored block, or of the gzip header's extra field. In front of each field of that, this is 0.
    left: usize,
    /// Whether to decode in lanes
    parallel: Parallel,
    /// The checksum of the output so far. Before that, of the gzip header
    sum: u32,
    /// The size of the output so far, as far as gzip counts it
    size: u32,
    /// These two are only for the output up to here.
    summed: usize,
    /// 2^32 + the Adler-32 of the preset dictionary if there is one in front of the output of a zlib stream, or else 0
    dictionary: u64,
}

impl Place {
    /// In front of a stream
    const fn new(format: Format) -> Place {
        Place {
            pos: 0,
            format,
            stage: Stage::Header,
            is_last: false,
            fields: 0,
            left: 0,
            parallel: Parallel::new(),
            sum: 0,
            size: 0,
            summed: 0,
            dictionary: 0,
        }
    }

    /// Adds all output that is new to the checksum: what is in `data` up to `end`.
    #[inline(never)]
    fn sum_up(&mut self, data: &[u8], end: usize) {
        let new = part(data, self.summed..end);
        self.sum = match self.format {
            Format::Raw => 0,
            Format::Zlib => adler32(self.sum, new),
            Format::Gzip => crc32(self.sum, new),
        };
        self.size = self.size.wrapping_add(new.len() as u32);
        self.summed = end;
    }

    /// Reads the header of a zlib or gzip stream, without its optional fields.
    fn header(&mut self, s: &mut Input, out: &mut Output) -> Result<(), DecompressError> {
        if self.format == Format::Gzip {
            // It starts at a whole byte.
            let head: &[u8; 10] = s.bytes().first_chunk().ok_or(Truncated)?;
            let magic = load32(head, 0);
            if magic & 0xe0ff_ffff != 0x08_8b1f {
                return Err(BadData);
            }
            let flags = (magic >> 24) as u8;
            if flags & !1 != 0 {
                self.sum = crc32(0, head);
                self.fields = flags & 0x1c | (flags & 2) << 4;
            }
            s.pos += 80;
            return Ok(());
        }
        let (all, start) = (s.peek(), s.pos);
        s.pos += 16;
        if s.pos > s.end {
            s.pos = start;
            return Err(Truncated);
        }
        let head = all as u32 & 0xffff;
        // (Hidden, because the compiler's way to divide a number that it knows to have 16 bits takes more code.)
        if head & 0x8f != 8 || !hidden((head as u16).swap_bytes() as u32).is_multiple_of(31) {
            return Err(BadData);
        }
        if head & 0x2000 != 0 {
            // It needs a preset dictionary.
            if self.dictionary == 0 {
                return Err(BadData);
            }
            s.pos += 32;
            if s.pos > s.end {
                s.pos = start;
                return Err(Truncated);
            }
            if ((all >> 16) as u32).swap_bytes() != self.dictionary as u32 {
                return Err(BadData);
            }
        } else if replace(&mut self.dictionary, 0) != 0 {
            // Then nothing in the stream may refer to the one that is there. This starts again without it.
            (s.pos, out.at, self.summed) = (start, 0, 0);
            return Err(NoSpace);
        }
        self.sum = 1;
        Ok(())
    }

    /// Goes past the optional fields of a gzip header. They can be longer than what is there at a time.
    #[cold]
    #[inline(never)]
    fn fields(&mut self, s: &mut Input) -> Result<(), DecompressError> {
        while self.fields != 0 {
            let field = self.fields & self.fields.wrapping_neg();
            // The size of the extra field and the CRC have two bytes. Everything else goes byte by byte.
            let size = if (field & (4 | 32) != 0) & (self.left == 0) { 2 } else { 1 };
            let Some(bytes) = s.bytes().get(..size) else { return Err(Truncated) };
            s.pos += 8 * size as u64;
            let next = bytes.iter().rfold(0, |next, &byte| next << 8 | byte as u32);
            if field == 32 {
                if next != self.sum & 0xffff {
                    return Err(BadData);
                }
                self.fields = 0;
                break;
            }
            self.sum = crc32(self.sum, bytes);
            // The name and the comment go on up to a zero.
            self.left = if field == 4 && size == 1 { self.left - 1 } else { next as usize };
            if self.left == 0 {
                self.fields -= field;
            }
        }
        self.sum = 0;
        Ok(())
    }

    /// Copies what is there of a stored block, as far as there is room.
    fn stored(&mut self, s: &mut Input, out: &mut Output) -> Result<(), DecompressError> {
        let from = s.bytes();
        let n = self.left.min(from.len()).min(out.max.saturating_sub(out.at)); // (see `PAST`)
        part_mut(part_mut(out.data, out.at..), ..n).copy_from_slice(&from[..n]);
        out.at += n;
        s.pos += 8 * n as u64;
        self.left -= n;
        match self.left {
            0 => Ok(()),
            _ if n == from.len() => Err(Truncated),
            _ => Err(NoSpace),
        }
    }

    /// Checks what comes behind the last block.
    fn trailer(&mut self, s: &mut Input, out: &Output) -> Result<(), DecompressError> {
        s.pos = s.pos.next_multiple_of(8);
        if self.format == Format::Raw {
            return Ok(());
        }
        self.sum_up(out.data, out.at);
        let found = s.peek(); // all 8 bytes, because this is the start of one
        let (bits, is_right) = if self.format == Format::Gzip {
            (64, found == self.sum as u64 | (self.size as u64) << 32)
        } else {
            (32, (found as u32).swap_bytes() == self.sum)
        };
        if s.pos + bits > s.end {
            return Err(Truncated);
        }
        s.pos += bits;
        if is_right { Ok(()) } else { Err(BadData) }
    }
}

/// The decoder's own memory, as soon as it needs it
#[derive(Default)]
#[repr(C)]
struct Engine {
    parts: EngineParts,
    /// See [`Own`].
    static_tables: Own<Small>,
}

impl Engine {
    const fn new() -> Engine {
        Engine { parts: EngineParts::new(), static_tables: own() }
    }

    /// Goes on from `p` as far as the input and the room for output allow. `Truncated` and `NoSpace` say that one of them is
    /// used up. If this is a piece of the input, it can go on later with more of it, and with more room.
    fn run(&mut self, p: &mut Place, data: &[u8], rest: Rest, out: &mut Output) -> Result<(), DecompressError> {
        let mut s = Input::new(data, p.pos, rest);
        let result = self.blocks(p, &mut s, out);
        p.pos = s.pos;
        result
    }

    /// The same for an input with a position of its own
    fn blocks(&mut self, p: &mut Place, s: &mut Input, out: &mut Output) -> Result<(), DecompressError> {
        if p.stage == Stage::Header {
            if p.fields == 0 && p.format != Format::Raw {
                p.header(s, out)?;
            }
            if p.fields != 0 {
                p.fields(s)?;
            }
            p.stage = Stage::Block;
        }
        loop {
            if p.stage == Stage::Block {
                if p.is_last {
                    return p.trailer(s, out);
                }
                let start = s.pos;
                p.stage = self.block(p, s).inspect_err(|_| (s.pos, p.is_last) = (start, false))?;
            }
            self.symbols(p, s, out)?;
            debug_assert!(
                s.pos <= s.end && out.at <= out.max + s.past,
                "a block that isn't there as a whole, or doesn't fit"
            );
            if out.at - p.summed >= 32768 {
                p.sum_up(out.data, out.at); // while it is still in the cache
            }
            p.stage = Stage::Block;
        }
    }

    /// Reads a block's header.
    fn block(&mut self, p: &mut Place, s: &mut Input) -> Result<Stage, DecompressError> {
        let (b, start) = (s.peek(), s.pos);
        s.pos += 3;
        p.is_last = b & 1 != 0;
        let kind = b as u32 >> 1 & 3;
        let (mut stage, mut ok) = (Stage::Static, kind == BLOCK_STATIC);
        if kind == BLOCK_STORED {
            s.pos = s.pos.next_multiple_of(8);
            let size = (b >> (s.pos - start & 63)) as u32;
            s.pos += 32;
            p.left = size as u16 as usize;
            (stage, ok) = (Stage::Stored, size >> 16 == !size & 0xffff);
        } else if kind == BLOCK_DYNAMIC {
            let t = Reused::find(&mut self.parts.tables).ok_or(NoMemory)?;
            // The table can have this space, because the other one that it belongs to comes later.
            let space = t.litlen.first_chunk_mut().unwrap();
            stage = Stage::Codes;
            (ok, s.pos) = prof!(header, t.codes.read(space, s.data, s.pos, 286));
        }
        // What isn't there as a whole ends behind the end, whatever it seems to be.
        if s.pos > s.end {
            return Err(Truncated);
        }
        if ok { Ok(stage) } else { Err(BadData) }
    }

    /// Decodes a block whose header has been read.
    fn symbols(&mut self, p: &mut Place, s: &mut Input, out: &mut Output) -> Result<(), DecompressError> {
        if p.stage == Stage::Stored {
            return p.stored(s, out);
        }
        if p.stage == Stage::Static {
            let (max, start) = (out.max, s.pos);
            out.max = max.min(out.at + STATIC_MAX);
            let t = STATIC.get(&mut self.static_tables).ok_or(NoMemory)?;
            let result = prof!(single, single::decode(t, None, s, out));
            let is_short = out.max == max || result != Err(NoSpace);
            out.max = max;
            if is_short {
                return result;
            }
            let t = Reused::find(&mut self.parts.tables).ok_or(NoMemory)?;
            t.set_static();
            if joint::WORKS && !joint::pays_off_static(s.pos - start) {
                t.codes.end_bits += 16;
            }
            p.stage = Stage::Codes;
        }
        self.long_block(p, s, out)
    }

    /// The same for a block with codes of its own, or for the rest of a long static one. (On x86-64, this needs so many registers that short static
    /// blocks would take longer if it were a part of the function above.)
    #[cfg_attr(target_arch = "x86_64", inline(never))]
    fn long_block(&mut self, p: &mut Place, s: &mut Input, out: &mut Output) -> Result<(), DecompressError> {
        let is_new = replace(&mut p.stage, Stage::Symbols) == Stage::Codes;
        let EngineParts { tables, pairs, lanes, less } = &mut self.parts;
        let t = tables.as_deref_mut().ok_or(NoMemory)?;
        p.parallel.block((lanes, less), t, pairs, is_new, p.is_last, s, out)
    }
}

/// Memory for the end of an input, with something behind it
type End = [u8; TAIL + PAD];
zeroable! {
    /// This, and a buffer for a small output, which is also the first window of a stream. When a stream has the larger one, all of this is for
    /// the ends of its pieces.
    pub(crate) struct Few { all: [u8; size_of::<End>() + stream::SMALL], }
}
zeroable! {
    /// The window of all other streams, and in one go, that of an output that is too small for the lanes
    pub(crate) struct Many { window: [u8; WINDOW_SIZE + stream::NEW], }
}

impl Buffers {
    /// The bridge and the window of a stream. If it gets the larger window, that starts with what was in the smaller one.
    fn get(&mut self, is_large: bool) -> Option<(&mut [u8], &mut [u8])> {
        let Buffers { few, many } = self;
        let few = &mut Reused::find(few)?.all;
        if is_large && many.is_none() {
            // (In one line, the compiler would copy it to the stack first.)
            let start = Reused::find(many)?.window.first_chunk_mut::<{ stream::SMALL }>()?;
            *start = *few.last_chunk()?;
        }
        match many.as_deref_mut() {
            Some(many) => Some((few, &mut many.window)),
            None => few.split_at_mut_checked(size_of::<End>()),
        }
    }
    fn window(&self) -> &[u8] {
        match self {
            Buffers { many, .. } if let Some(many) = &**many => &many.window,
            Buffers { few, .. } if let Some(few) = &**few => few.all.get(size_of::<End>()..).unwrap_or_default(),
            _ => &[],
        }
    }
}

/// If a static block is longer than this, the rest is worth the tables of other blocks, and lanes.
const STATIC_MAX: usize = 8192;
