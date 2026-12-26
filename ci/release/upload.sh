#!/usr/bin/env bash
# upload.sh [-n] TAG - uploads the crate to crates.io. It has to be the one that the release on GitHub has, byte for byte, so each
#   version is the same in both places.
#   If crates.io has this version already, nothing happens. So this can be started again.
#   -n  only checks everything, and says what it would do
# It needs the version of Rust that has made the crate of the release, GitHub's tool gh with GH_TOKEN and GITHUB_REPOSITORY, and for
# the upload, CARGO_REGISTRY_TOKEN. crate.yml has all of them.
set -euo pipefail
cd "$(dirname "$0")/../.."
dry=
[ "${1:-}" != -n ] || { dry=1; shift; }
[ $# = 1 ] || { sed -n '2,7s/^# \{0,1\}//p' "$0"; exit 2; }
fail() { echo "upload.sh: $*" >&2; exit 1; }
tag=$1 version=$(ci/release/version.py) name=$(ci/release/version.py --name)
[ "$tag" = "v$version" ] || fail "the tag is $tag, but this is version $version"

# The checksum of this version in crates.io's list, or nothing if it isn't there
there() {
	local said
	said=$(curl -sS --max-time 60 --retry 5 --retry-all-errors -w '\n%{http_code}' "https://index.crates.io/${name:0:2}/${name:2:2}/$name")
	case ${said##*$'\n'} in
	200) jq -r --arg version "$version" 'select(.vers == $version) | .cksum' <<<"${said%$'\n'*}";;
	404) ;; # The crate itself is new.
	*) fail "crates.io answers ${said##*$'\n'} instead of the list of versions";;
	esac
}

work=$(mktemp -d); trap 'rm -rf "$work"' EXIT
crate=$name-$version.crate
gh release download "$tag" -R "$GITHUB_REPOSITORY" -p "$crate" -D "$work" || fail "the release $tag has no $crate, or isn't published"
ci/release/crate.sh "$work/again"
cmp "$work/$crate" "$work/again/$crate" || fail "this commit and $(rustc -V) don't make the crate that the release has"
sum=$(sha256sum <"$work/$crate" | cut -d' ' -f1)

have=$(there)
if [ -z "$have" ]; then
	[ -z "$dry" ] || { echo "$crate is the one of the release, and crates.io doesn't have this version yet."; exit; }
	cargo publish -p "$name" --no-verify # The same bytes have been built and tested before the release.
	for _ in 1 2 3 4 5 6; do have=$(there); [ -z "$have" ] || break; sleep "${PAUSE:-20}"; done
	[ -n "$have" ] || fail "crates.io has taken $crate, but doesn't list it yet. Start this again in a few minutes."
fi
[ "$have" = "$sum" ] || fail "crates.io has another $crate: its SHA-256 is $have, and that of the release is $sum"
said="crates.io has [$name $version](https://crates.io/crates/$name/$version), and it is the same file as in the release."
echo "$said"; [ -z "${GITHUB_STEP_SUMMARY:-}" ] || echo "$said" >>"$GITHUB_STEP_SUMMARY"
