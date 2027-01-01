#!/usr/bin/env bash
# bundle-wasm.sh [OUTDIR] - builds the WebAssembly module and packs it up with zmash.js, for browsers, Node.js, Deno and Bun.
#   It makes zmash-VERSION-js.tgz in OUTDIR (target/packages), which npm can install, and a .json file that says what is in it.
#   It needs rustup's component rust-src.
set -euo pipefail
cd "$(dirname "$0")/.."
out=${1:-target/packages}
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
dir=target/package/zmash-$version-js
rm -rf "$dir"; mkdir -p "$dir"

# As in package.sh: Rust's core and alloc are built from their source, with the library's own settings from .cargo/config.toml, and
# nothing about this computer gets into the module.
unset RUSTFLAGS CARGO_ENCODED_RUSTFLAGS "${!CARGO_TARGET_@}" "${!CARGO_PROFILE_@}"
export RUSTC_BOOTSTRAP=1 CARGO_INCREMENTAL=0 CARGO_UNSTABLE_ADVANCED_ENV=true
flags=("--remap-path-prefix=$PWD=zmash" "--remap-path-prefix=$(rustc --print sysroot)=rust")
# All browsers have had SIMD since 2023. With it, levels 1 to 9 have the match finders for ARM, which take 17 KB of the module. Levels 1 to 8
# are up to twice as fast as without SIMD, level 9 is three to eight times as fast, and level 10 two to three times.
flags+=(-Ctarget-feature=+simd128)
# The size after compression matters most here. So there are no texts for panics, and Rust's own functions, such as those that
# sort, are the small variants. With the level "s", the module would be another 5% smaller, but only half as fast.
flags+=(-Zunstable-options -Cpanic=immediate-abort)
CARGO_BUILD_RUSTFLAGS="[$(printf "'%s', " "${flags[@]}")]" RUSTC_WRAPPER=$PWD/ci/packages/rustc.sh \
	cargo rustc -q --release -p zmash-wasm --target wasm32-unknown-unknown -Z build-std=core,alloc \
		-Z build-std-features=optimize_for_size -- -C strip=symbols
cp target/wasm32-unknown-unknown/release/zmash_wasm.wasm "$dir/zmash.wasm"
cp wasm/zmash.js wasm/zmash.d.ts wasm/package.json wasm/README.md LICENSE-MIT LICENSE-APACHE "$dir/"
ci/bundle.py wasm "$dir" "$out/zmash-$version-js.tgz"
