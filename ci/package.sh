#!/usr/bin/env bash
# package.sh TARGET [OUTDIR] - builds the C library for one of Rust's platforms (see targets.py) and packs it up.
#   It makes zmash-VERSION-TARGET.tar.gz (.zip for Windows) in OUTDIR (target/packages), and a .json file with the same
#   name that says what is in it. README.md describes both. It needs rustup's components rust-src and llvm-tools, and for a few
#   platforms a linker of Ubuntu's (targets.py --linkers). With REUSE=1, it keeps a package that is there already. FLAGS are more
#   options for rustc, for packages that are only for tests.
# The same commit and compiler make the same bytes, on every computer and in every folder.
# For Apple's systems and Windows, package-apple.sh and package-windows.sh make the libraries. They get the target and a folder,
# and put the libraries into lib/ and bin/ there. Everything else in a package is the same for all.
set -euo pipefail
[ $# -ge 1 ] || { sed -n '2,6s/^# \{0,1\}//p' "$0"; exit 2; }
cd "$(dirname "$0")/.."
target=$1 out=${2:-target/packages}
value() { sed -n "s/^$1 = \"\(.*\)\"/\1/p" Cargo.toml | head -1; }
lib=$(value name) version=$(value version)
name=$lib-$version-$target
for archive in "$out/$name".{zip,tar.gz}; do
	if [ -n "${REUSE:-}" ] && [ -f "$archive" ]; then echo "$archive"; exit; fi
done
about=$(ci/targets.py --about "$target"); eval "$about" # format, linker, shared and so on
work=$PWD/target/package/$target dir=$PWD/target/package/$name
rm -rf "$work" "$dir"; mkdir -p "$work" "$dir/lib"

# Rust's own copies of LLVM's tools (llvm-ar, rust-lld and so on) work for all platforms.
sysroot=$(rustc --print sysroot) tools=$(dirname "$(rustc --print target-libdir)")/bin
if ! ls "$tools"/llvm-ar* "$sysroot/lib/rustlib/src" >/dev/null 2>&1; then
	[ -n "${GITHUB_ACTIONS:-}" ] || { echo "package.sh needs: rustup component add rust-src llvm-tools" >&2; exit 1; }
	# Several of these can run at once.
	(flock 9 2>/dev/null || true; rustup component add rust-src llvm-tools) 9>"$work/../lock" >&2
fi
export PATH="$tools:$PATH"
# The compiler is the stable one. This only allows it to build Rust's core and alloc from their source, with the library's own
# settings. That takes a lot less space, because only what the library uses gets into it.
export RUSTC_BOOTSTRAP=1
# Nothing about this computer gets into the library, and none of its owner's settings, such as the language, which changes the
# order of files.
unset RUSTFLAGS CARGO_ENCODED_RUSTFLAGS "${!CARGO_TARGET_@}" "${!CARGO_PROFILE_@}"
export CARGO_TARGET_DIR=$work/build CARGO_INCREMENTAL=0 LC_ALL=C
# These are added to what the library's own .cargo/config.toml has. RUSTFLAGS would take its place. With the unstable setting,
# this can be a list, and the names of folders can have spaces.
CARGO_BUILD_RUSTFLAGS=$(printf "'%s', " "--remap-path-prefix=$PWD=$lib" "--remap-path-prefix=$sysroot=rust" $flags ${FLAGS:-})
export CARGO_BUILD_RUSTFLAGS="[$CARGO_BUILD_RUSTFLAGS]" CARGO_UNSTABLE_ADVANCED_ENV=true

# compiler_builtins has the functions that small CPUs need for divisions and the like. objects.py takes those out that the
# library needs.
static() {
	RUSTC_WRAPPER=$PWD/ci/packages/rustc.sh cargo rustc -q --release -p "$lib-capi" --no-default-features --target "$target" --crate-type staticlib -Z build-std=core,alloc \
		--config "profile.release.package.compiler_builtins.codegen-units=$units"
	ci/packages/objects.py "$CARGO_TARGET_DIR/$target/release/lib$lib.a" "$work/objects"
	llvm-ar rcsD --format="$archive_format" "$dir/lib/lib$lib.a" "$work"/objects/*
}

# Makes the shared library out of the same objects.
shared() {
	local file=lib$lib.so soname=lib$lib.so mark= relro=relro
	case $shared in
	minor) file=lib$lib.so.$(cut -d. -f1-2 <<<"$version") soname=$file;;
	full) file=lib$lib.so.$version soname=lib$lib.so.${version%%.*};;
	esac
	if [ "$c_library" = libroot.so ]; then
		# Haiku's C compiler puts this into all that it links. Its loader takes a library without it for one from BeOS, and then
		# doesn't find the system's own libraries for the program any more.
		mark=_gSharedObjectHaikuABI
		echo "@$mark = constant i32 262144" | llc -filetype=obj -mtriple="$target" -o "$work/objects/haiku.o"
	fi
	# RELRO splits the writable part of the file, and then the second half often is nothing but zeros (.bss) that don't begin with a
	# page. Loaders on Solaris and illumos don't expect that, and RELRO protects nothing there anyway.
	[ "$c_library" != libc.so.1 ] || relro=norelro
	echo "{ global: ${mark:+$mark; }$(llvm-nm -g --defined-only -j "$work/objects/$lib.o" | sed 's/$/;/' | tr '\n' ' ')local: *; };" >"$work/exports"
	link() { # SONAME FILE [LIBRARY]
		$linker -shared -soname "$1" -o "$2" --version-script="$work/exports" -z "$relro" -z now -z noexecstack \
			${pages:+-z max-page-size="$pages"} --hash-style="$hash_style" --build-id=sha1 --eh-frame-hdr -s "$work"/objects/* ${3:+"$3"}
	}
	# The linker writes down which libraries it has seen. So it gets to see something with the C library's name.
	[ -z "$c_library" ] || link "$c_library" "$work/$c_library"
	link "$soname" "$dir/lib/$file" ${c_library:+"$work/$c_library"}
	[ "$file" = "$soname" ] || ln -s "$file" "$dir/lib/$soname"
	[ "$soname" = lib$lib.so ] || ln -s "$soname" "$dir/lib/lib$lib.so"
}

case $format in
apple | windows) "ci/package-$format.sh" "$target" "$dir";;
*)
	static
	[ -z "$shared" ] || shared;;
esac
ci/packages/pack.py "$target" "$dir" "$out"
rm -rf "$work"
