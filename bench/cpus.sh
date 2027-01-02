#!/usr/bin/env bash
# cpus.sh [compress|decompress|pieces|checksums|smallest|files|memory|dna] - times this library beside the fastest others on this machine, in the tests that
# the tables of docs/design.md and RESULTS.md are made from, and prints one line per measurement. Takes about ten minutes (9 on a Ryzen 7
# 9800X3D, 21 on a Cortex-A76), or with a word, only this part of them. "smallest" are the other libraries that make the smallest output,
# whatever it takes: one round of 3 to 5 minutes, or 10 on a Cortex-A76. "files" is only done when asked for: the table of the smallest output,
# file by file, is the same for all CPUs.
# It takes about 24 minutes on an Apple M1, and cpus.py adds it as "files". "memory" is how much memory each library has in use, only when
# asked for, too, and only on Linux. It takes about a minute with 16 threads, and cpus.py adds it as "memory".
# "dna" is sequencing data, only when asked for, in about two minutes: it needs 'dna.py ~/bench-data'. 'dna.py table' shows the numbers, and
# cpus.py adds them as "dna".
# The other libraries and the test data come from 'TAGS="gccn clangn" setup.sh ~/bench-data all' (or the folder that BENCH_DATA names).
# It names those that are missing, and does without them.
#   BUILT=1  uses what was built last time.  BUILD_ONLY=1  stops after building.  CPU=N  runs on this one (Linux, default 2)
#   PROCESSES=N  see below. On a Cortex-A72, 16 of them are better for "decompress" and "dna".
# Example: bench/cpus.sh >raw.tsv; bench/cpus.py add zen5 raw.tsv; bench/cpus.py
set -eu
cd "$(dirname "$0")/.."; R=$PWD; PATH=$HOME/.cargo/bin:$PATH; what=${1:-all}
case $what in all | compress | decompress | pieces | checksums | smallest | files | memory | dna) ;; *) echo "cpus.sh: there is no part called $what" >&2; exit 2;; esac
B=${BENCH_DATA:-~/bench-data}; to=$R/target/cpus; mkdir -p "$to"
if [ "$(uname)" = Darwin ]; then X=dylib PIN= LINK="-dynamiclib -Wl,-exported_symbol,_library_get -Wl,-dead_strip"
	cpu=$(sysctl -n machdep.cpu.brand_string)
else X=so PIN="taskset -c ${CPU:-2}" LINK="-shared -Wl,-Bsymbolic -Wl,--exclude-libs,ALL -Wl,--gc-sections"
	# There may be several kinds of cores. This is the one for the tests.
	cpu=$(LC_ALL=C lscpu -e=CPU,MODELNAME 2>/dev/null | sed -n "s/^ *${CPU:-2}  *//p")
	[ -n "$cpu" ] || cpu=$(LC_ALL=C lscpu | sed -n 's/^ *Model name: *//p' | head -1); fi
case $cpu in "" | -) cpu="unknown CPU";; esac
if [ -z "${BUILT:-}" ]; then
	CARGO_TARGET_DIR=$to/lib cargo build -q --release -p zmash-capi >&2
	cc -O2 -fPIC -fvisibility=hidden $LINK -DRNAME='"zmash"' -Icapi/include bench/adapters/ad_zmash.c "$to/lib/release/libzmash.a" -o "$to/zmash.$X"
	cc -std=gnu11 -O2 bench/bench.c -o "$to/bench" -ldl
fi
[ -z "${BUILD_ONLY:-}" ] || exit 0
printf 'cpu\t%s\n' "$cpu"
# Each library as the compiler that suits it best makes it, for this CPU (folders with an n) or for any. clang takes a Cortex-A72 for one
# that has PMULL, and what it makes for that crashes.
makers="clangn gccn clang gcc"
if grep -qs '^Features' /proc/cpuinfo && ! grep -q pmull /proc/cpuinfo; then makers="gccn gcc"; fi
find_it() { for d in $makers; do [ ! -e "$B/libraries/out/$d/$1.$X" ] || { echo "$B/libraries/out/$d/$1.$X"; return; }; done; echo "cpus.sh: no $1" >&2; }
libs=$to/zmash.$X levels=()
add() { local f; f=$(find_it "$1"); [ -z "$f" ] || { libs=$libs,$f; [ -z "${2:-}" ] || levels+=(-L "$2"); }; }
# TEST BENCH_ARGS... The memory that a process gets from the system can change its speed, on a Cortex-A72 by up to 15%. So four processes do
# the same, one after the other, and cpus.py takes the median.
processes=${PROCESSES:-4}
t() {
	local n=$1 i; shift
	for ((i = 0; i < processes; i++)); do
		(cd "$B/${data:-corpus/s1}" && { $PIN "$to/bench" -R "$libs" "$@" -- * 2>"$to/err" || echo "cpus.sh: the benchmark for '$n' ended with exit code $?" >&2; } | sed "s/^/$n	/")
		grep -E 'FAILED|skipped' "$to/err" >&2 || true
	done
}
wants() { [ "$what" = all ] && [ "$1" != files ] && [ "$1" != memory ] && [ "$1" != dna ] || [ "$what" = "$1" ]; }
if wants compress; then
	libs=$to/zmash.$X; levels=(-L zmash=1,2,3,4,5,6,7,8,9,10)
	add libdeflate-prs libdeflate+PRs=1,2,3,4,5,6,7,8,9,10,11,12; add isal isa-l=0,1,2,3
	add libslz libslz=1; add zlib-ng zlib-ng=1,2,3,6,9; add zlib zlib=6,9
	add sirocco; add zenflate zenflate=1,9,15,22; add lastpng-deflate lastpng-deflate=1,2,3
	add zlib-turbo zlib-turbo=1,4,6,9; add zflate zflate=1,3,6,9; add ferroflate
	t c -m c -r 5 -T 16 "${levels[@]}"
	t c -m c -r 9 -T 12 -s 64,256,1024,4096 -B 32768 "${levels[@]}"
fi
if wants decompress; then
	libs=$to/zmash.$X; for l in libdeflate-prs isal zlib-ng zlib sirocco zenflate zlib-turbo zflate ferroflate; do add $l; done
	z=$(find_it zlib) l=$(find_it libdeflate)
	t d -m d -r 15 -T 7 -S "$z:6"
	t d -m d -r 15 -T 7 -s 64,256,1024,4096,65536 -B 131072 -S "$z:6,$l:12"
fi
if wants pieces; then
	# gzip files that arrive bit by bit, like everything that a program gets from a network
	libs=$to/zmash.$X; for l in isal zlib-ng zlib zlib-rs dougallj chromium cloudflare sirocco zenflate zlib-turbo ferroflate; do add $l; done
	for n in 1024 4096 65536; do t "s$n" -m ds -f gzip -k "$n,65536" -r 15 -T 2.5 -S "$(find_it zlib):6"; done
fi
if wants checksums; then
	libs=$to/zmash.$X; for l in libdeflate-prs isal zlib-ng zlib crcfast crc32fast dougallj zenflate zlib-turbo zflate; do add $l; done
	t k -m k -r 20 -T 2.5 -s 64,-64,1024,-1024,65536,0 -B 262144
fi
if wants smallest; then
	libs= levels=() processes=1; add ect ect=9; add zopfli zopfli=15; add zenflate zenflate=23,26,30; add lastpng-deflate lastpng-deflate=5,6
	add zlib-turbo zlib-turbo=10,11,12; add zflate zflate=10,12; libs=${libs#,}
	t c -m c -r 1 "${levels[@]}"
	t c -m c -r 1 -s 64,256,1024,4096 -B 32768 "${levels[@]}"
fi
if wants files; then
	# Only sizes count here, so all cores work at once
	libs=$to/zmash.$X levels=(-L zmash=10)
	add libdeflate-prs libdeflate+PRs=12; add 7zip 7zip=10; add zultra; add zopfli zopfli=15; add ect ect=9,10060,30250
	add zenflate zenflate=30; add lastpng-deflate lastpng-deflate=6; add zlib-turbo zlib-turbo=12; add ferroflate ferroflate=10
	for d in s1 g1; do
		(cd "$B/corpus/$d" && ls | xargs -P "$(getconf _NPROCESSORS_ONLN)" -I{} "$to/bench" -R "$libs" -m c -r 1 "${levels[@]}" -- {} 2>"$to/err" | sed "s/^/f$d	/")
		grep -E 'FAILED|skipped' "$to/err" >&2 || true
	done
fi
if wants dna; then
	# BAM files, and some FASTQ files, consist of blocks. samtools and bgzip put up to 65280 bytes of data into one. Other FASTQ files are in one piece.
	data=dna libs=$to/zmash.$X levels=()
	add libdeflate-prs; add isal; add zlib-ng zlib-ng=1,2,3,6,9; add zlib zlib=1,6,9
	add sirocco; add zenflate zenflate=1,9,15,22; add lastpng-deflate lastpng-deflate=1,2,3
	add zlib-turbo zlib-turbo=1,4,6,9; add zflate zflate=1,3,6,9; add ferroflate
	z=$(find_it zlib) l=$(find_it libdeflate)
	t nc -m c -r 5 -T 8 -s 65280 -B 2097152 "${levels[@]}"
	t nd -m d -r 15 -T 7 -s 65280 -S "$z:6,$l:6"
	t nd -m d -r 9 -T 7 -S "$z:6"
fi
if wants memory; then
	# This counts pages, which doesn't depend on what else the machine does, so all cores work at once. Each writes whole lines.
	cc -std=gnu11 -O2 -rdynamic bench/memory.c -ldl -lpthread -o "$to/memory"
	libs=$to/zmash.$X; m() { local f; f=$(find_it "$1"); [ -z "$f" ] || libs="$libs $f${2:+=$2}"; }
	m libdeflate-prs 1,2,3,4,5,6,7,8,9,10,11,12; m isal; m zlib 1,6,9; m zlib-ng 1,6,9; m zlib-rs 1,6,9; m miniz_oxide 1,6,9; m libslz 1; m ect 9; m zopfli 15
	m sirocco 1,6,9; m zenflate 1,9,15,22,30; m lastpng-deflate 1,2,3,6; m zlib-turbo 1,6,9,12; m zflate 1,6,9,12; m ferroflate 1,4,7,9,10
	for f in "$B"/corpus/s1/*; do for l in $libs; do echo "$f $l"; done; done | xargs -P "$(getconf _NPROCESSORS_ONLN)" -L 1 \
		sh -c '"$0" -s 1024,4096,65536,0 "$1:6" "$2" "$3" 2>&1 | sed -u "s/^/m	/"' "$to/memory" "$(find_it zlib)"
fi
