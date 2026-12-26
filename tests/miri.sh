#!/usr/bin/env bash
# miri.sh [TARGET...] - runs the small tests in Miri, which finds undefined behavior and can stand in for other computers:
# by default for an x86-64, a big-endian and a 32-bit one, whatever this one is. (Not for one with a 64-bit ARM CPU: most tests
# would stop at a NEON instruction that Miri doesn't know.) It needs nightly Rust with the components miri and rust-src.
# Miri only uses one core, so each test gets a process of its own, and JOBS=4 of them run at a time (default: one per core).
# One that takes more than MINUTES=10 has failed. It should do less work in Miri: see small() in tests/util/harness.rs.
# Another way to choose tests: ONLY=plain::copies miri.sh s390x-unknown-linux-gnu
# In Miri, a program can't ask what the CPU can do. So for x86-64, there are several rounds, until each function for certain CPUs
# has had its turn. FEATURES=+avx2,+bmi1,+bmi2,+lzcnt,+popcnt is a single round with these CPU features.
set -u
cd "$(dirname "$0")/.." || exit
[ $# -gt 0 ] || set -- x86_64-unknown-linux-gnu s390x-unknown-linux-gnu i686-unknown-linux-gnu
flags=${MIRIFLAGS:-} count=0 failed=0
# The checks of all references and values take up to three quarters of the time. So they are only for the functions with unsafe code,
# and for those that everybody calls. Elsewhere, Miri still finds what is outside of an allocation, or has no value.
# ci/exhaustive/miri.py reads these two lines, too.
export fast="-Zmiri-disable-stacked-borrows -Zmiri-disable-validation"
export checked="mem:: checksum:: interface:: plain::streams plain::pieces"
export CARGO_PROFILE_TEST_OPT_LEVEL=0 # Miri has no optimizations, and complains if it should.
export target MIRIFLAGS MINUTES=${MINUTES:-10} CONFIG CARGO_TARGET_DIR
command -v timeout >/dev/null || { timeout() { shift; "$@"; }; export -f timeout; } # Macs don't have it.

one() { # the name of a test, and the program that it is in
	[[ $1 =~ ^(${checked// /|}) ]] || MIRIFLAGS+=" $fast"
	local out more r=0 start=$SECONDS name=$1; shift
	out=$(timeout "${MINUTES}m" cargo +nightly miri test -q --config "$CONFIG" --target "$target" "$@" -- --exact "$name" --nocapture 2>&1) || r=$?
	case $r:$out in
	0:*"test result: ok. 1 passed"*)
		more=$(grep "^fingerprints" <<<"$out")
		printf '%s\n' "ok $((SECONDS - start)) s  $name${more:+, $more}"
		return
		;;
	0:*"test result: ok. 0 passed; 0 failed; 1 ignored"*)
		printf '%s\n' "ignored  $name"
		return
		;;
	esac
	[ $r != 124 ] || out+=$'\n'"It takes more than $MINUTES minutes."
	printf '%s\n' "FAILED $name" "$out"
	return 1
}
export -f one

cpu() { # the CPU features that a type in src/cpu.rs stands for. Without one of them, tests for these CPUs would do nothing.
	local list; list=$(sed -nE "s/^ *$1 = [A-Z0-9_ |]+, \"(.+)\";/\1/p" src/cpu.rs)
	[ -n "$list" ] || { echo "$1 isn't in src/cpu.rs." >&2; exit 1; }
	echo "+${list//,/,+}"
}

round() { # the CPU features, and regular expressions for the names of the tests, and for those among them that aren't needed
	local program list tests=
	CONFIG="build.rustflags=[${1:+'-Ctarget-feature=$1'}]" CARGO_TARGET_DIR=target/miri${1:+-features}
	echo "== $target ${1//+/}"
	for program in --lib "--test all"; do
		list=$(cargo +nightly miri test -q --config "$CONFIG" --target "$target" $program -- --list ${ONLY:+"$ONLY"}) || { failed=1; return; }
		tests+=$(sed -nE "/${2:-.}/s/: test\$/ $program/p" <<<"$list")$'\n'
	done
	tests=$(grep -E . <<<"$tests" | grep -vE "${3:-^$}") || { [ -n "${ONLY:-}" ] || { echo "No test is called ${2:-anything}."; failed=1; }; return; }
	count=$((count + $(wc -l <<<"$tests")))
	xargs -P "${JOBS:-$(getconf _NPROCESSORS_ONLN)}" -L 1 bash -c 'one "$@"' one <<<"$tests" || failed=1
}

pclmul=$(cpu Pclmul) && avx2=$(cpu Vpclmul) && vnni=$(cpu Vnni) && avx512=$(cpu Avx512) || exit
for target in "$@"; do
	case $target in
	x86_64-* | aarch64-*) MIRIFLAGS=$flags ;;
	# These are there to compare results, and have no unsafe code of their own.
	*) MIRIFLAGS="$flags $fast" ;;
	esac
	case ${FEATURES-all}:$target in
	all:x86_64-*)
		# Without AVX2, only the checksums have unsafe code. (Without this feature, only CRC-32 is different: the plain code, which has
		# a test of its own.) The rest is what the other computers get, too.
		round "$pclmul" "checksum|mem::|cpu::|plain::"
		round "$avx2" . fast_plain
		round "$vnni,+avx512f,+avx512vl,+avx512vnni" "checksum::tests::(vnni|edges|long)" # Miri wants the features of AVX-512 for AVX-VNNI, too.
		round "$avx512" "checksum|mem::"
		;;
	all:*) round "" ;;
	*) round "$FEATURES" ;;
	esac
done
echo "$count tests"
[ $count != 0 ] && [ $failed = 0 ]
