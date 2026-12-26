//! Leaves the C compiler's start-up files out of the shared library on Linux. They call functions when a library is loaded or unloaded,
//! and this one has none. The packages of ci/package.sh don't have them either.
use std::env::var;

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    // If somebody has chosen a linker, it may be one that has no such files and doesn't know this option.
    let is_chosen =
        var("RUSTC_LINKER").is_ok() || var("CARGO_ENCODED_RUSTFLAGS").is_ok_and(|flags| flags.contains("linker"));
    if var("CARGO_CFG_TARGET_OS").is_ok_and(|os| os == "linux") && !is_chosen {
        println!("cargo::rustc-cdylib-link-arg=-nostartfiles");
    }
}
