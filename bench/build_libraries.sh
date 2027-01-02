#!/usr/bin/env bash
# Builds the benchmark (OUT/bench), and every other library and zmash into one shared object each (OUT/TAG/NAME.so).
#   build_libraries.sh SRC OUT [TAG] [NAME...]
# TAG picks compiler and flags: gcc, gccn, clang, clangn ("n" = -march=native).
#   Tags such as gcc-O2, gcc-O3 and gcc-own are for sizes.py. With these flags for everybody, or with each project's own
#   ones, they build four small static programs per library (OUT/TAG/NAME.0 to .3, see library.h), and the whole library.
# Libraries that can't be built on this machine are reported and skipped. ISA-L and QPL need nasm on x86. If it isn't in the
# PATH, NASM_DIR can be its folder or the program itself.
set -u
SRC=$(cd "$1" && { pwd -W 2>/dev/null || pwd; }); mkdir -p "$2"; OUT=$(cd "$2" && pwd); TAG=${3:-gcc}; shift $(( $# < 3 ? $# : 3 ))
HERE=$(cd "$(dirname "$0")" && pwd); AD=$HERE/adapters; B=$OUT/obj-$TAG; O=$OUT/$TAG; mkdir -p "$B" "$O"
OS=$(uname -s); ARCH=$(uname -m); J=${J:-4}
NASM=$(PATH="${NASM_DIR:-/nonexistent}:$PATH" command -v nasm) || NASM=${NASM_DIR:-}
[ -f "$NASM" ] && NASM_DIR=$(dirname "$NASM")
case $TAG in clang*) CC=clang CXX=clang++;; *) CC=gcc CXX=g++;; esac
NAT=; case $TAG in gccn | clangn) NAT=-march=native;; esac
[ "$OS" = Darwin ] && CC=clang CXX=clang++
# On ARM, Clang takes the CPU's name and most of its features from -mcpu only.
case $ARCH in arm64 | aarch64) NAT=${NAT:+-mcpu=native};; esac
# Windows, with Git's bash. gcc doesn't align the stack for AVX there, so nothing may count on that.
SYS=; case $OS in MINGW*) SYS="-lws2_32 -luserenv -lntdll -lsynchronization -loleaut32 -luuid" NAT=${NAT:+$NAT -Wa,-muse-unaligned-vector-move};; esac
OPT= RUSTOPT=; case $TAG in *-O?) OPT="-${TAG##*-} -ffunction-sections -fdata-sections -DNDEBUG" RUSTOPT=-Copt-level=${TAG##*-O};; esac
F="${OPT:--O3} -fPIC $NAT"
if [ "$OS" = Darwin ]; then SO=dylib; LD="-dynamiclib -Wl,-exported_symbol,_library_get"; else SO=so; LD="-shared -Wl,-Bsymbolic -Wl,--exclude-libs,ALL -Wl,--gc-sections"; fi
CMK="cmake -DCMAKE_BUILD_TYPE=$([ -n "$OPT" ] && echo Plain || echo Release) -DCMAKE_POSITION_INDEPENDENT_CODE=ON -DCMAKE_POLICY_VERSION_MINIMUM=3.5"
ver() { git -C "$SRC/$1" log -1 --format=%h 2>/dev/null || cat "$SRC/$1/.commit" 2>/dev/null || echo unknown; }
# Ubuntu's gcc makes functions touch every page of a large structure on the stack, unless it is told not to.
link() { local n=$1; shift; $CC $F -fno-stack-clash-protection -fvisibility=hidden $LD -o "$O/$n.$SO" "$@" $SYS; }
linkxx() { local n=$1; shift; $CXX $F -fno-stack-clash-protection -fvisibility=hidden $LD -o "$O/$n.$SO" "$@" $SYS; }
cm() { local n=$1 s=$2; shift 2; $CMK -S "$s" -B "$B/$n" -DCMAKE_C_COMPILER=$CC -DCMAKE_CXX_COMPILER=$CXX -DCMAKE_C_FLAGS="$OPT $NAT ${XF:-}" -DCMAKE_CXX_FLAGS="$OPT $NAT" "$@" >/dev/null && cmake --build "$B/$n" -j"$J" >/dev/null; }
z() { local n=$1 inc=$2 lib=$3; shift 3; link "$n" -DRNAME="\"$n\"" "$@" -I"$inc" "$AD/ad_zlib.c" "$lib"; }
whole() { :; }
case $TAG in *-*)
	if [ "$OS" = Darwin ]; then LD="-Wl,-dead_strip" WHOLE="-dynamiclib -Wl,-all_load" END=; else LD="-static -Wl,--gc-sections" WHOLE="-shared -Wl,--whole-archive" END=-Wl,--no-whole-archive; fi
	programs() { # COMPILER NAME ARG...: what link would be called with
		local c=$1 n=$2 k a rest= files=; shift 2
		# The first one has no library at all, because parts of some stay in every program, such as what runs when it starts.
		printf '#include "%s/library.h"\nR_EXPORT const library *library_get(void) { return 0; }\n' "$HERE" | $CC $F $LD -DPROGRAM=0 -o "$O/$n.0" -x c - || return 1
		for k in 1 2 3; do $c $F $LD -DPROGRAM=$k -DNO_CSUM -o "$O/$n.$k" "$@" || return 1; done
		for a; do case $a in "$AD"/*) ;; *) rest="$rest $a"; [ -f "$a" ] && files=1;; esac; done
		rm -f "$O/$n.$SO"; [ -z "$files" ] || $c $F $WHOLE -o "$O/$n.$SO" $rest $END || echo "no shared library of $n"
	}
	link() { programs $CC "$@"; }
	linkxx() { programs $CXX "$@"; }
	whole() { cp "$2" "$O/$1.$SO"; } # Rust makes it by itself
esac

# zmash from this checkout, by way of its C library. With the same flags for everybody, it loses its own settings, as all others do.
b_zmash() { ( cd "$HERE/.." && if [ -n "$RUSTOPT" ]; then export RUSTFLAGS=$RUSTOPT; else unset RUSTFLAGS; fi && CARGO_TARGET_DIR="$B/zmash" cargo build -q --release -p zmash-capi --config "build.rustflags=[${NAT:+'-Ctarget-cpu=native'}]" ) && link zmash -Wall -I"$HERE/../capi/include" "$AD/ad_zmash.c" "$B/zmash/release/libzmash.a" && whole zmash "$B/zmash/release/libzmash.$SO"; }
b_libdeflate() { cm ld "$SRC/libdeflate" -DLIBDEFLATE_BUILD_SHARED_LIB=OFF -DLIBDEFLATE_BUILD_GZIP=OFF && link libdeflate -I"$SRC/libdeflate" "$AD/ad_libdeflate.c" "$B/ld/libdeflate.a"; }
# Its lanes (pull request 488) are only faster than its newest main loop (511) on Macs.
b_libdeflateprs() { XF=$([ "$OS" = Darwin ] || echo -DLIBDEFLATE_NO_MLSD) cm ldprs "$SRC/libdeflate-prs" -DLIBDEFLATE_BUILD_SHARED_LIB=OFF -DLIBDEFLATE_BUILD_GZIP=OFF && link libdeflate-prs -DRNAME='"libdeflate+PRs"' -I"$SRC/libdeflate-prs" "$AD/ad_libdeflate.c" "$B/ldprs/libdeflate.a"; }
# Its Makefile doesn't know the name that macOS has for 64-bit ARM, and would leave out all assembly code there.
b_isal() { rm -rf "$B/isal" && cp -r "$SRC/${1:-isa-l}" "$B/isal" && sed -i.orig "s/ -O2 / ${OPT:--O2} /" "$B/isal/make.inc" && ( cd "$B/isal" && PATH="${NASM_DIR:-/nonexistent}:$PATH" make -s -f Makefile.unx -j"$J" lib CC=$CC CFLAGS_$CC="-fPIC $NAT" $([ "$ARCH" != arm64 ] || echo host_cpu=aarch64 arch=aarch64) ) >/dev/null 2>"$B/isal.log" && link "${2:-isal}" -DRNAME="\"${2:-isa-l}\"" -DVER="\"$(ver "${1:-isa-l}")\"" -I"$B/isal/include" "$AD/ad_isal.c" "$B"/isal/bin/isa-l.a; }
b_zlibng() { cm zng "$SRC/zlib-ng" -DBUILD_SHARED_LIBS=OFF -DBUILD_TESTING=OFF -DWITH_GTEST=OFF ${NAT:+-DWITH_NATIVE_INSTRUCTIONS=ON} && z zlib-ng "$B/zng" "$(ls "$B"/zng/libz-ng*.a | head -1)" -DUSE_ZNG -I"$SRC/zlib-ng"; }
b_zlib() { cm zlib "$SRC/zlib" -DZLIB_BUILD_SHARED=OFF -DZLIB_BUILD_TESTING=OFF && z zlib "$B/zlib" "$(ls "$B"/zlib/libz*.a | head -1)" -I"$SRC/zlib" && z zlib-small "$B/zlib" "$(ls "$B"/zlib/libz*.a | head -1)" -I"$SRC/zlib" -DTUNE_SMALL; }
# It can use AVX2 and PCLMUL for checksums, but doesn't ask whether the CPU has them. So that is only for the one at hand.
b_zlibturbo() { local simd=OFF; if [ -n "$NAT" ] && [ "$(echo | $CC $NAT -dM -E - | grep -cE '__(AVX2|PCLMUL)__')" = 2 ]; then simd=ON; fi; cm zt "$SRC/zlib-turbo" -DZLIB_BUILD_SHARED=OFF -DZLIB_BUILD_TESTING=OFF -DZLIB_TURBO_THREADS=OFF -DZLIB_TURBO_SIMD=$simd && z zlib-turbo "$B/zt" "$(ls "$B"/zt/libz*.a | head -1)" -I"$SRC/zlib-turbo" -DLEVELS=1,2,3,4,5,6,7,8,9,10,11,12 -DVER="$(sed -n 's/^#define ZLIB_TURBO_VERSION //p' "$SRC/zlib-turbo/zturbo.h")"; }
b_cloudflare() { XF="-std=gnu11 -w" cm cf "$SRC/cloudflare" -DBUILD_SHARED_LIBS=OFF -DBUILD_EXAMPLES=OFF && z cloudflare "$B/cf" "$(ls "$B"/cf/libz*.a | head -1)" -I"$SRC/cloudflare"; }
# Its CMake file makes something for Windows from win32/zlib.def, which isn't in the repository.
b_chromium() { local a="-DZLIB_DEF_WRITTEN=ON"; mkdir -p "$B/cr"; : >"$B/cr/zlib.def.cmakein"; [ "$ARCH" = x86_64 ] && grep -q avx512f /proc/cpuinfo && a="$a -DENABLE_SIMD_AVX512=ON"; cm cr "$SRC/chromium" -DZLIB_BUILD_SHARED=OFF -DBUILD_SHARED_LIBS=OFF -DZLIB_BUILD_TESTING=OFF -DENABLE_SIMD_OPTIMIZATIONS=ON $a; [ -f "$B/cr/libz.a" ] && z chromium "$B/cr" "$(ls "$B"/cr/libz*.a | head -1)" -I"$SRC/chromium"; }
b_dougallj() {
	local d=$SRC/dougallj
	# its CMake file sets an -march that lacks dotprod on current Macs, so compile it directly there
	if [ "$OS" = Darwin ]; then link dougallj -DRNAME='"dougallj"' -std=gnu11 -w -Dfdopen=fdopen -D_LARGEFILE64_SOURCE=1 -DINFLATE_CHUNK_SIMD_NEON -DINFLATE_CHUNK_READ_64LE -DADLER32_SIMD_NEON -I"$d" "$AD/ad_zlib.c" "$d"/{adler32,adler32_simd,compress,crc32,crc32_simd,deflate,infback,inffast,inffast_chunk,inflate,inftrees,trees,uncompr,zutil}.c; return; fi
	XF="-std=gnu11 -w" cm dj "$d" -DBUILD_SHARED_LIBS=OFF -DBUILD_EXAMPLES=OFF && z dougallj "$B/dj" "$(ls "$B"/dj/libz*.a | head -1)" -I"$d"
}
b_aocl() { [ "$ARCH" = x86_64 ] || return 1; cm aocl "$SRC/aocl" -DBUILD_STATIC_LIBS=ON -DAOCL_ENABLE_THREADS=OFF -DAOCL_EXCLUDE_BZIP2=ON -DAOCL_EXCLUDE_LZ4=ON -DAOCL_EXCLUDE_LZ4HC=ON -DAOCL_EXCLUDE_LZMA=ON -DAOCL_EXCLUDE_SNAPPY=ON -DAOCL_EXCLUDE_ZSTD=ON -DENABLE_STRICT_WARNINGS=OFF && z aocl "$SRC/aocl/algos/zlib" "$(find "$B/aocl" -name 'libaocl_compression.a' | head -1)" -I"$B/aocl/include" -I"$B/aocl/generated/algos/common" -lm; }
b_miniz() { mkdir -p "$B/miniz" && printf '#define MINIZ_EXPORT\n' > "$B/miniz/miniz_export.h" && link miniz -DRNAME='"miniz"' -DUSE_MINIZ -DLEVELS=1,2,3,4,5,6,7,8,9,10 -DFMTS=3u -I"$B/miniz" -I"$SRC/miniz" "$AD/ad_zlib.c" "$SRC"/miniz/miniz{,_tdef,_tinfl}.c; }
b_slz() { link libslz -DVER="\"$(ver libslz)\"" -I"$SRC/libslz/src" "$AD/ad_slz.c" "$SRC"/libslz/src/{slz,slz_common,uslz}.c; }
b_qpl() { [ "$ARCH" = x86_64 ] || return 1; # gcc 16 needs -fno-tree-vectorize here
	XF=-fno-tree-vectorize PATH="${NASM_DIR:-/nonexistent}:$PATH" cm qpl "$SRC/qpl" -DQPL_BUILD_TESTS=OFF -DQPL_BUILD_EXAMPLES=OFF -DCMAKE_ASM_NASM_COMPILER="${NASM_DIR:-}/nasm" && $CC $F -fvisibility=hidden -c -DVER="\"$(ver qpl)\"" -I"$SRC/qpl/include" -o "$B/ad_qpl.o" "$AD/ad_qpl.c" && linkxx qpl "$B/ad_qpl.o" "$(find "$B/qpl" -name 'libqpl.a' | head -1)" -ldl; }
b_zopfli() { link zopfli -I"$SRC/zopfli/src/zopfli" "$AD/ad_zopfli.c" "$SRC"/zopfli/src/zopfli/{blocksplitter,cache,deflate,gzip_container,hash,katajainen,lz77,squeeze,tree,util,zlib_container,zopfli_lib}.c -lm; }
b_ect() { local d=$SRC/ect/src f; mkdir -p "$B/ect"; for f in zopfli/blocksplitter.c zopfli/lz77.c zopfli/squeeze.c zopfli/util.c LzFind.c; do $CC -std=gnu11 -O3 -fPIC ${NAT:--march=native} -DNOMULTI=1 -fvisibility=hidden -c -o "$B/ect/$(basename $f .c).o" "$d/$f" || return 1; done; for f in zopfli/deflate.cpp zopfli/katajainen.cpp; do $CXX -O3 -fPIC ${NAT:--march=native} -DNOMULTI=1 -fvisibility=hidden -c -o "$B/ect/$(basename $f .cpp).o" "$d/$f" || return 1; done; linkxx ect -DNOMULTI=1 -I"$d" "$AD/ad_ect.cpp" "$B"/ect/*.o -lm; }
b_zultra() { local d=$SRC/zultra/src; link zultra -I"$d" -I"$d/huffman" -I"$d/libdivsufsort/include" -DHAVE_CONFIG_H=1 "$AD/ad_zultra.c" "$d"/*.c "$d"/huffman/*.c "$d"/libdivsufsort/lib/*.c; }
b_wuffs() { link wuffs -w -I"$SRC/wuffs/release/c" "$AD/ad_wuffs.c"; }
b_7z() { local d=$SRC/7zip f; mkdir -p "$B/7z"; for f in Alloc CpuArch HuffEnc LzFind LzFindOpt Sort; do $CC $F -w -DZ7_ST -c -o "$B/7z/$f.o" "$d/C/$f.c" || return 1; done; for f in CPP/7zip/Compress/{DeflateEncoder,DeflateDecoder,LzOutWindow,BitlDecoder} CPP/7zip/Common/{InBuffer,OutBuffer,StreamObjects,StreamUtils,CWrappers} CPP/Common/{MyWindows,MyString,MyVector,NewHandler,IntToString,StringConvert,UTFConvert}; do [ -f "$d/$f.cpp" ] || continue; $CXX $F -w -DZ7_ST -DNO_BLAKE2 -fvisibility=hidden -c -o "$B/7z/$(basename $f)_.o" "$d/$f.cpp" || return 1; done; linkxx 7zip -w -DZ7_ST -DVER='"26.06"' -I"$d" "$AD/ad_7z.cpp" "$B"/7z/*.o; }
b_zlibrs() { local rf="-Cllvm-args=-enable-dfa-jump-thread"; [ -n "$NAT" ] && rf="$rf -Ctarget-cpu=native"; rf="$rf $RUSTOPT"; ( cd "$SRC/zlib-rs/libz-rs-sys-cdylib" && RUSTFLAGS="$rf" CARGO_TARGET_DIR="$B/zlibrs" cargo build -q --release ) 2>"$B/zlibrs.log" && z zlib-rs "$SRC/zlib" "$B/zlibrs/release/libz_rs.a" -DVER="\"0.6.10-$(ver zlib-rs)\"" -I"$B/zlib" -lm && whole zlib-rs "$B/zlibrs/release/libz_rs.$SO"; }
# Rust libraries: rs NAME FEATURES [RUSTFLAGS] builds those of libraries-rs. Cargo wants to see all that are listed there, also those
# that aren't used. So the ones that aren't there have to go.
rs() {
	local d=$B/$1 line path; mkdir -p "$d/src" && cp "$HERE"/libraries-rs/src/*.rs "$d/src/" || return 1
	while IFS= read -r line; do path=${line#*path = \"}; [ "$path" = "$line" ] || [ -d "${path%%\"*}" ] || continue; printf '%s\n' "$line"; done \
		< <(sed "s|@SRC@|$SRC|" "$HERE/libraries-rs/Cargo.toml.in") >"$d/Cargo.toml"
	( cd "$d" && RUSTFLAGS="${3:-} ${NAT:+-Ctarget-cpu=native}" cargo build -q --release --features "$2" ) 2>"$d.log"
}
rslink() { link "$1" -D"$2" -DVER="\"$(ver "$3")\"" "$AD/ad_rust.c" "$B/$4/target/release/liblibraries_rs.a" -lm; } # LIBRARY DEFINE FOLDER NAME
b_rust() { rs rust miniz_oxide,fdeflate,zune-inflate,crc32fast,crc-fast,simd-adler32 && rslink miniz_oxide RS_MINIZ miniz_oxide rust && rslink fdeflate RS_FDEFLATE fdeflate rust && rslink zune RS_ZUNE zune-image rust && rslink crc32fast RS_CRC32FAST crc32fast rust && rslink crcfast RS_CRCFAST crc-fast rust; }
b_sirocco() { rs sirocco sirocco && rslink sirocco RS_SIROCCO sirocco sirocco; }
b_zenflate() { rs zenflate zenflate && rslink zenflate RS_ZENFLATE zenflate zenflate; }
b_lastpng() { local v2=; [ "$ARCH" != x86_64 ] || v2=-Ctarget-cpu=x86-64-v2; rs lastpng lastpng-deflate "$v2" && rslink lastpng-deflate RS_LASTPNG lastpng lastpng; } # Its README recommends the flag.
b_zflate() { rs zflate zflate && rslink zflate RS_ZFLATE zflate zflate; }
b_ferroflate() { rs ferroflate ferroflate && rslink ferroflate RS_FERROFLATE ferroflate ferroflate; }
b_go() { [ "$OS" = Linux ] && command -v go >/dev/null || return 1; mkdir -p "$B/go" && sed "s|@SRC@|$SRC|" "$HERE/libraries-go/go.mod.in" > "$B/go/go.mod" && cp "$HERE/libraries-go/main.go" "$B/go/" && ( cd "$B/go" && GOAMD64=${GOAMD64:-v3} GOFLAGS=-mod=mod go build -buildmode=c-shared -o "$O/libkp.so" . ) && $CC $F -fvisibility=hidden -shared -DVER="\"$(ver klauspost)\"" -I"$O" -o "$O/klauspost.so" "$AD/ad_go.c" "$O/libkp.so" -Wl,-rpath,'$ORIGIN'; }
b_apple() { [ "$OS" = Darwin ] || return 1; link apple "$AD/ad_apple.c" -lcompression; }
b_shapes() { link shapes -Wall "$AD/ad_shapes.c"; }
b_applezlib() { [ "$OS" = Darwin ] || return 1; link apple-zlib -DRNAME='"apple-zlib"' "$AD/ad_zlib.c" -lz; }

$CC -std=gnu11 -O2 -Wall -o "$OUT/bench" "$HERE/bench.c" -ldl || exit 1
ALL="zmash zlib libdeflate libdeflateprs isal zlibng cloudflare chromium dougallj aocl miniz slz qpl zopfli ect zultra wuffs 7z zlibrs rust sirocco zenflate lastpng zlibturbo zflate ferroflate go apple applezlib shapes"
[ $# -gt 0 ] && ALL="$*"
for n in $ALL; do
	{ if b_$n >"$B/$n.out" 2>&1; then echo "ok   $TAG $n"; else echo "FAIL $TAG $n: $(grep -h -m1 -i -E 'error|not found|undefined' "$B/$n.out" "$B/$n.log" "$B/isal.log" 2>/dev/null | head -1 | cut -c1-200)"; fi; } &
done
wait
