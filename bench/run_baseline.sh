#!/usr/bin/env bash
# Times all other libraries on this machine: run_baseline.sh OUTDIR CORPUSDIR RESULTS [PART...]
# With BENCH_LOCK (see README.md), every part waits there for its turn.
set -u
OUT=$1; CO=$2; RES=$3; shift 3; mkdir -p "$RES"; cd "$OUT" || exit 1
host=$(hostname -s); X=so; [ "$(uname -s)" = Darwin ] && X=dylib
LOCK=${BENCH_LOCK:-}
PIN=; command -v taskset >/dev/null && PIN="taskset -c ${CPU:-2}"
G=gccn C=clangn; [ -d gccn ] || [ -d clangn ] || G=gcc C=clang # setup.sh only makes the last two
[ $X = dylib ] && G=$C
have() { local r= f; for f in "$@"; do [ -f "$f.$X" ] && r=$r,$f.$X; done; echo "${r#,}"; }
# The faster compiler for each library in a first test, on a Zen 5, or on an Alder Lake with ALDERLAKE=1
if [ -n "${ALDERLAKE:-}" ]; then
	CF=$(have $G/{zlib,zlib-small,libdeflate,libdeflate-prs,isal,zlib-ng,chromium,aocl,libslz,qpl,klauspost,miniz_oxide,fdeflate,sirocco,zenflate,lastpng-deflate,zlib-turbo,zflate,ferroflate} $C/{cloudflare,dougallj,miniz})
	CS=$(have $G/{libdeflate,zlib-ng,isal,zlib,zenflate,lastpng-deflate,zlib-turbo,zflate,ferroflate} $C/{7zip,zopfli,ect,zultra})
	DF=$(have $C/{7zip,aocl,miniz,zlib,isal,zlib-ng,zlib-rs,libdeflate,libdeflate-prs,chromium,cloudflare} $G/{dougallj,libslz,wuffs,qpl,klauspost,miniz_oxide,zune,sirocco,zenflate,zlib-turbo,zflate,ferroflate})
else
	CF=$(have $G/{zlib,zlib-small,libdeflate,libdeflate-prs,isal,zlib-ng,cloudflare,chromium,aocl,libslz,qpl,klauspost,miniz_oxide,fdeflate,sirocco,zenflate,lastpng-deflate,zlib-turbo,zflate,ferroflate,apple,apple-zlib} $C/miniz)
	CS=$(have $G/{libdeflate,zlib-ng,isal,zlib,zenflate,lastpng-deflate,zlib-turbo,zflate,ferroflate,zopfli,zultra} $C/{7zip,ect})
	DF=$(have $C/{7zip,aocl,miniz,zlib,isal,zlib-ng,zlib-rs,libdeflate,libdeflate-prs} $G/{chromium,cloudflare,dougallj,libslz,wuffs,qpl,klauspost,miniz_oxide,zune,sirocco,zenflate,zlib-turbo,zflate,ferroflate,apple,apple-zlib})
fi
CF=$CF,$(have $G/zlib-rs); VER=$(have $G/{libdeflate,zlib,isal})
S1=$(ls "$CO"/s1/*); N1=$(ls "$CO"/[gn]1/*); FULL=$(ls "$CO"/silesia/*)
run() { local n=$1 min=$2; shift 2; ${LOCK:+$LOCK "$HOSTNAME/zmash: baseline $n, ~$min min"} $PIN ./bench -t "$host" "$@" >"$RES/$n.tsv.tmp" 2>"$RES/$n.err" && mv "$RES/$n.tsv.tmp" "$RES/$n.tsv"; echo "$n exit $? $(wc -l <"$RES/$n.err") messages"; }
FASTL="-L zlib=1,3,6,9 -L zlib-small=1,6 -L aocl=1,3,6,9 -L miniz=1,6,9 -L miniz_oxide=1,3,6,9 -L zlib-turbo=1,3,4,6,9 -L zflate=1,3,5,6,9"
p_small()  { for s in 64 256 1024 4096; do run c-$s 2 -m c -r 5 -s $s -B 131072 $FASTL -V "$VER" -R "$CF" -- $S1; done; }
p_mid()    { run c-16384 2 -m c -r 4 -s 16384 -B 524288 $FASTL -V "$VER" -R "$CF" -- $S1; run c-65536 2 -m c -r 3 -s 65536 -B 1048576 $FASTL -V "$VER" -R "$CF" -- $S1; }
p_qpl()   { for s in 64 256 1024 4096 0; do run c-qpl-$s 1 -m c -r 5 -s $s -B 131072 -V "$VER" -R "$(have $G/qpl)" -- $S1; done; }
p_whole()  { run c-whole 3 -m c -r 3 $FASTL -V "$VER" -R "$CF" -- $S1; }
p_max()    { run c-max 6 -m c -r 1 -L libdeflate=9,10,11,12 -L zlib-ng=9 -L isa-l=3 -L zlib=9 -L zenflate=23,26,30 -L lastpng-deflate=5,6 -L zlib-turbo=10,11,12 -L zflate=10,12 -L ferroflate=10 -L zopfli=5,15 -L ect=2,3,5,9 -V "$VER" -R "$CS" -- $S1; }
p_kinds()  { run c-kinds 4 -m c -r 3 -L zlib=1,6 -L aocl=1,6 -L miniz=1 -L miniz_oxide=1 -L klauspost=1,5 -L zlib-ng=1,3,6,9 -L cloudflare=1,6 -L chromium=1,6 -L dougallj=6 -L zlib-rs=1,6 -L fdeflate=1,4 -L sirocco=1,3,6,9 -L zenflate=1,5,10,15,22 -L lastpng-deflate=1,2,3,6 -L zlib-turbo=1,6,9 -L zflate=1,3,6,9 -L ferroflate=1,4,7,9,10 -L zlib-small=1 -V "$VER" -R "$CF" -- $N1; }
Z6=$G/zlib.$X:6 L12=$G/libdeflate.$X:12 # who makes the streams for decoders. Those that aren't there get skipped.
p_d()      { run d-whole 2 -m d -r 9 -S "$Z6,$L12,$G/isal.$X:1,$G/libdeflate.$X:1" -R "$DF" -- $S1; run d-kinds 2 -m d -r 7 -S "$Z6" -R "$DF" -- $N1; }
p_dsmall() { for s in 64 256 1024 4096 16384 65536; do run d-$s 1 -m d -r 9 -s $s -B 524288 -S "$Z6,$L12" -R "$DF" -- $S1; done; }
p_stream() { run cs-64k 2 -m cs -r 3 -k 65536,65536 $FASTL -V "$VER" -R "$CF" -- $S1; run ds-64k 1 -m ds -r 7 -k 65536,65536 -S "$Z6" -R "$DF" -- $S1; run ds-4k 1 -m ds -r 7 -k 4096,4096 -S "$Z6" -R "$DF" -- $S1; }
p_sums()   { run k 1 -m k -r 9 -s 1,8,16,31,64,100,256,1000,4096,65536,0 -B 262144 -R "$(have $G/{zlib,libdeflate,isal,zlib-ng,zlib-rs,cloudflare,chromium,aocl,dougallj,libslz,miniz,wuffs,zenflate,zlib-turbo,zflate,crc32fast,crcfast,apple-zlib})" -- "$CO/s1/mozilla"; }
p_full()   { run d-full 2 -m d -r 5 -S "$Z6" -R "$(have $C/{isal,zlib-ng,libdeflate,libdeflate-prs,zlib})" -- $FULL; run c-full 3 -m c -r 3 -L libdeflate=1,2,6 -L libdeflate+PRs=1 -L isa-l=0,1,2,3 -L zlib-ng=1,2,6 -L zlib=1 -R "$(have $G/{libdeflate,libdeflate-prs,isal,zlib-ng,libslz,zlib})" -- $FULL; }
for p in ${*:-small mid whole d dsmall stream sums kinds full max}; do p_$p; done
