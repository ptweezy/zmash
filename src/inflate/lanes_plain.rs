//! The loop that takes the lanes' steps, in plain code. It pays off on 64-bit ARM, which has registers for all lanes.
//!
//! What a lane waits for is mostly the loads that depend on each other: the input, an entry, and the bits of the step. The
//! input at a position is loaded a step before it is needed. The next step then only has to shift it by the bits of this one.
//! So the bits that a step looks at come from 8 bytes that were loaded where the step before began: 57 bits or more, of which
//! that one has used up to 32, and this one needs 23 for its two lookups.
use super::lanes::{LANES, PerLane, State};
use super::step_bits::STEP_MAX;
use super::store::{BATCH, GROUP, PARTS, STRIDE, Store};
use super::tables::*;
use crate::common::{no_unrolling, part, part_mut};
use crate::cpu::hidden;
#[cfg(all(target_arch = "aarch64", target_endian = "little", target_feature = "neon"))]
use crate::cpu::{SHA3, has};

/// Any 16-bit number is a valid place to load 8 bytes from, without a check.
pub(super) type Window = [u8; (1 << 16) + 8];

/// What the functions of `lanes_fn!` want
#[cfg(all(target_arch = "aarch64", target_endian = "little", target_feature = "neon"))]
pub(super) type Cpu = crate::cpu::Neon;
#[cfg(not(all(target_arch = "aarch64", target_endian = "little", target_feature = "neon")))]
pub(super) type Cpu = AnyCpu;
#[cfg(not(all(target_arch = "aarch64", target_endian = "little", target_feature = "neon")))]
#[derive(Clone, Copy)]
pub(super) struct AnyCpu;
#[cfg(not(all(target_arch = "aarch64", target_endian = "little", target_feature = "neon")))]
impl AnyCpu {
    fn get() -> AnyCpu {
        AnyCpu
    }
}

/// The loop, for an input that it can read
pub(super) struct Loop<'a> {
    pub(super) cpu: Cpu,
    input: &'a Window,
    /// The last bit where a step may start
    last: u32,
}

impl<'a> Loop<'a> {
    /// Whether they pay off on some CPUs of this kind. In WebAssembly, they would be up to a quarter faster in Safari on Apple's CPUs, but
    /// a quarter slower in V8, the engine of Chrome and Node.js, on x86-64 and ARM servers. Elsewhere, nobody has measured it yet.
    pub(super) const WORKS: bool =
        cfg!(all(target_arch = "aarch64", target_endian = "little", target_feature = "neon", not(zmash_narrow)));

    /// Something that only exists if lanes pay off on this CPU. Except for Apple's, the cores without SHA-3 instructions (those before
    /// Neoverse V1 and Cortex-X2) decode at most four instructions per cycle, and are faster at one symbol after the other.
    pub(super) fn cpu() -> Option<Cpu> {
        #[cfg(all(target_arch = "aarch64", target_endian = "little", target_feature = "neon"))]
        if !cfg!(target_vendor = "apple") && !has(SHA3) {
            return None;
        }
        Some(Cpu::get())
    }

    /// Steps start up to bit `last` of the input, and read 8 bytes there.
    pub(super) fn new(cpu: Cpu, input: &'a [u8], last: u32, copy: &'a mut Window) -> Option<Loop<'a>> {
        let input = input.first_chunk().unwrap_or_else(|| {
            let reach = last as usize / 8 + 8;
            part_mut(copy, ..reach).copy_from_slice(part(input, ..reach));
            copy
        });
        Some(Loop { cpu, input, last })
    }

    pub(super) fn input(&self) -> &'a Window {
        self.input
    }
}

/// Takes `n` steps in every lane, and writes their records. The compiler only has registers for all lanes if this isn't a part of
/// another function.
#[inline(never)]
fn run(t: &Tables, window: &Window, lanes: &mut State, store: &mut Store, n: u32) {
    const { assert!(STEP_MAX + LITLEN_BITS as u32 + 3 + OFFSET_BITS as u32 <= 57) };
    let load = |p: u32| u64::from_le_bytes(*window[(p >> 3) as u16 as usize..].first_chunk().unwrap()) >> (p & 7);
    let some = |of: &PerLane| *of.first_chunk::<LANES>().unwrap();
    let (mut p, first) = (some(&lanes.pos), some(&lanes.step));
    let mut b = p.map(load);
    // `min` doesn't change anything here. It is shorter than a check for each lane.
    let mut parts = store.lanes.iter_mut().zip(first);
    let out: [&mut [u32; (PARTS - 1) * STRIDE + BATCH]; LANES] = core::array::from_fn(|_| {
        let (lane, first) = parts.next().unwrap();
        lane[(first as usize).min(STRIDE - BATCH)..].first_chunk_mut().unwrap()
    });
    // Without copies of the code for each lane, everything would have to go through memory. (Those for more than there are disappear.)
    macro_rules! step {
        ($i:ident: $($k:literal)*) => {
            const { assert!([$($k),*].len() >= LANES) };
            $(if $k < LANES {
                let k = $k % LANES;
                let word = load(p[k]);
                let e = t.litlen[b[k] as usize & ((1 << LITLEN_BITS) - 1)];
                let x = t.step_bits[(e & ROW) as usize | (b[k] >> (e & 63)) as u8 as usize];
                (out[k][$i], out[k][STRIDE + $i], out[k][2 * STRIDE + $i]) = (e, word as u32, x);
                b[k] = word >> (x & 63);
                p[k] += x & 0xff;
            })*
        };
    }
    for i in 0..(n as usize).min(BATCH) {
        step!(i: 0 1 2 3 4 5 6 7 8 9);
    }
    *lanes.pos.first_chunk_mut().unwrap() = p;
    for step in &mut lanes.step {
        *step += n;
    }
}

/// The last position of all lanes, and the most records that one of them has. This looks at one lane after the other, because a load
/// of several numbers would have to wait until all of them have got from the store buffer to the cache.
#[inline(always)]
fn largest(lanes: &State) -> (u32, u32) {
    // (The compiler would unroll the loop if it knew how often it runs, and then load several numbers at once.)
    let (mut pos, mut step, mut left) = (0, 0, hidden((1u32 << LANES) - 1));
    while left != 0 {
        let k = left.trailing_zeros() as usize % 16;
        (pos, step) = (pos.max(lanes.pos[k]), step.max(lanes.step[k]));
        left &= left - 1;
    }
    (pos, step)
}

lanes_fn! {
    /// Takes up to `n` steps in every lane, as many as there is room and input for, and writes their records. Returns how many: a
    /// multiple of 8. A lane that comes to a step that the tables can't resolve stays there, and writes the same record again
    /// and again. The other number says which lanes are stuck like that, as bits.
    pub(super) fn take_steps(steps: &Loop, t: &Tables, lanes: &mut State, store: &mut Store, n: u32) -> (u32, u32) {
        let (pos, step) = largest(lanes);
        let input_for = steps.last.checked_sub(pos).map_or(0, |left| left / STEP_MAX + 1);
        let n = n.min(input_for) & !7;
        if n == 0 || step as usize > STRIDE - GROUP - BATCH {
            return (0, 0);
        }
        run(t, steps.input, lanes, store, n);
        let last = store.lanes.iter().zip(&lanes.step).rev();
        let stuck = last.fold(0, |stuck, (lane, step)| {
            no_unrolling();
            let x = part(&lane.as_chunks::<STRIDE>().0[PARTS - 1], step.wrapping_sub(1) as usize);
            stuck << 1 | (x & 0xff == 0) as u32
        });
        (n, stuck)
    }
}
