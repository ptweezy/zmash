#!/usr/bin/env bash
# contribute.sh - times zmash beside other libraries on this computer, shows how it does, and writes a text file for an issue:
#   https://github.com/ptweezy/zmash/issues/new?template=benchmark.yml
# It needs Linux (also in WSL) or macOS, git, cmake, make, clang or gcc, Python 3.9 and Rust 1.100, and nasm for ISA-L on x86.
# It installs nothing and sends nothing. What it downloads and builds stays in ~/bench-data (or the folder that BENCH_DATA names)
# and in target/. The first time, it asks before it downloads anything.
#   YES=1  doesn't ask.  PROCESSES=4  gives steadier numbers, and takes four times as long.  CPU=N  runs on this core (Linux)
set -euo pipefail
cd "$(dirname "$0")/.."; PATH=$HOME/.cargo/bin:$PATH
export BENCH_DATA=${BENCH_DATA:-$HOME/bench-data} PROCESSES=${PROCESSES:-1}
stop() { echo "contribute.sh: $*" >&2; exit 1; }
case $(uname) in Linux | Darwin) ;; *) stop "this needs Linux or macOS. On Windows, WSL works.";; esac
missing=; for p in git cmake make python3 cargo; do command -v $p >/dev/null || missing="$missing $p"; done
[ -z "$missing" ] || stop "please install these first:$missing"
needs=$(sed -n 's/^rust-version = "\([0-9.]*\)".*/\1/p' Cargo.toml); rust=$(rustc --version | cut -d ' ' -f 2)
[ "$(printf '%s\n' "$needs" "$rust" | sort -V | head -n 1)" = "$needs" ] || stop "Rust $rust is too old: this needs $needs or newer"
if [ "$(uname)" = Darwin ]; then X=dylib; else X=so; fi
# The libraries are built for this CPU. clang takes a Cortex-A72 for one that has PMULL, and what it makes for that crashes.
if grep -qs '^Features' /proc/cpuinfo && ! grep -q pmull /proc/cpuinfo; then makers="gcc"; else makers="clang gcc"; fi
maker=; for c in $makers; do [ -n "$maker" ] || ! command -v $c >/dev/null || maker=$c; done
[ -n "$maker" ] || stop "please install one of these compilers first: $makers"
export MAKER=$maker
have() { [ -e "$BENCH_DATA/libraries/out/clangn/$1.$X" ] || [ -e "$BENCH_DATA/libraries/out/gccn/$1.$X" ]; }
ready() { have zlib && have libdeflate && have libdeflate-prs && [ -e "$BENCH_DATA/corpus/s1/xml" ]; }
if ! ready; then
	cat <<-END
	This downloads into $BENCH_DATA:
	  - the Silesia corpus, 12 files for testing compression (66 MB), from sun.aei.polsl.pl or mattmahoney.net
	  - the source code of zlib, libdeflate, ISA-L, zlib-ng and libslz, from GitHub, and builds it
	END
	case $(uname -m) in x86_64) command -v nasm >/dev/null || echo "There is no nasm, so ISA-L won't take part.";; esac
	if [ -z "${YES:-}" ]; then
		[ -t 0 ] || stop "set YES=1 to go on without a question"
		read -r -p "Go on? [y/N] " answer; case $answer in y | Y | yes) ;; *) exit 1;; esac
	fi
	mkdir -p "$BENCH_DATA"; log=$BENCH_DATA/setup.log
	TAGS=${maker}n bench/setup.sh "$BENCH_DATA" >"$log" 2>&1 || true # it fails if any of them is missing
	ready || { tail -n 20 "$log" >&2; stop "the other libraries can't be built. All messages are in $log"; }
fi
mkdir -p target; raw=target/contribute.tsv
# (Some systems have a variable CPU with the name of the architecture.)
case ${CPU:-} in "" | *[!0-9]*) CPU=; [ "$(uname)" = Darwin ] || CPU=$(python3 bench/contribute.py core);; esac
export CPU
echo "Timing takes a few minutes. Please leave the computer alone, and plug in a laptop."
: >"$raw"
for part in compress decompress pieces checksums; do
	echo "- $part"
	bench/cpus.sh $part >>"$raw" 2>"$raw.err" || { cat "$raw.err" >&2; stop "'$part' didn't work"; }
	! grep -E "FAILED|ended with" "$raw.err" >&2 || stop "something went wrong. Please report this, too!"
	export BUILT=1
done
python3 bench/contribute.py report "$raw" zmash-benchmark.txt
