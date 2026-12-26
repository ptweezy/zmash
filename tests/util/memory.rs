//! Buffers whose neighborhood can't be touched unnoticed

/// Where a buffer lies
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// Right in front of memory that can't be accessed
    End,
    /// Right behind such memory
    Start,
    /// So many bytes behind the start, between bytes that are checked afterward
    Middle(usize),
}

/// Bytes on both sides of a buffer that have to stay the same
const CANARY: usize = 320;

#[cfg(all(unix, not(miri)))]
mod map {
    use std::ffi::{c_int, c_void};
    unsafe extern "C" {
        fn mmap(p: *mut c_void, n: usize, prot: c_int, flags: c_int, file: c_int, at: Offset) -> *mut c_void;
        fn munmap(p: *mut c_void, n: usize) -> c_int;
        fn getpagesize() -> c_int;
    }
    /// off_t has 64 bits, except in these where they are 32-bit.
    #[cfg(all(any(target_env = "gnu", target_env = "uclibc", target_os = "android"), not(target_abi = "x32")))]
    type Offset = std::ffi::c_long;
    #[cfg(not(all(any(target_env = "gnu", target_env = "uclibc", target_os = "android"), not(target_abi = "x32"))))]
    type Offset = i64;

    const NONE: c_int = 0;
    const MIPS: bool =
        cfg!(any(target_arch = "mips", target_arch = "mips64", target_arch = "mips32r6", target_arch = "mips64r6"));
    /// PROT_READ | PROT_WRITE, MAP_SHARED, MAP_PRIVATE, MAP_FIXED and MAP_ANONYMOUS
    const NUMBERS: [c_int; 5] = if cfg!(target_os = "hurd") {
        [6, 16, 0, 0x100, 2]
    } else if cfg!(target_os = "haiku") {
        [3, 1, 2, 4, 8]
    } else if cfg!(any(target_os = "illumos", target_os = "solaris")) {
        [3, 1, 2, 0x10, 0x100]
    } else if cfg!(any(target_os = "linux", target_os = "android", target_os = "cygwin")) {
        [3, 1, 2, 0x10, if MIPS { 0x800 } else { 0x20 }]
    } else {
        [3, 1, 2, 0x10, 0x1000] // Apple's systems and the BSDs
    };
    const READ_WRITE: c_int = NUMBERS[0];
    const SHARED: c_int = NUMBERS[1];
    const PRIVATE: c_int = NUMBERS[2];
    const FIXED: c_int = NUMBERS[3];
    const ANONYMOUS: c_int = NUMBERS[4];

    pub fn page() -> usize {
        // SAFETY: this is always allowed.
        unsafe { getpagesize() as usize }
    }
    /// MAP_NORESERVE, where it makes a difference: these systems want to have enough memory for everything that is mapped, even if
    /// nobody ever uses it.
    const NO_RESERVE: c_int = if cfg!(any(target_os = "illumos", target_os = "solaris")) { 0x40 } else { 0 };

    /// Memory with an inaccessible page on both sides
    pub struct Guarded {
        whole: *mut u8,
        page: usize,
        size: usize,
    }
    impl Guarded {
        pub fn new(size: usize) -> Guarded {
            // SAFETY: all of it becomes accessible.
            unsafe { Guarded::with_file(size, None, 0, 0..0) }
        }
        /// The first `unit` bytes of this file fill the memory from `at` on, again and again.
        ///
        /// # Safety
        /// The caller has to know that the same bytes are there more than once.
        pub unsafe fn with_file(
            size: usize,
            file: Option<&std::fs::File>,
            unit: usize,
            at: std::ops::Range<usize>,
        ) -> Guarded {
            use std::os::fd::AsRawFd;
            let page = page();
            let size = size.next_multiple_of(page);
            assert!([unit, at.start, at.end].iter().all(|n| n.is_multiple_of(page)) && at.end <= size);
            // SAFETY: the system chooses where the memory lies, and everything else stays inside of that.
            unsafe {
                let whole = mmap(std::ptr::null_mut(), size + 2 * page, NONE, PRIVATE | ANONYMOUS | NO_RESERVE, -1, 0);
                assert!(whole as isize != -1, "{size} bytes: {}", std::io::Error::last_os_error());
                let start = whole.cast::<u8>().add(page);
                // mprotect() would do for memory without a file, but NetBSD never allows more than in the beginning.
                let replace = |i: usize, n: usize, flags: c_int, file: c_int| {
                    let p = start.add(i).cast();
                    let there = mmap(p, n, READ_WRITE, flags | FIXED, file, 0);
                    assert!(there == p, "{n} of {size} bytes at {i}: {}", std::io::Error::last_os_error());
                };
                for part in [0..at.start, at.end..size] {
                    if !part.is_empty() {
                        replace(part.start, part.len(), PRIVATE | ANONYMOUS | NO_RESERVE, -1);
                    }
                }
                for i in at.clone().step_by(unit.max(1)) {
                    replace(i, unit.min(at.end - i), SHARED, file.unwrap().as_raw_fd());
                }
                Guarded { whole: whole.cast(), page, size }
            }
        }
        pub fn bytes(&mut self) -> &mut [u8] {
            // SAFETY: `with_file` has made all but the first and the last page accessible, and nobody else has a pointer.
            unsafe { std::slice::from_raw_parts_mut(self.whole.add(self.page), self.size) }
        }
    }
    impl Drop for Guarded {
        fn drop(&mut self) {
            // SAFETY: this is what mmap() returned, and no slice of it can be left.
            unsafe { munmap(self.whole.cast(), self.size + 2 * self.page) };
        }
    }
}
#[cfg(all(unix, not(miri)))]
pub use map::Guarded;

#[cfg(all(windows, not(miri)))]
pub use super::windows::Guarded;

/// Without such functions, there is only the check of the bytes around a buffer.
#[cfg(any(miri, not(any(unix, windows))))]
pub struct Guarded(Vec<u8>);
#[cfg(any(miri, not(any(unix, windows))))]
impl Guarded {
    pub fn new(size: usize) -> Guarded {
        Guarded(vec![0; size])
    }
    pub fn bytes(&mut self) -> &mut [u8] {
        &mut self.0
    }
}

/// How many bytes of memory programs can still get before the system runs short of it, if it says that (Linux does)
pub fn available() -> Option<u64> {
    let info = std::fs::read_to_string("/proc/meminfo").ok()?;
    let kilobytes = info.lines().find_map(|line| line.strip_prefix("MemAvailable:")?.trim().strip_suffix(" kB"))?;
    Some(kilobytes.parse::<u64>().ok()? << 10)
}

/// A buffer that can be used for many sizes
pub struct Buffer {
    pub memory: Guarded,
    /// Where the bytes lie that the last call of [`at`](Self::at) returned
    pub now: std::ops::Range<usize>,
    canary: std::ops::Range<usize>,
}

impl Buffer {
    pub fn new(max: usize) -> Buffer {
        let size = if cfg!(miri) { 0 } else { max + 2 * CANARY + 64 };
        Buffer { memory: Guarded::new(size), now: 0..0, canary: 0..0 }
    }

    /// `n` bytes there. What they contain is left over from earlier.
    pub fn at(&mut self, place: Place, n: usize) -> &mut [u8] {
        if cfg!(miri) {
            // Miri knows where memory ends, so every use gets some of its own.
            *self = Buffer { memory: Guarded::new(n), now: 0..n, canary: 0..n };
            return self.memory.bytes();
        }
        let all = self.memory.bytes().len();
        assert!(n + 2 * CANARY + 64 <= all, "{n} bytes don't fit");
        let edge = if cfg!(any(unix, windows)) { 0 } else { CANARY };
        let from = match place {
            Place::End => all - edge - n,
            Place::Start => edge,
            Place::Middle(at) => CANARY + at % 64,
        };
        self.now = from..from + n;
        self.canary = from.saturating_sub(CANARY)..(from + n + CANARY).min(all);
        let bytes = self.memory.bytes();
        for around in [self.canary.start..from, from + n..self.canary.end] {
            // C functions that use AVX-512 look at no byte with a mask then, and that takes microseconds if the memory is inaccessible.
            if !around.is_empty() {
                bytes[around].fill(0xa5);
            }
        }
        &mut bytes[self.now.clone()]
    }
    /// The bytes from the last call of [`at`](Self::at)
    pub fn now(&mut self) -> &mut [u8] {
        &mut self.memory.bytes()[self.now.clone()]
    }
    /// Whether nothing around them has changed
    pub fn intact(&mut self) -> bool {
        let (now, canary) = (self.now.clone(), self.canary.clone());
        let bytes = self.memory.bytes();
        let same = |from: usize, to: usize| from == to || bytes[from..to] == [0xa5; CANARY][..to - from];
        same(canary.start, now.start) && same(now.end, canary.end)
    }
}
