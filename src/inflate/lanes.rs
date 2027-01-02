//! Decoding one block in several places at once.
//!
//! A decoder has to finish one symbol to know where the next one starts, so it mostly waits for its own table lookups.
//! But a decoder that starts at a wrong bit position soon falls into step with the right one, after about 8 steps on
//! average. So here, [`LANES`] decoders start at evenly spaced positions of the block and run side by side.
//!
//! A lane doesn't write any output, as it knows neither where that would go nor whether its first symbols are right. It
//! only leaves a record per step (see `replay/mod.rs`). It runs on into the next lane's part until it comes to a position where
//! that one has started a step, too: from there on, the next lane's records are right. (With most codes that happens soon,
//! but if nearly all symbols have codes of the same length, it can take long, or forever. `Tables::lanes_fit` is false for
//! the obvious cases, and [`run`] notices the others.) The records of the parts that belong together are then
//! turned into output by the replay.
//!
//! One step is a litlen entry (one or two literals, a length, or a literal and a length), and then the offset, or without a
//! length one more literal if its code is short. The lanes take a batch of steps without a branch. One that comes to a step that
//! the tables can't resolve stays there until the batch is over, and the general way of decoding helps it on.
//!
//! Nobody knows in advance where the block ends, so the lanes start with a guess (see [`Parallel::block`]). One of them will then
//! come to the end. The ones behind it have worked for nothing. If the block is longer than expected, more rounds follow.
use super::DecompressError::{self, NoSpace};
use super::SMALL_LANES;
use super::header::Codes;
use super::input::Input;
use super::joint;
#[cfg(not(all(target_arch = "x86_64", target_feature = "sse2")))]
use super::lanes_plain::{Cpu, Loop, Window, take_steps};
#[cfg(all(target_arch = "x86_64", target_feature = "sse2"))]
use super::lanes_x86::{Cpu, Loop, Window, take_steps};
use super::replay::{self, Records, replay};
use super::single::{self, Output};
use super::step_bits::STEP_MAX;
use super::store::{BATCH, FEW, GROUP, MOST, NUMBERS, Number, PARTS, STRIDE, Store, help, is_end, walk};
use super::tables::*;
use crate::common::{PLAIN_32, no_unrolling, part, part_mut};
use crate::cpu::hidden;
use crate::mem::Reused;
use core::mem::replace;

/// 64-bit ARM has enough registers for the state of six lanes, and CPUs that decode few instructions per cycle are faster with five. Only
/// Apple's cores are so wide that ten are worth it, although some of their state goes through memory.
pub(super) const LANES: usize = if cfg!(all(target_arch = "aarch64", not(target_vendor = "apple"))) { 5 } else { 10 };
const ALL_LANES: u32 = (1 << LANES) - 1;
const BATCH_MIN: u32 = 16;
/// The most bits of input for a round: positions in bytes fit in 16 bits.
const ROUND_BITS: u32 = 8 << 16;
const SEGMENTS_MAX: usize = 64;
/// In the place of the last segment is what comes behind all of them.
const NONE: u32 = SEGMENTS_MAX as u32 - 1;
/// The shortest rest of a segment that is worth sharing with another lane, in bits
const SPLIT_MIN: u32 = 1000;
/// After so many steps, a lane is taken at its word if it says that the block has ended. Most of them have fallen into step
/// then, and the end of the block is a rare symbol even for the others.
const IN_STEP: u32 = 32;
/// A round is over when it has cost so many times as much as the steps that it should take. That is less than 1.5 times for most data, and
/// up to 3 for some. If lanes go on for long without meeting the next one, it is over earlier.
const COST_MAX: u32 = 4;
/// Less than this isn't worth it, in bits of the input. (On Neoverse N2, it takes six times as much as elsewhere.)
pub(super) const INPUT_MIN: u64 = if ARM_SERVER { 48 << 10 } else { 8 << 10 };
/// The same if the input comes in pieces. Then many rounds can be as short as that, and on x86-64, the other loop is 5 to 18% faster there.
const PIECE_MIN: u64 = if cfg!(target_arch = "x86_64") { 10 << 10 } else { INPUT_MIN };
/// Neither are blocks that probably have less bits than this. They start without lanes, which take over if a block turns out to
/// be longer. That is checked whenever there is so much more output.
const BLOCK_MIN: u64 = if ARM_SERVER { 62 << 10 } else { LARGE_MIN << PLAIN_32 as u32 };
const PART: usize = 4096;
/// The shortest round
const ROUND_MIN: u64 = 8 << 10;
/// From so many bits on, a block is worth the larger tables, with two symbols in many entries. On ARM CPUs without lanes and on 32-bit
/// CPUs without SIMD, it has to be twice as long.
const LARGE_MIN: u64 = 12 << 10;
/// If the input comes in pieces, the one where a block starts has to have so many bits for the table of joint.rs, with what was left of the last one.
const PIECE_LEAST: u64 = 1 << 10;
/// A block with less steps isn't worth it, either.
const USEFUL_MIN: u32 = 500;
/// So many steps in vain are all right.
const DEBT_MAX: u32 = 1 << 18;

/// In one go, an output of at least this size has most of its records behind it. They only need memory of their own at the end of the buffer.
/// The rounds are shorter there, so that less than half of it is enough: see [`Less`]. (On ARM, records are larger, so there would be more of
/// these rounds, which costs an M1 4% with 1 MB. So all records have memory of their own there.)
const LARGE: usize = 1000 << 10;
/// But a buffer with more than so many bytes for each bit of the input probably doesn't get full. If records went to its end, the system would
/// have to find memory for them again in each new buffer. So these have their own, too.
const FULL: u64 = 4;
/// Whether [`Less`] has a record for each byte of the output
#[inline(always)]
pub(super) const fn need_less(max: usize) -> bool {
    !HAS_X && max <= LANES * FEW
}

zeroable! {
    /// What the lanes write
    #[repr(C, align(64))]
    pub(crate) struct Lanes {
        /// The records, unless they are behind the output
        store: [Number; NUMBERS],
        /// The end of the input, if the loop needs a copy of it
        window: Window,
    }
}

zeroable! {
    /// The records of a short round, for the end of a large output or for a small one
    #[repr(C, align(64))]
    pub(crate) struct Less { store: [Number; LANES / 3 * PARTS * STRIDE + (PARTS - 1) * STRIDE + LANES % 3 * FEW], }
}

/// A number for each lane. The others aren't used, but so there are no checks for an index that is taken modulo 16.
pub(super) type PerLane = [u32; 16];

/// What the lanes are doing. Positions are in bits from the round's first byte on.
#[repr(C)]
pub(super) struct State {
    /// Where the next step starts
    pub(super) pos: PerLane,
    /// The number of its record
    pub(super) step: PerLane,
    /// Where the next segment starts, or 0 for a lane without work
    goal: PerLane,
    /// Its records start with this one, and there is room for so many, and for [`GROUP`] more.
    pub(super) begin: PerLane,
    pub(super) room: u32,
}

impl State {
    pub(super) const NEW: State = State { pos: [0; 16], step: [0; 16], goal: [0; 16], begin: [0; 16], room: 0 };

    /// Each lane gets room for at least `size` records. As many of them as possible share a bank.
    #[inline(always)]
    pub(super) fn spread(&mut self, size: u32) {
        let size = STRIDE as u32 / (STRIDE as u32 / size).max(1);
        self.room = size - GROUP as u32;
        let (mut begin, mut bank) = (0, 0);
        // (If the compiler knew the number of lanes, it would unroll the loop.)
        for k in 0..hidden(LANES as u32) {
            no_unrolling();
            self.begin[k as usize % 16] = begin;
            begin += size;
            if begin + size > bank + STRIDE as u32 {
                bank += (PARTS * STRIDE) as u32;
                begin = bank;
            }
        }
    }

    /// The one of these lanes that has most left until its goal, and how much that is
    #[inline(always)]
    fn slowest(&self, busy: u32) -> (usize, u32) {
        // Both are in one number.
        let left = |k: usize| self.goal[k].saturating_sub(self.pos[k]) << 4 | k as u32;
        let most = Bits(busy).fold(0, |most, k| most.max(left(k)));
        (most as usize % 16, most >> 4)
    }
}

/// A part of the block that one lane decodes
#[derive(Clone, Copy)]
struct Segment {
    lane: u32,
    /// Its records are those from number `step` to `last`. They go from bit `pos` to `end`. Once the segment in
    /// front has met this one, `step` and `pos` say where. There is always room for [`GROUP`] more records behind them.
    step: u32,
    last: u32,
    pos: u32,
    end: u32,
    /// The segment behind it, or [`NONE`]
    next: u32,
    /// With 32 bytes, its address takes less code.
    _more: [u32; 2],
}

impl Segment {
    /// Whether one of its steps starts at bit `to`. If so, it starts there from now on.
    #[inline(always)]
    fn met(&mut self, w: &Work, store: &Store, to: u32) -> bool {
        count!(meets, 1);
        (self.step, self.pos) = walk(store, w.t, self.step..self.last, self.pos, to);
        self.pos == to
    }
}

/// The numbers of the lanes whose bits are set. (Loops over the lanes use this because the compiler would unroll them otherwise.)
struct Bits(u32);
impl Iterator for Bits {
    type Item = usize;
    #[inline(always)]
    fn next(&mut self) -> Option<usize> {
        let k = self.0.trailing_zeros() as usize % 16;
        self.0 &= self.0.checked_sub(1)?;
        Some(k)
    }
}

/// What a round works on
struct Work<'a> {
    t: &'a Tables<'a>,
    /// The loop, and the input from the round's first byte on
    steps: Loop<'a>,
    /// Steps per bit * 65536
    density: u32,
    /// The most steps in a batch
    batch: u32,
}

impl Work<'_> {
    /// About how many steps there are in so many bits
    fn steps_in(&self, bits: u32) -> u32 {
        (bits as u64 * self.density as u64 >> 16) as u32
    }
}

/// The lanes at work. (On x86, what is in the first 128 bytes takes less code.)
#[repr(C)]
struct Round {
    /// Bit k says whether lane k has work.
    busy: u32,
    /// The number of segments
    num: u32,
    /// The steps of all lanes, and how many of them needed help
    steps: u32,
    helped: u32,
    /// The most that it may cost
    most: u32,
    /// How many more steps it probably takes until all lanes have met the next one, as far as the last look at the slowest one says
    enough: u32,
    /// The segment that each lane works on, or has worked on last
    segment: [u8; 16],
    lanes: State,
    segments: [Segment; SEGMENTS_MAX],
}

impl Round {
    const NEW: Round = Round {
        busy: 0,
        num: 0,
        steps: 0,
        helped: 0,
        most: 0,
        enough: 0,
        segment: [0; 16],
        lanes: State::NEW,
        segments: [Segment { lane: 0, step: 0, last: 0, pos: 0, end: 0, next: 0, _more: [0; 2] }; SEGMENTS_MAX],
    };

    /// Gives a lane something to do: the segment in front of `next`, from bit `pos` on, with records from `step` on. The caller
    /// makes sure that there aren't too many segments.
    fn start(&mut self, lane: u32, step: u32, pos: u32, next: u32) {
        let (k, goal, num) = (lane as usize % 16, self.at(next).pos, self.num);
        *self.at(num) = Segment { lane, step, last: 0, pos, end: 0, next, _more: [0; 2] };
        (self.lanes.pos[k], self.lanes.step[k]) = (pos, step);
        (self.lanes.goal[k], self.segment[k]) = (goal, num as u8);
        self.busy |= 1 << k;
        self.num += 1;
    }

    /// The start of a round: each lane gets the same part of what is between these bits.
    #[inline(always)]
    fn start_all(&mut self, begin: u32, end: u32) {
        let (part, mut pos) = ((end - begin) / LANES as u32, begin);
        for lane in 0..hidden(LANES as u32) {
            no_unrolling();
            let k = lane as usize % 16;
            // The first places of the store are for lanes without work.
            let step = (self.lanes.begin[k] + GROUP as u32).max(BATCH as u32);
            (self.lanes.pos[k], self.lanes.step[k], self.segment[k]) = (pos, step, lane as u8);
            let s = self.at(lane);
            (s.lane, s.step, s.pos, s.next) = (lane, step, pos, lane + 1);
            pos += part;
            self.lanes.goal[k] = pos;
        }
        self.at(LANES as u32 - 1).next = NONE;
        self.at(NONE).pos = pos;
        (self.busy, self.num) = (ALL_LANES, LANES as u32);
    }

    /// What it has cost so far, in steps. Help takes about as long as 32 of them.
    fn cost(&self) -> u32 {
        self.steps + 32 * self.helped
    }

    fn at(&mut self, segment: u32) -> &mut Segment {
        &mut self.segments[segment as usize % SEGMENTS_MAX]
    }
    /// The segment that lane k works on. Its `last` and `end` are only up to date after [`write_down`](Round::write_down).
    fn of(&mut self, k: usize) -> &mut Segment {
        self.at(self.segment[k % 16] as u32)
    }
    #[inline(never)]
    fn write_down(&mut self, lanes: u32) {
        for k in Bits(self.busy & lanes) {
            let (last, end) = (self.lanes.step[k], self.lanes.pos[k]);
            let s = self.of(k);
            (s.last, s.end) = (last, end);
        }
    }

    /// Segment h isn't needed any more, and neither are its records. Returns the one behind it.
    fn drop(&mut self, h: u32) -> u32 {
        let s = self.at(h);
        (s.last, s.end) = (s.step, s.pos);
        let (lane, next) = (s.lane, s.next);
        if self.segment[lane as usize % 16] as u32 == h {
            self.busy &= !(1 << lane);
        }
        next
    }

    /// Lane k has come to the next segment, or to the end of the block. If it has met that segment, its work is done. If not, it
    /// goes on until it does, or until the end if there is none.
    fn join(&mut self, w: &Work, store: &Store, k: usize, is_end: bool) {
        self.write_down(1 << k);
        let Segment { end, mut next, .. } = *self.of(k);
        while next != NONE {
            // What is behind the end of the block isn't needed. (Without the hint, there would be a copy of the loop for that.)
            if !hidden(is_end) {
                let lane = self.at(next).lane;
                self.write_down(1 << lane);
                if prof!(meet, self.at(next).met(w, store, end)) {
                    break;
                }
                // The two can still meet if the other one is working on it, or if this lane isn't behind its last record.
                let s = *self.at(next);
                let is_done = self.segment[s.lane as usize % 16] as u32 != next || self.busy >> s.lane & 1 == 0;
                if end < if is_done { s.end } else { self.at(s.next).pos } {
                    // With some data, no lane ever meets another. So the whole round may only take half as many steps for every 2048 bits
                    // that this one is behind its goal, and that again after each batch.
                    self.most = self.most.wrapping_shr((end - self.lanes.goal[k % 16]) >> 11);
                    return;
                }
                // It went through all of the next segment without meeting it, so that one isn't needed, either.
                count!(failed, 1);
            }
            next = self.drop(next);
            self.lead_to(k, next);
        }
        self.busy &= !(1 << k);
    }

    /// From now on, lane k goes to segment `next`.
    fn lead_to(&mut self, k: usize, next: u32) {
        self.lanes.goal[k] = self.at(next).pos;
        self.of(k).next = next;
    }
}

lanes_fn! {
    /// Lets the idle lanes take over parts of what the slowest ones have left. Returns how much the slowest one has then.
    fn share(r: &mut Round, w: &Work) -> u32 {
        let mut idle = Bits(ALL_LANES & !r.busy);
        loop {
            let (slowest, left) = r.lanes.slowest(r.busy);
            let Some(k) = idle.next() else { return left };
            // Without work, it stays near the start, where it can read safely, and writes to the first places of the store, which nobody reads.
            // So a lane whose room is full doesn't keep the others from going on.
            (r.lanes.pos[k], r.lanes.step[k]) = (0, 0);
            // It takes half of that.
            let part = left / 2;
            // There has to be enough room for its records, behind those that it has written.
            let step = r.of(k).last.max(r.lanes.begin[k]) + GROUP as u32;
            let last = step + w.steps_in(part) + BATCH as u32;
            if part < SPLIT_MIN / 2 || r.num == NONE || last > r.lanes.begin[k] + r.lanes.room {
                continue;
            }
            let (num, pos) = (r.num, r.lanes.goal[slowest] - part);
            let next = r.of(slowest).next;
            r.start(k as u32, step, pos, next);
            r.lead_to(slowest, num);
        }
    }
}

lanes_fn! {
    /// Runs the lanes from bit `begin` to `end`, or to the end of the block if that comes first. Then the segments are in order,
    /// starting with segment 0. It is over early if it costs too much: with some codes, lanes practically never meet, for example if
    /// the data is one match after the other with always the same length and offset, and with others, they need help at every step.
    fn run(r: &mut Round, w: &Work, store: &mut Store, begin: u32, end: u32) {
        r.start_all(begin, end);
        r.most = COST_MAX * w.steps_in(end - begin);
        while r.busy != 0 && r.cost() <= r.most {
            // Don't go on for longer than it probably takes until all of them have met. As long as that is far away, and no lane needs work,
            // nobody has to look for the slowest one again.
            if r.enough < BATCH as u32 || r.busy != ALL_LANES {
                r.enough = w.steps_in(share(w.steps.cpu, r, w)) + BATCH_MIN;
            }
            let (n, stuck) = take_steps(w.steps.cpu, &w.steps, w.t, &mut r.lanes, store, w.batch.min(r.enough));
            if n == 0 {
                break; // There is no input or no room for records left.
            }
            r.enough -= n;
            r.steps += n * LANES as u32;

            let mut ended = 0;
            for k in Bits(stuck & r.busy) {
                r.helped += 1;
                let is_end = help(w.steps.cpu, store, w.t, w.steps.input(), &mut r.lanes, k, n);
                // The first segment starts at the block's real position, so its end is always the real one.
                if is_end && (r.segment[k] == 0 || r.lanes.step[k] - r.of(k).step > IN_STEP) {
                    ended |= 1 << k;
                }
            }
            for k in Bits(r.busy) {
                let is_end = ended >> k & 1 != 0;
                // One of the others may have found out that it isn't needed.
                if (is_end || r.lanes.pos[k] >= r.lanes.goal[k]) && r.busy >> k & 1 != 0 {
                    r.join(w, store, k, is_end);
                }
            }
        }
        r.write_down(ALL_LANES);
        count!(segments, r.num);
        count!(steps, r.steps);
        count!(fixes, r.helped);
    }
}

/// Decodes the blocks of a stream with lanes, where these are worth it. This is what it has to remember between two of them, or
/// between two parts of a block, if the input comes in pieces.
pub(super) struct Parallel {
    /// The bits of the code for the end of this block, or 0 in front of the first one
    end_bits: u32,
    /// How many symbols this block probably has
    symbols: u32,
    /// About how many bits a symbol of this block has, times 1024
    symbol_bits: u32,
    /// The bits of this block so far. When the next one begins, this and `symbol_bits` say how many symbols there were.
    size: u64,
    /// How many bytes of output the last round made from 256 bits
    ratio: u32,
    /// How often lanes needed help in it, for 4096 steps
    helped: u32,
    /// One bit for each of the last rounds in a row that were in vain, up to 6
    failures: u8,
    /// This block and so many more, less one, are decoded without lanes because of that.
    pause: u8,
    /// What the lanes have done in vain so far, in steps, less what has been decoded in the meantime. While this is more than
    /// [`DEBT_MAX`], there are no lanes. Without that, a stream of blocks for which they are of no use would take up to 20 times as long.
    debt: u32,
}

/// Whether there are lanes for this kind of CPU. Where there aren't, nobody finds out anything for them. The unit tests have them everywhere.
pub(super) const EXIST: bool = Loop::WORKS || cfg!(test);

pub(super) fn no_lanes() -> bool {
    !Loop::WORKS || Loop::cpu().is_none()
}

/// Whether this CPU has any
#[cfg(test)]
pub(super) fn are_there() -> bool {
    Loop::WORKS && Loop::cpu().is_some()
}

/// About how many symbols there are in the first block of a stream: as many as in those of zlib and many others
const FIRST: u32 = 16384;

/// Memory for the records, unless there is room for them in the output's buffer. If the larger one is there already, it also serves as the
/// smaller one, so that nobody has both.
type Stores<'a> = (&'a mut Option<Reused<Lanes>>, &'a mut Option<Reused<Less>>);

/// Lets the output go on in a window, if it can have one, because the replay needs more room than there is.
fn widen((lanes, less): Stores, out: &mut Output) -> Option<()> {
    let window = out.window.take()?;
    // Linux's usual allocator may clear the first 100 KB that it gives a program. So the records come first, because nearly all is used of these.
    let _ = if need_less(out.max) && lanes.is_none() {
        Reused::find(less).is_some()
    } else {
        Reused::find(lanes).is_some()
    };
    let window = &mut Reused::find(window)?.window;
    part_mut(window, ..out.at).copy_from_slice(part(out.data, ..out.at));
    let data = replace(&mut out.data, window);
    // (Behind a small output, the caller's buffer is there already.)
    if !SMALL_LANES || out.to.is_none() {
        out.to = Some(data);
    }
    Some(())
}

impl Parallel {
    pub(super) const fn new() -> Parallel {
        Parallel {
            end_bits: 0,
            symbols: 0,
            symbol_bits: 0,
            size: 0,
            ratio: 0,
            helped: 0,
            failures: 0,
            pause: 0,
            debt: 0,
        }
    }

    /// Guesses how many symbols a new block has.
    ///
    /// Nobody knows how long it is. But a compressor makes codes to fit what the block has, and the end comes up once: a code of n
    /// bits for it says that there are about 2^n symbols. There are hardly ever less, and mostly up to four times as many. (If hardly
    /// any other symbol is as rare, it can be a lot more.) Many compressors end a block after always the same number of symbols, so this
    /// one probably has as many as the last one, but not less than its own code says. In front of the first block of a stream, there is no
    /// last one, and many streams are small.
    fn begin(&mut self, codes: &Codes) {
        let end_bits = codes.end_bits;
        let last = replace(&mut self.end_bits, end_bits);
        let about = 1 << (end_bits % 16);
        let mut symbols = if last == 0 {
            FIRST.min(2 * about)
        } else {
            (self.size.min(1 << 21) * 1024 / self.symbol_bits.max(1) as u64) as u32
        };
        if last != end_bits {
            symbols = symbols.max(about);
        }
        self.symbols = symbols;
        self.symbol_bits = 8 << 10; // This is enough to decide.
        if EXIST {
            self.debt = self.debt.saturating_sub((self.size / 2) as u32); // This is too little for more than 1 GB, which doesn't matter.
            // Behind long matches, there can be a block without any. So whatever the last one was like, an empty window has room for a round.
            self.ratio = self.ratio.min(1024);
            self.pause = self.pause.saturating_sub(1);
        }
        self.size = 0;
    }

    /// So many bits are left, or there probably is room for the output of so many. Without that, whatever is behind the stream would count,
    /// too. If the room is all that there ever is, the rest of the block could take more input than so far, but hardly more than its output.
    /// The second value says whether that is enough for lanes.
    #[inline(never)]
    fn left(&self, s: &Input, out: &Output) -> (u64, bool) {
        let room = out.max.saturating_sub(out.at).min(1 << 23) as u32 * 256;
        let (ratio, min) = if s.more { (self.ratio.max(1), PIECE_MIN) } else { (32, INPUT_MIN) };
        let left = s.end.saturating_sub(s.pos).min((room / ratio) as u64);
        (left, left >= min)
    }

    /// About how many bits this block has
    fn expected(&self) -> u64 {
        self.symbols as u64 * self.symbol_bits as u64 >> 10
    }

    /// Decodes a block whose codes are in `t`, with lanes where these are worth it, or as much of it as the input and the room for
    /// the output allow. The next call then goes on there. `is_new` says that this is the first one for the block.
    #[allow(clippy::too_many_arguments)]
    #[inline(always)]
    pub(super) fn block(
        &mut self,
        stores: Stores,
        t: &mut Small,
        large: &mut Option<Reused<Large>>,
        mut is_new: bool,
        is_last: bool,
        s: &mut Input,
        out: &mut Output,
    ) -> Result<(), DecompressError> {
        let is_start = is_new;
        if is_start {
            self.begin(&t.codes);
        }
        // In the loop, this is the size less the position. It wraps around, as the block can start in front of this piece of the input.
        self.size = self.size.wrapping_sub(s.pos);
        let result = loop {
            let max = out.max;
            let (left, is_enough) = self.left(s, out);
            if is_new || is_enough || t.are_small() {
                let expected = self.expected();
                // No block has more than all of the input, and the last one probably ends with it, unless there is much more. If it comes in
                // pieces, that goes for the one where the block starts, if it is as long as the block has to be. If there is another one,
                // nobody knows.
                let is_all = !s.more || is_start && left >> (t.codes.end_bits & 15) >= 4;
                let is_rest = is_all && left < if is_last { 8 * expected } else { expected };
                let size = if is_rest { left } else { expected.max(self.size.wrapping_add(s.pos)) };
                let is_long = size >= BLOCK_MIN;
                let large_min = LARGE_MIN << (PLAIN_32 || ARM_SERVER && Loop::cpu().is_none()) as u32;
                // Near the end of each piece of the input, the table of joint.rs is of no use. If this one is tiny, the next ones probably are, too.
                let can_join = joint::WORKS && s.end >= PIECE_LEAST && out.data.len() >= joint::START && no_lanes();
                // What is left of the input can be too little for that table. Then the block gets the other large one.
                let is_short = joint::HAS_LEAST && is_rest && !s.more && size < joint::LEAST;
                let more = if size >= large_min { Reused::find(large) } else { None };
                if is_new || more.is_some() && t.are_small() {
                    let is_joint = joint::WORKS && more.is_some() && can_join && !is_short;
                    prof!(tables, t.build_for(more, is_joint));
                    is_new = false;
                }
                if is_enough && !(joint::WORKS && t.codes.joint != 0) {
                    if !is_long {
                        // See first whether it is as short as expected.
                        out.max = max.min(out.at + PART);
                    } else if Loop::WORKS
                        && t.codes.lanes_fit
                        && let (Some(large), Some(cpu)) = (large.as_deref_mut(), Loop::cpu())
                        && self.in_lanes(
                            cpu,
                            (&mut *stores.0, &mut *stores.1),
                            &mut Tables { small: t, more: large },
                            is_rest,
                            s,
                            out,
                        )
                    {
                        break Ok(());
                    }
                }
            }
            let (mut more, near) = (large.as_deref_mut(), s.near);
            if joint::WORKS
                && t.codes.joint != 0
                && let Some(more) = more.take()
            {
                prof!(single, joint::run(more.joint(), t, s, out));
            }
            let result = prof!(single, single::decode(t, more.as_deref(), s, out));
            if joint::WORKS && t.codes.joint != 0 {
                s.near = near; // for the next block
            }
            let is_all = out.max == max;
            out.max = max;
            if is_all || result != Err(NoSpace) {
                break result;
            }
        };
        self.size = self.size.wrapping_add(s.pos);
        result
    }

    /// Decodes the rest of a block for as long as lanes are worth it. `is_rest` says that it probably is all that is left of the input.
    /// Returns whether it has ended. If it hasn't, what is left (maybe all of it) has to be decoded in another way, which also finds out
    /// what is wrong with invalid data.
    #[cfg_attr(not(target_arch = "x86_64"), inline(never))] // Which one is smaller depends on the CPU.
    #[allow(clippy::too_many_arguments)]
    fn in_lanes(
        &mut self,
        cpu: Cpu,
        stores: Stores,
        t: &mut Tables,
        is_rest: bool,
        s: &mut Input,
        out: &mut Output,
    ) -> bool {
        loop {
            let (left, is_enough) = self.left(s, out);
            // If a block is mostly long matches, most of the work is copying, which the other loop does with less steps in between.
            if !is_enough || self.pause > 0 || self.debt > DEBT_MAX || t.matches[2] > 1 << 15 {
                return false;
            }
            debug_assert!(out.at <= out.max, "the end of the block would look as if everything had fit");
            if out.data.len() < size_of::<replay::Window>() && widen((&mut *stores.0, &mut *stores.1), out).is_none() {
                return false;
            }
            if !t.is_ready {
                prof!(tables, build_for_lanes(cpu, t));
            }
            self.symbol_bits = t.symbol_bits; // This is more exact.
            // Somewhat more than expected: the end then nearly always is in the last lane's part. If the block is longer than that, nobody
            // knows how much, so each round goes on for a part of what has been.
            let done = self.size.wrapping_add(s.pos); // (see `block`)
            let expected = (self.expected() / 20 * 21).checked_sub(done).unwrap_or(done / 2);
            let way = if is_rest { left } else { expected.min(left) };
            if let Some(has_ended) = self.round(cpu, (&mut *stores.0, &mut *stores.1), t, way, s, out) {
                return has_ended;
            }
        }
    }

    /// One round of that, for up to so many bits. Returns whether the block has ended, or `None` if there should be another round.
    #[cfg_attr(not(target_arch = "aarch64"), inline(never))]
    fn round(
        &mut self,
        cpu: Cpu,
        (lanes, less): Stores,
        t: &mut Tables,
        way: u64,
        s: &mut Input,
        out: &mut Output,
    ) -> Option<bool> {
        // The records have room for a round of this length even if every step is only one symbol, and for some local differences, too.
        let round_max = (((MOST - 3 * BATCH) * LANES) as u32 / 64 * self.symbol_bits / 16).min(ROUND_BITS / 4 * 3);
        let mut way = way.max(ROUND_MIN).min(round_max as u64) as u32;
        let (at, max, mut data) = (out.at, out.max, &mut *out.data);
        // Short rounds have a third of the room for records. Their lanes need a bit more of it for their part, or else they too often have to stop
        // just before their goal. If that has just happened to the first one, all that the others did was in vain, so this round is shorter.
        let short = round_max / 64 * (20 - 4 * (self.failures & 1) as u32);
        // For a large output, the records go to the end of the buffer if there probably is enough room for the output of a short round, with as
        // much of it for each bit as in the last one. Half of it has to fit in front of the records, because the output of the other half can go
        // where the first ones have been. If there isn't enough after all, the next round goes on where this one stops. The last one may have
        // had no output, which says nothing about this one, so there is always room for the longest group and the margin of the replay. That's also
        // needed for a round without any bits: if a block has nothing but its end, nobody expects more.
        let is_behind = !HAS_X & (max >= LARGE) & (max as u64 <= FULL * s.end);
        let front = max.saturating_sub(at + size_of::<[Number; NUMBERS]>() + 4480);
        let room = front.min(1 << 22) as u32 * 512 / self.ratio.max(1);
        let is_short = !HAS_X & lanes.is_none() & need_less(max) | is_behind & (room <= way.min(short));
        // Where the output has to end, which is where the store begins if that is behind it, and the first record there
        let (mut to, mut from) = (max, 0);
        let (mut store, window): (Store, &mut Window) = if is_short | is_behind {
            let store: &mut [Number] = if is_short {
                way = way.min(short);
                if let Some(lanes) = lanes {
                    &mut lanes.store
                } else if let Some(less) = Reused::find(less) {
                    &mut less.store
                } else {
                    return Some(false);
                }
            } else {
                let Some((front, behind)) = data.split_last_chunk_mut::<{ size_of::<[Number; NUMBERS]>() }>() else {
                    return Some(false);
                };
                (to, data, way) = (front.len(), front, way.min(room));
                behind.as_chunks_mut().0
            };
            // (Without `x`, a store can have any length, and the loop needs no window.)
            #[allow(clippy::useless_conversion)] // Elsewhere, both are arrays, and this has to compile there, too.
            let (Ok(store), Ok(none)) = (store.try_into(), (&mut [][..]).try_into()) else { return Some(false) };
            (store, none)
        } else {
            let Some(lanes) = Reused::find(lanes) else { return Some(false) };
            (&mut lanes.store, &mut lanes.window)
        };
        debug_assert!(at <= to, "the records would be where the output is finished");
        let mut o = Output::new(data, at, to);
        let data = part(s.data, (s.pos >> 3) as usize..);
        let begin = s.pos as u32 & 7; // Positions are in bits from the round's first byte on.
        let base = s.pos - begin as u64;
        let last = (s.end - base).min(ROUND_BITS as u64) as u32 - 64;
        let end = (begin + way).min(last - BATCH_MIN * STEP_MAX);
        let last = last.min(end + BATCH as u32 * STEP_MAX);
        let Some(steps) = Loop::new(cpu, data, last, window) else { return Some(false) };
        let w = Work {
            t,
            steps,
            density: 65536 * 820 / self.symbol_bits.max(1), // A step has about 1.25 symbols.
            // Short batches cost time between them. In long ones, a lane that is stuck has to wait for longer. This is close to the best
            // length, which is about the square root of 8 * the number of steps for each time that a lane needs help.
            batch: (BATCH as u32).saturating_sub(self.helped).max(BATCH_MIN),
        };
        let mut r = Round::NEW;
        // A lane can need more records than the others.
        let size = w.steps_in(way) / (LANES as u32 * 4 / 5) + (4 * BATCH - BATCH / 2) as u32;
        r.lanes.spread(size.min(if is_short { FEW } else { MOST } as u32));
        count!(rounds, 1);
        prof!(lanes, run(cpu, &mut r, &w, &mut store, begin, end));
        self.helped = (r.helped << 12) / r.steps.max(1);

        // Follow the right track from segment to segment.
        let (mut g, mut useful) = (0, 0);
        let end = loop {
            let v = *r.at(g);
            if v.step < from {
                break None; // The output has got to its records.
            }
            let records = Records::new(store, v.step - from..v.last - from);
            let done = prof!(replay, replay(cpu, t, &t.small.codes.constants.rows, records, &mut o)) as u32;
            useful += done;
            let i = v.step + done;
            if i < v.last {
                // The end of the block belongs to it, but whatever else it was, somebody else has to look at. Nearly always, there
                // is nothing behind it.
                let is_end = hidden(is_end(&store, i - from));
                // The output has come to the records. It can go on where the first ones have been. (With `&`, the compiler doesn't copy what follows.)
                if !HAS_X & (to != max) & !is_end & (i - from >= 256) {
                    r.at(g).step = i;
                    to += (i - from) as usize * size_of::<Number>();
                    from = i;
                    let at = o.at;
                    let (data, behind) = out.data.split_at_mut(to);
                    #[allow(clippy::useless_conversion, irrefutable_let_patterns)] // Elsewhere, both are arrays.
                    let Ok(rest) = behind.as_chunks_mut().0.try_into() else { return Some(false) };
                    (o, store) = (Output::new(data, at, to), rest);
                    continue;
                }
                s.pos = base + (v.end - walk(&store, t, i - from + is_end as u32..v.last - from, 0, u32::MAX).1) as u64;
                // If there may only be no more room in front of the records, there is another round.
                break if is_end || to == max { Some(is_end) } else { None };
            }
            s.pos = base + v.end as u64;
            if v.next == NONE || r.at(v.next).pos != v.end {
                break None;
            }
            g = v.next;
        };
        count!(useful, useful);
        let output = o.at - replace(&mut out.at, o.at);
        self.ratio = ((output as u32) << 8) / ((s.pos - base) as u32).max(1);
        #[cfg(test)]
        tests::FROM_LANES.set(tests::FROM_LANES.get() + output);
        let has_ended = end == Some(true);
        // Was most of the work for nothing? Lanes are worse than none if less than an eighth of the steps is useful. If a short
        // block has ended, it has to be half of them, because there was other work, too.
        let least = if has_ended && useful < USEFUL_MIN { 2 } else { 8 };
        let is_in_vain = least * useful <= r.cost();
        self.failures = if is_in_vain { (self.failures << 1 | 1) & 0x3f } else { 0 };
        // Once can be bad luck. If it happens again and again, do without lanes for a while.
        self.pause = (self.failures + 1) >> 2;
        // One step of the other loop takes about as long as 8.
        self.debt = (self.debt + r.cost()).saturating_sub(8 * useful);
        end
    }
}

#[cfg(test)]
mod tests {
    use super::super::input::{PAD, Rest, peek};
    use super::super::store::{get, set};
    use super::*;
    use crate::common::{EOB, WINDOW_SIZE};
    use crate::cpu::limit_cpu_features;
    use crate::mem::zeroed;
    use crate::{Compressor, Format};
    use alloc::vec::Vec;
    use core::cell::Cell;

    std::thread_local! {
        /// The bytes of output that lanes have made in this thread
        pub(super) static FROM_LANES: Cell<usize> = const { Cell::new(0) };
    }

    /// Pseudo-random numbers below `n`
    struct Random(u64);
    impl Random {
        fn below(&mut self, n: usize) -> usize {
            self.0 = self.0.wrapping_mul(0xd134_2543_de82_ef95).wrapping_add(1);
            ((self.0 >> 32) * n as u64 >> 32) as usize
        }
    }

    /// The code lengths of `used` of `num` symbols: a complete code, more or less skewed, or as flat as possible
    fn code(rng: &mut Random, num: usize, used: usize) -> Vec<u8> {
        let mut leaves = alloc::vec![1u8, 1];
        let skew = rng.below(5);
        while leaves.len() < used {
            let tries = (0..=skew).map(|_| rng.below(leaves.len()));
            let deep = tries.max_by_key(|&i| leaves[i]).unwrap();
            let i = if skew == 4 { (0..leaves.len()).min_by_key(|&i| leaves[i]).unwrap() } else { deep };
            if leaves[i] < 15 {
                leaves[i] += 1;
                leaves.push(leaves[i]);
            }
        }
        let mut lens = alloc::vec![0; num];
        while let Some(&n) = leaves.last() {
            let i = rng.below(num);
            if lens[i] == 0 && !(num == 288 && i > 285) {
                lens[i] = n;
                leaves.pop();
            }
        }
        lens
    }

    /// The memory for the tables of a block
    struct Memory(Box<Small>, Option<Reused<Large>>);
    impl Memory {
        fn new() -> Memory {
            Memory(zeroed().unwrap(), Reused::new())
        }
        fn set(&mut self, mut lens: Vec<u8>, offset: Vec<u8>) {
            lens.extend(offset);
            self.0.codes.set(288, 318, |sym| lens[sym] as usize);
        }
        fn build(&mut self) -> Tables<'_> {
            let Memory(small, large) = self;
            small.build(large.as_deref_mut());
            Tables { small, more: large.as_deref_mut().unwrap() }
        }
    }

    /// Two outputs in which each of the first 32 KB says where it is: in one the low part of that, in the other the high one
    struct Outputs([Vec<u8>; 2]);
    impl Outputs {
        fn new() -> Outputs {
            let size = size_of::<replay::Window>().max(WINDOW_SIZE + 512);
            Outputs([0, 8].map(|shift| (0..size).map(|i| (i >> shift) as u8).collect()))
        }
        /// What a step writes behind them, or `None` if it returns that it is the end of the block, or invalid
        fn after(&mut self, mut step: impl FnMut(&mut [u8], &mut usize) -> bool) -> Option<[Vec<u8>; 2]> {
            let mut is_done = false;
            let new = self.0.each_mut().map(|out| {
                let mut at = WINDOW_SIZE;
                is_done = step(out, &mut at);
                out[WINDOW_SIZE..at].to_vec()
            });
            is_done.then_some(new)
        }
    }

    /// Room for the records of any round, and for a copy of the input's end
    fn room() -> Box<Lanes> {
        zeroed().unwrap()
    }

    /// Behind the records of a segment, there is nothing that is left of another one.
    #[test]
    fn behind_a_segment() {
        let mut memory = room();
        let mut store: Store = &mut memory.store;
        for n in 1..=2 * GROUP {
            (0..4 * GROUP).for_each(|i| set(&mut store, i as u32, [!0; 3]));
            let Records { from, to, .. } = Records::new(store, 5..5 + n as u32);
            assert_eq!((from, to), (5, 5 + n.next_multiple_of(GROUP)));
            assert!((5 + n..to).all(|i| get(&store, i as u32) == [0; 3]));
        }
    }

    /// Whether the lanes get their tables for a large block with these codes, if there is so much debt
    fn get_tables(litlen: Vec<u8>, debt: u32) -> Option<bool> {
        let mut memory = Memory::new();
        memory.set(litlen, code(&mut Random(1), 30, 20));
        let mut t = memory.build();
        let (data, mut bytes) = (alloc::vec![0x55; 80_000 + PAD], alloc::vec![0; 1 << 17]);
        let max = bytes.len();
        let (mut s, mut out) = (Input::new(&data, 0, Rest::Short), Output::new(&mut bytes, 0, max));
        let mut p = Parallel { debt, symbols: 20_000, symbol_bits: 8 << 10, ..Parallel::new() };
        p.in_lanes(Loop::cpu()?, (&mut None, &mut None), &mut t, false, &mut s, &mut out);
        Some(t.is_ready)
    }

    /// Without lanes, nobody needs their tables. That is so while the debt is too high, and where most symbols are long matches.
    #[test]
    fn no_tables_without_lanes() {
        let usual = code(&mut Random(1), 288, 200);
        let mut long = alloc::vec![0; 288];
        long[..15].fill(6);
        long[EOB] = 6;
        long[283..286].fill(2);
        if let Some(built) = get_tables(usual.clone(), DEBT_MAX) {
            assert!(built);
            assert_eq!(
                [(usual, DEBT_MAX + 1), (long, 0)].map(|(litlen, debt)| get_tables(litlen, debt)),
                [Some(false); 2]
            );
        }
    }

    /// Lanes that start anywhere in random data, with random codes, leave the records that single steps would.
    #[test]
    fn records_are_right() {
        let (rounds, batches) = if cfg!(miri) { (2, 2) } else { (40, 6) };
        let mut rng = Random(1);
        let mut outputs = Outputs::new();
        let (mut memory, mut other) = (room(), room());
        let Lanes { store, window, .. } = &mut *memory;
        let (mut store, mut one): (Store, Store) = (store, &mut other.store);
        let mut tables = Memory::new();
        for round in 0..rounds {
            let (litlen, offset) = (2 + rng.below(280), 2 + rng.below(28));
            tables.set(code(&mut rng, 288, litlen), code(&mut rng, 30, offset));
            let mut t = tables.build();
            let Some(cpu) = Loop::cpu() else { return }; // There is none on x86-64 without AVX2.
            build_for_lanes(cpu, &mut t);
            let data: Vec<u8> = (0..5000).map(|_| rng.below(256) as u8).collect();
            let steps = Loop::new(cpu, &data, data.len() as u32 * 8 - 64, window).unwrap();
            let mut sizes: Vec<u32> = (1..batches).map(|_| 8 * (1 + rng.below(BATCH / 8)) as u32).collect();
            sizes.push(BATCH as u32);
            // All lanes share as few banks as possible, or have one each. Every other time, the last records are as far behind as they can be.
            let room = sizes.iter().sum::<u32>();
            let mut lanes = State::NEW;
            lanes.spread([room + GROUP as u32, MOST as u32][round / 2 % 2]);
            for k in 0..LANES {
                lanes.pos[k] = rng.below(8000) as u32;
                lanes.step[k] = lanes.begin[k] + [0, lanes.room - room][round % 2];
            }
            for n in sizes {
                let (mut pos, first) = (lanes.pos, lanes.step);
                let (taken, stuck) = take_steps(cpu, &steps, &t, &mut lanes, &mut store, n);
                assert_eq!(taken, n);
                for k in 0..LANES {
                    let at_end = stuck >> k & 1 != 0 && help(cpu, &mut store, &t, &data, &mut lanes, k, n);
                    let (mut end, mut is_one) = (false, false);
                    let (first, last) = (first[k], lanes.step[k]);
                    assert!(last > first && last <= first + n);
                    for i in first..last {
                        let b = peek(&data, pos[k] as u64);
                        let view = t.small.view(Some(t.more));
                        // Where the tables say nothing, the lane was stuck, and got help with the last steps: one symbol each.
                        let e = t.litlen[b as usize % (1 << LITLEN_BITS)];
                        is_one |= t.step_bits[(e & ROW) as usize | (b >> (e & 63)) as u8 as usize].is_multiple_of(64);
                        let step = if is_one { Step::from(view.symbol(b)) } else { view.step(b) };
                        let is_valid = step.len == 0 || step.offset != 0;
                        let mut bits = if is_valid { step.bits } else { 1 };
                        let mut literals = (step.entry >> 16).to_le_bytes()[..step.num_literals].to_vec();
                        // With literals that fit in an entry, there can be another one.
                        if MORE_LITERALS
                            && !is_one
                            && let Step { len: 0, num_literals: 1.., bits: 1..=12, .. } = step
                            && let (e, _) = t.small.codes.litlen().find(LONG, b >> bits)
                            && let (literal, n @ 1..=8, 1) = ((e >> 16) as u8, e & 63, e >> 6 & 3)
                        {
                            literals.push(literal);
                            bits += n;
                        }
                        let expected = outputs.after(|out, at| {
                            if !is_valid {
                                return false;
                            }
                            let start = *at + literals.len();
                            out[*at..start].copy_from_slice(&literals);
                            if start + step.len == *at {
                                return false; // the end of the block
                            }
                            *at = start + step.len;
                            for i in start..*at {
                                out[i] = out[i - step.offset];
                            }
                            true
                        });
                        let found = outputs.after(|out, at| {
                            let max = out.len();
                            let mut o = Output::new(out, *at, max);
                            // A copy, because what is behind these records can change.
                            set(&mut one, 0, get(&store, i));
                            let done = replay(cpu, &t, &t.small.codes.constants.rows, Records::new(one, 0..1), &mut o);
                            *at = o.at;
                            done > 0
                        });
                        assert_eq!(found, expected, "round {round}, lane {k}, step {i}");
                        end = i + 1 == last && is_valid && expected.is_none();
                        assert!(!is_valid || end == is_end(&store, i));
                        assert_eq!(walk(&store, &t, i..i + 1, 0, u32::MAX), (i + 1, bits));
                        pos[k] += bits;
                    }
                    assert_eq!((pos[k], end, is_one), (lanes.pos[k], at_end, stuck >> k & 1 != 0));
                }
            }
        }
    }

    /// However many records a round needs, no two lanes have places in common, and all of them are in the banks that it takes.
    #[test]
    fn lanes_have_room() {
        for size in 4 * BATCH..=MOST + 1 {
            let mut lanes = State::NEW;
            lanes.spread(size as u32);
            let all = lanes.room as usize + GROUP;
            assert!(all >= size.min(MOST));
            let mut parts: Vec<_> =
                (0..LANES * PARTS).map(|i| lanes.begin[i / PARTS] as usize + i % PARTS * STRIDE).collect();
            parts.sort_unstable();
            parts.push(NUMBERS);
            assert!(parts.windows(2).all(|p| p[0] + all <= p[1]), "{size} records");
        }
    }

    /// On x86-64, the store can be a part of the caller's buffer. The loop doesn't write behind it, whatever the lanes say about their room.
    #[test]
    #[cfg(all(target_arch = "x86_64", target_feature = "sse2"))]
    fn nothing_behind_the_store() {
        let Some(cpu) = Loop::cpu() else { return };
        let mut memory = room();
        memory.store.fill([!0; 4]);
        let mut tables = Memory::new();
        tables.set(alloc::vec![9; 288], alloc::vec![5; 30]);
        let t = tables.build();
        let data = alloc::vec![0; 1000];
        let steps = Loop::new(cpu, &data, data.len() as u32 * 8 - 64, &mut memory.window).unwrap();
        let mut lanes = State::NEW;
        lanes.spread(MOST as u32);
        lanes.step = lanes.begin;
        let (mut store, behind) = memory.store.split_at_mut(NUMBERS / 2);
        assert_eq!(take_steps(cpu, &steps, &t, &mut lanes, &mut store, BATCH as u32), (0, 0));
        assert!(behind.iter().all(|&v| v == [!0; 4]));
    }

    /// Idle lanes get work for as long as there is room for another segment. The last place belongs to what is behind all of them.
    #[test]
    fn segments_run_out() {
        let Some(cpu) = Loop::cpu() else { return };
        let mut memory = room();
        let mut tables = Memory::new();
        tables.set(alloc::vec![9; 288], alloc::vec![5; 30]);
        let t = tables.build();
        let data = alloc::vec![0; 100];
        let steps = Loop::new(cpu, &data, data.len() as u32 * 8 - 64, &mut memory.window).unwrap();
        let w = Work { t: &t, steps, density: 256, batch: 0 };
        for free in 1..LANES as u32 + 2 {
            let mut r = Round::NEW;
            r.lanes.spread(MOST as u32);
            r.at(NONE).pos = ROUND_BITS;
            r.num = NONE - free;
            r.start(0, 0, 0, NONE);
            share(cpu, &mut r, &w);
            assert_eq!((r.num, r.at(NONE).pos), (NONE.min(NONE - free + LANES as u32), ROUND_BITS));
            assert_eq!(r.busy.count_ones(), free.min(LANES as u32));
        }
    }

    /// Lanes without work don't keep the others from going on when their room is full, and don't touch what they have written.
    #[test]
    fn idle_lanes_need_no_room() {
        let Some(cpu) = Loop::cpu() else { return };
        let mut memory = room();
        let Lanes { store, window, .. } = &mut *memory;
        let mut tables = Memory::new();
        tables.set(alloc::vec![9; 288], alloc::vec![5; 30]);
        let t = tables.build();
        let data = alloc::vec![0; 1000];
        let steps = Loop::new(cpu, &data, data.len() as u32 * 8 - 64, window).unwrap();
        let w = Work { t: &t, steps, density: 256, batch: 0 };
        let mut r = Round::NEW;
        r.lanes.spread(MOST as u32);
        for k in 0..LANES {
            r.start(k as u32, r.lanes.begin[k] + BATCH as u32, 0, NONE);
            r.of(k).last = r.lanes.begin[k] + r.lanes.room;
        }
        r.busy = 1;
        let mut store: Store = store;
        store.fill([!0; 4]);
        share(cpu, &mut r, &w);
        assert_eq!((r.num, r.busy), (LANES as u32, 1));
        assert_eq!(take_steps(cpu, &w.steps, &t, &mut r.lanes, &mut store, BATCH as u32).0, BATCH as u32);
        for (i, part) in store.chunks(STRIDE).enumerate() {
            let used = if i < PARTS { 2 * BATCH } else { 0 };
            assert!(part[used..].iter().all(|&v| v == [!0; 4]));
        }
    }

    #[derive(Clone, Copy, PartialEq, Debug)]
    enum Way {
        Single,
        Lanes,
        Any,
    }

    /// Random blocks come out the same as without lanes, even if these meet late or never. With too little room for the output,
    /// that is what the error says.
    #[test]
    fn blocks_are_right() {
        let (blocks, bytes) = if cfg!(miri) { (1, 0) } else { (300, 20000) };
        let mut rng = Random(2);
        let mut tables = Memory::new();
        let mut lanes: Option<Reused<Lanes>> = Reused::new();
        let mut in_vain = 0;
        for block in 0..blocks {
            let (used, offsets) = (2 + rng.below(285), 2 + rng.below(28));
            let (mut litlen, offset) = (code(&mut rng, 288, used), code(&mut rng, 30, offsets));
            // The end of the block should come late.
            let last = (0..288).max_by_key(|&i| litlen[i]).unwrap();
            litlen.swap(EOB, last);
            tables.set(litlen, offset);
            let num = 3000 + rng.below(bytes + 1);
            let mut data: Vec<u8> = (0..num).map(|_| rng.below(256) as u8).collect();
            data.resize(num + PAD, 0);
            // About how many symbols it has. That is wrong, of course.
            let symbols = [0, rng.below(1000), rng.below(20000)][block % 3] as u32;

            // The end of the block or what is wrong with it, the output, and how much of that comes from the lanes
            let mut decode = |way: Way, room: usize| {
                let mut s = Input::new(&data, 0, Rest::Short);
                let max = WINDOW_SIZE + room;
                let mut out = alloc::vec![7; max.max(size_of::<replay::Window>())];
                let mut o = Output::new(&mut out, WINDOW_SIZE, max);
                let mut parallel = Parallel::new();
                let mut result = Err(NoSpace);
                if way == Way::Any {
                    // what the last block would have left
                    (parallel.size, parallel.symbol_bits) = ((symbols ^ FIRST) as u64, 1024);
                    parallel.end_bits = tables.0.codes.end_bits;
                    let Memory(small, large) = &mut tables;
                    result =
                        parallel.block((&mut lanes, &mut None), small, large, true, block % 2 != 0, &mut s, &mut o);
                } else if way == Way::Lanes
                    && let (mut t, Some(cpu)) = (tables.build(), Loop::cpu())
                    && parallel.left(&s, &o).1
                    && parallel.in_lanes(cpu, (&mut lanes, &mut None), &mut t, block % 4 == 0, &mut s, &mut o)
                {
                    result = Ok(());
                }
                let made = o.at - WINDOW_SIZE;
                if result == Err(NoSpace) {
                    result = {
                        let t = tables.build();
                        single::decode(t.small, Some(t.more), &mut s, &mut o)
                    };
                }
                let at = o.at;
                out.truncate(at);
                (result.map(|_| s.pos), out, made)
            };
            let enough = 1 << 19;
            let expected = decode(Way::Single, enough);
            in_vain += (decode(Way::Lanes, enough).2 == 0 && num as u64 * 8 >= INPUT_MIN) as usize;
            let len = expected.1.len() - WINDOW_SIZE;
            let less = rng.below(len + 1);
            for (way, room) in [Way::Lanes, Way::Any].into_iter().flat_map(|w| [(w, enough), (w, less)]) {
                let (result, out, _) = decode(way, room);
                // If the input is also wrong or too short behind what there is room for, either error is right.
                let right = if room < len { [Err(NoSpace), expected.0.and(Err(NoSpace))] } else { [expected.0; 2] };
                assert!(right.contains(&result), "block {block}, {way:?}: {result:?} instead of {right:?}");
                // Before an error is noticed, there can be a few more or less literals.
                let num = if result.is_ok() { len } else { len.min(out.len() - WINDOW_SIZE) };
                assert!(out[WINDOW_SIZE..][..num] == expected.1[WINDOW_SIZE..][..num], "block {block}, {way:?}");
            }
        }
        // If this CPU can't run them, such as in Miri, that's always.
        assert!(!Loop::WORKS || Loop::cpu().is_none() || in_vain < 1 + blocks / 10, "{in_vain}");
    }

    /// A short message at the start of a stream doesn't keep the lanes away from what follows, however it was flushed.
    #[test]
    fn short_message_first() {
        if !Loop::WORKS || Loop::cpu().is_none() || cfg!(miri) {
            return;
        }
        // The bits of a raw stream up to where it stops with `end`, and how much of its output comes from the lanes
        let decode = |stream: &[u8], plain: &[u8], end: Result<(), DecompressError>| {
            let data = [stream, &[0; PAD]].concat();
            let mut out = alloc::vec![0; plain.len()];
            let mut o = Output::new(&mut out, 0, plain.len());
            FROM_LANES.set(0);
            let mut place = super::super::Place::new(Format::Raw);
            assert_eq!(super::super::Decompressor::new().engine.run(&mut place, &data, Rest::Short, &mut o), end);
            assert!(out == plain);
            let bits = 0..place.pos as usize;
            (bits.map(|i| stream[i / 8] >> (i % 8) & 1).collect::<Vec<u8>>(), FROM_LANES.get())
        };
        let mut rng = Random(3);
        let words: Vec<Vec<u8>> =
            (0..1000).map(|_| (0..2 + rng.below(8)).map(|_| b'a' + rng.below(26) as u8).collect()).collect();
        let mut compressor = Compressor::new(6).unwrap();
        let (mut made, mut all) = (0, 0);
        for case in 0..36 {
            let mut plain: Vec<u8> =
                (0..[1, 50, 100, 200, 500, 3000][case % 6]).map(|_| b'0' + rng.below(10) as u8).collect();
            let mut message = compressor.compress_to_vec(Format::Raw, &plain);
            message[0] &= !1; // It isn't the last block.
            let mut stream = decode(&message, &plain, Err(DecompressError::Truncated)).0;
            match case / 6 % 3 {
                0 => {}                                             // Z_BLOCK
                1 => stream.extend([0, 1, 0, 0, 0, 0, 0, 0, 0, 0]), // Z_PARTIAL_FLUSH: an empty static block
                _ => {
                    // Z_SYNC_FLUSH and Z_FULL_FLUSH: an empty stored one
                    stream.extend([0; 3]);
                    stream.resize(stream.len().next_multiple_of(8), 0);
                    stream.extend([0; 16]);
                    stream.extend([1; 16]);
                }
            }
            let mut text = Vec::new();
            while text.len() < 200_000 {
                match rng.below(2) {
                    0 => (0..rng.below(8)).for_each(|_| text.push(b'0' + rng.below(10) as u8)),
                    _ => text.extend(&words[rng.below(words.len()).min(rng.below(words.len()))]),
                }
                text.push(b" ,.:\n"[rng.below(5)]);
            }
            stream.extend(decode(&compressor.compress_to_vec(Format::Raw, &text), &text, Ok(())).0);
            plain.extend(text);
            let bytes: Vec<u8> = stream.chunks(8).map(|b| b.iter().rev().fold(0, |all, bit| all << 1 | bit)).collect();
            made += decode(&bytes, &plain, Ok(())).1;
            all += plain.len();
        }
        // ARM servers begin a block without lanes if it isn't clear that it is a long one.
        assert!(made > all / 10 * if ARM_SERVER { 8 } else { 9 }, "{made} of {all} bytes");
    }

    /// Of many small streams in a piece of the input, one behind the other, none gets lanes, whatever comes behind it.
    #[test]
    fn small_streams() {
        if !Loop::WORKS || Loop::cpu().is_none() || cfg!(miri) {
            return;
        }
        let mut rng = Random(5);
        let words: Vec<Vec<u8>> =
            (0..300).map(|_| (0..2 + rng.below(8)).map(|_| b'a' + rng.below(26) as u8).collect()).collect();
        for size in [500, 1500] {
            let mut compressor = Compressor::new(6).unwrap();
            let (mut all, mut texts) = (Vec::new(), Vec::new());
            for _ in 0..40 {
                let mut text = Vec::new();
                while text.len() < size {
                    text.extend(&words[rng.below(words.len()).min(rng.below(words.len()))]);
                    text.push(b' ');
                }
                let packed = compressor.compress_to_vec(Format::Gzip, &text);
                assert!((200..1000).contains(&packed.len()), "{} bytes", packed.len());
                all.extend(packed);
                texts.push(text);
            }
            for piece in [1500, 2500, 4096, 8192, all.len()] {
                let (mut d, mut at, mut out) = (super::super::StreamDecompressor::new(Format::Gzip), 0, [0; 4096]);
                for (i, text) in texts.iter().enumerate() {
                    FROM_LANES.set(0);
                    d.reset(Format::Gzip);
                    let mut made = 0;
                    while d.result().is_err() {
                        let p = d.decompress(&all[at..all.len().min(at + piece)], &mut out[made..]).unwrap();
                        (at, made) = (at + p.read, made + p.written);
                    }
                    assert!(out[..made] == text[..]);
                    // In front of the first one, nobody knows that they are small.
                    assert!(i == 0 || FROM_LANES.get() == 0, "stream {i} of {size} bytes, in pieces of {piece}");
                }
                assert_eq!(at, all.len());
            }
        }
    }

    /// On CPUs without lanes, a block has the table of joint.rs if the output is large enough, and what is left of the input, unless that comes in tiny
    /// pieces. On ARM, that is all. In WebAssembly, less is enough if more of the input comes later, or if there is more than the block probably needs.
    /// Otherwise, a block has the other large table, and so does one of literals. That one can also be shorter.
    #[test]
    fn blocks_without_lanes() {
        if !joint::WORKS {
            return;
        }
        // The end of the block has 11 bits, and nearly half of the other symbols are matches, or none.
        let codes = [257, 128].map(|first| {
            let mut litlen = alloc::vec![0; 288];
            litlen[..8].fill(4);
            litlen[8..15].copy_from_slice(&[5, 6, 7, 8, 9, 10, 11]);
            litlen[EOB] = 11;
            litlen[first..first + 7].fill(4);
            litlen
        });
        let [matches, literals] = &codes;
        let data = alloc::vec![0; 1 << 16];
        let mut memory = Memory::new();
        // `last` is how many bits the block in front of this one had, and `start` is where this one begins in the input.
        let mut table_from = |start: u64, litlen: &Vec<u8>, bits: u64, rest: Rest, room: usize, last: u64| {
            memory.set(litlen.clone(), alloc::vec![5; 30]);
            let Memory(small, large) = &mut memory;
            let mut bytes = alloc::vec![0; room];
            let mut p = Parallel { end_bits: 11, size: last, symbol_bits: 8 << 10, ..Parallel::new() };
            let input = &data[..(start + bits) as usize / 8 + PAD];
            let (mut s, mut out) = (Input::new(input, start, rest), Output::new(&mut bytes, 0, room));
            let result = p.block((&mut None, &mut None), small, large, true, false, &mut s, &mut out);
            // All of the input are literals with 4 bits.
            assert_eq!((result, out.at), (Err(DecompressError::Truncated), bits as usize / 4));
            match small.are_small() {
                true => "small",
                false if small.codes.joint == 0 => "large",
                false => "joint",
            }
        };
        let mut table = |litlen: &Vec<u8>, bits, rest, room, last| table_from(0, litlen, bits, rest, room, last);
        const START: usize = joint::START;
        let least = joint::LEAST.max(LARGE_MIN << ARM_SERVER as u32);
        limit_cpu_features(0);
        if no_lanes() {
            assert_eq!(table(matches, least, Rest::Short, START, 1 << 16), "joint");
            let other = if joint::HAS_LEAST { "large" } else { "small" };
            assert_eq!(table(matches, least - 8, Rest::Short, START, 1 << 16), other);
            assert_eq!(table(matches, 1 << 16, Rest::Short, START - 1, 1 << 17), "large");
            assert_eq!(table(literals, least, Rest::Short, START, 1 << 16), "large");
            assert_eq!(table(matches, PIECE_LEAST, Rest::Unknown, START, 1 << 16), "joint");
            assert_eq!(table(matches, PIECE_LEAST - 8, Rest::Unknown, START, 1 << 16), "large");
            if joint::HAS_LEAST {
                assert_eq!(table(literals, least - 8, Rest::Short, START, 1 << 16), "large");
                assert_eq!(table(matches, least - 8, Rest::Unknown, START, 1 << 16), "joint");
                assert_eq!(table(matches, 1 << 16, Rest::Short, START, least - (2 << 10)), "joint");
            }
            // It doesn't matter how little is left of a longer piece.
            assert_eq!(table_from(PIECE_LEAST - 8, matches, 8, Rest::Unknown, START, 1 << 16), "joint");
        }
        limit_cpu_features(!0);
    }

    fn words(size: usize) -> Vec<u8> {
        let mut rng = Random(6);
        let words: Vec<Vec<u8>> =
            (0..1000).map(|_| (0..2 + rng.below(8)).map(|_| b'a' + rng.below(26) as u8).collect()).collect();
        let mut text = Vec::new();
        while text.len() < size {
            text.extend(&words[rng.below(words.len()).min(rng.below(words.len()))]);
            text.push(b' ');
        }
        text
    }

    /// If the larger block is there already, nobody gets the smaller one, too. But what changes behind an output doesn't depend on that.
    #[test]
    fn one_block_for_records() {
        if HAS_X || !Loop::WORKS || Loop::cpu().is_none() || cfg!(miri) {
            return;
        }
        let text = words(3 * LARGE / 2);
        for level in [1, 6] {
            let mut d = super::super::Decompressor::new();
            for (size, room) in [(100_000, 100_000), (6500, 6500), (LARGE, LARGE), (LARGE, text.len())] {
                let packed = Compressor::new(level).unwrap().compress_to_vec(Format::Raw, &text[..size]);
                let mut out = alloc::vec![7; room];
                FROM_LANES.set(0);
                assert_eq!(d.decompress(Format::Raw, &packed, &mut out).unwrap().written, size);
                assert!(out[..size] == text[..size]);
                assert!(FROM_LANES.get() > size / 2, "level {level}: {} of {size} bytes", FROM_LANES.get());
                assert!(d.engine.parts.less.is_none(), "level {level}, {size} bytes");
                let mut other = alloc::vec![7; room];
                assert!(super::super::Decompressor::new().decompress(Format::Raw, &packed, &mut other).is_ok());
                assert!(out == other, "level {level}, {size} bytes, room for {room}");
            }
        }
    }

    /// A part with nothing but long matches doesn't keep the lanes away from the blocks behind it. (ARM servers want more bits for them.)
    #[test]
    fn room_behind_long_matches() {
        let mut memory = Memory::new();
        memory.set(code(&mut Random(1), 288, 200), code(&mut Random(1), 30, 20));
        let t = memory.build();
        let (data, mut window) = (alloc::vec![0; 65536 + PAD], alloc::vec![0; 4 * WINDOW_SIZE]);
        let max = window.len() - single::ROOM;
        let (s, out) = (Input::new(&data, 0, Rest::Unknown), Output::new(&mut window, WINDOW_SIZE, max));
        let mut p = Parallel { ratio: 255 << 8, ..Parallel::new() };
        assert!(!p.left(&s, &out).1);
        p.begin(&t.small.codes);
        assert!(p.left(&s, &out).1 || ARM_SERVER);
    }

    /// If the first lane of a short round has no room for all of its records, the next round is shorter. So it can get to its end with data
    /// where one of the same length couldn't.
    #[test]
    fn shorter_after_one_in_vain() {
        let Some(cpu) = Loop::cpu() else { return };
        if HAS_X {
            return; // There are no short rounds.
        }
        // The zeros of the input are literals with 1 bit. Half of all symbols should have 8 or 9.
        let mut litlen = alloc::vec![0; 288];
        litlen[129..EOB].fill(8);
        (litlen[0], litlen[EOB], litlen[257]) = (1, 9, 9);
        let mut offset = alloc::vec![0; 30];
        offset[..2].fill(1);
        let mut memory = Memory::new();
        memory.set(litlen, offset);
        let mut t = memory.build();
        build_for_lanes(cpu, &mut t);
        let (data, mut bytes) = (alloc::vec![0; 80_000 + PAD], alloc::vec![7; size_of::<replay::Window>()]);
        let mut better = 0;
        // If symbols seem to have so many bits, the part of each lane has a few more records than there is room for. A step takes 3 bits here,
        // and lanes only meet if the distance between them is a multiple of that. So the shorter round isn't always better.
        for symbol_bits in (3300..4000).step_by(16) {
            let mut p = Parallel { symbol_bits, ..Parallel::new() };
            let (mut s, mut out) = (Input::new(&data, 0, Rest::Short), Output::new(&mut bytes, 0, LANES * FEW));
            let [first, second] = [0; 2].map(|_| {
                let at = out.at;
                p.round(cpu, (&mut None, &mut None), &mut t, 1 << 18, &mut s, &mut out);
                (p.failures, out.at - at)
            });
            assert_eq!(first.0, 1, "{symbol_bits}");
            better += (second.0 == 0 && second.1 > 2 * first.1) as u32;
        }
        assert!(better > 10, "{better} times");
    }

    /// Behind a round without any output, nobody knows how much the next one has. So however near the records are, it makes some.
    #[test]
    fn room_in_front_of_records() {
        let Some(cpu) = Loop::cpu() else { return };
        if HAS_X {
            return;
        }
        // The zeros of the input are matches of 258 bytes, which need the most room.
        let (mut litlen, mut offset) = (alloc::vec![0; 288], alloc::vec![0; 30]);
        litlen[..3].fill(3);
        (litlen[EOB], litlen[285]) = (3, 1);
        offset[..2].fill(1);
        let mut memory = Memory::new();
        memory.set(litlen, offset);
        let mut t = memory.build();
        build_for_lanes(cpu, &mut t);
        let (data, mut bytes) = (alloc::vec![0; 80_000 + PAD], alloc::vec![0; LARGE]);
        for front in (0..10_000).step_by(50) {
            let at = LARGE - size_of::<[Number; NUMBERS]>() - front;
            let (mut s, mut out) = (Input::new(&data, 0, Rest::Short), Output::new(&mut bytes, at, LARGE));
            let mut p = Parallel { symbol_bits: 8 << 10, ..Parallel::new() };
            p.round(cpu, (&mut None, &mut None), &mut t, 1 << 18, &mut s, &mut out);
            assert!(out.at > at, "{front} bytes in front of them");
        }
    }

    /// A large output has the records behind it, and at its end in a smaller block. So it doesn't need the larger one, and neither does a small
    /// output.
    #[test]
    fn memory_for_records() {
        if !Loop::WORKS || Loop::cpu().is_none() || cfg!(miri) {
            return;
        }
        let mut rng = Random(4);
        let mut text: Vec<u8> = Vec::new();
        while text.len() < 3 * LARGE / 2 {
            (0..1 + rng.below(6)).for_each(|_| text.push(b'a' + rng.below(16) as u8));
            let from = text.len() - 1 - rng.below(text.len().min(30_000));
            (from..from + 3 + rng.below(12)).for_each(|i| text.push(text[i]));
        }
        for level in [1, 6] {
            for size in [6000, 40_000, 100_000, LARGE - 1, LARGE, LARGE + 100_000, text.len()] {
                let is_less = need_less(size) || !HAS_X && size >= LARGE;
                if size == 6000 && !is_less {
                    continue; // (ARM servers have no lanes for so little.)
                }
                let packed = Compressor::new(level).unwrap().compress_to_vec(Format::Raw, &text[..size]);
                let (mut out, mut d) = (alloc::vec![0; size], super::super::Decompressor::new());
                FROM_LANES.set(0);
                let done = d.decompress(Format::Raw, &packed, &mut out).unwrap();
                assert!((done.read, done.written) == (packed.len(), size) && out == text[..size]);
                let made = FROM_LANES.get();
                // (see `short_message_first`)
                assert!(made > size / 10 * if ARM_SERVER { 5 } else { 7 }, "level {level}: {made} of {size} bytes");
                let parts = &d.engine.parts;
                assert_eq!([parts.lanes.is_some(), parts.less.is_some()], [!is_less, is_less], "{size} bytes");
            }
        }
    }
}
