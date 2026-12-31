//! Finds the nearest match of every length from 3 to 17 for each position, and with more than 16 bytes the nearest one and the longest one.
//!
//! There is a list for each length. For each place in it, it says how far away the nearest match of the string with so many bytes is that ends
//! there. So it's also a list of links: the next farther match of the same length is the nearest one of the place that a match leads to.
//!
//! Strings of 3 bytes come from a hash table. All others come from those with one byte less: each string has two of them inside it, and its match is
//! at least as far away as both of theirs. If these two are the same, which is mostly the case, that's it. If not, it's the farther one if that goes
//! on for one more byte, in front of it or behind it. Otherwise, the links lead to the next one. In a long run of zeros, that can take thousands of
//! steps, so the links of the other string get their turn, too.
//!
//! Where two strings next to each other have different matches, the farther one belongs to a string that had two different ones inside it, too. So
//! for each length, only strings that were looked at for the one before can lead to others that have to be looked at.
//!
//! Nothing depends on what an earlier input has left in the memory: the table only knows places where a string with the same hash has ended, those in
//! front of the input don't count, and every other match comes from one of these and is compared byte by byte. So the matches are always real ones,
//! and the same ones on all CPUs.
use crate::common::*;
use crate::cpu::hidden;
use crate::deflate::batches::equal;
use crate::mem;
use core::cell::Cell;
use core::hint::select_unpredictable as choose;

const WINDOW: usize = WINDOW_SIZE;
/// Strings with so many bytes are the longest ones that have their own list.
pub(super) const TOP: usize = 17;
/// A segment has so many positions.
pub(super) const CHUNK: usize = super::SEGMENT;
/// What the loops see of a list has so many places. A position there fits in 16 bits, so it doesn't need a check.
const PLACES: usize = 1 << 16;
/// New bytes begin at this place in what the loops see.
const NEW: usize = WINDOW + 32;
/// So many places have to stay in front of the next one.
pub(super) const KEEP: usize = NEW + 1;
/// At most so many bytes are done at a time. With a whole segment, large CPUs would be a bit faster, but small ones slower.
pub(super) const PART: usize = CHUNK / 2;
/// There is no match
pub(super) const NONE: u16 = 0xffff;
/// So many places behind the last byte have no matches.
pub(super) const BEHIND: usize = 64;
/// Places in each list: the ones that stay in front of a region, the region itself, and up to 600 behind it
pub(super) const ROOM: usize = KEEP + super::MOST * CHUNK + MORE + BEHIND;
/// So many numbers are between those of a string and of the one with one more byte from the same place on.
pub(super) const NEXT: usize = ROOM + 1;
/// Matches of a region can end so many bytes behind it, a bit more than the longest one and a lane.
pub(super) const MORE: usize = 600;
/// In front of the text in the copy of the window, there are so many bytes.
const FRONT: usize = 32;
/// At most so many matches are compared to find the longest one.
const STEPS: usize = 256;
/// After so many links of one string, those of the other one may be faster.
const ROUNDS: usize = 64;
/// The offset of the longest match as long as there is none: farther than any input can reach
const NOTHING: usize = 1 << (usize::BITS - 1);
/// So many positions are looked at for long matches.
pub(super) const LONG: usize = CHUNK + BEHIND;

/// What the loops see of the lists for one length and the next one. The string that ends at a place has the number behind it in the first one, so the
/// one in front of that string has the same number as the place. In the other list, that's `ROOM` more.
type Lists = [Cell<u16>; ROOM + PLACES + 32];
type List = [Cell<u16>; PLACES];
/// All lists from a position on. Each one begins [`NEXT`] numbers behind the one for a byte less.
pub(super) type Nearest = [u16; (TOP - 3) * NEXT - WINDOW + PLACES];
type Text = [u8; PLACES + 4096];

zeroable! {
    #[repr(C)]
    pub(super) struct Finder {
        /// The place of the next byte
        at: usize,
        /// The place of the input's start, which can be less than 0
        origin: usize,
        /// The place of the input's first byte in what the loops see, or less than 0 if it's in front of that
        first: i64,
        /// Strings that are looked at, each with the place of its last byte. (On 64-bit ARM, arrays that begin at a multiple of 4096 take less code.)
        strings: [u16; PLACES + 2048 - size_of::<usize>() - 4],
        /// A copy of the window and of the new bytes
        text: Text,
        /// For each hash of 3 bytes, the number of the last string with it, or junk. Strings are numbered as they come, and the numbers go around.
        table: [u16; 1 << 16],
        /// The number of the next string
        count: u16,
        /// The hash has so many bits less than 32.
        pub(super) shift: u32,
        /// The lists. The first one has the nearest strings with the same hash of 3 bytes instead, one place earlier than where they end.
        near: [u16; (TOP - 1) * ROOM + PLACES + 32],
    }
}

zeroable! {
    /// The first three entries of a segment's positions, see [`ENTRIES`](super::segment::ENTRIES), and the offsets minus 1 of the longest matches
    #[repr(C)]
    pub(super) struct Long {
        pub(super) own: [[u8; LONG]; 3],
        pub(super) offs: [u16; LONG],
    }
}

impl Finder {
    /// Before an input of which it has `seen` so many bytes. If it's 0, this one has nothing to do with the one before.
    #[inline(always)]
    pub(super) fn start(&mut self, seen: usize) {
        if seen == 0 {
            (self.at, self.first, self.shift) = (KEEP, NEW as i64, 32);
        }
        self.origin = self.at.wrapping_sub(seen);
    }

    /// The place of a position in the input
    #[inline(always)]
    pub(super) fn place(&self, at: usize) -> usize {
        self.origin.wrapping_add(at)
    }

    /// Goes on with the input up to `to`. For matches, it has to know what's 32 KB in front of `base`.
    #[inline(always)]
    pub(super) fn see(&mut self, input: &[u8], base: usize, to: usize) {
        // Sliding takes as long as some KB of the input, so streams of small pieces only do that about every 32 KB. A region needs most of the room.
        let by = self.place(base) - KEEP;
        if by > KEEP - BEHIND || self.place(to) > ROOM - BEHIND {
            self.slide(by);
        }
        // The table has one to four places for each string, but at least 4096. With all of them, a few strings would already need each page of it.
        let shift = (self.place(to).saturating_sub(KEEP + 1) as u32 | 4095).min(65535).leading_zeros() & !1;
        if shift < self.shift {
            self.grow(shift);
        }
        loop {
            no_unrolling();
            let seen = self.at.wrapping_sub(self.origin);
            let next = to.min(seen + PART);
            self.find(part(input, seen..next));
            if next >= to {
                break;
            }
        }
    }

    /// Makes the table larger, and enters all strings again.
    #[cold]
    #[inline(never)]
    pub(super) fn grow(&mut self, shift: u32) {
        self.shift = shift;
        let number = self.count.wrapping_sub(NEW as u16);
        for at in (self.first + 2).max(0) as usize..NEW {
            no_unrolling();
            self.table[hash(load32(&self.text, FRONT - 2 + at), shift)] = number.wrapping_add(at as u16);
        }
    }

    /// Forgets so many places at the start of the lists.
    #[inline(never)]
    pub(super) fn slide(&mut self, by: usize) {
        for list in self.near.as_chunks_mut::<ROOM>().0 {
            no_unrolling();
            let list: &mut [u8; 2 * ROOM] = mem::seen_as(list);
            mem::keep(list, &mut (self.at * 2), (self.at - by) * 2);
        }
        self.at -= by;
        self.origin = self.origin.wrapping_sub(by);
    }

    /// For each place the offset - 1 of the nearest match of `l` bytes that begins there, or `NONE`. If all bytes of the input up to `n` have
    /// been given to `find`, the position `i` in it has the place `at + i - n`, and only matches that end in front of `n` are known.
    #[cfg(test)]
    pub(super) fn links(&self, l: usize) -> &[u16; ROOM] {
        chunk(&self.near, (l - 2) * ROOM + l - 1)
    }

    /// The same from the window in front of a place on, so the place itself has the number `WINDOW`
    #[inline(always)]
    pub(super) fn back<const N: usize>(&self, l: usize, place: usize) -> &[u16; N] {
        chunk(&self.near, (l - 2) * ROOM + l - 1 + place - WINDOW)
    }

    /// The same for all lengths, from a position on
    #[inline(always)]
    pub(super) fn nearest(&self, from: usize) -> &Nearest {
        chunk(&self.near, NEXT + 1 + self.place(from))
    }

    /// Finds the matches of all strings that end in the next bytes of the input. There must be room for them in the lists. This also writes down that
    /// nothing is known behind them, so an empty input needs a call, too.
    #[inline(never)]
    pub(super) fn find(&mut self, new: &[u8]) {
        debug_assert!(new.len() <= PART && self.at + new.len() + BEHIND <= ROOM);
        let count = there((new.len() <= PART).then_some(new.len()));
        let (origin, first, number) = (self.at - KEEP, self.first, self.count.wrapping_sub(NEW as u16));
        let Finder { near, text, table, strings, shift, .. } = self;
        let strings: &mut [u16; PLACES] = chunk_mut(strings, 0);
        part_mut(text, FRONT + NEW..FRONT + NEW + count).copy_from_slice(new);
        // Behind the new bytes, no string has a match yet.
        let near: &mut [u16; (TOP - 2) * ROOM + PLACES + 32] = chunk_mut(near, origin);
        let none: &mut [u8; 2 * BEHIND] = mem::seen_as(chunk_mut::<BEHIND, _>(near, ROOM + 1 + NEW + count));
        set_bytes(none, 255);
        let near = Cell::from_mut(near).as_array_of_cells();
        let mut lists: &Lists = chunk(near, 0);
        // For each length, `strings` has three parts, and it goes around. Behind `front` are those whose match has to go on in front of it, from
        // `middle` on those whose match has to go on behind it, and from `behind` on those of either kind that need a farther one. At first, all
        // strings of 3 bytes are in front of `behind`, and those whose hash has led to another string come after them.
        let (mut k, mut front, mut middle, mut behind) = (0, u16::MAX, 0u16, count as u16);
        let (mut from, mut to) = (behind, enter(count, text, table, lists, strings, number, first, *shift));
        // The next match for each place where one ends, the byte that is compared, and the first place where a match that begins in the input can end.
        // It's compared together with a byte next to it, which is always the same, except in strings of 3 bytes: there, these are the first two, and
        // the third one is the same if those are, because the hash is.
        let mut links: &List = chunk(lists, 0);
        let mut bytes: &[u8; PLACES + 1] = chunk(text, FRONT - 2);
        let mut low = first + 2;
        // Whether these are the last strings of this length
        let mut last = true;
        loop {
            let next: &List = chunk(lists, ROOM + 1);
            let mut rounds = 0usize;
            while from != to {
                #[cfg(test)]
                super::tests::STEPS.set(super::tests::STEPS.get() + to.wrapping_sub(from) as usize);
                let mut rest = behind;
                while from != to {
                    no_unrolling();
                    let at = strings[from as usize];
                    from = from.wrapping_add(1);
                    let mut link = next[at as usize].get() as u32;
                    // If there is no match, that's the string itself, so the byte is the same.
                    let mut place = at.wrapping_sub(link as u16).wrapping_sub(1);
                    if (place as i64) < low {
                        core::hint::cold_path();
                        (link, place) = (NONE as u32, at);
                    }
                    let more = link + links[place as usize].get() as u32 + 1;
                    let more = choose(more < WINDOW as u32, more, NONE as u32);
                    let differs = load16(bytes, at as usize) != load16(bytes, place as usize);
                    next[at as usize].set(choose(differs, more, link) as u16);
                    strings[rest as usize] = at;
                    rest = rest.wrapping_add(differs as u16);
                }
                (from, to) = (behind, rest);
                rounds += 1;
                if rounds >= ROUNDS && rounds.is_power_of_two() && k > 0 {
                    // The match also goes on from one of the string on the other side, and there may be fewer of these. From here on, each side gets
                    // as many rounds as both have had so far.
                    core::hint::cold_path();
                    (links, bytes) = if core::ptr::eq(links.as_ptr(), lists.as_ptr()) {
                        (chunk(lists, 1), chunk(text, FRONT - 2 - k))
                    } else {
                        (chunk(lists, 0), chunk(text, FRONT - 1))
                    };
                    let mut i = from;
                    while i != to {
                        no_unrolling();
                        let at = strings[i as usize] as usize;
                        next[at].set(links[at].get());
                        i = i.wrapping_add(1);
                    }
                }
            }
            if !last {
                last = true;
                (links, bytes, from, to) = (chunk(lists, 0), chunk(text, FRONT - 1), middle, behind);
                continue;
            }
            // The match of the last string in front of the new bytes may go on in them.
            strings[behind as usize] = NEW as u16 - 1;
            k += 1;
            low += 1;
            if k == TOP - 2 {
                break;
            }
            lists = chunk(near, k * ROOM);
            longer(lists, NEW + count + BEHIND);
            let end = hidden(behind as usize + 1) as u16;
            let mut i = front.wrapping_add(1);
            (middle, behind) = (i, i);
            loop {
                no_unrolling();
                let at = strings[i as usize];
                i = i.wrapping_add(1);
                // Is its match farther away than those of the strings next to it? No match is never farther away, so it's 0 here.
                let link = lists[1 + at as usize].get();
                let link = link.wrapping_add(link >> 15);
                strings[front as usize] = at;
                front = front.wrapping_sub((lists[at as usize].get() < link) as u16);
                strings[behind as usize] = at.wrapping_add(1);
                behind = behind.wrapping_add((lists[2 + at as usize].get() < link) as u16);
                if i == end {
                    break;
                }
            }
            (links, bytes, from, to) = (chunk(lists, 1), chunk(text, FRONT - 2 - k), front.wrapping_add(1), middle);
            last = false;
        }
        // What's in front of the input doesn't matter, so for a small one, this doesn't touch all of the window.
        let start = (first + FRONT as i64).clamp(count as i64, (count + FRONT + NEW) as i64) as usize;
        text.copy_within(start..count + FRONT + NEW, start - count);
        self.at += count;
        self.count = self.count.wrapping_add(count as u16);
        self.first -= count as i64;
    }
}

impl Long {
    /// The nearest and the longest match with more than 16 bytes for each of so many positions, but at most `LONG`, and the bytes there. Behind the
    /// end of the input are zeros without matches. All of the input up to 16 bytes behind the last position must have been given to the finder.
    #[inline(never)]
    pub(super) fn find(&mut self, nearest: &Nearest, input: &[u8], from: usize, size: usize) {
        let links: &[u16; PLACES] = chunk(nearest, (TOP - 3) * NEXT - WINDOW);
        // The offsets of both matches of the position behind this one, and where they end
        let (mut near, mut end, mut far, mut far_end) = (0, 0, NOTHING, 0);
        for i in (0..size.min(LONG)).rev() {
            no_unrolling();
            let at = from + i;
            let (byte, mut offset) = match input.get(at) {
                Some(&byte) => (byte, links[(WINDOW + i) % PLACES] as usize + 1),
                None => (0, NOTHING),
            };
            let (mut len, mut far_len) = (0, 0);
            if offset <= WINDOW {
                let limit = at + MAX_MATCH;
                if offset != near {
                    (near, end) = (offset, at + equal(input, limit, at, offset));
                }
                // Unless the longest match goes on in front of the position behind this one, look for another one.
                if input.get(at.wrapping_sub(far)) != Some(&byte) {
                    (far, far_end) = (offset, end);
                    // A longer match also has each string of 17 bytes in this one, and the one that ends right behind it. So only the places with the
                    // rarest one of them matter, whose next place is the farthest one.
                    let (mut seen, mut rarest, mut most) = (i, 0, 0);
                    for _ in 0..STEPS {
                        no_unrolling();
                        if far_end >= limit {
                            break;
                        }
                        while seen <= far_end + 1 - TOP - from {
                            no_unrolling();
                            let link = links[(WINDOW + seen) % PLACES];
                            if link >= most {
                                (most, rarest, offset) = (link, seen, 0);
                            }
                            seen += 1;
                        }
                        offset += links[(WINDOW + rarest - offset) % PLACES] as usize + 1;
                        // The match can't begin in front of the input.
                        if offset > WINDOW.min(at) {
                            break;
                        }
                        if offset > far {
                            let to = at + equal(input, limit, at, offset);
                            if to > far_end {
                                (far, far_end) = (offset, to);
                            }
                        }
                    }
                }
                len = end.min(limit) - at - 3;
                far_len = far_end.min(limit) - at - 3;
            } else {
                (near, far) = (0, NOTHING);
            }
            // If the nearest one is as long as the longest one, that one is enough.
            self.own[0][i] = if len == far_len { 0 } else { len as u8 };
            self.own[1][i] = byte;
            self.own[2][i] = far_len as u8;
            self.offs[i] = far.wrapping_sub(1) as u16;
        }
    }
}

/// Are all bytes from one place up to another one the same as those that are `offset` bytes in front of them? The last ones come first, 8 at a
/// time, so the ones in front of the first place have to be the same, too.
#[inline(always)]
pub(super) fn same(input: &[u8], from: usize, to: usize, offset: usize) -> bool {
    let mut to = hidden(to);
    while to > from {
        no_unrolling();
        let Some(now) = input.get(..to) else { return false };
        let Some(start) = to.checked_sub(offset) else { return false };
        let Some(before) = now.get(..start) else { return false };
        let Some(now) = now.last_chunk::<8>() else { return false };
        let Some(before) = before.last_chunk::<8>() else { return false };
        if now != before {
            return false;
        }
        to = hidden(to - 8);
    }
    true
}

/// The hash of the first 3 of 4 bytes. If the first two are the same, it has at least 8 bits that are only the same if the third one is, too.
#[inline(always)]
fn hash(string: u32, shift: u32) -> usize {
    (string.wrapping_mul(0x9E37_79B1 << 8) >> (shift % 32)) as u16 as usize
}

/// Links each string of 3 new bytes to the last one with the same hash. Mostly that's a match. This makes a list of all these strings and, behind it,
/// one of those that need another match. Returns where that one ends.
#[inline(always)]
#[allow(clippy::too_many_arguments)]
fn enter(
    new: usize,
    text: &Text,
    table: &mut [u16; 1 << 16],
    lists: &Lists,
    strings: &mut [u16; PLACES],
    number: u16,
    first: i64,
    shift: u32,
) -> u16 {
    let mut searched = new as u16;
    for at in NEW..NEW + new {
        no_unrolling();
        let string = load32(text, FRONT - 2 + at);
        let slot = &mut table[hash(string, shift)];
        let place = number.wrapping_add(at as u16);
        let link = place.wrapping_sub(*slot).wrapping_sub(1);
        *slot = place;
        // Where that string begins, and what is there. If it's too far away or has another hash, the table has had junk, or a number from another
        // time.
        let before = load32(text, FRONT + (at as u16).wrapping_sub(3).wrapping_sub(link) as usize);
        let limit = (at as i64 - 2 - first).min(WINDOW as i64);
        let real = ((link as i64) < limit) & (hash(before, shift) == hash(string, shift));
        let link = choose(real, link, NONE);
        lists[at].set(link);
        lists[ROOM + 1 + at].set(link);
        let differs = real & (before as u16 != string as u16);
        strings[at - NEW] = at as u16;
        strings[searched as usize] = at as u16;
        searched = searched.wrapping_add(differs as u16);
    }
    searched
}

/// The match of a string with one more byte is at least as far away as those of both strings inside it.
#[inline(always)]
fn longer(lists: &Lists, end: usize) {
    let mut at = NEW;
    while at < end {
        no_unrolling();
        let load = |at: usize| chunk::<8, _>(lists, at).each_ref().map(Cell::get);
        let (front, back) = (load(at), load(at + 1));
        let to: &[Cell<u16>; 8] = chunk(lists, ROOM + 1 + at);
        for i in 0..8 {
            to[i].set(front[i].max(back[i]));
        }
        at = hidden(at + 8);
    }
}

#[cfg(test)]
impl Finder {
    /// Puts junk into all that an earlier stream may have changed. What `find` relies on stays true: there is room.
    pub(crate) fn spoil(&mut self, junk: &mut crate::mem::Junk) {
        crate::mem::spoil(self, junk);
        self.at = KEEP + self.at % (ROOM - BEHIND - KEEP);
    }
}
