#!/usr/bin/env bash
# compare.sh OLD [LEVELS] - times this checkout ("new") beside another version of it ("old") and a few other libraries, in
# the most important tests. It prints a table for each and a short one for all, and takes about three minutes.
#   OLD     a commit, or a folder with another checkout
#   LEVELS  for compression, such as 1,6,9. Without them, only decompression and the checksums are timed.
# The other libraries and the test data come from setup.sh, in $BENCH_DATA (~/bench-data by default). Only compare numbers
# from the same run with each other. If one of the other libraries can't take part, it says so at the end. On GitHub's machines,
# it stops then, because the best one may be missing.
set -eu
[ $# -ge 1 ] || { sed -n '2,8s/^# \{0,1\}//p' "$0"; exit 2; }
from=$1 levels=${2:-}; [ -d "$from" ] && from=$(cd "$from" && pwd)
cd "$(dirname "$0")/.."
data=${BENCH_DATA:-~/bench-data}; export OUT=$data/libraries/out
if [ "$(uname)" = Darwin ]; then G=clang X=dylib; else G=gcc X=so; fi
to=$PWD/target/compare; rm -rf "$to"; mkdir -p "$to"

# The others. libdeflate-prs has other open pull requests that make libdeflate faster (see setup.sh).
all="libdeflate libdeflate-prs isal zlib zlib-ng libslz"
"$OUT/bench" -i -R "$(printf "$OUT/$G/%s.$X," $all)" 2>"$to/problems" >/dev/null ||
	{ cat "$to/problems"; echo "compare.sh: bench/setup.sh has to make the other libraries first"; exit 1; }
[ "$(uname -sm)" = "Darwin x86_64" ] && may_lack=/isal. || may_lack=/nothing # see setup.sh
if [ -n "${CI:-}" ] && grep -vF $may_lack "$to/problems"; then
	echo "${GITHUB_ACTIONS:+::error::}compare.sh: the best of the others may be missing, so nothing is timed."; exit 1
fi

if [ -d "$from" ]; then versions="new old@$from"
else # it can't be in a folder of this checkout, or Cargo builds it with the settings of this one, too
	old=$(mktemp -d); trap 'rm -rf "$old"' EXIT
	git archive "$(git rev-parse --verify "$from^{commit}")" | tar -x -C "$old"; versions="new old@$old"
fi
BUILD_ONLY=1 bench/time.sh "$versions" ""

t() { # NAME WHAT BENCH_ARGS...
	local name=$1; printf '\n== %s: %s\n' "$1" "$2"; shift 2
	SHOW=$to/$name.tsv BUILT=1 bench/time.sh "$versions" "$libraries" "$@"
	grep -E '^bench: (skipped|FAILED)' target/time/last.err >>"$to/problems" || true
}
libraries=$(printf "$G/%s " $all) made="$G/zlib:6,$G/libdeflate:12"
t files 'decompression, files of 1 MB' -m d -r 50 -T 25 -S $made -- "$data"/corpus/s1/*
t kinds 'decompression, other kinds of data' -m d -r 50 -T 20 -S $G/zlib:6 -- "$data"/corpus/[gn]1/*
for s in 64 1024 16384; do
	t $s "decompression, pieces of $s bytes" -m d -r 50 -T 15 -s $s -B 262144 -S $made -- "$data"/corpus/s1/*
done
t sums 'checksums' -m k -r 100 -T 5 -s 16,256,4096,0 -B 262144 -- "$data"/corpus/s1/mozilla
for s in 64 1024 65536; do
	t new-$s "decompression, a new decompressor for each piece of $s bytes" -m d -n -r 50 -T 10 -s $s -B 524288 -S $G/zlib:6 -- "$data"/corpus/s1/*
done
if [ -n "$levels" ]; then
	L=(-L "new=$levels" -L "old=$levels"); case ,$levels, in *,1,*) and=$levels;; *) and=1,$levels;; esac
	t c-files 'compression, files of 1 MB' -m c -r 25 -T 45 "${L[@]}" -L "libdeflate=$levels" -L "libdeflate+PRs=$and" -L "zlib=$levels" -L "zlib-ng=$levels" -- "$data"/corpus/s1/*
	# With small pieces, the others take part with all levels but libdeflate's three slowest ones: any of them can be the best.
	L+=(-L libdeflate=1,2,3,4,5,6,7,8,9 -L libdeflate+PRs=1,2,3,4,5,6,7,8,9)
	t c-1024 'compression, pieces of 1 KB' -m c -r 25 -T 30 -s 1024 -B 65536 "${L[@]}" -- "$data"/corpus/s1/*
	t c-new 'compression, a new compressor for each piece of 1 KB' -m c -n -r 25 -T 30 -s 1024 -B 65536 "${L[@]}" -- "$data"/corpus/s1/*
fi
printf '\n== All tests, each with everything in it added up\n'
(cd "$to"; python3 ../../bench/quick.py -s $(ls -tr ./*.tsv))
[ ! -s "$to/problems" ] || { printf '\nNot everybody could take part:\n'; sort -u "$to/problems" | sed 's/^bench: //' | head -20; }
