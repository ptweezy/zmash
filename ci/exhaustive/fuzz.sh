#!/usr/bin/env bash
# fuzz.sh TARGET - runs one of the fuzzers for MINUTES (default: 1) on all cores. fuzz/run.sh says what it needs.
#   It goes on from the inputs in fuzz/build/TARGET/corpus. At the end, only those stay that are needed to reach everything that
#   all of them reach. What made it fail is copied to the folder KEEP.
set -euo pipefail
cd "$(dirname "$0")/../.."
target=$1 seconds=$(awk "BEGIN { print int(60 * ${MINUTES:-1}) + 1 }") built=fuzz/build/$1
mkdir -p target/tmp; log=$PWD/target/tmp/fuzz.log keep=$(cd "${KEEP:-target/tmp}" && pwd)
rm -f "$built"/*-*
# as in fuzz/run.sh
[ "$(uname -m)" != aarch64 ] || export ASAN_OPTIONS=detect_leaks=0

code=0; fuzz/run.sh "$target" "$seconds" "$(nproc)" 2>&1 | tee "$log" || code=$?
# #123456: cov: 5131 ft: 14522 corp: 1999 exec/s 5000 oom/timeout/crash: 0/0/0 time: 60s job: 12 dft_time: 0
did=$(sed -nE 's/^#([0-9]+): cov: ([0-9]+) .* corp: ([0-9]+) .*/\1 inputs, \2 places in the code reached/p' "$log" | tail -1)

# What went wrong, without all that libFuzzer prints after it
[ $code = 0 ] || sed -nE '/panicked at/ {p; n; p}; /^SUMMARY: /p' "$log" | head -n 8
for file in "$built"/*-*; do
	[ -f "$file" ] || continue
	cp "$file" "$keep/"
	echo "Again: fuzz/run.sh $target 0 0; base64 -d <<<'$(base64 -w 0 "$file")' >input; $built/fuzz input"
done
if [ $code != 0 ]; then echo "Did: ${did:-nothing}"; exit $code; fi

cd "$built"
rm -rf needed; mkdir needed
before=$(find corpus -type f | wc -l)
./fuzz -merge=1 -timeout=60 -rss_limit_mb=4000 needed corpus >>"$log" 2>&1 || { tail -n 30 "$log"; exit 1; }
rm -rf corpus; mv needed corpus
echo "Did: $did; $(find corpus -type f | wc -l) inputs kept of $before"
