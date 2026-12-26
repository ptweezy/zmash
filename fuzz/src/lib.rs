//! What the fuzzers share
#[path = "../../tests/util/mod.rs"]
pub mod util;

use util::check::FORMATS;
use util::random::{self, MISTAKES};
use util::rng::Rng;
use zmash::Format;

/// Makes a stream out of anything. The first byte says what the others are: a stream in one of the three formats, or what a
/// generator of streams makes its decisions with. The number is left over from that byte.
pub fn stream(data: &[u8]) -> Option<(Format, Vec<u8>, usize)> {
    let (&kind, data) = data.split_first()?;
    let (kind, more) = (kind % 8, kind as usize / 8);
    if kind < 3 {
        return Some((FORMATS[kind as usize], data.to_vec(), more));
    }
    let mut r = Rng::scripted(data);
    let r = &mut r;
    // Large streams take long, and most of what there is to find needs only small ones.
    let max = r.pick(&[100, 300, 300, 1000, 1000, 3000, 10_000, 30_000]);
    let mut s = match kind {
        3 => {
            let mistake = r.pick(&MISTAKES);
            random::invalid(r, mistake, max)
        }
        4 => random::fake_ends(r, 2),
        // Some of the code only runs if there is much to do.
        5 => random::uneven(r, 100_000),
        6 if more % 4 == 0 => random::long_symbols(r),
        6 => {
            let s = random::window(r);
            random::valid_behind(r, s, 32768 + max)
        }
        _ => random::valid(r, max),
    };
    for _ in 0..r.skewed(5) {
        // Damage near something interesting
        let mark = if s.marks.is_empty() { 0 } else { r.pick(&s.marks) } as usize;
        let bit = (mark + r.skewed(300)) % (8 * s.bytes.len());
        s.bytes[bit / 8] ^= 1 << (bit % 8);
    }
    if r.one_in(4) {
        let n = r.below(s.bytes.len() + 1);
        s.bytes.truncate(n);
    }
    Some((Format::Raw, s.bytes, more))
}

/// Makes `$f(&mut Tester, &[u8])` a target for libFuzzer.
#[macro_export]
macro_rules! target {
    ($f:path) => {
        /// # Safety
        /// `data` has `size` bytes.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn LLVMFuzzerTestOneInput(data: *const u8, size: usize) -> i32 {
            use std::cell::RefCell;
            use $crate::util::check::Tester;
            thread_local!(static TESTER: RefCell<Tester> = RefCell::new(Tester::new("fuzz")));
            // SAFETY: libFuzzer passes a pointer and its size, and doesn't change the bytes meanwhile.
            let data = if size == 0 { &[] } else { unsafe { std::slice::from_raw_parts(data, size) } };
            TESTER.with_borrow_mut(|t| $f(t, data));
            0
        }
    };
}
