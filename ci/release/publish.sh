#!/usr/bin/env bash
# publish.sh [-n] TAG FOLDER SEAL - makes a draft of a release on GitHub, with the text and the files in FOLDER (see files.py)
#   A draft is only visible to those who can write to the repository. One of them has to look at it, and publish it by hand.
#   If this stops in the middle, starting it again continues where it was. It never touches a release that is published.
#   -n  only checks everything, and says what it would do
# It uses GitHub's tool gh, which needs GH_TOKEN with the right to write to the repository, GITHUB_REPOSITORY and GITHUB_SHA.
set -euo pipefail
export LC_ALL=C
dry=
[ "${1:-}" != -n ] || { dry=1; shift; }
[ $# = 3 ] || { sed -n '2,7s/^# \{0,1\}//p' "$0"; exit 2; }
tag=$1 folder=$2 seal=$3 here=$(cd "$(dirname "$0")" && pwd) pause=${PAUSE:-20}
fail() { echo "publish.sh: $*" >&2; exit 1; }
# gh also prints GitHub's answer when it fails, so what a try says only counts if it worked.
again() {
	local i said
	for i in 1 2 3 4; do
		if said=$("$@"); then printf '%s' "${said:+$said$'\n'}"; return; fi
		echo "This failed: $*. $said The next try is in $((pause * i)) seconds." >&2; sleep $((pause * i))
	done
	"$@"
}

version=$("$here/version.py") name=$("$here/version.py" --name)
[ "$tag" = "v$version" ] || fail "the tag is $tag, but this is version $version"
title="$name $version" early=; case $version in *-*) early=1;; esac
"$here/files.py" check "$folder" "$seal"
cd "$folder"
files=(SHA256SUMS); while read -r _ file; do files+=("$file"); done <SHA256SUMS
echo "$title${early:+ (a pre-release)}: ${#files[@]} files with $(cat "${files[@]}" | wc -c) bytes, and a text with $(wc -c <NOTES.md) bytes"
[ -z "$dry" ] || { echo "Nothing was published, because this is a rehearsal."; exit; }

# The tag has to be where it was when this run began. (Without "refs/", GitHub only finds tags that "git tag" makes without -a.)
at=$(again gh api "repos/$GITHUB_REPOSITORY/commits/refs/tags/$tag" --jq .sha)
[ "$at" = "$GITHUB_SHA" ] || fail "$tag is at $at now, but the packages were built from $GITHUB_SHA"

# All releases for this tag, drafts included
releases() { gh api --paginate "repos/$GITHUB_REPOSITORY/releases?per_page=100" --jq ".[] | select(.tag_name == \"$tag\") | [.id, .draft, .html_url] | @tsv"; }
text=(--title "$title" --notes-file NOTES.md)
found=$(again releases)
if [ -z "$found" ]; then
	gh release create "$tag" -R "$GITHUB_REPOSITORY" --draft --verify-tag ${early:+--prerelease} "${text[@]}"
	for _ in 1 2 3 4 5; do found=$(again releases); [ -z "$found" ] || break; sleep "$pause"; done # GitHub can take a moment
	[ -n "$found" ] || fail "the draft was made, but GitHub doesn't list it. Start this job again."
fi
[ "$(wc -l <<<"$found")" = 1 ] || fail "there is more than one release for $tag. Delete the drafts that are wrong: $found"
IFS=$'\t' read -r id draft url <<<"$found"
[ "$draft" = true ] || fail "$tag is published already: $url. A release never changes afterward. Make a new version instead."
again gh release edit "$tag" -R "$GITHUB_REPOSITORY" "${text[@]}" >/dev/null

# GitHub computes a checksum of each file that it gets. So this knows what is missing, and in the end that all of it is right.
# It doesn't like more than about 80 new things in a minute. That is what the pauses are for.
uploaded() { gh api --paginate "repos/$GITHUB_REPOSITORY/releases/$id/assets?per_page=100" --jq '.[] | [.name, .digest] | @tsv'; }
wanted=$(sha256sum "${files[@]}" | sed -E 's/^([0-9a-f]{64}) [ *](.*)$/\2\tsha256:\1/' | sort)
for round in 1 2 3 4 5; do
	have=$(again uploaded | sort)
	mapfile -t missing < <(comm -23 <(echo "$wanted") <(echo "$have") | cut -f 1)
	[ "${#missing[@]}" -gt 0 ] || break
	echo "Round $round: ${#missing[@]} files to upload"
	for ((i = 0; i < ${#missing[@]}; i += 20)); do
		gh release upload "$tag" -R "$GITHUB_REPOSITORY" --clobber "${missing[@]:i:20}" || echo "Some of these didn't arrive."
		sleep "$pause"
	done
done
have=$(again uploaded | sort)
[ "$have" = "$wanted" ] || fail "the draft doesn't have exactly the files that it should. < is missing, > is too much: $(diff <(echo "$wanted") <(echo "$have") | head -20)"
echo "The draft has all ${#files[@]} files, each with the right checksum. Look at it, and publish it: $url"
[ -z "${GITHUB_STEP_SUMMARY:-}" ] || echo "The [draft of $title]($url) has all ${#files[@]} files. If this job is green, look at it, and publish it: docs/releasing.md says how." >>"$GITHUB_STEP_SUMMARY"
