//! Random streams: valid ones, and some with exactly one mistake
use super::harness::small;
use super::rng::Rng;
use super::stream::*;

/// How the symbols of a block are chosen
#[derive(Clone, Copy, Debug)]
enum Choice {
    /// As often as their codes are made for
    Fitting,
    /// All that have a code are as likely as the others.
    Any,
    /// A match every so many symbols
    MatchEvery(usize),
    /// The same symbols for a while
    Repeat,
    /// Matches with the longest codes and the most extra bits, and a few literals: the longest, or any
    Longest,
    /// One or two that take as little input as possible
    Shortest,
}

/// Writes symbols of a block
pub struct Filler<'a> {
    c: &'a Codes,
    choice: Choice,
    literals: Vec<usize>,
    lengths: Vec<usize>,
    offsets: Vec<usize>,
    litlen: Option<Sampler>,
    offset: Option<Sampler>,
    /// How often extra bits are all 0 or all 1, once in so many times
    extreme: usize,
    /// Like that, how often a match goes back as far as possible
    far: usize,
}

impl<'a> Filler<'a> {
    pub fn new(r: &mut Rng, c: &'a Codes) -> Filler<'a> {
        let choice = match r.below(13) {
            0..4 => Choice::Fitting,
            4..6 => Choice::Any,
            6..8 => Choice::MatchEvery(r.pick(&[1, 1, 2, 3, 10, 100, 1000])),
            8..10 => Choice::Repeat,
            10..12 => Choice::Longest,
            _ => Choice::Shortest,
        };
        Filler::with(r, c, choice)
    }

    fn with(r: &mut Rng, c: &'a Codes, choice: Choice) -> Filler<'a> {
        let fitting = matches!(choice, Choice::Fitting);
        let mut literals: Vec<usize> = c.litlen.symbols().filter(|&s| s < EOB).collect();
        let mut lengths: Vec<usize> = c.litlen.symbols().filter(|&s| s > EOB && s < 286).collect();
        let mut offsets: Vec<usize> = c.offset.symbols().filter(|&s| s < 30).collect();
        if matches!(choice, Choice::Longest | Choice::Shortest) {
            let longest = matches!(choice, Choice::Longest);
            let order = |bits: u8| if longest { !bits } else { bits };
            literals.sort_by_key(|&s| order(c.litlen.len[s]));
            let any = longest && r.one_in(2);
            if any {
                r.shuffle(&mut literals);
            }
            lengths.sort_by_key(|&s| order(c.litlen.len[s] + LENGTHS[s - 257].1));
            offsets.sort_by_key(|&s| order(c.offset.len[s] + OFFSETS[s].1));
            let num = if longest { 2 } else { 1 };
            literals.truncate(r.range(0, if any { 8 } else { num + 1 }));
            lengths.truncate(num);
            offsets.truncate(num);
        }
        Filler {
            c,
            choice,
            literals,
            lengths,
            offsets,
            litlen: fitting.then(|| Sampler::new(&c.litlen)),
            offset: fitting.then(|| Sampler::new(&c.offset)),
            extreme: r.pick(&[3, 20, 1000]),
            far: r.pick(&[3, 20, 1000]),
        }
    }

    fn extra(&self, r: &mut Rng, bits: u8) -> u32 {
        let max = (1 << bits) - 1;
        if r.one_in(self.extreme) { r.pick(&[0, max as u32]) } else { r.range(0, max) as u32 }
    }

    /// Any match that has codes. Its offset can be too large.
    fn any_match(&self, r: &mut Rng, len_sym: usize) -> Option<Match> {
        let offset_sym = match &self.offset {
            Some(s) => (0..20).find_map(|_| s.pick(r).filter(|&s| s < 30))?,
            None if self.offsets.is_empty() => return None,
            None => r.pick(&self.offsets),
        };
        let len_extra = self.extra(r, LENGTHS[len_sym - 257].1);
        Some(Match { len_sym, len_extra, offset_sym, offset_extra: self.extra(r, OFFSETS[offset_sym].1) })
    }

    /// Writes about `count` symbols, as long as the output has room.
    pub fn fill(&mut self, r: &mut Rng, s: &mut Stream, count: usize, max_out: usize) {
        let (mut last_sym, mut last_match, mut done, mut failed) = (None, None, usize::MAX, 0);
        for _ in 0..count {
            let room = max_out.saturating_sub(s.out.len());
            failed = if s.out.len() == done { failed + 1 } else { 0 };
            done = s.out.len();
            if room == 0 || failed == 50 {
                return;
            }
            if failed == 30 && !self.literals.is_empty() {
                // No match fits. That is so at the start and at the end.
                s.literal(self.c, r.pick(&self.literals) as u8);
                continue;
            }
            let (literals, lengths) = (!self.literals.is_empty(), !self.lengths.is_empty() && !self.offsets.is_empty());
            let sym = match (self.choice, last_sym) {
                (Choice::Repeat, Some(sym)) if !r.one_in(50) => sym,
                (Choice::Fitting, _) => match self.litlen.as_ref().unwrap().pick(r) {
                    Some(s) => s,
                    None => continue,
                },
                (Choice::MatchEvery(n), _) if lengths && r.one_in(n) => r.pick(&self.lengths),
                (Choice::MatchEvery(_), _) if literals => r.pick(&self.literals),
                _ => {
                    let k = r.below(self.literals.len() + self.lengths.len());
                    match self.literals.get(k).or_else(|| self.lengths.get(k - self.literals.len())) {
                        Some(&s) => s,
                        None => return, // The end is the only symbol.
                    }
                }
            };
            if sym < EOB {
                s.literal(self.c, sym as u8);
                (last_sym, last_match) = (Some(sym), None);
                continue;
            }
            if sym == EOB || sym > 285 {
                continue;
            }
            let again = last_match.filter(|m: &Match| m.len_sym == sym && !r.one_in(100));
            let Some(mut m) = again.or_else(|| self.any_match(r, sym)) else { continue };
            if done > 0 && r.one_in(self.far) {
                // The first byte of the output, or of the window
                let far = Match::new(3, done.min(32768));
                if self.c.offset.has(far.offset_sym) {
                    m = Match { offset_sym: far.offset_sym, offset_extra: far.offset_extra, ..m };
                }
            }
            if m.offset() > done {
                // Any other that is possible here
                let first = |s: usize| OFFSETS[s].0 as usize;
                let possible = self.offsets.iter().copied().filter(|&s| first(s) <= done);
                let k = r.below(possible.clone().count());
                let Some(offset_sym) = possible.clone().nth(k) else { continue };
                let max = ((1 << OFFSETS[offset_sym].1) - 1).min(done - first(offset_sym));
                m = Match { offset_sym, offset_extra: r.range(0, max) as u32, ..m };
            }
            if m.len() <= room {
                s.matched(self.c, m);
                (last_sym, last_match) = (Some(sym), Some(m));
            }
        }
    }
}

/// Writes about `count` symbols, of one kind or of several, one after the other. Then some parts of the block take far more
/// input per symbol than others, and decoders that work in several places at once don't get on equally fast.
fn fill(r: &mut Rng, s: &mut Stream, c: &Codes, count: usize, max_out: usize) {
    let parts = if count < 1000 { 1 } else { r.pick(&[1, 1, 1, 1, 2, 3, 10, 40]) };
    for _ in 0..parts {
        Filler::new(r, c).fill(r, s, count.div_ceil(parts), max_out);
    }
}

/// How many symbols a block gets
fn block_size(r: &mut Rng) -> usize {
    match r.below(12) {
        0 => r.below(4),
        1..6 => r.skewed(6000),
        6..8 => r.range(1000, 12_000),
        8 => 16383, // like zlib's
        _ => r.range(5000, 70_000),
    }
}

/// The start of a stream with so much output that there can be a match with any offset behind it
pub fn window(r: &mut Rng) -> Stream {
    let (mut s, mut data) = (Stream::new(), vec![0; 32768]);
    r.fill(&mut data);
    s.stored(false, 0, &data);
    s
}

/// A valid stream with up to `max_out` bytes of output
pub fn valid(r: &mut Rng, max_out: usize) -> Stream {
    let s = if max_out >= 1 << 16 && r.one_in(4) { window(r) } else { Stream::new() };
    valid_behind(r, s, max_out)
}
/// The same with this at the start
pub fn valid_behind(r: &mut Rng, mut s: Stream, max_out: usize) -> Stream {
    let tiny = r.one_in(12);
    // Every block has tables, which take long to build in Miri.
    let num = match (tiny, small()) {
        (true, false) => r.range(5, 200),
        (true, true) => 5,
        (false, _) => 1 + r.skewed(6),
    };
    let mut codes = None;
    for i in 0..num {
        let size = if tiny { r.skewed(12) } else { block_size(r) };
        block(r, &mut s, &mut codes, i + 1 == num, size, max_out);
    }
    s.finish();
    s
}

/// A valid stream that is a single dynamic block with about so many bytes of output
pub fn large_block(r: &mut Rng, size: usize) -> Stream {
    loop {
        let mut s = Stream::new();
        let c = Codes::random(r);
        s.begin(true, 2);
        s.header(r, &c);
        fill(r, &mut s, &c, size, size);
        // Some codes have nothing but the end, or no literal to start with.
        if s.out.len() > size / 2 {
            s.end(&c);
            s.finish();
            return s;
        }
    }
}

/// A valid stream with large blocks that have very short codes for a few symbols. In some of their parts there is nothing
/// else, so the same amount of input holds many more symbols there than these codes let expect.
pub fn uneven(r: &mut Rng, max_out: usize) -> Stream {
    let mut s = Stream::new();
    for last in [false, true] {
        let c = loop {
            let c = Codes::random(r);
            if c.litlen.symbols().any(|s| s != EOB && c.litlen.len[s] <= 2) {
                break c;
            }
        };
        s.begin(last, 2);
        s.header(r, &c);
        for _ in 0..r.range(1, 8) {
            let mut f = if r.one_in(2) { Filler::with(r, &c, Choice::Shortest) } else { Filler::new(r, &c) };
            let (end, mut done) = (s.pos() + (1 << r.range(10, 17)), usize::MAX);
            while s.pos() < end && s.out.len() != done {
                done = s.out.len();
                f.fill(r, &mut s, 100, max_out);
            }
        }
        s.end(&c);
    }
    s.finish();
    s
}

/// A long static block, sometimes behind one that ends near the place where decoders may treat the rest in another way. Unless it is
/// `right`, there is a symbol that doesn't exist somewhere in the long one, and `out` is what comes in front of that.
pub fn long_static(r: &mut Rng, right: bool) -> Stream {
    let (mut s, c) = (Stream::new(), Codes::fixed());
    if r.one_in(2) {
        s.begin(false, 1);
        Filler::new(r, &c).fill(r, &mut s, 4000, 4000);
        let size = 4096 + r.range(0, 15) - 4;
        while s.out.len() < size {
            s.literal(&c, r.below(256) as u8);
        }
        s.end(&c);
    }
    s.begin(true, 1);
    let mut good = None;
    for part in 0..4 {
        let (mut f, size) = (Filler::new(r, &c), r.range(1000, 20_000));
        f.fill(r, &mut s, size, (part + 1) << 18);
        s.mark();
        if part == 1 && !right {
            good = Some(s.out.len());
            let symbol = r.pick(&[30, 31, 286, 287]);
            if symbol < EOB {
                s.code(&c.litlen, 257);
                s.code(&c.offset, symbol);
            } else {
                s.code(&c.litlen, symbol);
            }
            // Otherwise it could look like a stream that ends too early.
            (0..100).for_each(|_| s.literal(&c, 0));
        }
    }
    s.end(&c);
    s.finish();
    s.out.truncate(good.unwrap_or(usize::MAX));
    s
}

/// Writes a block of any type. `codes` are those of the block before.
pub fn block(r: &mut Rng, s: &mut Stream, codes: &mut Option<Codes>, last: bool, size: usize, max_out: usize) {
    if r.one_in(8) {
        let size = if r.one_in(10) { r.pick(&[0, 65535, 65534]) } else { r.skewed(3000) };
        let mut data = vec![0; size.min(max_out.saturating_sub(s.out.len()))];
        r.fill(&mut data);
        let padding = r.below(128) as u32;
        s.stored(last, padding, &data);
        return;
    }
    let c = match codes.take() {
        Some(c) if r.one_in(5) => c,
        Some(c) if r.one_in(5) => c.vary(r),
        _ if r.one_in(7) => Codes::fixed(),
        _ => Codes::random(r),
    };
    s.begin(last, if c.fixed { 1 } else { 2 });
    if !c.fixed {
        s.header(r, &c);
    }
    fill(r, s, &c, size, max_out);
    s.end(&c);
    *codes = Some(c);
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mistake {
    BlockType,
    StoredSize,
    Header(HeaderFault),
    /// Too many codes, or too few
    LitlenCode,
    OffsetCode,
    NoEnd,
    /// Symbols that only static blocks have a code for
    LitlenSymbol,
    OffsetSymbol,
    /// The offset goes back behind the start of the output.
    Offset,
    /// The offset has no code.
    NoOffset,
}
pub const MISTAKES: [Mistake; 15] = [
    Mistake::BlockType,
    Mistake::StoredSize,
    Mistake::Header(HeaderFault::LitlenCount),
    Mistake::Header(HeaderFault::OffsetCount),
    Mistake::Header(HeaderFault::PreCode),
    Mistake::Header(HeaderFault::NoPreCode),
    Mistake::Header(HeaderFault::RepeatFirst),
    Mistake::Header(HeaderFault::TooLong),
    Mistake::LitlenCode,
    Mistake::OffsetCode,
    Mistake::NoEnd,
    Mistake::LitlenSymbol,
    Mistake::OffsetSymbol,
    Mistake::Offset,
    Mistake::NoOffset,
];

/// A stream with one mistake somewhere. Everything else is right, so that a decoder that doesn't notice the mistake has a
/// chance to go on up to the end. `out` is what comes in front of the mistake.
pub fn invalid(r: &mut Rng, mistake: Mistake, max_out: usize) -> Stream {
    let mut s = Stream::new();
    let mut codes = None;
    // No offset is too large behind that.
    let before = if mistake == Mistake::Offset { max_out.min(32767) } else { max_out };
    for _ in 0..r.skewed(4) {
        let size = block_size(r);
        block(r, &mut s, &mut codes, false, size, before);
    }
    if mistake == Mistake::OffsetSymbol && max_out >= 100_000 && r.one_in(2) {
        // Offsets over 32768 would still be inside of the output.
        for _ in 0..2 {
            s.stored(false, 0, &super::data::any(r, 40_000));
        }
    }

    let last = r.one_in(2);
    let mut c = if r.one_in(3) { Codes::fixed() } else { Codes::random(r) };
    let mut good = s.out.len();
    // The header, which has the mistake or not
    match mistake {
        Mistake::BlockType => {
            s.begin(last, 3);
            match r.below(3) {
                0 => c = Codes::fixed(),
                1 => {
                    if c.fixed {
                        c = c.vary(r);
                    }
                    s.header(r, &c);
                }
                _ => {
                    s.align(0);
                    s.put(0xffff << 16, 32);
                    c = Codes::fixed();
                }
            }
        }
        Mistake::StoredSize => {
            let (n, bit) = (r.skewed(65536), r.below(16));
            s.begin(last, 0);
            s.align(0);
            s.put(n as u32, 16);
            s.put(!n as u32 ^ 1 << bit, 16);
            s.bytes.extend(super::data::any(r, n));
        }
        Mistake::Header(_) | Mistake::LitlenCode | Mistake::OffsetCode | Mistake::NoEnd => {
            let repeat = mistake == Mistake::Header(HeaderFault::RepeatFirst);
            for _ in 0..1000 {
                c = Codes::random(r);
                let enough = c.litlen.symbols().count() >= 3 && c.offset.symbols().count() >= 3;
                let zeros = c.litlen.len[..3] == [0; 3] || !repeat;
                if enough && zeros && c.litlen.last() != EOB {
                    break;
                }
            }
            let (mut litlen, mut offset) = (c.litlen.len.clone(), c.offset.len.clone());
            // Too few codes or too many: without the last one, the others stay the same; a single one that is longer than
            // one bit; one more of the longest ones; or any change.
            let change = |r: &mut Rng, len: &mut Vec<u8>, code: &mut Code, only: usize| {
                match r.below(4) {
                    0 => len[code.last()] = 0,
                    1 => {
                        len.fill(0);
                        len[only] = r.range(2, 15) as u8;
                    }
                    2 if len.contains(&0) => {
                        let s = (0..len.len()).find(|&s| len[s] == 0).unwrap();
                        len[s] = len[code.last()];
                    }
                    _ => {
                        let s = r.below(len.len());
                        len[s] = (len[s] + r.range(1, 15) as u8) % 16;
                        return;
                    }
                }
                *code = Code::new(len.clone());
            };
            let mut fault = None;
            match mistake {
                Mistake::Header(f) => fault = Some(f),
                Mistake::LitlenCode => change(r, &mut litlen, &mut c.litlen, EOB),
                Mistake::OffsetCode => change(r, &mut offset, &mut c.offset, 0),
                _ => {
                    // The end's code goes to another symbol.
                    let other = (0..286).find(|&s| litlen[s] == 0);
                    litlen.swap(EOB, other.unwrap_or(0));
                    litlen[EOB] = 0;
                    c.litlen = Code::new(litlen.clone());
                }
            }
            s.begin(last, 2);
            s.lengths(r, &litlen, &offset, fault);
        }
        _ => {
            match mistake {
                Mistake::LitlenSymbol | Mistake::OffsetSymbol => c = Codes::fixed(),
                Mistake::NoOffset => {
                    if c.fixed || c.litlen.symbols().all(|s| s <= EOB) {
                        c = Codes::fixed().vary(r);
                    }
                    let none = r.one_in(2);
                    c.offset = Code::new((0..30).map(|s| (s == 3 && !none) as u8).collect());
                }
                Mistake::Offset if last && (c.litlen.symbols().all(|s| s <= EOB) || !c.offset.has(29)) => {
                    c = Codes::fixed(); // can say it in this block
                }
                _ => (),
            }
            s.begin(last, if c.fixed { 1 } else { 2 });
            if !c.fixed {
                s.header(r, &c);
            }
        }
    }

    let lengths: Vec<usize> = c.litlen.symbols().filter(|&s| s > EOB && s < 286).collect();
    let a_length = |r: &mut Rng, s: &mut Stream| {
        let len = r.pick(&lengths);
        s.code(&c.litlen, len);
        s.put(r.below(32) as u32, LENGTHS[len - 257].1 as u32);
    };
    let in_symbols = [Mistake::LitlenSymbol, Mistake::OffsetSymbol, Mistake::Offset, Mistake::NoOffset];
    if in_symbols.contains(&mistake) {
        let size = block_size(r);
        Filler::new(r, &c).fill(r, &mut s, size, before);
        s.mark();
        good = s.out.len();
    }
    match mistake {
        Mistake::LitlenSymbol => {
            let sym = r.pick(&[286, 287]);
            s.code(&c.litlen, sym);
            s.code(&c.offset, 0);
        }
        Mistake::OffsetSymbol => {
            a_length(r, &mut s);
            let sym = r.pick(&[30, 31]);
            s.code(&c.offset, sym);
            s.put(r.below(1 << 14) as u32, 14);
        }
        Mistake::NoOffset => {
            a_length(r, &mut s);
            s.put(1, 1); // If there is a code, it is 0.
        }
        Mistake::Offset => {
            // As little too far as possible, or anything
            let len = r.range(3, 258);
            let candidates = [good + 1, good + 1, r.range(good + 1, 32768), 32768];
            let mut m =
                candidates.map(|offset| Match::new(len, offset)).into_iter().find(|m| c.offset.has(m.offset_sym));
            if lengths.is_empty() {
                m = None;
            }
            match m {
                Some(m) if c.litlen.has(m.len_sym) => s.match_symbols(&c, m),
                Some(m) => {
                    let len_sym = r.pick(&lengths);
                    s.match_symbols(&c, Match { len_sym, len_extra: 0, ..m });
                }
                None => {
                    // These codes can't say that. The next block can.
                    s.end(&c);
                    s.begin(false, 1);
                    s.match_symbols(&Codes::fixed(), Match::new(len, good + 1));
                    s.end(&Codes::fixed());
                    s.begin(last, 1);
                    c = Codes::fixed();
                }
            }
        }
        _ => (),
    }
    s.mark();
    if mistake != Mistake::StoredSize {
        let size = block_size(r);
        Filler::new(r, &c).fill(r, &mut s, size, max_out);
        if c.litlen.has(EOB) {
            s.end(&c);
        }
    }
    let mut codes = None;
    if !last {
        block(r, &mut s, &mut codes, true, 100, max_out);
    }
    s.finish();
    // Too close to the end, an invalid code would look as if it was cut off.
    s.bytes.extend((0..2 + r.skewed(500)).map(|i| i as u8));
    s.out.truncate(good);
    s
}

/// A valid stream with a block that contains the end of that block and the header of another one, but not where a symbol
/// starts: `fakes` times among random literals.
pub fn fake_ends(r: &mut Rng, fakes: usize) -> Stream {
    let mut s = Stream::new();
    // Only literals, so that all bits mean something
    let litlen = loop {
        let shape = Shape::random(r);
        let shape = if matches!(shape, Shape::Multiples(_)) { Shape::Any } else { shape };
        let all: Vec<usize> = (0..=EOB).collect();
        let c = Code::random(r, 257, &all, shape, 14);
        if c.len[EOB] >= 8 {
            break c;
        }
    };
    let c = Codes::dynamic(litlen, Codes::random(r).offset);
    let decoder = Sampler::new(&c.litlen);
    for _ in 0..r.skewed(3) {
        block(r, &mut s, &mut None, false, 20, 1000);
    }
    s.begin(false, 2);
    s.header(r, &c);
    // zlib's blocks have so many symbols. After one of them, a decoder can expect that the next one is as long.
    let usual = r.one_in(2);
    let fitting = usual || r.one_in(2);
    let literals = |r: &mut Rng, s: &mut Stream, count: usize| {
        for _ in 0..count {
            let sym = if fitting { decoder.pick(r).unwrap() } else { r.below(256) };
            s.literal(&c, sym as u8); // 0 instead of the end
        }
    };
    if usual {
        literals(r, &mut s, 16383);
        s.end(&c);
        s.begin(false, 2);
        s.header(r, &c);
    }
    for k in 0..=fakes {
        let count = if usual && k == 0 { r.range(15_400, 17_400) } else { r.range(3000, 33_000) };
        literals(r, &mut s, count);
        if k == fakes {
            break;
        }
        loop {
            // Some bits, the code of the end, and a header; then decode all that as literals.
            let mut f = Stream::new();
            f.put(r.below(128) as u32, r.range(1, 7) as u32);
            f.code(&c.litlen, EOB);
            if r.one_in(3) {
                f.put(0, 3);
                f.put(0, (8 - (s.pos() + f.pos()) % 8) as u32 % 8);
                let n = r.below(65536) as u32;
                f.put(n, 16);
                f.put(!n, 16);
            } else {
                let other = Codes::random(r);
                f.put(2 << 1, 3);
                f.header(r, &other);
            }
            f.put(r.below(1 << 16) as u32, 16);
            f.put(r.below(1 << 16) as u32, 16);
            let bits = f.pos() - 16;
            f.finish();
            let peek = |at: u64| {
                (0..15).fold(0, |v, i| {
                    let at = at + i;
                    v | (f.bytes.get((at / 8) as usize).copied().unwrap_or(0) as u16 >> (at % 8) & 1) << i
                })
            };
            let (mut at, mut literals) = (0, Vec::new());
            while at + 14 < bits {
                let sym = decoder.symbol(peek(at)).unwrap();
                if sym == EOB {
                    break;
                }
                literals.push(sym as u8);
                at += c.litlen.len[sym] as u64;
            }
            if at + 14 >= bits {
                s.mark();
                literals.into_iter().for_each(|b| s.literal(&c, b));
                break;
            }
        }
    }
    s.end(&c);
    // The search for the end may not be used in the last block.
    let mut codes = None;
    block(r, &mut s, &mut codes, true, 10, usize::MAX);
    s.finish();
    s
}

/// A valid stream of symbols that need many bits. A decoder loads some input, and then looks up as many symbols as there are in
/// it at least. If it counts on one bit too few for them, only streams like these show it. That depends on the sizes of its
/// tables, which can be others for short blocks. So codes of all lengths get their turn, all symbols of a kind have equally
/// long ones, and there are many bits behind those of lengths and offsets. Some streams also have shorter literals between them.
pub fn long_symbols(r: &mut Rng) -> Stream {
    // Many decoders have one way for codes where one bit can be a literal or a length, and another way for others.
    let (least, lengths_first) = (r.range(1, 2), r.one_in(2));
    // A complete code where these symbols have so many bits, if there is one. Others fill it up.
    let code = |num: usize, some: &[(usize, usize)]| {
        let (mut len, mut left) = (vec![0u8; num], 1u32 << 15);
        for &(sym, n) in some {
            len[sym] = n as u8;
            left = left.checked_sub(1 << (15 - n))?;
        }
        for n in least..=15 {
            while left >> (15 - n) != 0 {
                let mut free = (0..num).filter(|&s| len[s] == 0);
                let sym = if lengths_first { free.next_back() } else { free.next() }?;
                len[sym] = n as u8;
                left -= 1 << (15 - n);
            }
        }
        Some(Code::new(len))
    };
    let c = loop {
        let (literals, end) = (r.range(9, 15), r.range(1, 15));
        // Those that take the most input of all, those at the limits of tables, or any
        let (lengths, offsets) = match r.below(5) {
            0 => (15, 15),
            1 => (literals, r.range(7, 9)),
            2 => (r.range(1, 15), r.range(1, 15)),
            _ => (r.range(1, 15), r.pick(&[7, 8, 9, 13, 14, 15])),
        };
        let litlen = [(100, literals), (200, literals), (283, lengths), (284, lengths), (EOB, end)];
        if let (Some(litlen), Some(offset)) = (code(286, &litlen), code(30, &[(28, offsets), (29, offsets)])) {
            break Codes::dynamic(litlen, offset);
        }
    };
    let mut s = window(r);
    s.begin(true, 2);
    s.header(r, &c);
    let (most, others) = (r.range(1, 5), r.pick(&[1, 2, 1000]));
    let any: Vec<usize> = c.litlen.symbols().filter(|&s| s < EOB).collect();
    for _ in 0..r.pick(&[100, 1000, 3000]) {
        for _ in 0..r.below(most) {
            let b = if r.one_in(others) { r.pick(&any) } else { r.pick(&[100, 200]) };
            s.literal(&c, b as u8);
        }
        let (len_sym, len_extra) = (r.range(283, 284), r.below(1 << 5) as u32);
        let (offset_sym, offset_extra) = (r.range(28, 29), r.below(1 << 13) as u32);
        s.matched(&c, Match { len_sym, len_extra, offset_sym, offset_extra });
    }
    s.end(&c);
    s.finish();
    s
}

/// A gzip header with these flags, whose texts have up to `max` bytes
pub fn gzip_header(r: &mut Rng, flags: u8, max: usize) -> Vec<u8> {
    let mut s = vec![0; 10];
    r.fill(&mut s[4..10]); // time, flags and system: anything goes
    s[..4].copy_from_slice(&[0x1f, 0x8b, 8, flags]);
    if flags & 4 != 0 {
        let n = r.pick(&[0, 1, 5, 255, 256, 300, 700, 65535]).min(max);
        s.extend([n as u8, (n >> 8) as u8]);
        s.extend((0..n).map(|_| r.byte()));
    }
    for text in [8, 16] {
        if flags & text != 0 {
            s.extend((0..r.skewed(max)).map(|_| 1 + r.below(255) as u8));
            s.push(0);
        }
    }
    if flags & 2 != 0 {
        s.extend((super::reference::crc32(&s) as u16).to_le_bytes());
    }
    s
}

/// Codes for everything that a block can contain, static or dynamic
pub fn all_symbols(r: &mut Rng) -> Codes {
    if r.one_in(3) {
        return Codes::fixed();
    }
    let shape = r.pick(&[Shape::Any, Shape::Skewed, Shape::Even, Shape::Steep]);
    let mut code = |num: usize| {
        let all: Vec<usize> = (0..num).collect();
        [shape, Shape::Any].map(|s| Code::random(r, num, &all, s, 15)).into_iter().find(|c| !c.len.contains(&0))
    };
    match (code(286), code(30)) {
        (Some(litlen), Some(offset)) => Codes::dynamic(litlen, offset),
        _ => Codes::fixed(),
    }
}
/// Starts a stream with this many random bytes, as a stored block or as literals, and then a block with codes for everything.
pub fn start(r: &mut Rng, size: usize) -> (Stream, Codes) {
    let c = all_symbols(r);
    let mut s = Stream::new();
    let mut data = vec![0; size];
    r.fill(&mut data);
    let stored = r.one_in(2);
    if stored {
        data.chunks(65535).for_each(|d| s.stored(false, 0, d));
    }
    s.begin(true, if c.fixed { 1 } else { 2 });
    if !c.fixed {
        s.header(r, &c);
    }
    if !stored {
        data.iter().for_each(|&b| s.literal(&c, b));
    }
    (s, c)
}
pub fn literals(r: &mut Rng, s: &mut Stream, c: &Codes, count: usize) {
    for _ in 0..count {
        let b = r.byte();
        s.literal(c, b);
    }
}
