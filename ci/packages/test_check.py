#!/usr/bin/env python3
"""test_check.py ARCHIVE - damages a package in many ways, and fails if check.py doesn't notice one of them

ARCHIVE is the package for x86_64-unknown-linux-gnu, x86_64-pc-windows-msvc or aarch64-apple-darwin.
"""
import json, os, re, shutil, struct, subprocess, sys, tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(HERE))
import targets
from targets import NAME

STATIC, SHARED, HEADER = f"lib/lib{NAME}.a", f"lib/lib{NAME}.so", f"include/{NAME}.h"
CRC = f"{NAME}_crc32"
SONAME = f"lib{NAME}.so.{targets.VERSION.split('.')[0]}"


def change(old, new):
    """Replaces bytes in a file by as many others"""
    old, new = (x.encode() if isinstance(x, str) else x for x in (old, new))

    def damage(path):
        with open(path, "rb") as f:
            data = f.read()
        assert old in data and len(old) == len(new)
        with open(path, "wb") as f:
            f.write(data.replace(old, new))
    return damage


def objcopy(*options):
    return lambda path: subprocess.run(["llvm-objcopy", *options, path], check=True)


def segment(kind, at, change):
    """Changes the 32-bit (or for p_align, the lower half of a 64-bit) number at this place of the program headers of one kind"""
    def damage(path):
        with open(path, "r+b") as f:
            data = bytearray(f.read())
            start, size, count = struct.unpack_from("<Q", data, 32)[0], *struct.unpack_from("<HH", data, 54)
            for header in range(start, start + size * count, size):
                if struct.unpack_from("<I", data, header)[0] == kind:
                    struct.pack_into("<I", data, header + at, change(struct.unpack_from("<I", data, header + at)[0]))
            f.seek(0)
            f.write(data)
    return damage


def number(where, change):
    """Changes the 32-bit number at the place that where(data) returns"""
    def damage(path):
        with open(path, "r+b") as f:
            data = bytearray(f.read())
            at = where(data)
            struct.pack_into("<I", data, at, change(struct.unpack_from("<I", data, at)[0]))
            f.seek(0)
            f.write(data)
    return damage


def link(to):
    def damage(path):
        os.remove(path)
        os.symlink(to, path)
    return damage


LOAD, STACK, RELRO = 1, 0x6474E551, 0x6474E552
TYPE, FLAGS, ALIGN = 0, 4, 48
# what is wrong, the file, how to damage it, and what check.py has to say
DAMAGES = [
    ("no license", "LICENSE-MIT", os.remove, "don't have the same files"),
    ("another file", "lib/more", lambda path: open(path, "w").close(), "don't have the same files"),
    ("a mistake in the header", HEADER, change("size_t size)", "sizet  size)"), f"doesn't accept {NAME}.h"),
    ("something that C++ doesn't have", HEADER, change("size_t size)", "size_t this)"), f"clang -xc++ -std=c++98 doesn't accept {NAME}.h"),
    ("another function in the header", HEADER, change(CRC, f"{NAME}_crc64"), f"it doesn't have {NAME}_crc64"),
    ("another CPU", STATIC, change(b"\x01\0\x3e\0\x01\0\0\0", b"\x01\0\xb7\0\x01\0\0\0"), "the static library is for [('ELF', 64, 'little', 183)]"),
    ("a function is missing", STATIC, objcopy(f"--localize-symbol={CRC}"), f"the static library: it doesn't have {CRC}"),
    ("one function too many", STATIC, objcopy(f"--add-symbol=rust_begin_unwind=.text.{CRC}:0,global,function"), "can be seen from outside: rust_begin_unwind"),
    ("a strange need", STATIC, objcopy("--redefine-sym=free=__rust_dealloc"), "a C library doesn't have: __rust_dealloc"),
    ("no word about the stack", STATIC, objcopy("--remove-section=.note.GNU-stack"), "it has no .note.GNU-stack"),
    ("the raw library with the compiler's own functions", STATIC, None, "can be seen from outside: memcpy"),
    ("another CPU for the shared library", SHARED, change(b"\x03\0\x3e\0\x01\0\0\0", b"\x03\0\x03\0\x01\0\0\0"), "the shared library is for ('ELF', 64, 'little', 3)"),
    ("another name for programs", SHARED, change(f"\0{SONAME}\0", f"\0{SONAME[:-1]}x\0"), f"['{SONAME[:-1]}x'] instead of {SONAME}"),
    ("another C library", SHARED, change("\0libc.so.6\0", "\0libc.so.5\0"), "needs ['libc.so.5'] instead of libc.so.6"),
    ("a function is missing in the shared library", SHARED, change(f"\0{CRC}\0", f"\0{CRC[:-2]}xx\0"), f"the shared library: it doesn't have {CRC}"),
    ("a link to the wrong file", SHARED, link(f"lib{NAME}.so.{targets.VERSION}"), "the links to the shared library should be"),
    ("another kind of relocations", SHARED, change(b"\x09" + bytes(7) + b"\x18", b"\x13" + bytes(7) + b"\x10"), "relocations of the kind REL,"),
    ("no RELRO", SHARED, segment(RELRO, TYPE, lambda _: 4), "no RELRO"),
    ("an executable stack", SHARED, segment(STACK, FLAGS, lambda flags: flags | 1), "the stack executable"),
    ("writable code", SHARED, segment(LOAD, FLAGS, lambda flags: flags | 2), "writable and executable"),
    ("small pages", SHARED, segment(LOAD, ALIGN, lambda _: 1024), "memory pages up to 1024 bytes"),
    ("a file that is much too large", SHARED, lambda path: os.truncate(path, 1 << 20), "the shared library has 1048576 bytes"),
]

LIBRARY, DLL, OTHER_CRC = f"lib/{NAME}.lib", f"bin/{NAME}.dll", CRC[:-2] + "xx"
WINDOWS = [
    ("another CPU", LIBRARY, change(b"\x64\x86", b"\x64\xaa"), "the static library is for [('COFF', 43620)]"),
    ("a function is missing", LIBRARY, change(f"{CRC}\0", f"{OTHER_CRC}\0"), f"the static library: it doesn't have {CRC}"),
    ("one function too many", LIBRARY, change(f"{CRC}\0", f"{OTHER_CRC}\0"), f"can be seen from outside: {OTHER_CRC}"),
    ("only for programs with a DLL as their C library", LIBRARY, objcopy("--redefine-sym=free=__imp_free"), "a C library doesn't have: __imp_free"),
    ("another CPU for the DLL", DLL, change(b"PE\0\0\x64\x86", b"PE\0\0\x64\xaa"), "the shared library is for ('COFF', 43620)"),
    ("a function is missing in the DLL", DLL, change(f"{CRC}\0", f"{OTHER_CRC}\0"), f"the DLL: it doesn't have {CRC}"),
    ("another DLL", DLL, change("api-ms-win-crt-heap-l1-1-0.dll", "VCRUNTIME140.dll".ljust(30, "\0")), "not every computer has: ['VCRUNTIME140.dll']"),
    ("a fixed address", DLL, number(lambda data: data.index(b"PE\0\0") + 94, lambda flags: flags & ~0x40), "the mark DYNAMIC_BASE"),
    ("data that can be run", DLL, number(lambda data: data.index(b"PE\0\0") + 94, lambda flags: flags & ~0x100), "the mark NX_COMPAT"),
    ("no unwind tables", DLL, number(lambda data: data.index(b"PE\0\0") + 164, lambda _: 0), "the DLL has no unwind tables"),
    ("another version", DLL, change("ProductVersion\0".encode("utf-16le"), "ProductVersi__\0".encode("utf-16le")), "that it has the version"),
]

ARCHIVE, DYLIB = f"lib/lib{NAME}.a", f"lib/lib{NAME}.dylib"
INSTALL_NAME = f"@rpath/lib{NAME}.{targets.VERSION.split('.')[0]}.dylib"
OLDEST = b"\x32\0\0\0\x18\0\0\0\x01\0\0\0"  # the beginning of LC_BUILD_VERSION. The version is behind it.
APPLE = [
    ("another CPU", ARCHIVE, change(b"\xcf\xfa\xed\xfe\x0c", b"\xcf\xfa\xed\xfe\x07"), "the static library is for [('Mach-O', 16777223, 0)]"),
    ("a function is missing", ARCHIVE, change(f"_{CRC}\0", f"_{OTHER_CRC}\0"), f"the static library: it doesn't have _{CRC}"),
    ("only for new systems", ARCHIVE, number(lambda data: data.index(OLDEST) + 12, lambda _: 26 << 16), "['26.0'] on, instead of 11.0"),
    ("another CPU for the shared library", DYLIB, change(b"\xcf\xfa\xed\xfe\x0c", b"\xcf\xfa\xed\xfe\x07"), "the shared library is for ('Mach-O', 16777223, 0)"),
    ("a function is missing in the shared library", DYLIB, change(f"_{CRC}\0", f"_{OTHER_CRC}\0"), f"the shared library: it doesn't have _{CRC}"),
    ("another name for programs", DYLIB, change(INSTALL_NAME, INSTALL_NAME.replace("rpath", "wrong")), "@wrong/"),
    ("a link to the wrong file", DYLIB, link(f"lib{NAME}.{targets.VERSION}.dylib"), "should be a link to"),
]


def main():
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    archive, missed = os.path.abspath(sys.argv[1]), []
    path = archive.removesuffix(".tar.gz").removesuffix(".zip")
    name, kind = os.path.basename(path), {"filter": "data"} if archive.endswith(".tar.gz") else {}
    damages = WINDOWS if "-windows-" in name else APPLE if "-apple-" in name else DAMAGES
    os.environ["PATH"] = targets.tools() + os.pathsep + os.environ["PATH"]
    with open(f"{path}.json", encoding="utf-8") as f:
        says = json.load(f)

    def check(damage=None, file=""):
        with tempfile.TemporaryDirectory() as work:
            shutil.unpack_archive(archive, work, **kind)
            if damage:
                damage(f"{work}/{name}/{file}")
            damaged = shutil.make_archive(f"{work}/{name}", "gztar" if kind else "zip", work, name)
            with open(f"{work}/{name}.json", "w", encoding="utf-8") as f:
                json.dump(says, f)
            done = subprocess.run([f"{HERE}/check.py", damaged], capture_output=True, text=True)
            return done.returncode, done.stdout + done.stderr

    code, said = check()
    if code:
        sys.exit(f"test_check.py: check.py doesn't even accept the package as it is:\n{said}")

    def raw(path):  # Rust's own memcpy and so on in a second object, as in the library that Cargo makes
        with tempfile.TemporaryDirectory() as work:
            with open(f"{work}/more.s", "w") as f:
                f.write(".globl memcpy\nmemcpy: ret\n")
            subprocess.run(["clang", "-c", f"{work}/more.s", "-o", f"{work}/more.o"], check=True)
            subprocess.run(["llvm-ar", "r", path, f"{work}/more.o"], check=True, capture_output=True)

    for what, file, damage, has_to_say in damages:
        code, said = check(damage or raw, file)
        fine = code == 1 and has_to_say in said
        print(f"{'noticed' if fine else 'MISSED '} {what}")
        if not fine:
            missed.append(what)
            print(f"  exit code {code}, and it should have said \"{has_to_say}\":\n{said}")
    print(f"check.py noticed {len(damages) - len(missed)} of {len(damages)} kinds of damage.")
    sys.exit(bool(missed))


if __name__ == "__main__":
    main()
