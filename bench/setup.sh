#!/usr/bin/env bash
# setup.sh DIR [NAME...] - prepares benchmarks on a machine that has nothing yet:
#   DIR/corpus      the test data (see corpus.py)
#   DIR/libraries/src  the sources of other libraries, at the versions that the results are from
#   DIR/libraries/out  what build_libraries.sh makes of them with gcc and clang, and the benchmark itself
# NAMEs are those of build_libraries.sh, or "all". By default, only the fastest ones are built, which takes a minute or two.
# If something can't be downloaded or built, it does the rest, says at the end what is missing, and fails. With "all", it only
# fails without the test data, because no machine can build every library.
# With NEWEST=1 in the environment, it takes the newest version of each instead, or the usual one if that can't be built.
# TAGS are the compilers and flags for build_libraries.sh. By default, all that work on other computers, too. With TAGS=
# nothing is built.
set -euo pipefail
[ $# -ge 1 ] || { sed -n '2,11s/^# \{0,1\}//p' "$0"; exit 2; }
mkdir -p "$1/corpus" "$1/libraries/src" "$1/libraries/out"; D=$(cd "$1" && pwd); shift; H=$(cd "$(dirname "$0")" && pwd); S=$D/libraries/src O=$D/libraries/out
names=${*:-zlib libdeflate libdeflateprs isal zlibng slz}

# All of them are at the newest state that there is, released or not. For some, that isn't the newest commit of the main branch:
# libdeflate is its branch dev, which is pull request 511 by its author: faster decompression.
# libdeflate-prs is that branch, the first commit here, with all other open pull requests that make it faster: 501 is about level 1 and
# about small blocks at all levels, and has 478 in it. 486 is about levels 10 to 12, 504 about tiny blocks, 505 about small inputs, 509
# about levels 5 to 9, and 488 about decompression on Macs. 488 and 511 change the same code, see libdeflate-488.patch.
requests='e1d78fd01f65b0868bdeac5e41a2e2676c747fc2 c1e6052572c0601e51510c8d6f24158055b84a0e caec1abc1ba055940e928122fb7d99360f7c1544 1ebc13114e8083d81f89303bed9632c6a7ce2d7f aa205d3a7f2cfea6c79bf066a0e388b1b955e43c 64e317d8ba05becb634429d8a15d3c0c95b75fb5 837f4660e8568fba8ee213b67627d23daa557962' # 501 486 504 505 509 488
# isa-l is the main branch of ISA-L, the first commit here, with pull request 465: faster decompression on 64-bit ARM.
isal='0ffa80654c81af2b03e9713b044a48ce6db292df b37e9e5a384369a921b043f2bf47d8c64e8122c9' # 465
# zlib-ng is its pull request 2636, which has 2610, 2612 and 2613 in it: faster decompression.

# name, folders, repository, commit, and the branch with the newest version if it isn't the main one
sources='
zlib           zlib           https://github.com/madler/zlib                     3a4e51569cbdf19726935cd308e69d395d051935
libdeflate     libdeflate     https://github.com/ebiggers/libdeflate             e1d78fd01f65b0868bdeac5e41a2e2676c747fc2 dev
libdeflateprs  libdeflate-prs https://github.com/ebiggers/libdeflate             2ac7e1559c8baf22845a23844e19a4d2c988972c
isal           isa-l          https://github.com/intel/isa-l                     b4916ccb46bf409da22fe2cc66c74a9c2a5e7235
zlibng         zlib-ng        https://github.com/zlib-ng/zlib-ng                 60203a58fb449c4dc5ed273a4e687eb59c0aa432 refs/pull/2636/head
zlibrs         zlib-rs        https://github.com/trifectatechfoundation/zlib-rs  ead6f425b038de4a274cc51efafa9a968c5cc6cd
cloudflare     cloudflare     https://github.com/cloudflare/zlib                 3944b7d59cf50aa144d8bba69809edea072161d4
chromium       chromium       https://chromium.googlesource.com/chromium/src/third_party/zlib 2ca6c6d74020a2b02b80741c68843ff121490186
dougallj       dougallj       https://github.com/dougallj/zlib-dougallj          35ab598c216c4a985c108d7b425bc8e24d87419b
aocl           aocl           https://github.com/amd/aocl-compression            2629f887dc01950c006fb6faaca834ff36e6e0b5
miniz          miniz          https://github.com/richgel999/miniz                347653fb1b4dec254f71cebe3b6ca40fdaeab458
slz            libslz         https://github.com/wtarreau/libslz                 f7b592759e62a60b68d906a4935811e51972bf3e
qpl            qpl            https://github.com/intel/qpl                       dc670af5511f0dbd84c2f32012f0664d6fcc6684
zopfli         zopfli         https://github.com/google/zopfli                   9b5629e1d1e9890661902d5e0265de2e7359865b
ect            ect            https://github.com/fhanau/Efficient-Compression-Tool 70cd6502af54022f3426fee6d5e78250eaf5b6ec
zultra         zultra         https://github.com/emmanuel-marty/zultra           5490882fd561a8eae93c8004a46d11e641e46a0b
wuffs          wuffs          https://github.com/google/wuffs                    f2828ab7f9c1df8ae4a0494ca623e69e0d99ef1e
7z             7zip           https://github.com/ip7z/7zip                       d3296e39e1f1f92c7b41c0c3848e65640428d42d
go             klauspost      https://github.com/klauspost/compress              ba49eb8291791805be9fc1f0a63f3fc9322e74f1
rust           miniz_oxide    https://github.com/Frommi/miniz_oxide              760072554b0e80efc832a681e3affba1e652a030
rust           zune-image     https://github.com/etemesi254/zune-image           9fc5be27a1a310db6295db60619f3a96ef8fcdcd
rust           fdeflate       https://github.com/image-rs/fdeflate               a13ea986916ce0a887893efab3ca85f739b32b55
rust           simd-adler32   https://github.com/mcountryman/simd-adler32        d93164f98d7fe2daf883f2e1bec82778dd26199a
rust           crc32fast      https://github.com/srijs/rust-crc32fast            3daff451e52e0375686349a10948ab83cfb35212
rust           crc-fast       https://github.com/awesomized/crc-fast-rust        3a853cc7daf2cd47cc4466f198680cabdfb0b5fa
sirocco        sirocco        https://github.com/srijs/sirocco                   fdee909c99701f6bcae5e671b6fd839214855bbb
zenflate       zenflate       https://github.com/imazen/zenflate                 4349e93ced97a18b0daf6744614d1847e39671b1
lastpng        lastpng        https://github.com/homm/lastpng                    ada8ab9702bda7f7b15ca19a58b811b0a3e41ded
zlibturbo      zlib-turbo     https://github.com/icodywu/zlib-turbo              ebfc019d935e8d5e842085b45800e154fad83cae
zflate         zflate         https://github.com/DylanCosto/zflate               43d8bd73485a22eb8901116ffb15e52df7b633cf
ferroflate     ferroflate     https://github.com/wolfiesch/ferroflate            f0461d66bbd2737eca6f6261b9a5874846ee8cde
'
all=
if [ "$names" = all ]; then
	all=yes names=$(awk '{ print $1 }' <<<"$sources" | sort -u | paste -s -d ' ' -)
	[ "$(uname -s)" != Darwin ] || names="$names apple applezlib" # They come with the system.
fi

get() { # folder, repository, commit. Afterward, the folder is complete, or it isn't there.
	local d=${S:?}/${1:?} try
	[ "$(git -C "$d" rev-parse -q --verify HEAD 2>/dev/null)" = "$3" ] && return
	for try in 1 2 3; do
		[ $try = 1 ] || sleep 5
		rm -rf "$d"; GIT_DEFAULT_HASH=sha1 git init -q "$d"
		case $1/$3 in libdeflate-prs/* | isa-l/[0-9a-f]*) merged "$d" "$2" "$3" && return || continue;; esac
		git -C "$d" fetch -q --depth 1 "$2" "$3" && git -C "$d" -c advice.detachedHead=false checkout -q FETCH_HEAD || continue
		[ -f "$d/.gitmodules" ] && [ "$1" != lastpng ] || return 0 # Its submodules are only pictures for its tests.
		git -C "$d" remote add origin "$2" && git -C "$d" submodule -q update --init --recursive --depth 1 && return
	done
	rm -rf "$d"; return 1
}

merged() { # folder, repository, the commit that has to come out: a version with the pull requests above
	local base more; read -r base more <<<"$requests"
	[ "${1##*/}" != isa-l ] || read -r base more <<<"$isal"
	(	cd "$1" && git fetch -q "$2" "$base" $more && git -c advice.detachedHead=false checkout -q "$base"
		export GIT_{AUTHOR,COMMITTER}_{NAME=bench,EMAIL=bench,DATE=2026-12-12T00:00:00Z}
		# Two of them add a CPU feature in the same place. It gets both.
		echo 'lib/x86/cpu_features.* merge=union' >.git/info/attributes
		# Somebody's own settings, such as signatures or hooks, would make other commits.
		export HOME=/dev/null XDG_CONFIG_HOME=/dev/null GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1
		for r in $more; do git merge -q --no-ff -X ours -m "Merge $r" "$r" || exit; done
		if [ "${1##*/}" = libdeflate-prs ]; then
			git apply "$H/libdeflate-488.patch" && git commit -q -a -m "Call the lanes of 488 from the code of 511" || exit
		fi
		[ "$(git rev-parse HEAD)" = "$3" ]
	)
}

get_all() { # newest or usual, and names
	local which=$1 name folder url commit branch d downloads=; shift
	while read -r name folder url commit branch; do
		[[ -n $name && " $* " == *" $name "* ]] || continue
		# The other one with libdeflate's name has pull requests that fit the version above, so it stays what it is.
		[ $which = usual ] || [[ $name == libdeflate?* ]] || commit=${branch:-HEAD}
		get "$folder" "$url" "$commit" & downloads="$downloads $!:$folder"
	done <<<"$sources"
	lost=; for d in $downloads; do wait "${d%%:*}" || lost="$lost, ${d#*:}"; done
}

python3 "$H/corpus.py" "$D/corpus" & corpus=$!
if [ -n "${NEWEST:-}" ]; then get_all newest $names; else get_all usual $names; fi
# ISA-L and QPL need an assembler on x86. It can't always be installed on Intel Macs, so ISA-L may be missing there.
may_fail=
if [ -n "${GITHUB_ACTIONS:-}" ] && ! command -v nasm >/dev/null; then
	case $(uname -sm) in
	"Linux x86_64") "$H/../ci/apt.sh" nasm;;
	"Darwin x86_64") brew install -q nasm >/dev/null || { echo "There is no nasm, so ISA-L won't take part."; may_fail=isal:; };;
	esac
fi
[ "$(uname -s)" = Darwin ] && tags=${TAGS-clang} || tags=${TAGS-gcc clang}
build() { for t in $tags; do "$H/build_libraries.sh" "$S" "$O" $t "$@"; done | tee "$O/built"; }
build $names
if [ -n "${NEWEST:-}" ]; then
	failed=$(sed -n 's/^FAIL [^ ]* \([^:]*\):.*/\1/p' "$O/built" | sort -u)
	[ -z "$failed" ] || { echo "The usual versions of these:" $failed; get_all usual $failed; build $failed; }
fi
missing=$lost; wait $corpus || missing="$missing, corpus.py"
while read -r what tag name _; do [ "$what" != FAIL ] || [ "$name" = "$may_fail" ] || missing="$missing, $tag/${name%:}"; done <"$O/built"
[ -z "$missing" ] || echo "setup.sh: not everything could be downloaded and built: ${missing#, }" >&2
[[ -z $missing || ($all && $missing != *corpus.py*) ]]
