//! Compares the match finder with a simple version of it.
use super::find::{self, Long, NONE, TOP};
use super::*;
use crate::deflate::tests::{Random, random_case};
use crate::mem::{Junk, spoil};
use std::vec;
use std::vec::Vec;

impl Best {
    /// Puts junk into all that an earlier stream may have changed.
    pub(crate) fn spoil(&mut self, junk: &mut Junk) {
        self.passes.lens.check();
        spoil(self, junk);
        self.finder.spoil(junk);
        self.passes.lens.repair();
        // Nothing is ever in front of the first block, and only this one goes on.
        (self.passes.ends[0], self.passes.fronts[1]) = (0, [0; SYMBOLS + 8]);
        // Nothing is ever written behind the last row of a lane.
        self.passes.work.wanted()[0] = [0; LANES];
        self.passes.prices.ways[price::WAYS][price::SINGLE..].fill(0);
        for segment in &mut self.passes.segments {
            segment.rows[0] = [[0; LANES]; segment::ENTRIES];
        }
    }
}

fn cases() -> impl Iterator<Item = (u64, Vec<u8>)> {
    let (seeds, most) = if cfg!(miri) { (2, 300) } else { (60, usize::MAX) };
    let case = move |seed| (seed, random_case(seed).input.into_iter().take(most).collect());
    (1..=seeds).map(case).filter(|c: &(u64, Vec<u8>)| !c.1.is_empty())
}

/// The offsets - 1 of the nearest matches of so many bytes, or `NONE`
fn nearest(input: &[u8], l: usize) -> Vec<u16> {
    let mut last = std::collections::HashMap::new();
    (0..input.len())
        .map(|i| {
            let before = input.get(i..i + l).and_then(|bytes| last.insert(bytes, i)).filter(|at| i - at <= WINDOW_SIZE);
            before.map_or(NONE, |at| (i - at - 1) as u16)
        })
        .collect()
}

#[test]
fn finds_the_nearest_matches() {
    let mut finder: Heap<Finder> = Heap::new().unwrap();
    let mut long: Heap<Long> = Heap::new().unwrap();
    let same = |input: &[u8], i: usize, offset: usize, end: usize| {
        (i..end.min(i + MAX_MATCH)).take_while(|&k| input[k] == input[k - offset]).count()
    };
    for (seed, input) in cases().step_by(if cfg!(miri) { 1 } else { 2 }) {
        let mut r = Random::new(seed);
        let mut junk = Random::new(seed + 1000);
        finder.spoil(&mut |bytes| bytes.fill_with(|| junk.next() as u8));
        finder.start(0);
        finder.grow(16 + r.below(5) as u32);
        let real: Vec<Vec<u16>> = (3..=TOP).map(|l| nearest(&input, l)).collect();
        // The input comes in parts. Each region begins a bit in front of the end of the last one, where strings weren't complete.
        let (mut from, mut done) = (0, 0);
        while from < input.len() {
            let end = (from + 1 + r.size(MOST * SEGMENT)).max(done).min(input.len());
            if finder.place(end) + find::BEHIND > find::ROOM {
                let by = finder.place(from) - find::KEEP;
                finder.slide(by);
            }
            for piece in input[done..end].chunks(1 + r.below(find::PART)) {
                // The size of the table only matters for the time.
                if r.below(3) == 0 {
                    let least = finder.shift;
                    finder.grow(16 + r.below(least as usize - 15) as u32);
                }
                finder.find(piece);
            }
            done = end;
            for l in 3..=TOP {
                for i in from..end {
                    let want = if i + l <= end { real[l - 3][i] } else { NONE };
                    assert_eq!(finder.links(l)[finder.place(i)], want, "case {seed}: {l} bytes at {i}");
                }
            }
            // A part of a stream begins with up to a window of what came before it.
            let start = from.saturating_sub(WINDOW_SIZE + r.below(100));
            finder.start(end - start);
            for first in (from..end).step_by(find::CHUNK) {
                long.find(finder.nearest(first - start), &input[start..end], first - start, find::CHUNK);
                for i in first..first + find::CHUNK {
                    let [near, byte, far] = [0, 1, 2].map(|entry| long.own[entry][i - first] as usize);
                    let (want, link) =
                        if i < end { (input[i], finder.links(TOP)[finder.place(i - start)]) } else { (0, NONE) };
                    assert_eq!(byte, want as usize, "case {seed}: the byte at {i}");
                    if link == NONE {
                        assert_eq!((near, far, long.offs[i - first]), (0, 0, NONE), "case {seed}: a long match at {i}");
                        continue;
                    }
                    let len = same(&input, i, link as usize + 1, end) - 3;
                    // If the nearest one is as long as the longest one, that one is enough.
                    assert_eq!(near, if len == far { 0 } else { len }, "case {seed}: the nearest one at {i}");
                    let offset = long.offs[i - first] as usize + 1;
                    assert!(far + 3 <= same(&input, i, offset, end), "case {seed}: the longest one at {i}");
                }
            }
            finder.start(end);
            from = if end == input.len() { end } else { end - r.below(end - from).min(600) };
        }
    }
}

std::thread_local!(
    /// So many links has the finder looked at.
    pub(super) static STEPS: core::cell::Cell<usize> = const { core::cell::Cell::new(0) }
);

/// In a long run of zeros, the links of a few zeros lead through each byte of it. A match that goes on with another byte isn't there, but strings
/// with a few zeros behind such a byte have links that go there directly. The finder has to try both.
#[test]
fn walks_end_soon() {
    // Behind each run, there are shorter ones with each of these bytes in front of them and behind them.
    let input = |run: usize, bytes: usize| {
        let (mut input, mut byte) = (Vec::new(), 0);
        for _ in 0..if cfg!(miri) { 1 } else { 500_000 / (run + 150 * bytes) } {
            input.resize(input.len() + if cfg!(miri) { 300 } else { run }, 0);
            for _ in 0..if cfg!(miri) { 3 } else { bytes } {
                byte = byte % 255 + 1;
                for zeros in 2..17 {
                    input.push(byte);
                    input.resize(input.len() + zeros, 0);
                }
                input.push(byte);
            }
        }
        input
    };
    // Every pair of two bytes with so many zeros between them, but each of them only once in a window
    let pairs = |zeros: usize| {
        let pair =
            |i: usize| [vec![1 + (i % 90) as u8], vec![0; zeros], vec![100 + (i % 90 + i / 90) as u8 % 90]].concat();
        (0..if cfg!(miri) { 30 } else { 20_000 }).flat_map(pair).collect()
    };
    let inputs = [input(8000, 163), input(16_384, 108), input(24_000, 57), pairs(2), pairs(5), pairs(11)];
    let mut finder: Heap<Finder> = Heap::new().unwrap();
    for (i, input) in inputs.into_iter().enumerate() {
        finder.start(0);
        STEPS.set(0);
        for from in (0..input.len()).step_by(find::PART) {
            finder.see(&input, from, input.len().min(from + find::PART));
        }
        let steps = STEPS.get() / input.len();
        assert!(steps < 100, "input {i}: {steps} steps for each byte");
    }
}
