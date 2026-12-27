#!/usr/bin/env bash
# run.sh TARGET [SECONDS [JOBS]] - builds a fuzzer and runs so many of it at a time, with nightly Rust and libFuzzer from clang.
#   TARGET: decompress, pieces, compress, flushes or checksum. The inputs that it finds stay in fuzz/build/TARGET/corpus and are used again.
#   What fails ends up in fuzz/build/TARGET/ as crash-* or similar. To repeat it: fuzz/build/TARGET/fuzz FILE
#   FUZZER_LIB: libclang_rt.fuzzer.a, if it isn't found. NIGHTLY: the version of Rust, if it isn't called nightly. JOBS=0 only builds.
#   FUZZ_SEED: for libFuzzer's random numbers, from 1 to 4294967295 (a new one if it isn't there)
set -eu
cd "$(dirname "$0")"
target=${1:?which target?} seconds=${2:-60} jobs=${3:-$(nproc)}
arch=$(uname -m)
lib=${FUZZER_LIB:-$(ls /usr/lib/llvm-*/lib/clang/*/lib/linux/libclang_rt.fuzzer-$arch.a /usr/lib*/clang/*/lib/*/libclang_rt.fuzzer*.a 2>/dev/null | grep -v no_main | tail -1)}
[ -n "$lib" ] || { echo "there is no libFuzzer" >&2; exit 1; }
# Only the library is watched for new ways through the code. The judges and the generators would hide what is new there.
watched='"-Cpasses=sancov-module", "-Cllvm-args=-sanitizer-coverage-level=4", "-Cllvm-args=-sanitizer-coverage-pc-table"'
watched+=', "-Cllvm-args=-sanitizer-coverage-inline-8bit-counters", "-Cllvm-args=-sanitizer-coverage-trace-compares"'
# On ARM, libFuzzer needs functions of libgcc's static part. RUSTFLAGS would take the place of the settings in .cargo/config.toml.
flags="'-Zsanitizer=address', '-Clink-arg=$lib', '-Clink-arg=-lstdc++', '-Clink-arg=-lgcc'"
CARGO_TARGET_DIR=build/target cargo "+${NIGHTLY:-nightly}" build -q --release --bin "$target" --target "$arch-unknown-linux-gnu" \
	--config "build.rustflags=[$flags]" -Zprofile-rustflags --config "profile.release.package.zmash.rustflags=[$watched]"
mkdir -p "build/$target/corpus"
cp "build/target/$arch-unknown-linux-gnu/release/$target" "build/$target/fuzz"
[ "$jobs" != 0 ] || exit 0
if [ -z "$(ls "build/$target/corpus")" ]; then
	SEEDS=$PWD/build/$target/corpus cargo test -q --release --manifest-path ../Cargo.toml --test all "seeds::$target" -- --ignored
fi
cd "build/$target"
# There, the search for leaks finds 32 bytes of libFuzzer itself, and stops. On x86, it finds ours.
[ "$arch" != aarch64 ] || export ASAN_OPTIONS=detect_leaks=0
# With the scale, quick inputs get more tries than slow ones.
# An input that takes a while isn't a mistake: level 10 needs up to 20 seconds here. Only what takes longer than the timeout is one.
./fuzz -fork="$jobs" -max_total_time="$seconds" -max_len=5000 -timeout=60 -report_slow_units=60 -rss_limit_mb=4000 -entropic_scale_per_exec_time=1 -print_final_stats=1 ${FUZZ_SEED:+-seed="$FUZZ_SEED"} corpus
