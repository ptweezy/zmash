#!/bin/sh
# test-package.sh [-e EMULATOR] [-n ROUNDS] [-w WHERE] [-f] ARCHIVE|FOLDER
#   Tests a package like somebody who uses it: builds tests/capi.c and tests/portable.c with it, and runs them, once with the
#   static library and once with the shared one, if there is one. If pkg-config or CMake is here, it has to find the library, too.
#   Then it tells tested.sh. It is for sh and not for bash, because some systems have nothing else.
#   EMULATOR  is put in front of the programs, such as "qemu-riscv64 -L /usr/riscv64-linux-gnu"
#   WHERE     for tested.sh. Without it, this computer's system and CPU are used.
#   -f        The package is for a foreign system with the same CPU. The programs are for Linux, and packages/load.c loads the
#             shared library, because Linux would refuse it.
#   CC, CFLAGS, LDLIBS: the C compiler for the platform, and what it needs. It can also be Microsoft's cl, or clang-cl.
#   HOW       native or emulated, for tested.sh. Without it, everything with an EMULATOR is emulated.
set -eu
emulator= rounds=500 where= foreign=
while getopts e:n:w:f o; do
	case $o in e) emulator=$OPTARG;; n) rounds=$OPTARG;; w) where=$OPTARG;; f) foreign=yes;; *) exit 2;; esac
done
shift $((OPTIND - 1))
[ $# = 1 ] || { sed -n '2,11s/^# \{0,1\}//p' "$0"; exit 2; }
package=$(cd "$(dirname "$1")" && pwd)/$(basename "$1") archive= exe=
cd "$(dirname "$0")/.."
here=$PWD
case $(uname -s) in
CYGWIN*) exe=.exe;;
MINGW* | MSYS*) # Compilers for Windows want paths like C:/folder. The shell also understands them, and has nothing to translate then.
	package=$(cygpath -m "$package") here=$(cygpath -m "$here") exe=.exe; export MSYS2_ARG_CONV_EXCL='*';;
esac
name=$(basename "$package"); name=${name%.tar.gz}; name=${name%.zip}
lib=${name%%-*} # zmash-0.1.0-x86_64-unknown-linux-gnu
version=$(echo "$name" | sed -E 's/^[^-]*-([0-9]+\.[0-9]+\.[0-9]+(-(alpha|beta|rc)[.0-9]*)?)-.*/\1/')
target=${name#"$lib-$version-"} # not in the same line, because NetBSD's shell would look at it first
work=$here/target/test-package/$name; rm -rf "$work"; mkdir -p "$work" # a folder for each, because several can be tested at once
case $package in
*.tar.gz) archive=$package package=$work/$name; (cd "$work" && gzip -dc "$archive" >tar && tar xf tar && rm tar);;
*.zip) archive=$package package=$work/$name; (cd "$work" && if [ -z "$exe" ]; then unzip -q "$archive"; else 7z x "$archive" >/dev/null; fi);;
esac
# Programs in an SGX enclave can't ask what the CPU can do, so this library never uses AVX2. portable.c has to know that.
case $target in *-sgx) CFLAGS="${CFLAGS:-} -DWITHOUT_AVX2";; esac
cc=${CC:-cc} what=package microsoft=
case $(basename "${cc%% *}" .exe) in cl | clang-cl) microsoft=yes;; esac

run() { # PROGRAM [ARGUMENT...]
	echo "$target, $(basename "$1"):"
	if [ -n "$exe" ]; then PATH=$(cygpath -u "$package/bin"):$PATH "$@"
	else # FreeBSD has another variable for 32-bit programs, and Haiku for all.
		LD_LIBRARY_PATH=$package/lib LD_32_LIBRARY_PATH=$package/lib LIBRARY_PATH=$package/lib:${LIBRARY_PATH:-/boot/system/lib} $emulator "$@"
	fi
}
compile() { # PROGRAM SOURCE LIBRARY...
	program=$1; shift
	if [ -n "$microsoft" ]; then
		$cc -nologo -O2 -D_CRT_SECURE_NO_WARNINGS ${CFLAGS:-} -I"$package/include" -Fo"$work/" -Fe"$program" "$@" ${LDLIBS:-}
	else
		$cc -std=c99 -O2 ${CFLAGS:-} -I"$package/include" "$@" ${LDLIBS:-} -o "$program"
	fi
}
try() { # KIND LIBRARY...
	kind=$1; shift
	compile "$work/capi-$kind$exe" tests/capi.c "$@"
	run "$work/capi-$kind$exe"
	compile "$work/portable-$kind$exe" tests/portable.c "$@"
	{ run "$work/portable-$kind$exe" "$rounds" && echo fine >"$work/fine"; } | tee "$work/output"
	rm "$work/fine" 2>/dev/null || exit 1 # Shells only look at the last program of a pipe.
}
if [ -f "$package/lib/$lib.lib" ]; then try static "$package/lib/$lib.lib"; else try static "$package/lib/lib$lib.a"; fi
set -- # what a compiler needs for the shared library
rpath=
if [ -f "$package/lib/$lib.dll.lib" ]; then
	set -- "$package/lib/$lib.dll.lib"
elif [ -f "$package/lib/lib$lib.dll.a" ]; then
	set -- "$package/lib/lib$lib.dll.a"
elif [ -f "$package/lib/lib$lib.dylib" ]; then
	rpath=-Wl,-rpath,$package/lib
	set -- "-L$package/lib" "-l$lib" "$rpath"
elif [ -f "$package/lib/lib$lib.so" ] && [ -n "$foreign" ]; then
	# The programs call the functions through pointers, which load.c fills in.
	sed -n "s/^[A-Z0-9_]*_API .*[ *]\\(${lib}_[a-z0-9_]*\\)(.*/FUNCTION(\\1)/p" "$package/include/$lib.h" >"$work/functions.h"
	echo "#include \"$lib.h\"" >"$work/pointers.h"
	sed 's/FUNCTION(\(.*\))/extern __typeof__(\1) *load_\1;/' "$work/functions.h" >>"$work/pointers.h"
	sed 's/FUNCTION(\(.*\))/#define \1 (*load_\1)/' "$work/functions.h" >>"$work/pointers.h"
	LIBRARY=$package/lib/lib$lib.so; export LIBRARY
	set -- ci/packages/load.c -D_GNU_SOURCE "-I$work" -include pointers.h
elif [ -f "$package/lib/lib$lib.so" ]; then
	set -- "-L$package/lib" "-l$lib"
fi
kinds=static
if [ $# -gt 0 ]; then
	try shared "$@"
	kinds="static $lib"
fi
# With -static among its options, the compiler takes the static library both times. (Not every grep looks behind a zero byte, and
# not every tr takes bytes that aren't text.)
if [ $# -gt 0 ] && [ -z "$foreign" ] &&
	! LC_ALL=C tr '\0' '\n' <"$work/capi-shared$exe" | LC_ALL=C grep -q -e "lib$lib\.so" -e "lib$lib\.[0-9]*\.dylib" -e "$lib\.dll"; then
	what="static library" kinds=static
fi

if [ -z "$microsoft$foreign" ] && pkg-config --version >/dev/null 2>&1; then
	PKG_CONFIG_PATH=$package/lib/pkgconfig; export PKG_CONFIG_PATH
	found=$(pkg-config --modversion "$lib")
	[ "$found" = "$version" ] || { echo "pkg-config has found version $found of the library instead of $version" >&2; exit 1; }
	# shellcheck disable=SC2046 # It prints several options.
	$cc -std=c99 ${CFLAGS:-} tests/capi.c $(pkg-config --cflags --libs "$lib") ${rpath:+"$rpath"} ${LDLIBS:-} -o "$work/capi-pkg-config$exe"
	run "$work/capi-pkg-config$exe"
fi
generator=
if command -v ninja >/dev/null 2>&1; then generator=Ninja; elif command -v make >/dev/null 2>&1; then generator="Unix Makefiles"; fi
if [ -n "$generator" ] && [ -z "$foreign" ] && command -v cmake >/dev/null 2>&1; then
	numbers=${version%%-*} # CMake doesn't accept versions like 1.0.0-rc.1.
	mkdir -p "$work/cmake/build"
	cat >"$work/cmake/CMakeLists.txt" <<-END
		cmake_minimum_required(VERSION 3.10)
		project(use C)
		find_package($lib $numbers REQUIRED)
		foreach(kind $kinds)
			add_executable(capi-cmake-\${kind} "$here/tests/capi.c")
			target_link_libraries(capi-cmake-\${kind} $lib::\${kind} ${LDLIBS:-})
			set_target_properties(capi-cmake-\${kind} PROPERTIES C_STANDARD 99)
		endforeach()
	END
	(cd "$work/cmake/build" && { CC=$cc cmake -G "$generator" -DCMAKE_PREFIX_PATH="$package" .. && cmake --build .; } >log 2>&1 || { cat log; exit 1; })
	for kind in $kinds; do run "$work/cmake/build/capi-cmake-$kind$exe"; done
fi

# The compressor has to make the same everywhere. ci/exhaustive/same.py compares what is in these files.
if grep -q '^Output of' "$work/output"; then
	mkdir -p "${TESTED:-target/tested}"
	grep '^Output of' "$work/output" >"${TESTED:-target/tested}/$target.output"
fi
if [ -z "$where" ]; then
	cpu=$(sed -n 's/^model name[^:]*: *//p' /proc/cpuinfo 2>/dev/null | head -1)
	where="$(uname -s), ${cpu:-$(uname -m)}"
fi
[ -z "$foreign" ] || where="in a program for $where"
if [ -z "${HOW:-}" ]; then HOW=native; [ -z "$emulator" ] || HOW=emulated; fi
ci/tested.sh "$target" "$HOW" "$what" "$where" ${archive:+"$archive"}
