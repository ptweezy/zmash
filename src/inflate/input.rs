//! The compressed data as a stream of bits
use super::single::PAST;

/// So many bytes can be read behind the end of an input. Whoever stops at the last of them has gone past the end.
pub(super) const PAD: usize = 32;
/// Copies all of `bytes` to `buffer`, from byte `at` on, and puts [`PAD`] zeros behind them. Returns everything up to there, or `None` if
/// there isn't enough room. (What a loop makes of bytes behind the end can get into the caller's buffer, so they must not be what is left
/// of another stream.)
#[inline(always)]
pub(super) fn padded<'a>(buffer: &'a mut [u8], at: usize, bytes: &[u8]) -> Option<&'a [u8]> {
    let end = at + bytes.len();
    let all = buffer.get_mut(..end + PAD)?;
    all.get_mut(at..end)?.copy_from_slice(bytes);
    *all.last_chunk_mut()? = [0; PAD];
    Some(all)
}

/// All of the compressed data, or a piece of it. Nobody goes past its end: whatever isn't there as a whole has to wait for the next one.
pub(super) struct Input<'a> {
    pub(super) data: &'a [u8],
    /// The next bit of `data`
    pub(super) pos: u64,
    /// The number of bits. Behind them, `data` has [`PAD`] more bytes: the next ones, or zeros if these aren't there yet.
    pub(super) end: u64,
    /// Nobody knows how much comes behind this piece.
    pub(super) more: bool,
    /// As long as everything is in the first so many bytes of `data`, nobody has to ask for the end. If nothing comes behind it, this can be
    /// all of them (see [`ASKS`]).
    pub(super) near: usize,
    /// A place in the output and in `data` to go back to from there: the last one where somebody has asked
    pub(super) before: (usize, u64),
    /// [`PAST`] in a stream, or else 0
    pub(super) past: usize,
}

/// What comes behind the input that the decoder gets
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Rest {
    /// This is a piece of a stream, and nobody knows how much.
    Unknown,
    /// This is the last part of such a piece. What it has isn't enough to be worth other tables.
    Last,
    /// Not enough to be worth other tables
    Short,
    /// Nothing. Then the [`PAD`] bytes are zeros.
    Nothing,
}

/// `next` is the byte of the input behind those that are in a buffer, of which `left` bits are left.
#[inline(always)]
pub(super) fn position(next: usize, left: u32) -> u64 {
    8 * next as u64 - (left & 63) as u64
}

/// Whether the loop always asks for the end when it comes near it. Elsewhere, it goes past the end of an input that nothing comes behind.
/// Only invalid streams have to start again then, and take longer.
///
/// 64-bit ARM has enough registers to ask without a call, which takes less time than what else has to be done for the other way.
pub(super) const ASKS: bool = cfg!(target_arch = "aarch64") && !crate::common::NARROW;

impl<'a> Input<'a> {
    /// It starts at bit `pos`. The last [`PAD`] bytes don't belong to it.
    pub(super) fn new(data: &'a [u8], pos: u64, rest: Rest) -> Input<'a> {
        let len = data.len() - PAD;
        // The loops load 8 bytes at a time, and then only use bits from 7 of them.
        let near = if rest == Rest::Nothing && !ASKS { data.len() } else { (len + 1).max(8) };
        let past = if matches!(rest, Rest::Unknown | Rest::Last) { PAST } else { 0 };
        Input { data, pos, end: 8 * len as u64, more: rest == Rest::Unknown, near, before: (0, 0), past }
    }

    /// The 8 bytes at `next`, if they aren't all in front of the end, for a loop that has decoded up to `at` in the output. It goes on
    /// with what is behind the end until it is past it. Then it has to go back to `before`.
    #[cfg_attr(target_arch = "aarch64", inline(always))]
    #[cfg_attr(not(target_arch = "aarch64"), cold, inline(never))]
    pub(super) fn load_behind(&mut self, at: usize, next: usize, left: u32) -> Option<u64> {
        let pos = position(next, left);
        if pos > self.end {
            return None;
        }
        self.before = (at, pos);
        load(self.data, next)
    }

    /// The whole bytes from the next bit on
    #[inline(never)]
    pub(super) fn bytes(&self) -> &'a [u8] {
        self.data.get((self.pos + 7 >> 3) as usize..(self.end >> 3) as usize).unwrap_or_default()
    }

    /// The next 57 bits or more
    #[inline(always)]
    pub(super) fn peek(&self) -> u64 {
        peek(self.data, self.pos)
    }
}

/// The 8 bytes of `data` from `next` on, if they are there
#[inline(always)]
pub(super) fn load(data: &[u8], next: usize) -> Option<u64> {
    data.get(next..next.wrapping_add(8))?.first_chunk().map(|bytes| u64::from_le_bytes(*bytes))
}

/// The 57 bits or more of `data` from bit `pos` on
#[inline(never)]
pub(super) fn peek(data: &[u8], pos: u64) -> u64 {
    load(data, (pos >> 3) as usize).unwrap_or_default() >> (pos & 7)
}
