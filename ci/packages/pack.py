#!/usr/bin/env python3
"""pack.py TARGET FOLDER OUTDIR - makes a package out of a folder with the C library's files, for package.sh

FOLDER has lib/ (and bin/ on Windows). This adds the header, the licenses, a README, and files for pkg-config and CMake. Then it
writes OUTDIR/FOLDER.tar.gz (.zip for Windows), and a .json file that says what is in it. Its fields:
  target, system, cpu, bits, tier, about  what Rust says about the platform
  version, commit, rustc                  what it was made from
  linker                                  GNU's linker, if that has made the shared library, or null for the one that comes with Rust
  archive, files                          its name, and the names of the files in it
  static, shared                          the libraries, or null
  code                                    how many bytes of code and constants the static library has
  needs                                   the functions that it takes from other libraries
"""
import io, json, os, re, struct, subprocess, sys, tarfile, time, zlib

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
GIT = os.path.exists(f"{ROOT}/.git")
sys.path.insert(0, os.path.join(ROOT, "ci"))
import targets

URL = "https://github.com/ptweezy/zmash"
CODE = re.compile(r"\.text|\.rodata|\.rdata|\.data\.rel\.ro|\.srodata|__text|__const|__cstring|__literal|CODE|DATA")
# Names that object files ask for, but that the linker makes itself
LINKER_MAKES = r"_GLOBAL_OFFSET_TABLE_|\.TOC\.|_gp_disp|__gnu_local_gp|__stack_pointer|__indirect_function_table|__(memory|table)_base|__(start|stop)_\w+"

PKG_CONFIG = """\
prefix=${{pcfiledir}}/../..

Name: {lib}
Description: DEFLATE, zlib and gzip
URL: {url}
Version: {version}
Cflags: -I${{prefix}}/include
Libs: -L${{prefix}}/lib -l{lib}
"""

CMAKE = """\
# For find_package({lib}). {lib}::static is the static library. {lib}::{lib} is the shared one, or the static one if there is no
# other. The folder can be anywhere.
get_filename_component(_{lib}_folder "${{CMAKE_CURRENT_LIST_DIR}}/../../.." ABSOLUTE)
if(NOT TARGET {lib}::static)
	add_library({lib}::static STATIC IMPORTED)
	set_target_properties({lib}::static PROPERTIES
		IMPORTED_LOCATION "${{_{lib}_folder}}/{static}"
		INTERFACE_INCLUDE_DIRECTORIES "${{_{lib}_folder}}/include")
{shared_target}
endif()
unset(_{lib}_folder)
"""
CMAKE_SHARED = """\
	add_library({lib}::{lib} SHARED IMPORTED)
	set_target_properties({lib}::{lib} PROPERTIES
		IMPORTED_LOCATION "${{_{lib}_folder}}/{file}"
		{more}
		INTERFACE_INCLUDE_DIRECTORIES "${{_{lib}_folder}}/include")"""
CMAKE_STATIC = """\
	add_library({lib}::{lib} INTERFACE IMPORTED)
	set_target_properties({lib}::{lib} PROPERTIES INTERFACE_LINK_LIBRARIES {lib}::static)"""

# As long as the version is 0.x, a new x can be incompatible.
CMAKE_VERSION = """\
set(PACKAGE_VERSION {version})
if(PACKAGE_FIND_VERSION VERSION_GREATER PACKAGE_VERSION OR PACKAGE_FIND_VERSION VERSION_LESS {oldest})
	set(PACKAGE_VERSION_COMPATIBLE FALSE)
else()
	set(PACKAGE_VERSION_COMPATIBLE TRUE)
	if(PACKAGE_FIND_VERSION VERSION_EQUAL PACKAGE_VERSION)
		set(PACKAGE_VERSION_EXACT TRUE)
	endif()
endif()
# for another CPU
if(CMAKE_SIZEOF_VOID_P AND NOT CMAKE_SIZEOF_VOID_P EQUAL {bytes})
	set(PACKAGE_VERSION_UNSUITABLE TRUE)
endif()
"""

README = """\
# {lib} {version} for {target}

A DEFLATE, zlib and gzip library: <{url}>

`include/{lib}.h` explains the functions. To use the library in a program:

- with a C compiler: `{cc} -I{name}/include program.c {name}/{static}`{with_shared}
- with pkg-config: `PKG_CONFIG_PATH={name}/lib/pkgconfig pkg-config --cflags --libs {lib}`
- with CMake: `find_package({lib} REQUIRED)`, `target_link_libraries(program {lib}::{lib})`, and
  `cmake -DCMAKE_PREFIX_PATH=$PWD/{name}`. `{lib}::static` is always the static library.

The folder can be anywhere. The library takes these functions from the program's other libraries: {needs}.

It was made from commit {commit} with {rustc}, and is under the MIT license or the Apache License 2.0, whichever you prefer.
"""


def run(*args):
    return subprocess.run(args, check=True, capture_output=True, text=True, cwd=ROOT).stdout.strip()


def commit():
    """The commit, with -dirty behind it if something was changed. In an archive of the source, Git has written it into a file."""
    if GIT:
        return run("git", "describe", "--always", "--dirty", "--abbrev=40", "--exclude=*")
    with open(f"{ROOT}/ci/packages/commit", encoding="utf-8") as f:
        return f.read().strip()


def commit_time():
    """Everything in the package gets the commit's time. In an archive of the source, all files have it."""
    if "SOURCE_DATE_EPOCH" in os.environ:
        return int(os.environ["SOURCE_DATE_EPOCH"])
    return int(run("git", "log", "-1", "--format=%ct") if GIT else os.path.getmtime(f"{ROOT}/Cargo.toml"))


def pack_zip(files, when, archive):
    """Writes the files [(name in the archive, path)] into a zip file"""
    # A zip file has local times. If it was made a few hours ago in the east, its files would be from the future for somebody in
    # the west, and CMake and Ninja don't get along with that. So the files are half a day older than they should be.
    when, parts, directory, at = time.gmtime(when - 12 * 3600), [], [], 0
    for name, path in files:
        with open(path, "rb") as f:
            data = f.read()
        # Python would take the system's zlib, and not every zlib makes the same bytes. gzip has 10 bytes in front and 8 at the end.
        packed = subprocess.run(["gzip", "-n", "-9"], input=data, stdout=subprocess.PIPE, check=True).stdout[10:-8]
        about = struct.pack(
            "<5H3L2H", 20, 0, 8, when[3] << 11 | when[4] << 5 | when[5] // 2, when[0] - 1980 << 9 | when[1] << 5 | when[2],
            zlib.crc32(data), len(packed), len(data), len(name), 0)
        # made on Unix, with the rights rw-r--r--
        directory.append(b"PK\1\2" + struct.pack("<H", 3 << 8 | 20) + about + struct.pack("<3H2L", 0, 0, 0, 0o100644 << 16, at) + name.encode())
        parts.append(b"PK\3\4" + about + name.encode() + packed)
        at += len(parts[-1])
    size = sum(map(len, directory))
    with open(archive, "wb") as f:
        f.write(b"".join(parts + directory) + b"PK\5\6" + struct.pack("<4H2LH", 0, 0, len(files), len(files), size, at, 0))


def pack(folder, archive):
    """The same files always make the same archive: sorted, with one time, and without anything about this computer."""
    root, when, names = os.path.dirname(folder), commit_time(), [folder]
    for where, folders, files in os.walk(folder):
        names += [os.path.join(where, f) for f in folders + files]
    names.sort()
    if archive.endswith((".zip", ".aar")):
        return pack_zip([(os.path.relpath(name, root).replace(os.sep, "/"), name) for name in names if not os.path.isdir(name)], when, archive)
    tar = io.BytesIO()
    with tarfile.open(None, "w", tar, format=tarfile.USTAR_FORMAT) as t:  # Every tar can read this format.
        for name in names:
            info = t.gettarinfo(name, os.path.relpath(name, root))
            info.uid = info.gid = 0
            info.uname = info.gname = ""
            info.mtime = when
            info.mode = 0o755 if info.isdir() or info.mode & 0o100 else 0o644
            if info.isfile():
                with open(name, "rb") as f:
                    t.addfile(info, f)
            else:
                t.addfile(info)
    with open(archive, "wb") as f:  # Python would take the system's zlib, and not every zlib makes the same bytes.
        subprocess.run(["gzip", "-n", "-9"], input=tar.getvalue(), stdout=f, check=True)


def main():
    if len(sys.argv) != 4:
        sys.exit(__doc__)
    target, folder, out = sys.argv[1], os.path.abspath(sys.argv[2]), sys.argv[3]
    lib, version, spec, name = targets.NAME, targets.VERSION, targets.specs()[target], os.path.basename(folder)

    def first(*files):
        return next((f for f in files if os.path.exists(f"{folder}/{f}")), None)

    static = first(f"lib/lib{lib}.a", f"lib/{lib}.lib")
    shared = first(f"lib/lib{lib}.so", f"lib/lib{lib}.dylib", f"bin/{lib}.dll", f"bin/cyg{lib}.dll")
    import_library = first(f"lib/{lib}.dll.lib", f"lib/lib{lib}.dll.a")
    sizes = [line.split() for line in run("llvm-size", "-A", "-d", f"{folder}/{static}").splitlines()]
    symbols = [line.split()[:2] for line in run("llvm-nm", "-g", "-P", f"{folder}/{static}").splitlines() if not line.endswith(":")]
    here, needs = ({s[0] for s in symbols if s and (s[1] in "Uvw") == needed} for needed in (False, True))
    linker = targets.about(target, spec)["linker"].split()
    say = {
        "target": target, "system": spec.get("os", "none"), "cpu": spec["arch"], "bits": spec["target-pointer-width"],
        "tier": spec.get("metadata", {}).get("tier") or 3, "about": spec.get("metadata", {}).get("description") or "",
        "version": version, "commit": commit(), "rustc": run("rustc", "--version"),
        "linker": run(linker[0], "--version").splitlines()[0] if shared and linker and linker[0] != "rust-lld" else None,
        "archive": name + (".zip" if "-windows-" in target else ".tar.gz"), "static": static, "shared": shared,
        "code": sum(int(s[1]) for s in sizes if len(s) == 3 and CODE.match(s[0])), "needs": sorted(n for n in needs - here if not re.fullmatch(LINKER_MAKES, n)),
    }

    def write(path, text, **values):
        os.makedirs(os.path.dirname(f"{folder}/{path}"), exist_ok=True)
        with open(f"{folder}/{path}", "w", encoding="utf-8", newline="\n") as f:
            f.write(text.format(**{**say, "lib": lib, "url": URL, "name": name, **values}))

    for old, new in (f"capi/include/{lib}.h", f"include/{lib}.h"), ("LICENSE-MIT",) * 2, ("LICENSE-APACHE",) * 2:
        with open(f"{ROOT}/{old}", encoding="utf-8") as f:
            write(new, "{all}", all=f.read())
    write(f"lib/pkgconfig/{lib}.pc", PKG_CONFIG)
    shared_target = CMAKE_STATIC.format(lib=lib)
    if shared:
        # The file itself, and the name under which programs look for it: that is one of the links.
        file = os.path.relpath(os.path.realpath(f"{folder}/{shared}"), os.path.realpath(folder)).replace(os.sep, "/")
        soname = os.readlink(f"{folder}/{shared}") if os.path.islink(f"{folder}/{shared}") else os.path.basename(shared)
        more = f"IMPORTED_SONAME {soname}" if ".so" in shared else ""
        if import_library:
            more = f'IMPORTED_IMPLIB "${{_{lib}_folder}}/{import_library}"'
        shared_target = CMAKE_SHARED.format(lib=lib, file=file, more=more).replace("\t\t\n", "")
    write(f"lib/cmake/{lib}/{lib}-config.cmake", CMAKE, shared_target=shared_target)
    major, minor = version.split(".")[:2]
    oldest = f"{major}.{minor}" if major == "0" else major
    write(f"lib/cmake/{lib}/{lib}-config-version.cmake", CMAKE_VERSION, oldest=oldest, bytes=say["bits"] // 8)
    cc, with_shared = "cl" if static.endswith(".lib") else "cc", ""
    if import_library:
        with_shared = f",\n  or with the DLL: `{cc} -I{name}/include program.c {name}/{import_library}`. The program needs a copy of `{shared}` beside it."
    elif shared:
        with_shared = f", or with the shared one: `cc -I{name}/include program.c -L{name}/lib -l{lib}`"
    write("README.md", README, needs=", ".join(f"`{s}`" for s in say["needs"]), cc=cc, with_shared=with_shared)

    say["files"] = sorted(
        os.path.relpath(os.path.join(where, f), folder).replace(os.sep, "/") for where, _, files in os.walk(folder) for f in files
    )
    os.makedirs(out, exist_ok=True)
    pack(folder, f"{out}/{say['archive']}")
    with open(f"{out}/{name}.json", "w", encoding="utf-8", newline="\n") as f:
        json.dump(say, f, indent=1)
        f.write("\n")
    print(f"{out}/{say['archive']}")


if __name__ == "__main__":
    main()
