#!/usr/bin/env bash
# capi.sh - tests the C interface with two C programs (capi.c, portable.c), linked with both kinds of libraries, with and
# without debug assertions, which notice a slice from a null pointer. A third one (static.c) takes more from the static library.
set -eu
cd "$(dirname "$0")/.."
cc=${CC:-cc} out=target/capi-test
warnings="-Wall -Wextra -Werror -pedantic -Icapi/include"
echo '#include "zmash.h"' | $cc -std=c99 $warnings -fsyntax-only -x c -
! command -v "${CXX:-c++}" >/dev/null || echo '#include "zmash.h"' | "${CXX:-c++}" $warnings -fsyntax-only -x c++ -
wrap=
[ "$(uname)" != Linux ] || wrap="-DLIMIT_MEMORY -Wl,--wrap=calloc,--wrap=free"
for build in debug release; do
	cargo build -q $([ $build = debug ] || echo --release) -p zmash-capi
	for test in capi portable; do
		$cc -std=c99 -O2 $warnings tests/$test.c -Ltarget/$build -lzmash -Wl,-rpath,"$PWD/target/$build" -o $out
		$out
	done
	$cc -std=c99 $warnings tests/capi.c target/$build/libzmash.a $wrap -o $out
	$out
	$cc -std=c99 -O2 $warnings tests/portable.c target/$build/libzmash.a -o $out
	$out
	$cc -std=c99 -fno-builtin $warnings tests/static.c target/$build/libzmash.a -lm -o $out
	$out
done
