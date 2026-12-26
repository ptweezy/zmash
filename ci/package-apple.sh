#!/usr/bin/env bash
# package-apple.sh TARGET FOLDER - builds the C library for one of Apple's platforms. package.sh calls this.
#   FOLDER gets lib/libzmash.a and lib/libzmash.dylib. It also works without a Mac, because it needs nothing from Apple.
#   They work with the oldest version of the system that Rust supports: rustc --print deployment-target --target TARGET
set -euo pipefail
[ $# = 2 ] || { sed -n '2,4s/^# \{0,1\}//p' "$0"; exit 2; }
target=$1 dir=$2 work=$CARGO_TARGET_DIR/parts
cd "$(dirname "$0")/.."
rm -rf "$work"; mkdir -p "$work" "$dir/lib"
unset {MACOSX,IPHONEOS,TVOS,WATCHOS,XROS}_DEPLOYMENT_TARGET # which would change what the compiler makes
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1); version=${version%%-*}

RUSTC_WRAPPER=$PWD/ci/packages/rustc.sh \
	cargo rustc -q --release -p zmash-capi --no-default-features --target "$target" --crate-type staticlib -Z build-std=core,alloc
(cd "$work" && llvm-ar x "$CARGO_TARGET_DIR/$target/release/libzmash.a")
# One object is the whole library. The others have functions for the compiler, which come with every program anyway.
mv "$(grep -l zmash_crc32 "$work"/*)" "$work/zmash.o"
llvm-ar rcsD --format=darwin "$dir/lib/libzmash.a" "$work/zmash.o"

shared=; eval "$(ci/targets.py --about "$target")"
[ -n "$shared" ] || exit 0
arch=${target%%-*}; arch=${arch/aarch64/arm64}
case $target in
*-darwin) system=macos;;
*-ios-macabi) system=maccatalyst;;
*-ios-sim | x86_64-apple-ios) system=ios-simulator;;
*-tvos-sim | x86_64-apple-tvos) system=tvos-simulator;;
*-watchos-sim) system=watchos-simulator;;
*-visionos-sim) system=xros-simulator;;
*-visionos) system=xros;;
*) system=${target##*-};;
esac
oldest=$(rustc --print deployment-target --target "$target"); oldest=${oldest#*=}

# What the library needs from the system's own one, as a file for the linker
cat >"$work/libSystem.tbd" <<END
--- !tapi-tbd
tbd-version: 4
targets: [ $arch-$system ]
install-name: /usr/lib/libSystem.B.dylib
exports:
  - targets: [ $arch-$system ]
    symbols: [ $(llvm-nm -u -j "$work/zmash.o" | sed 's/$/,/') dyld_stub_binder ]
...
END
sed -nE 's/^ZMASH_API .*[ *](zmash_[a-z0-9_]+)\(.*/_\1/p' capi/include/zmash.h >"$work/exports"
# Programs find it with the paths that they have for this (@rpath). As long as the version is 0.x, a new x can be incompatible,
# so a program needs at least the x that it was made with.
name=libzmash.${version%%.*}.dylib
rust-lld -flavor darwin -dylib -arch "$arch" -platform_version "${system/maccatalyst/mac-catalyst}" "$oldest" "$oldest" \
	-install_name "@rpath/$name" -current_version "$version" -compatibility_version "${version%.*}" \
	-exported_symbols_list "$work/exports" -dead_strip -x -adhoc_codesign -o "$dir/lib/$name" "$work/zmash.o" "$work/libSystem.tbd"
ln -s "$name" "$dir/lib/libzmash.dylib"
