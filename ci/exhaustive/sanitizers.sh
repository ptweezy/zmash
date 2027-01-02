#!/usr/bin/env bash
# sanitizers.sh address|memory|thread [ARGUMENT of the test program...] - builds the library, the tests and Rust's own libraries
#   with one of the compiler's sanitizers, and runs the tests
# sanitizers.sh c - tests/capi.c and tests/portable.c, built with sanitizers and with a library that has them, too
# sanitizers.sh valgrind [ARGUMENT of the test program...] - the same programs with the normal library, and the tests in Rust with as
#   little work as in Miri, in valgrind
# All of them need rustup's component rust-src, and clang. The compiler is the one that builds releases.
# With ORIGINS=1, MemorySanitizer also says where memory without a value comes from, but it takes twice as long.
set -euo pipefail
cd "$(dirname "$0")/../.."
export RUSTC_BOOTSTRAP=1
target=$(rustc -vV | sed -n 's/^host: //p') out=$PWD/target/sanitizers; mkdir -p "$out"
# Reports have names and lines with this program, and with this little bit of debug information. Otherwise, they only have addresses.
symbolizer=$(command -v llvm-symbolizer || ls /usr/bin/llvm-symbolizer-* 2>/dev/null | tail -1 || true)
export ASAN_SYMBOLIZER_PATH=$symbolizer MSAN_SYMBOLIZER_PATH=$symbolizer TSAN_OPTIONS=external_symbolizer_path=$symbolizer
export CARGO_PROFILE_RELEASE_DEBUG=line-tables-only
strict="-std=c99 -g -Wall -Wextra -Werror -Icapi/include -fno-omit-frame-pointer -fno-sanitize-recover=all"

# What makes Cargo build everything with a sanitizer. RUSTFLAGS would replace the library's own settings instead of adding to them.
with() {
	local more=
	[ "$1" != memory ] || more=${ORIGINS:+",'-Zsanitizer-memory-track-origins'"}
	# ThreadSanitizer doesn't see what assembly does. For older ARM CPUs, src/mem.rs needs some to hand memory from one thread to another, and
	# then there are reports of races that don't exist. With this feature, it is a single instruction, which the compiler knows.
	[ "$1" != thread ] || ! grep -qsw atomics /proc/cpuinfo || more=",'-Ctarget-feature=+lse'"
	echo "build.rustflags=['-Zsanitizer=$1','-Cforce-frame-pointers=yes'$more]"
}
library() { # SANITIZER: builds libzmash.a with it, and prints its path
	cargo rustc -q --release -p zmash-capi --target "$target" --target-dir "$out/$1" --config "$(with "$1")" --crate-type staticlib -Zbuild-std=core,alloc
	echo "$out/$1/$target/release/libzmash.a"
}
build() { # NAME LIBRARY COMPILER...: capi.c and portable.c. In capi.c, memory runs out at every possible place, as in tests/capi.sh.
	local name=$1 library=$2; shift 2
	"$@" tests/capi.c "$library" -DLIMIT_MEMORY -Wl,--wrap=calloc,--wrap=free -o "$out/capi-$name"
	"$@" tests/portable.c "$library" -o "$out/portable-$name"
}
both() { # NAME COMMAND...: runs what build() has made
	local name=$1; shift
	for test in capi portable; do echo "== $test.c, $name"; "$@" "$out/$test-$name" $([ $test = capi ] || echo "${ROUNDS:-1000} ${SEED:-1}"); done
}

case ${1:-} in
address | memory | thread)
	kind=$1; shift
	[ $# -gt 0 ] || set -- ""
	# This is about our own code. zlib isn't built with the sanitizer, so memory that it has written would count as uninitialized.
	export JUDGES=; [ "$kind" != memory ] || export ZLIB=none
	export CARGO_PROFILE_RELEASE_PANIC=unwind # as in all tests; with -Zbuild-std, that has to be said
	export PATIENCE=${PATIENCE:-400} # On a slow CPU without AVX-512, MemorySanitizer takes four times as long as on others.
	cargo test -q --release --lib --test all --target "$target" --target-dir "$out/$kind" --config "$(with "$kind")" -Zbuild-std -- --nocapture "$@";;
c)
	for kind in address memory; do
		a=$(library $kind)
		more=$kind; [ $kind != address ] || more=address,undefined
		build $kind "$a" clang $strict -O1 -fsanitize=$more
		both $kind
	done
	cargo build -q --release -p zmash-capi
	for cc in clang gcc; do
		build $cc target/release/libzmash.a $cc $strict -O2 -fsanitize=undefined,address
		both $cc
	done
	echo "Did: 2 programs with 4 kinds of builds, ${ROUNDS:-1000} rounds of portable.c each";;
valgrind)
	shift
	cargo build -q --release -p zmash-capi
	build valgrind target/release/libzmash.a cc -std=c99 -g -O2 -Icapi/include
	valgrind="valgrind -q --error-exitcode=9 --track-origins=yes --suppressions=$PWD/ci/exhaustive/valgrind.supp"
	ROUNDS=${ROUNDS:-300} both valgrind $valgrind --leak-check=full --errors-for-leak-kinds=definite
	# Rust's test framework can have memory left at the end, so nothing looks for leaks here.
	runner=CARGO_TARGET_$(tr a-z- A-Z_ <<<"$target")_RUNNER
	env "$runner=$valgrind --leak-check=no --trace-children=yes" SMALL=1 JOBS="$(nproc)" PATIENCE=2000 \
		cargo test -q --release --test all -- --skip small_stack --skip big:: "$@"
	echo "Did: 2 programs in C with ${ROUNDS:-300} rounds, and the tests in Rust with little work";;
*) sed -n '2,9s/^# \{0,1\}//p' "$0"; exit 2;;
esac
