//! Writes DEFLATE streams that no compressor would write
use super::reference::{self, static_lengths};
use super::rng::Rng;
use zmash::Format;

pub const EOB: usize = 256;
/// The first length and the number of extra bits by symbol - 257. 258 can also be written with symbol 284.
pub const LENGTHS: [(u16, u8); 29] = {
    let mut t = [(258, 0); 29];
    let mut i = 0;
    while i < 28 {
        t[i] = steps(i as u16, 4, 3);
        i += 1;
    }
    t
};
/// The first offset and the number of extra bits by symbol
pub const OFFSETS: [(u16, u8); 30] = {
    let mut t = [(0, 0); 30];
    let mut i = 0;
    while i < 30 {
        t[i] = steps(i as u16, 2, 1);
        i += 1;
    }
    t
};
/// There is one more extra bit after every `group` symbols.
const fn steps(sym: u16, group: u16, min: u16) -> (u16, u8) {
    let extra = if sym < 2 * group { 0 } else { sym / group - 1 };
    (min + ((sym - extra * group) << extra), extra as u8)
}

/// A canonical code
#[derive(Clone, PartialEq)]
pub struct Code {
    /// By symbol, 0 for those that have none
    pub len: Vec<u8>,
    /// The codes with their first bit lowest
    bits: Vec<u16>,
}

impl Code {
    pub fn new(len: Vec<u8>) -> Code {
        let mut count = [0; 16];
        len.iter().for_each(|&n| count[n as usize] += 1);
        let mut next = [0u32; 17];
        for n in 1..=15 {
            next[n + 1] = (next[n] + count[n]) << 1;
        }
        let mut bits = vec![0; len.len()];
        for (b, &n) in bits.iter_mut().zip(&len).filter(|x| *x.1 != 0) {
            *b = (next[n as usize] as u16).reverse_bits() >> (16 - n);
            next[n as usize] += 1;
        }
        Code { len, bits }
    }
    /// The codes of a static block
    pub fn fixed() -> (Code, Code) {
        let (litlen, offset) = static_lengths();
        (Code::new(litlen), Code::new(offset))
    }

    /// Gives a random complete code to these symbols, or to fewer, if `lengths` doesn't allow that many.
    pub fn random(r: &mut Rng, num: usize, symbols: &[usize], shape: Shape, max_len: u8) -> Code {
        let mut leaves = shape.leaves(r, symbols.len().max(2), max_len);
        r.shuffle(&mut leaves);
        Code::with(num, symbols, leaves)
    }
    /// The same, but the earlier a symbol comes, the longer is its code.
    pub fn falling(r: &mut Rng, num: usize, symbols: &[usize], shape: Shape) -> Code {
        let mut leaves = shape.leaves(r, symbols.len().max(2), 15);
        leaves.sort_by_key(|&n| !n);
        Code::with(num, symbols, leaves)
    }
    /// If there are fewer lengths than symbols, the first symbols get them.
    fn with(num: usize, symbols: &[usize], leaves: Vec<u8>) -> Code {
        let mut symbols = symbols.to_vec();
        while symbols.len() < leaves.len() {
            symbols.push((0..num).find(|s| !symbols.contains(s)).unwrap());
        }
        let mut len = vec![0; num];
        for (s, n) in symbols.into_iter().zip(leaves) {
            len[s] = n;
        }
        Code::new(len)
    }
    /// The symbols that have a code
    pub fn symbols(&self) -> impl Iterator<Item = usize> {
        self.len.iter().enumerate().filter(|x| *x.1 != 0).map(|x| x.0)
    }
    /// The symbol with the last code. The others stay the same without it.
    pub fn last(&self) -> usize {
        (0..self.len.len()).max_by_key(|&s| self.len[s]).unwrap()
    }
    pub fn has(&self, sym: usize) -> bool {
        self.len.get(sym).is_some_and(|&n| n != 0)
    }
}

/// What the lengths of a random code look like
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Shape {
    Any,
    /// Some very short, some very long
    Steep,
    Skewed,
    /// As equal as possible
    Even,
    /// All are multiples of this number. A decoder that starts in the wrong place never meets the right one then.
    Multiples(u8),
    /// Codes of so many bits, and then one for every number of bits up to the longest ones. 16 symbols that start with 1 have all lengths.
    Chain(u8),
}
impl Shape {
    pub fn random(r: &mut Rng) -> Shape {
        match r.below(11) {
            0..3 => Shape::Any,
            3..5 => Shape::Steep,
            5..7 => Shape::Skewed,
            7..9 => Shape::Even,
            9 => Shape::Chain(r.range(1, 3) as u8),
            _ => Shape::Multiples(r.range(2, 5) as u8),
        }
    }
    /// The lengths of a complete code with (at most) k symbols, but at least two
    fn leaves(self, r: &mut Rng, k: usize, max_len: u8) -> Vec<u8> {
        let mut leaves = vec![0u8];
        let step = match self {
            Shape::Multiples(n) if 1 << n <= k => n,
            _ => 1,
        };
        // Splitting one makes it longer, and adds one or more of the same length.
        while leaves.len() + (1 << step) - 1 <= k || leaves.len() == 1 {
            let m = leaves.len();
            let mut i = match self {
                Shape::Any | Shape::Multiples(_) => r.below(m),
                Shape::Steep => m - 1 - r.below(m.min(4)),
                Shape::Skewed => r.skewed(m),
                Shape::Chain(n) if m >= 1 << n => m - 1,
                Shape::Even | Shape::Chain(_) => m - (1 << m.ilog2()), // the next one that hasn't been split as often as the others
            };
            if leaves[i] + step > max_len {
                let Some(j) = leaves.iter().position(|&n| n + step <= max_len) else { break };
                i = j;
            }
            leaves[i] += step;
            for _ in 1..1 << step {
                leaves.push(leaves[i]);
            }
        }
        leaves
    }
}

/// Picks symbols as often as their codes are made for: like a decoder that reads random bits.
pub struct Sampler {
    /// The symbols in the order of their codes: each one stands for the 15-bit numbers from the end of the one before to its
    /// own end.
    ends: Vec<(u16, u16)>,
}
impl Sampler {
    pub fn new(code: &Code) -> Sampler {
        let mut symbols: Vec<usize> = code.symbols().collect();
        symbols.sort_by_key(|&s| code.len[s]);
        let mut end = 0;
        let to_end = |s: usize| {
            end += 1 << (15 - code.len[s]);
            (end, s as u16)
        };
        Sampler { ends: symbols.into_iter().map(to_end).collect() }
    }
    /// `None` if there are no such symbols, or for the unused part of an incomplete code
    pub fn pick(&self, r: &mut Rng) -> Option<usize> {
        let v = r.below(1 << 15) as u16;
        self.ends.get(self.ends.partition_point(|e| e.0 <= v)).map(|e| e.1 as usize)
    }
    /// The symbol whose code these 15 bits start with
    pub fn symbol(&self, bits: u16) -> Option<usize> {
        let v = bits.reverse_bits() >> 1;
        self.ends.get(self.ends.partition_point(|e| e.0 <= v)).map(|e| e.1 as usize)
    }
}

/// A stream that is being written, and what it stands for
#[derive(Clone, Default)]
pub struct Stream {
    pub bytes: Vec<u8>,
    pending: u64,
    num_pending: u32,
    pub out: Vec<u8>,
    /// Bit positions where something begins or ends
    pub marks: Vec<u64>,
}

impl Stream {
    pub fn new() -> Stream {
        Stream::default()
    }
    pub fn pos(&self) -> u64 {
        self.bytes.len() as u64 * 8 + self.num_pending as u64
    }
    pub fn mark(&mut self) {
        self.marks.push(self.pos());
    }
    pub fn put(&mut self, v: u32, n: u32) {
        self.pending |= ((v as u64) & ((1 << n) - 1)) << self.num_pending;
        self.num_pending += n;
        while self.num_pending >= 8 {
            self.bytes.push(self.pending as u8);
            self.pending >>= 8;
            self.num_pending -= 8;
        }
    }
    pub fn code(&mut self, c: &Code, sym: usize) {
        assert!(c.has(sym), "symbol {sym} has no code");
        self.put(c.bits[sym] as u32, c.len[sym] as u32);
    }
    /// Fills up the last byte with these bits.
    pub fn align(&mut self, bits: u32) {
        self.put(bits, (8 - self.num_pending) % 8);
    }
    /// The finished stream
    pub fn finish(&mut self) -> &[u8] {
        self.align(0);
        &self.bytes
    }

    pub fn begin(&mut self, last: bool, kind: u32) {
        self.mark();
        self.put(last as u32 | kind << 1, 3);
    }
    pub fn stored(&mut self, last: bool, padding: u32, data: &[u8]) {
        self.begin(last, 0);
        self.align(padding);
        self.put(data.len() as u32, 16);
        self.put(!data.len() as u32, 16);
        self.bytes.extend_from_slice(data);
        self.out.extend_from_slice(data);
    }

    pub fn literal(&mut self, c: &Codes, b: u8) {
        self.code(&c.litlen, b as usize);
        self.out.push(b);
    }
    pub fn end(&mut self, c: &Codes) {
        self.mark();
        self.code(&c.litlen, EOB);
    }
    /// Symbols and extra bits of a match
    pub fn match_symbols(&mut self, c: &Codes, m: Match) {
        self.code(&c.litlen, m.len_sym);
        self.put(m.len_extra, LENGTHS[m.len_sym - 257].1 as u32);
        self.code(&c.offset, m.offset_sym);
        self.put(m.offset_extra, OFFSETS[m.offset_sym].1 as u32);
    }
    pub fn matched(&mut self, c: &Codes, m: Match) {
        self.match_symbols(c, m);
        for _ in 0..m.len() {
            self.out.push(self.out[self.out.len() - m.offset()]);
        }
    }

    /// Writes the header of a dynamic block in one of many possible ways.
    pub fn header(&mut self, r: &mut Rng, c: &Codes) {
        self.lengths(r, &c.litlen.len, &c.offset.len, None);
        self.mark();
    }

    /// The header for these code lengths, which can be invalid, and with at most one fault of its own. Apart from that,
    /// everything is right: a decoder that doesn't notice the fault can go on.
    pub fn lengths(&mut self, r: &mut Rng, litlen: &[u8], offset: &[u8], fault: Option<HeaderFault>) {
        use HeaderFault::*;
        let trim = |r: &mut Rng, lens: &[u8], min: usize| {
            let mut n = lens.len();
            while n > min && lens[n - 1] == 0 && !r.one_in(50) {
                n -= 1;
            }
            n
        };
        let (mut nl, mut no) = (trim(r, litlen, 257), trim(r, offset, 1));
        match fault {
            Some(LitlenCount) => nl = r.range(287, 288),
            Some(OffsetCount) => no = r.range(31, 32),
            // Then there is usually a run at the end.
            Some(TooLong) => no = 30,
            _ => (),
        }
        let or_0 = |lens: &[u8], i: usize| lens.get(i).copied().unwrap_or(0);
        let all: Vec<u8> = (0..nl).map(|i| or_0(litlen, i)).chain((0..no).map(|i| or_0(offset, i))).collect();
        let n = all.len();

        // Symbols of the code length code, with their extra bits
        let mut symbols: Vec<(usize, u32)> = Vec::new();
        let mut i = 0;
        if fault == Some(RepeatFirst) {
            let zeros = all.iter().take_while(|&&l| l == 0).count();
            i = r.range(3, zeros.clamp(3, 6));
            symbols.push((16, i as u32 - 3));
        }
        while i < n {
            let run = all[i..].iter().take_while(|&&l| l == all[i]).count();
            let at_end = fault == Some(TooLong) && i + run == n;
            if all[i] == 0 && run >= 3 && !r.one_in(20) {
                let k = if !at_end && r.one_in(4) { r.range(3, run.min(138)) } else { run.min(138) };
                symbols.push(if k > 10 { (18, k as u32 - 11) } else { (17, k as u32 - 3) });
                i += k;
            } else if i > 0 && all[i] == all[i - 1] && run >= 3 && !r.one_in(20) {
                let k = if !at_end && r.one_in(4) { r.range(3, run.min(6)) } else { run.min(6) };
                symbols.push((16, k as u32 - 3));
                i += k;
            } else {
                symbols.push((all[i] as usize, 0));
                i += 1;
            }
        }
        if fault == Some(TooLong) {
            let more = 1 + r.skewed(100) as u32;
            let longer = match symbols.pop().unwrap() {
                (16, x) if x < 3 => (16, r.range(x as usize + 1, 3) as u32),
                (17, x) if x + more <= 7 => (17, x + more),
                (17, x) => (18, (x + 3 + more).max(11) - 11),
                (18, x) if x < 127 => (18, (x + more).min(127)),
                // This one can't be longer, so it has to be another one.
                _ => (18, 127),
            };
            symbols.push(longer);
        }

        let mut used: Vec<usize> = Vec::new();
        for s in symbols.iter().map(|s| s.0).chain((0..r.skewed(4)).map(|_| r.below(19)).collect::<Vec<_>>()) {
            if !used.contains(&s) {
                used.push(s);
            }
        }
        let shape = if r.one_in(3) { Shape::Steep } else { Shape::random(r) };
        let shape = if matches!(shape, Shape::Multiples(_)) { Shape::Any } else { shape };
        let mut pre = Code::random(r, 19, &used, shape, 7);
        let mut lens = pre.len.clone();
        if fault == Some(NoPreCode) {
            lens.fill(0);
        }
        if fault == Some(PreCode) {
            let (needed, free): (Vec<usize>, Vec<usize>) = (0..19).partition(|&s| symbols.iter().any(|x| x.0 == s));
            let without_code = (0..19).find(|&s| !pre.has(s));
            match (r.below(3), without_code) {
                (0, _) if !free.is_empty() => {
                    // The last code is missing, and nobody needs it. (If this doesn't work out, it's still wrong.)
                    for _ in 0..200 {
                        let with_free: Vec<usize> = needed.iter().copied().chain([r.pick(&free)]).collect();
                        pre = Code::random(r, 19, &with_free, Shape::Any, 7);
                        if !needed.contains(&pre.last()) {
                            break;
                        }
                    }
                    lens = pre.len.clone();
                    lens[pre.last()] = 0;
                }
                // one more of the longest codes
                (1, Some(s)) => lens[s] = lens[pre.last()],
                _ => {
                    let s = r.below(19);
                    lens[s] = (lens[s] + r.range(1, 7) as u8) % 8;
                }
            }
        }
        const ORDER: [usize; 19] = [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15];
        let mut np = 19;
        while np > 4 && lens[ORDER[np - 1]] == 0 && !r.one_in(30) {
            np -= 1;
        }
        self.put(nl as u32 - 257, 5);
        self.put(no as u32 - 1, 5);
        self.put(np as u32 - 4, 4);
        self.mark();
        for &s in &ORDER[..np] {
            self.put(lens[s] as u32, 3);
        }
        self.mark();
        for (sym, extra) in symbols {
            self.code(&pre, sym);
            self.put(extra, [2, 3, 7].get(sym.wrapping_sub(16)).copied().unwrap_or(0));
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum HeaderFault {
    /// Too many symbols, but the last ones aren't used.
    LitlenCount,
    OffsetCount,
    /// The code length code is incomplete or has too many codes.
    PreCode,
    NoPreCode,
    /// The first code length repeats the one before, which isn't there.
    RepeatFirst,
    /// The last run goes past the end.
    TooLong,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Match {
    pub len_sym: usize,
    pub len_extra: u32,
    pub offset_sym: usize,
    pub offset_extra: u32,
}
impl Match {
    pub fn new(len: usize, offset: usize) -> Match {
        assert!((3..=258).contains(&len) && (1..=32768).contains(&offset));
        let l = if len == 258 { 28 } else { LENGTHS.iter().rposition(|l| l.0 as usize <= len).unwrap() };
        let o = OFFSETS.iter().rposition(|o| o.0 as usize <= offset).unwrap();
        Match {
            len_sym: l + 257,
            len_extra: (len - LENGTHS[l].0 as usize) as u32,
            offset_sym: o,
            offset_extra: (offset - OFFSETS[o].0 as usize) as u32,
        }
    }
    pub fn len(self) -> usize {
        LENGTHS[self.len_sym - 257].0 as usize + self.len_extra as usize
    }
    pub fn offset(self) -> usize {
        OFFSETS[self.offset_sym].0 as usize + self.offset_extra as usize
    }
}

/// Adds a header and the checksums.
pub fn wrap(format: Format, stream: &[u8], plain: &[u8]) -> Vec<u8> {
    match format {
        Format::Raw => stream.to_vec(),
        Format::Zlib => {
            // Any size of the window and any level: a decoder that knows the size of the output needs neither.
            let window = (plain.len() % 8 << 4 | 8) as u32;
            let level = (plain.len() / 8 % 4 << 6) as u32;
            let header = [window as u8, (level + 31 - (window * 256 + level) % 31) as u8];
            [&header[..], stream, &reference::adler32(plain).to_be_bytes()].concat()
        }
        Format::Gzip => {
            let header = [0x1f, 0x8b, 8, 0, 0, 0, 0, 0, 0, 3];
            let size = plain.len() as u32;
            [&header[..], stream, &reference::crc32(plain).to_le_bytes(), &size.to_le_bytes()].concat()
        }
    }
}

/// The two codes of a block
#[derive(Clone, PartialEq)]
pub struct Codes {
    pub litlen: Code,
    pub offset: Code,
    pub fixed: bool,
}
impl Codes {
    pub fn fixed() -> Codes {
        let (litlen, offset) = Code::fixed();
        Codes { litlen, offset, fixed: true }
    }
    pub fn dynamic(litlen: Code, offset: Code) -> Codes {
        Codes { litlen, offset, fixed: false }
    }

    /// Codes with many different lengths for a few symbols. Those with the most extra bits mostly have the longest codes: together they need
    /// more input than any others, and what comes in front of them or behind them can need any number of bits.
    pub fn extreme(r: &mut Rng) -> Codes {
        // Every other time, both codes have all lengths up to 15 bits.
        let all = r.one_in(2);
        let code = |r: &mut Rng, num: usize, first: [usize; 2], others: &[usize], more: usize| {
            let least = r.pick(&[1, 1, 2, 3]);
            let count = if all { (1 << least) + 13 - least } else { others.len() + r.below(20) };
            let mut symbols = others.to_vec();
            while symbols.len() < count {
                let s = r.below(more);
                if !symbols.contains(&s) {
                    symbols.push(s);
                }
            }
            r.shuffle(&mut symbols);
            symbols.splice(..0, first);
            let is_other = !all && r.one_in(2);
            if is_other {
                r.shuffle(&mut symbols);
            }
            let shape = if is_other { Shape::random(r) } else { Shape::Chain(least as u8) };
            Code::falling(r, num, &symbols, shape)
        };
        loop {
            let others = [EOB, 285, r.range(281, 282), r.range(257, 264), r.range(265, 280)];
            let litlen = code(r, 286, [284, 283], &others, 256);
            let others = [0, r.range(1, 3), r.range(4, 27)];
            let offset = code(r, 30, [29, 28], &others, 28);
            // With `Multiples`, some may not get a code.
            if litlen.has(EOB) {
                return Codes::dynamic(litlen, offset);
            }
        }
    }

    pub fn random(r: &mut Rng) -> Codes {
        if r.one_in(6) {
            return Codes::extreme(r);
        }
        let shape = Shape::random(r);
        // Any symbols, or a certain number of literals and lengths
        let mut symbols = vec![EOB];
        let mut add = |r: &mut Rng, from: usize, to: usize, count: usize| {
            let mut all: Vec<usize> = (from..to).collect();
            r.shuffle(&mut all);
            symbols.extend(all.into_iter().take(count));
        };
        match r.below(6) {
            0 => add(r, 0, 256, 256), // all literals, no lengths
            1 => {
                let (n, m) = (r.skewed(256), r.range(1, 29));
                add(r, 0, 256, n);
                add(r, 257, 286, m);
            }
            _ => {
                let (n, m) = (r.skewed(257), r.skewed(30));
                add(r, 0, 256, n);
                add(r, 257, 286, m);
            }
        }
        if let Shape::Multiples(k) = shape {
            // The extra bits have to be multiples as well.
            symbols.retain(|&s| s <= EOB || LENGTHS[s - 257].1.is_multiple_of(k));
        }
        let max_len = if r.one_in(3) { r.range(9, 15) as u8 } else { 15 };
        let litlen = Code::random(r, 286, &symbols, shape, max_len);

        let mut symbols: Vec<usize> = (0..30).collect();
        if r.one_in(4) {
            symbols.truncate(r.range(1, 30)); // only small offsets
        }
        if let Shape::Multiples(k) = shape {
            symbols.retain(|&s| OFFSETS[s].1.is_multiple_of(k));
        }
        r.shuffle(&mut symbols);
        symbols.truncate(2 + r.skewed(29));
        let offset = match r.below(12) {
            0 => Code::new(vec![0; 30]),
            1 => Code::new((0..30).map(|s| (s == symbols[0]) as u8).collect()),
            _ => {
                let shape = if matches!(shape, Shape::Multiples(_)) { shape } else { Shape::random(r) };
                let max_len = r.pick(&[8, 15, 15]);
                Code::random(r, 30, &symbols, shape, max_len)
            }
        };
        Codes::dynamic(litlen, offset)
    }

    /// Nearly the same codes: a decoder that keeps its tables has to notice.
    pub fn vary(&self, r: &mut Rng) -> Codes {
        let mut c = self.clone();
        c.fixed = false;
        if self.fixed {
            // The same lengths, but in a dynamic block, which can't have the symbols that are never used.
            return c.clone_valid();
        }
        let swap = |r: &mut Rng, code: &Code| {
            let used: Vec<usize> = code.symbols().collect();
            let mut len = code.len.clone();
            if used.len() > 1 {
                len.swap(r.pick(&used), r.pick(&used));
            }
            let unused = r.below(len.len());
            if r.one_in(3) && len[unused] == 0 && !used.is_empty() {
                let other = r.pick(&used);
                if other != EOB {
                    len.swap(unused, other);
                }
            }
            Code::new(len)
        };
        match r.below(4) {
            0 => c.litlen = swap(r, &c.litlen),
            1 => c.offset = swap(r, &c.offset),
            2 => c.offset = Codes::random(r).offset,
            _ => (),
        }
        c
    }
    /// A dynamic block can have 286 and 30 symbols, but the static codes are made for 288 and 32.
    fn clone_valid(&self) -> Codes {
        let mut litlen = self.litlen.len.clone();
        litlen.truncate(286);
        // 286 and 287 had codes of 8 bits. Two others of 8 bits get 7 instead, so that the code stays complete.
        litlen[280] = 7;
        litlen[281] = 7;
        let mut offset = self.offset.len.clone();
        offset.truncate(30);
        offset[29] = 4;
        offset[28] = 4;
        Codes::dynamic(Code::new(litlen), Code::new(offset))
    }
}
