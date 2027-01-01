//! Whole numbers for [`Lens`](super::lens::Lens), as many at once as a register has
//!
//! The compiler would also make vectors from loops over a few numbers, but on ARM it then moves half of them through other registers.
#[cfg(any(
    all(target_arch = "aarch64", target_endian = "little", target_feature = "neon"),
    all(target_arch = "wasm32", target_feature = "simd128")
))]
use crate::cpu::Neon;
#[cfg(all(target_arch = "x86_64", target_feature = "sse2"))]
use crate::cpu::Sse2;
#[allow(unused_imports)]
use crate::mem::*;
#[cfg(all(target_arch = "aarch64", target_endian = "little", target_feature = "neon"))]
use core::arch::aarch64::*;
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
use core::arch::wasm32::*;
#[cfg(all(target_arch = "x86_64", target_feature = "sse2"))]
use core::arch::x86_64::*;

pub(super) trait Numbers: Copy {
    const N: usize;
    type V: Copy;
    /// Those from number `N` * `at` on
    fn load(self, from: &[i32; 12], at: usize) -> Self::V;
    fn store(self, to: &mut [i32; 12], at: usize, v: Self::V);
    /// The same number, so many times
    fn all(self, x: i32) -> Self::V;
    /// The first one
    fn first(self, x: Self::V) -> i32;
    fn add(self, a: Self::V, b: Self::V) -> Self::V;
    fn sub(self, a: Self::V, b: Self::V) -> Self::V;
    /// The lesser one of each two. Both are between 2^23 and 127 * 2^24.
    fn less(self, a: Self::V, b: Self::V) -> Self::V;
    /// The least one, so many times
    fn least(self, x: Self::V) -> Self::V;
}

/// So many at once in plain code: one for CPUs without vectors, or four, of which the compiler makes a vector
#[derive(Clone, Copy)]
#[allow(dead_code)]
pub(super) struct Plain<const N: usize>;
impl<const N: usize> Numbers for Plain<N> {
    const N: usize = N;
    type V = [i32; N];
    #[inline(always)]
    fn load(self, from: &[i32; 12], at: usize) -> [i32; N] {
        from.as_chunks().0[at]
    }
    #[inline(always)]
    fn store(self, to: &mut [i32; 12], at: usize, v: [i32; N]) {
        to.as_chunks_mut().0[at] = v;
    }
    #[inline(always)]
    fn all(self, x: i32) -> [i32; N] {
        [x; N]
    }
    #[inline(always)]
    fn first(self, x: [i32; N]) -> i32 {
        x[0]
    }
    #[inline(always)]
    fn add(self, a: [i32; N], b: [i32; N]) -> [i32; N] {
        core::array::from_fn(|i| a[i] + b[i])
    }
    #[inline(always)]
    fn sub(self, a: [i32; N], b: [i32; N]) -> [i32; N] {
        core::array::from_fn(|i| a[i] - b[i])
    }
    #[inline(always)]
    fn less(self, a: [i32; N], b: [i32; N]) -> [i32; N] {
        core::array::from_fn(|i| {
            let (a, b) = (a[i], b[i]);
            debug_assert!(a.min(b) >= 1 << 23 && a.max(b) <= 127 << 24);
            // As with SSE2 below
            if cfg!(all(target_arch = "x86", target_feature = "sse2")) {
                let [a, b] = [a, b].map(|x| f32::from_bits(x as u32));
                return (if a < b { a } else { b }).to_bits() as i32;
            }
            a.min(b)
        })
    }
    #[inline(always)]
    fn least(self, x: [i32; N]) -> [i32; N] {
        // The compiler would also write the loop for a single one.
        if N == 1 { x } else { [x.into_iter().fold(i32::MAX, i32::min); N] }
    }
}

/// Implements [`Numbers`] for four of them, with functions for the CPUs that a type stands for. This is what all CPUs have that the library is
/// built for.
#[allow(unused_macros)]
macro_rules! four {
    ($cpu:ident = $features:literal, $v:ty; $(fn $name:ident($($a:ident: $t:ty),*) $(-> $r:ty)? $body:block)*) => {
        #[inline(always)]
        pub(super) fn numbers() -> $cpu {
            $cpu::get()
        }
        impl Numbers for $cpu {
            const N: usize = 4;
            type V = $v;
            $(
                #[inline(always)]
                fn $name(self, $($a: $t),*) $(-> $r)? {
                    simd_fn! { $cpu = $features; fn inner($($a: $t),*) $(-> $r)? $body }
                    inner(self, $($a),*)
                }
            )*
        }
    };
}

#[cfg(not(any(
    all(target_arch = "x86_64", target_feature = "sse2"),
    all(target_arch = "aarch64", target_endian = "little", target_feature = "neon"),
    all(target_arch = "wasm32", target_feature = "simd128")
)))]
#[inline(always)]
pub(super) fn numbers() -> Plain<{ if super::path::VECTORS { 4 } else { 1 } }> {
    Plain
}

// Only newer x86-64 CPUs have an instruction for the lesser one of whole numbers, but all have one for floating-point numbers. The bits of these
// are in the same order as long as they are positive.
#[cfg(all(target_arch = "x86_64", target_feature = "sse2"))]
four! { Sse2 = "sse2", __m128i;
    fn load(from: &[i32; 12], at: usize) -> __m128i { load128(&from.as_chunks::<4>().0[at]) }
    fn store(to: &mut [i32; 12], at: usize, v: __m128i) { store128(&mut to.as_chunks_mut::<4>().0[at], v) }
    fn all(x: i32) -> __m128i { _mm_set1_epi32(x) }
    fn first(x: __m128i) -> i32 { _mm_cvtsi128_si32(x) }
    fn add(a: __m128i, b: __m128i) -> __m128i { _mm_add_epi32(a, b) }
    fn sub(a: __m128i, b: __m128i) -> __m128i { _mm_sub_epi32(a, b) }
    fn less(a: __m128i, b: __m128i) -> __m128i { _mm_castps_si128(_mm_min_ps(_mm_castsi128_ps(a), _mm_castsi128_ps(b))) }
    fn least(x: __m128i) -> __m128i {
        let x = _mm_castsi128_ps(x);
        let x = _mm_min_ps(x, _mm_shuffle_ps::<0b10_11_00_01>(x, x));
        _mm_castps_si128(_mm_min_ps(x, _mm_shuffle_ps::<0b01_00_11_10>(x, x)))
    }
}
#[cfg(all(target_arch = "aarch64", target_endian = "little", target_feature = "neon"))]
four! { Neon = "neon", int32x4_t;
    fn load(from: &[i32; 12], at: usize) -> int32x4_t { vreinterpretq_s32_u8(load128(&from.as_chunks::<4>().0[at])) }
    fn store(to: &mut [i32; 12], at: usize, v: int32x4_t) { store128(&mut to.as_chunks_mut::<4>().0[at], vreinterpretq_u8_s32(v)) }
    fn all(x: i32) -> int32x4_t { vdupq_n_s32(x) }
    fn first(x: int32x4_t) -> i32 { vgetq_lane_s32::<0>(x) }
    fn add(a: int32x4_t, b: int32x4_t) -> int32x4_t { vaddq_s32(a, b) }
    fn sub(a: int32x4_t, b: int32x4_t) -> int32x4_t { vsubq_s32(a, b) }
    fn less(a: int32x4_t, b: int32x4_t) -> int32x4_t { vminq_s32(a, b) }
    fn least(x: int32x4_t) -> int32x4_t { vdupq_n_s32(vminvq_s32(x)) }
}
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
four! { Neon = "simd128", v128;
    fn load(from: &[i32; 12], at: usize) -> v128 { load128(&from.as_chunks::<4>().0[at]) }
    fn store(to: &mut [i32; 12], at: usize, v: v128) { store128(&mut to.as_chunks_mut::<4>().0[at], v) }
    fn all(x: i32) -> v128 { i32x4_splat(x) }
    fn first(x: v128) -> i32 { i32x4_extract_lane::<0>(x) }
    fn add(a: v128, b: v128) -> v128 { i32x4_add(a, b) }
    fn sub(a: v128, b: v128) -> v128 { i32x4_sub(a, b) }
    fn less(a: v128, b: v128) -> v128 { i32x4_min(a, b) }
    fn least(x: v128) -> v128 {
        let x = i32x4_min(x, i32x4_shuffle::<1, 0, 3, 2>(x, x));
        i32x4_min(x, i32x4_shuffle::<2, 3, 0, 1>(x, x))
    }
}
