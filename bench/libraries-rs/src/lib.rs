//! C entry points for the Rust libraries; bench/adapters/ad_rust.c wraps them. Each library is a feature, because
//! build_libraries.sh builds some of them by themselves: they need a newer compiler, or other flags.
#![allow(unexpected_cfgs)] // It leaves out the features of libraries that aren't there.
use std::slice::{from_raw_parts as sl, from_raw_parts_mut as slm};
const FAIL: usize = usize::MAX;

#[cfg(feature = "miniz_oxide")]
mod rust;
