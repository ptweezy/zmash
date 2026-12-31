//! Compression in pieces: what has to stay between two calls
//!
//! New data waits in a buffer of our own, behind the last 32 KB before it, which matches can go back to. When the buffer is
//! full, or when the caller wants everything to come out, all of that is compressed as one [`Segment`], with the same code as
//! an input that is there as a whole. No block and no match goes on in the next segment. So nothing that is only half done
//! has to be kept, and a segment is as fast as any other input. If a stream comes in a single call, and isn't larger than a segment, it
//! doesn't wait anywhere: it is compressed where the caller has it. (At levels 1 to 3, only short ones are, see [`STAY`].) From level 4 on, a
//! stream begins with a smaller buffer, which is enough for short ones. At level 0, a segment is a single stored block. That is so short that
//! there is room for its output in the same buffer.
use super::block::{HISTORY, PADDING, STORED_MAX};
use super::*;
use crate::mem::keep;
use crate::{Progress, Status};
use core::mem::{replace, take};

/// What has to happen to the end of the input that a [`StreamCompressor`] gets. The numbers are zlib's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Flush {
    /// Nothing special: it can wait for more input. This compresses best.
    None = 0,
    /// All of it has to come out, so that whoever decompresses the output gets everything so far. This takes about 5 bytes,
    /// and the next blocks compress worse if there are few bytes between two flushes. The output ends with `00 00 FF FF`,
    /// like after zlib's `Z_SYNC_FLUSH`.
    Sync = 2,
    /// The same, and nothing behind it refers to anything in front of it. So decompression can start there, too, and a
    /// mistake in front of it does no harm. zlib calls this `Z_FULL_FLUSH`.
    Full = 3,
    /// The stream ends there.
    Finish = 4,
}

/// Compresses streams that come in pieces, or that are too large for memory. The pieces can have any size, also 0, on both
/// sides.
///
/// This one doesn't copy the output, but lends it to the caller:
///
#[cfg_attr(feature = "std", doc = "```")]
#[cfg_attr(not(feature = "std"), doc = "```ignore")]
/// use std::io::{Read, Result, Write};
/// use zmash::{Flush, Format, StreamCompressor};
///
/// fn pack(mut from: impl Read, mut to: impl Write) -> Result<()> {
///     let mut c = StreamCompressor::new(6, Format::Gzip).expect("a level that exists");
///     let mut buffer = [0; 16384];
///     loop {
///         let n = from.read(&mut buffer)?;
///         let flush = if n == 0 { Flush::Finish } else { Flush::None };
///         let mut input = &buffer[..n];
///         while let Some(chunk) = c.next_chunk(&mut input, flush)? {
///             to.write_all(chunk)?;
///         }
///         if n == 0 {
///             return Ok(());
///         }
///     }
/// }
/// # let text = "This is a test. This is only a test. ".repeat(10_000).into_bytes();
/// # let mut packed = Vec::new();
/// # pack(&text[..], &mut packed).unwrap();
/// # let mut out = vec![0; text.len()];
/// # let done = zmash::Decompressor::new().decompress(Format::Gzip, &packed, &mut out).unwrap();
/// # assert!((done.read, done.written) == (packed.len(), text.len()) && out == text);
/// ```
///
/// With a flush, each message comes out at once, and can still refer to those before it. [`compress`](Self::compress)
/// writes to a buffer of the caller's:
///
/// ```
/// use zmash::{Flush, Format, Status, StreamCompressor};
///
/// let mut c = StreamCompressor::new(6, Format::Raw).unwrap();
/// let mut sizes = Vec::new();
/// for message in ["A message to all who read this", "Another message to all who read this"] {
///     let mut packed = vec![0; c.compress_bound(message.len())];
///     let p = c.compress(message.as_bytes(), &mut packed, Flush::Sync)?;
///     assert_eq!((p.read, p.status), (message.len(), Status::NeedsInput)); // It takes more messages.
///     sizes.push(p.written);
/// }
/// assert!(sizes[0] > 30 && sizes[1] < 20);
/// # Ok::<(), zmash::CompressError>(())
/// ```
///
/// It gets its memory when it first needs it, and keeps it for the next streams: what a [`Compressor`] has, and up to 0.25 MB more for input
/// that waits and for output that there may be no room for. If there always is as much room as [`compress_bound`](Self::compress_bound) says,
/// a stream that comes in a single call doesn't need that from level 1 on if it has up to 8,000 bytes, and from level 4 on, up to 96 KB. 14 KB are
/// enough for a stream of up to 12,000 bytes from level 4 on, and for any at level 0 if each call has a flush. From level 1 on, the last 32 KB of a
/// preset dictionary wait there like input. When it is gone, the same waits for the next one as with a [`Compressor`], and what it had of these
/// 0.25 MB. So up to level 8, a new one for each stream is nearly as fast as one for all of them.
#[repr(C)] // What is used most comes first, which makes the code for x86-64 shorter.
pub struct StreamCompressor {
    place: Place,
    parts: StreamParts,
    compressor: Compressor,
    waiting: Waiting,
}

/// Where the input that waits is in [`Long::data`], or in [`Short::data`]
struct Waiting {
    /// Its end and its start. What is in front of it is what matches in it can go back to. (With the end as the first field,
    /// [`append`](Self::append) takes less code.)
    end: usize,
    from: usize,
    /// The position of the first byte of the buffer in the stream. Only the lowest bits matter, so this may go around.
    base: usize,
    /// A stream with fewer bytes than this is in [`Short`], unless there is a [`Long`] already. With more, it goes on in that one, and also if
    /// it needs room for output.
    short: usize,
}

zeroable! {
    /// Where input waits, and then room for output that the caller may have no room for. Most systems only have to find memory for the part that
    /// has been in use. (64-bit ARM needs fewer instructions for a multiple of 4 KB.)
    pub(crate) struct Long { data: [u8; WAITING + room(SEGMENT).next_multiple_of(4096)], }
}
/// The first part: what matches can go back to, the input that waits, and then at least [`PADDING`] bytes. The last [`USED`] of them are a
/// number: from the byte with this number on, there are only zeros in front of it.
const WAITING: usize = HISTORY + SEGMENT + PADDING + USED;
zeroable! {
    /// The same for a stream with fewer than [`SHORT`] bytes that has enough room for its output
    pub(crate) struct Short { data: [u8; SHORT + PADDING + USED], }
}
const USED: usize = size_of::<usize>();
/// At level 0, the output of a block goes behind its input, with so many bytes between them. If the last 12 bits of both addresses were nearly
/// the same, some CPUs would take up to 14% longer for it.
const GAP: usize = 1024;
const _: () = assert!(STORED_MAX + GAP + room(STORED_MAX) <= WAITING - USED);
/// Enough for 100 messages of 100 bytes. With this, all buffers of a stream together have 250,000 bytes.
const SHORT: usize = 12_008;
/// The most that levels 1 to 3 compress where the caller has it. Their finders copy up to 64 KB of the end of that, which takes time, and then
/// these are in use in addition to what the streams that wait have in [`Long`]. A copy of so many bytes takes up two pages, and the first one
/// always is in use.
const STAY: usize = 8000;

/// Where the output of a stream is
pub(super) struct Place {
    format: Format,
    /// The number of preset dictionaries, which is 0 or 1, and the Adler-32 of it
    dictionary: [u32; 2],
    /// If nothing has come since the last flush, which one that was. After [`Flush::Finish`], nothing can come. `None` means
    /// that memory has run out. A part of the stream may be missing then, so it can't go on.
    flushed: Option<Flush>,
    /// Checksum and size of the input that has been compressed
    sum: u32,
    size: u32,
    /// The part of [`Long::data`] that hasn't been handed out
    at: usize,
    to: usize,
    /// The end of the output, with nothing in it before the header. If its last byte isn't complete, that isn't handed out either.
    bits: Bits,
}

/// The most that waits, and is then compressed together. A block can't go on in the next segment, which makes the output up to 0.15%
/// larger on average. With 128 KB, it would be up to 0.07% less than that, but a stream would use up to 0.1 MB more memory.
pub(super) const SEGMENT: usize = 3 << 15;

/// The most that comes out of a segment with so many bytes, with everything that can be around them
const fn room(len: usize) -> usize {
    len + more(len)
}
/// How many of them are more than what has come in. A segment has up to 15 if it is stored.
const fn more(len: usize) -> usize {
    len / (1 << 12) + 64
}

impl StreamCompressor {
    /// Returns `None` if there is no such level. This doesn't allocate anything yet.
    pub fn new(level: u32, format: Format) -> Option<StreamCompressor> {
        let compressor = Compressor::new(level)?;
        // The finders of the first levels copy what has less than 64 KB behind it, and that makes them up to 3% slower. And what waits at
        // level 0 is mostly the start of a long stream, because messages don't have to wait there. Only a dictionary, of which nothing stays at
        // that level, goes into the smaller buffer.
        let short = if level < 4 { (level == 0) as usize } else { SHORT };
        let waiting = Waiting { from: 0, end: 0, base: 0, short };
        Some(StreamCompressor { compressor, waiting, place: Place::new(format), parts: StreamParts::new() })
    }

    /// Forgets the current stream, and gets ready for the start of the next one.
    pub fn reset(&mut self, format: Format) {
        self.reset_with_dictionary(format, &[]);
    }

    /// The same, but the next stream refers to a preset dictionary as if that came before its start. Whoever decompresses it
    /// needs the same dictionary. A zlib stream says in its header which one it is. Gzip streams can't have any, so there, it
    /// isn't used. Only the last 32 KB of a dictionary count, and what is needed most should be at the end. For messages of up to 256
    /// bytes, levels 2 and 3 only know the last 16 KB, and farther away than 8 KB, they mostly find long strings. The other levels
    /// know all 32 KB, but at levels 4 to 8, a dictionary of more than 8 KB makes these messages take 3 to 30 times as long: the larger it
    /// is, the longer.
    pub fn reset_with_dictionary(&mut self, format: Format, dictionary: &[u8]) {
        let StreamCompressor { compressor, waiting, place, parts } = self;
        *place = Place::new(format);
        compressor.forget();
        waiting.forget();
        if format != Format::Gzip && !dictionary.is_empty() {
            // Level 0 refers to nothing, so it only gets its memory here.
            let most = if compressor.level == 0 { 0 } else { WINDOW_SIZE };
            let last = &dictionary[dictionary.len().saturating_sub(most)..];
            if waiting.append(parts, last, false, 1).is_none() {
                place.flushed = None; // The next call says so.
            }
            waiting.from = waiting.end;
            place.dictionary = [1, adler32(1, dictionary)];
        }
    }

    /// Puts junk into all that an earlier stream may have changed. After that, there has to be a [`reset`](Self::reset).
    #[cfg(test)]
    pub(super) fn spoil(&mut self, junk: &mut Junk) {
        let StreamCompressor { place: _, waiting: Waiting { from, end, base, short: _ }, parts, compressor } = self;
        spoil(from, junk);
        spoil(end, junk);
        spoil(base, junk);
        compressor.spoil(junk);
        let long = Reused::get(&mut parts.long).unwrap();
        spoil(long, junk);
        let short = Reused::get(&mut parts.short).unwrap();
        spoil(short, junk);
        for buffer in [&mut long.data[..WAITING], &mut short.data] {
            let (data, used) = buffer.split_last_chunk_mut().unwrap();
            let n = usize::from_ne_bytes(*used) % (data.len() + 1);
            *used = n.to_ne_bytes();
            data[n..].fill(0);
        }
    }

    /// The memory that it has beside that of its [`Compressor`]
    #[cfg(test)]
    pub(super) fn parts(&mut self) -> &mut StreamParts {
        &mut self.parts
    }
    /// How much of [`Long`] the next stream has to clear if it gets that one. Behind that, there have to be zeros.
    #[cfg(test)]
    pub(super) fn left_behind(&self) -> usize {
        let long = self.parts.long.as_deref().unwrap();
        let (data, used) = long.data[..WAITING].split_last_chunk().unwrap();
        let used = usize::from_ne_bytes(*used);
        assert!(data[used..].iter().all(|&byte| byte == 0), "something is behind {used}");
        used
    }

    /// Reads as much of `input` and writes as much to `output` as possible. What is in `output` behind the bytes that it says
    /// are written can change, too.
    ///
    /// If this returns [`Status::NeedsOutput`], it has to be called again with new room, with the rest of the input, which can
    /// be nothing, and with the same `flush`. Otherwise, all of the input has been read. `flush` only counts then. After
    /// [`Status::Done`], more calls do nothing, until [`reset`](Self::reset).
    ///
    /// The only possible error is [`CompressError::NoMemory`]. After that, the stream can't go on, and more calls say the same.
    pub fn compress(&mut self, input: &[u8], output: &mut [u8], flush: Flush) -> Result<Progress, CompressError> {
        let (mut rest, most) = (input, output.len());
        let mut room = output;
        let status = loop {
            // Mostly, nothing waits, because the output has gone directly into the caller's memory.
            if self.place.at != self.place.to {
                let pending = self.written(self.place.at);
                let n = room.len().min(pending.len());
                let (now, later) = take(&mut room).split_at_mut(n);
                now.copy_from_slice(&pending[..n]);
                room = later;
                self.place.at += n;
            }
            // (Without the hint, there would be a copy of the loop for each case.)
            if hidden(self.place.at) != self.place.to {
                break Status::NeedsOutput;
            }
            match self.place.flushed {
                Some(Flush::Finish) => break Status::Done,
                // Each kind of flush does more than the one before.
                Some(flushed) if rest.is_empty() && flush as u8 <= flushed as u8 => break Status::NeedsInput,
                _ => {
                    let n = self.advance(&mut rest, flush, room).ok_or(NoMemory)?;
                    room = part_mut(take(&mut room), n..);
                }
            }
        };
        Ok(Progress { read: input.len() - rest.len(), written: most - room.len(), status })
    }

    /// The same without copying the output: this returns a part of its own memory. `input` then starts behind what has been
    /// read. `None` means that all of it has been read, and that everything has come out that has to.
    pub fn next_chunk(&mut self, input: &mut &[u8], flush: Flush) -> Result<Option<&[u8]>, CompressError> {
        let p = self.compress(input, &mut [], flush)?;
        *input = &input[p.read..];
        Ok((p.status == Status::NeedsOutput).then(|| self.take_chunk()))
    }

    /// The output that waits, which counts as handed out from then on. This is for the C interface.
    #[doc(hidden)]
    pub fn take_chunk(&mut self) -> &[u8] {
        let at = replace(&mut self.place.at, self.place.to);
        self.written(at)
    }

    /// The part that can compress in one go, and doesn't know anything of a stream. In C, this type stands for both. What the stream has
    /// done so far is lost, so it has to start anew after that.
    #[doc(hidden)]
    pub fn whole(&mut self) -> &mut Compressor {
        &mut self.compressor
    }

    /// The stream has ended, and all of it has come out.
    pub fn is_done(&self) -> bool {
        self.place.flushed == Some(Flush::Finish) && self.place.at == self.place.to
    }

    /// The end of the output in our own memory from here on
    #[inline(never)]
    fn written(&self, at: usize) -> &[u8] {
        let long = self.parts.long.as_deref();
        long.and_then(|long| long.data.get(at..self.place.to)).unwrap_or_default()
    }
    /// The output that hasn't been handed out
    #[cfg(feature = "std")]
    pub(super) fn pending(&self) -> &[u8] {
        self.written(self.place.at)
    }
    /// So many bytes of it have been handed out.
    #[cfg(feature = "std")]
    pub(super) fn consume(&mut self, bytes: usize) {
        self.place.at += bytes.min(self.place.to - self.place.at);
    }

    /// With this much room, a single call of [`compress`](Self::compress) reads `len` bytes and writes everything, with any
    /// `flush`.
    pub fn compress_bound(&self, len: usize) -> usize {
        // Only `len` can be so large that the sum is too large.
        len.saturating_add(more(len) + room(self.waiting.end - self.waiting.from) + self.place.to - self.place.at)
    }

    /// Reads up to a segment, and compresses it if it is complete, or if `flush` asks for that. Everything from before has to
    /// be handed out. If `output` has enough room for sure, the result goes there. Returns how many bytes that are, or `None` if there
    /// isn't enough memory.
    #[cfg_attr(target_arch = "x86_64", inline(never))] // Which one is smaller depends on the CPU.
    fn advance(&mut self, input: &mut &[u8], flush: Flush, output: &mut [u8]) -> Option<usize> {
        let StreamCompressor { compressor, waiting, place, parts } = self;
        place.flushed.take()?; // If there is an error below, it stays `None`.
        let stored = compressor.level == 0;
        let most = if stored { STORED_MAX } else { SEGMENT };
        let (now, rest) = input.split_at(input.len().min(waiting.from + most - waiting.end));
        *input = rest;
        let flush = if rest.is_empty() { flush } else { Flush::None };
        let waits = rest.is_empty() & (flush == Flush::None);
        let len = waiting.end + now.len() - waiting.from;
        let need = room(len);
        let direct = output.len() >= need;
        // Whether nothing behind these bytes will refer to them. Level 0 never looks back, and each kind of flush does more than the one
        // before. (With `&` instead of `&&`, this takes less code.)
        let closed = stored | (flush as u8 >= Flush::Full as u8);
        // If nothing is in front of them, either, they can stay where they are.
        let stay = stored | (waiting.short != 0) | (len <= STAY);
        let alone = closed & !waits & (waiting.end == 0) & stay;
        let (mut from, mut padded) = (0, now);
        // Our own memory for output, if the caller doesn't have enough room, and where that begins
        let (mut own, mut start): (&mut [u8], usize) = (&mut [], 0);
        if alone & direct {
            if stored & parts.long.is_none() {
                // At level 0, nothing ever is in there. But tests/capi.c expects that a stream needs memory at each level.
                Reused::find(&mut parts.short)?;
            }
        } else {
            // This also finds the memory for the output, and that may be all.
            let new = if alone { &[] } else { now };
            let inside = !direct & !waits;
            // What is compressed needs zeros behind it, but at level 0, that is where the output goes, and also if there is nothing else in this
            // buffer: Linux's usual allocator may clear the first 100 KB that it gives a program, so these are in use in any case. If no output
            // goes there, `append` mustn't hear of it: the next stream would clear all of that, and then it would be in use.
            let near = inside & (stored | alone);
            let behind = if near { GAP + need } else { (stored | waits) as usize };
            let buffer = waiting.append(parts, new, inside, behind)?;
            if waits {
                place.flushed = Some(Flush::None);
                return Some(0);
            }
            start = if near { waiting.end + GAP } else { WAITING };
            let (data, room) = buffer.split_at_mut(buffer.len().min(start));
            // (Before a block gets stored after all, it may be there, too, and longer than what `behind` says.)
            own = if near { part_mut(room, ..need) } else { room };
            from = waiting.from;
            if !alone {
                padded = &data[..data.len() - USED];
            }
        }
        let base = waiting.base;
        let last = flush == Flush::Finish;
        let segment = Segment { padded, from, base, last, closed, ..Segment::whole(part(padded, ..from + len)) };
        let output = if direct { output } else { own };
        place.segment(compressor, segment, flush, output).ok()?;
        let n = place.written();
        waiting.from = waiting.end;
        if closed {
            waiting.forget();
        }
        let given = if direct { n } else { 0 };
        (place.at, place.to) = (start + given, start + n);
        Some(given)
    }
}

impl Waiting {
    /// Nothing refers to anything before this.
    fn forget(&mut self) {
        (self.from, self.end, self.base) = (0, 0, 0);
    }

    /// Adds these bytes, for which there has to be room in the segment, and returns the buffer that they are in. `with_room` says that it has
    /// to be the one with room for output. There are only zeros behind them if `behind` is 0. Otherwise, there can be anything, and so many bytes
    /// may change until the next call.
    fn append<'a>(
        &mut self,
        StreamParts { short, long }: &'a mut StreamParts,
        new: &[u8],
        with_room: bool,
        behind: usize,
    ) -> Option<&'a mut [u8]> {
        let n = new.len();
        let first = long.is_none();
        let buffer: &mut [u8] = if first & !with_room & (self.end + n < self.short) {
            &mut Reused::find(short)?.data
        } else {
            let data = &mut Reused::find(long)?.data;
            if first && let Some(short) = short.as_deref() {
                // What was in the small one goes on in this one. (With an array of the same size, one check is enough for both.)
                let front: &mut [u8; SHORT + PADDING + USED] = data.first_chunk_mut().unwrap();
                let n = self.end.min(SHORT);
                part_mut(&mut front[..], ..n).copy_from_slice(part(&short.data[..], ..n));
            }
            // With so many bytes, `from` is always more than `HISTORY`, because no more than a segment waits behind it.
            if self.from >= 2 * HISTORY || self.end + n > HISTORY + SEGMENT {
                // What is still needed moves to the front. So it doesn't depend on the caller's pieces how long a segment gets, and
                // a stream of short messages only uses half of the memory.
                let start = self.from - HISTORY;
                let n = self.end - start;
                keep(data, &mut self.end, n);
                (self.from, self.base) = (HISTORY, self.base.wrapping_add(start));
            }
            data
        };
        let size = buffer.len().min(WAITING);
        let (data, used) = buffer[..size].split_last_chunk_mut()?;
        let end = self.end + n;
        part_mut(part_mut(data, self.end..), ..n).copy_from_slice(new);
        self.end = end;
        let old = (end + behind).max(usize::from_ne_bytes(*used));
        *used = old.to_ne_bytes();
        if behind == 0 {
            // The finders may look at what is behind the end, so without this, the output would depend on what was there before.
            *used = end.to_ne_bytes();
            part_mut(data, end..old).fill(0);
        }
        Some(buffer)
    }
}

impl Place {
    /// The start of a stream
    pub(super) fn new(format: Format) -> Place {
        Place {
            format,
            dictionary: [0; 2],
            flushed: Some(Flush::None),
            sum: (format == Format::Zlib) as u32, // of nothing
            size: 0,
            at: 0,
            to: 0,
            bits: Bits::default(),
        }
    }

    /// Compresses a segment, with what has to be in front of it and behind it. [`written`](Self::written) says how large that is.
    pub(super) fn segment(
        &mut self,
        compressor: &mut Compressor,
        segment: Segment,
        flush: Flush,
        output: &mut [u8],
    ) -> Result<(), CompressError> {
        let mut out = BitWriter::after(output, self.bits);
        if self.bits.size == 0 {
            self.begin(compressor.level, &mut out);
        }
        let new = part(segment.input, segment.from..);
        self.size = self.size.wrapping_add(new.len() as u32);
        if self.format != Format::Raw {
            self.sum = if self.format == Format::Zlib { adler32 } else { crc32 }(self.sum, new);
        }
        compressor.segment(segment, &mut out)?;
        match flush {
            Flush::None => {}
            Flush::Sync | Flush::Full => out.put_stored(false, 0),
            Flush::Finish => {
                let sum = if self.format == Format::Zlib { self.sum.swap_bytes() } else { self.sum };
                let end = (sum as u64 | (self.size as u64) << 32).to_le_bytes();
                out.put_bytes(&end[..4 * self.format as usize]);
            }
        }
        out.fits()?;
        (self.bits, self.flushed) = (out.bits(), Some(flush));
        Ok(())
    }

    /// How many bytes of the last segment's output are complete
    pub(super) fn written(&self) -> usize {
        (self.bits.size / 8) as usize
    }

    /// Writes what comes in front of the compressed data.
    fn begin(&self, level: u32, out: &mut BitWriter) {
        let (header, bytes) = match self.format {
            Format::Raw => return,
            Format::Gzip => {
                out.put(0x08_8b1f, 56);
                (0xff_0000, 3) // 255 is an unknown operating system.
            }
            Format::Zlib => {
                let [named, id] = self.dictionary;
                // How hard the compressor has tried, from 0 to 3. Two bits for each level give what zlib writes for that. The bit below them
                // is for a dictionary.
                let kind = (0xffff_e550_u32 << 1).wrapping_shr(2 * level) & 6 | named;
                // The kind is in the highest 3 bits of the second byte. The others make a multiple of 31 out of the two.
                let flags = 31 * (kind + (kind != 0) as u32) + 1;
                ((0x78 | flags << 8) as u64 | (id.swap_bytes() as u64) << 16, 2 + 4 * named as u64)
            }
        };
        out.put(header, 8 * bytes);
    }
}
