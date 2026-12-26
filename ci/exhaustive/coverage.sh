#!/usr/bin/env bash
# coverage.sh [FUZZER...] - lists the code of the library that no test reaches, or that no input of these fuzzers does. The list
#   is saved in the folder KEEP. If tests/not-reached.txt has no reason for something that no test reaches, this fails.
#   It needs rustup's component llvm-tools (tests/coverage.py).
set -euo pipefail
cd "$(dirname "$0")/../.."
mkdir -p target/tmp; list=${KEEP:-target/tmp}/not-reached.txt what="no test reaches"
[ $# = 0 ] || what="none of the inputs of $* reaches"
tests/coverage.py ${1:+--fuzz "$@"} | tee "$list"
echo "Did: $(grep -cE '^ +[0-9]+  ' "$list" || true) lines of the library have something that $what"
