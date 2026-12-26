#!/usr/bin/env bash
# size.sh - builds the C library, and fails if it has grown past its limit, so that growth is always a decision.
# Raise a limit only for something that is worth its size, and say in the commit what it gains.
set -euo pipefail
cd "$(dirname "$0")/.."
# These limits are what libdeflate has: 78343 bytes on x86-64, and 61052 on 64-bit ARM (see docs/design.md).
case $(uname -sm) in
"Linux x86_64") limit=78343;;
"Linux aarch64") limit=61052;;
"Darwin arm64") limit=62300;;
*) echo "no limit for this system"; exit;;
esac
cargo build -q --release -p zmash-capi
library=${CARGO_TARGET_DIR:-target}/release/libzmash
size=$(if [ -f "$library.dylib" ]; then size -m "$library.dylib"; else size -A -d "$library.so"; fi |
	awk '/^\.(text|rodata|data\.rel\.ro) / { s += $2 }  /Section __(text|const):/ { s += $3 }  END { print s }')
echo "$size bytes of code and read-only data, limit $limit"
[ "$size" -le "$limit" ]
