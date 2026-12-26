#!/usr/bin/env bash
# crate.sh [OUTDIR] - makes the package of the crate as crates.io would get it, looks at what is in it, and builds and tests that.
#   With OUTDIR, it puts the package there instead, with a .json file like those of the other packages. The same commit and the same
#   version of Rust always make the same bytes.
#   Nothing gets uploaded. upload.sh does that.
set -euo pipefail
out=${1:-}
[ $# -le 1 ] || { sed -n '2,5s/^# \{0,1\}//p' "$0"; exit 2; }
[ -z "$out" ] || { mkdir -p "$out"; out=$(cd "$out" && pwd); }
cd "$(dirname "$0")/../.."
name=$(ci/release/version.py --name) version=$(ci/release/version.py)
target=${CARGO_TARGET_DIR:-$PWD/target}
# What goes to other people has to be a commit. Without OUTDIR, cargo also builds the package.
if [ -n "$out" ]; then how=--no-verify; else how=--allow-dirty; fi
cargo package -p "$name" "$how" --target-dir "$target"
crate=$target/package/$name-$version.crate

# Only what somebody needs who uses the crate, or wants to test it: no benchmarks, no scripts, no C interface.
right='^(Cargo\.toml(\.orig)?|Cargo\.lock|\.cargo_vcs_info\.json|README\.md|CHANGELOG\.md|LICENSE-(MIT|APACHE)|src/.*\.rs|tests/(all|util)/.*\.(rs|txt))$'
files=$(tar -tzf "$crate" | sed "s,^$name-$version/,,")
wrong=$(grep -vE "$right" <<<"$files" || true)
[ -z "$wrong" ] || { echo "crate.sh: these files don't belong into the crate. Cargo.toml has the list:" >&2; echo "$wrong" >&2; exit 1; }
for f in README.md CHANGELOG.md LICENSE-MIT LICENSE-APACHE src/lib.rs tests/all/main.rs; do
	grep -qx "$f" <<<"$files" || { echo "crate.sh: $f is missing in the crate" >&2; exit 1; }
done
echo "$(wc -l <<<"$files") files, $(wc -c <"$crate") bytes"
if [ -n "$out" ]; then
	cp "$crate" "$out/"
	printf '{"target": "crate", "version": "%s", "archive": "%s", "commit": "%s", "rustc": "%s"}\n' \
		"$version" "${crate##*/}" "$(git rev-parse HEAD)" "$(rustc -V)" >"$out/$name-$version.crate.json"
	exit
fi

work=$(mktemp -d); trap 'rm -rf "$work"' EXIT
tar -C "$work" -xzf "$crate"
cd "$work/$name-$version"
# All tests run elsewhere. This is about whether they are complete here, so one of 11 cases is enough.
SHARE=${SHARE:-1/11} SEEDS=${SEEDS:-21} cargo test --release --target-dir "$target/crate"
