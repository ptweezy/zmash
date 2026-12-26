#!/usr/bin/env python3
"""bundle-xcframework.py [OUTDIR] - makes an XCFramework, for Xcode and the Swift package manager

It has the static library for all of Apple's systems, each for all CPUs that Xcode still makes programs for, and the header with
a module map, so that Swift can import it. The libraries are those of the packages in OUTDIR (target/packages): package.sh builds
the ones that are missing. The result is OUTDIR/zmash-VERSION-apple.xcframework.zip, and a .json file that says what is in it.
"""
import os, plistlib, shutil, struct, subprocess, sys, tarfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "ci"))
from targets import NAME, VERSION

# Apple's names for the system and the variant, and Rust's platforms by Apple's names for the CPUs
LIBRARIES = [
    ("macos", None, {"arm64": "aarch64-apple-darwin", "arm64e": "arm64e-apple-darwin", "x86_64": "x86_64-apple-darwin"}),
    ("ios", None, {"arm64": "aarch64-apple-ios", "arm64e": "arm64e-apple-ios"}),
    ("ios", "simulator", {"arm64": "aarch64-apple-ios-sim", "x86_64": "x86_64-apple-ios"}),
    ("ios", "maccatalyst", {"arm64": "aarch64-apple-ios-macabi", "x86_64": "x86_64-apple-ios-macabi"}),
    ("tvos", None, {"arm64": "aarch64-apple-tvos", "arm64e": "arm64e-apple-tvos"}),
    ("tvos", "simulator", {"arm64": "aarch64-apple-tvos-sim", "x86_64": "x86_64-apple-tvos"}),
    ("watchos", None, {"arm64": "aarch64-apple-watchos", "arm64_32": "arm64_32-apple-watchos", "armv7k": "armv7k-apple-watchos"}),
    ("watchos", "simulator", {"arm64": "aarch64-apple-watchos-sim", "x86_64": "x86_64-apple-watchos-sim"}),
    ("xros", None, {"arm64": "aarch64-apple-visionos"}),
    ("xros", "simulator", {"arm64": "aarch64-apple-visionos-sim"}),
]

MODULE_MAP = f"""\
module {NAME} {{
	header "{NAME}.h"
	export *
}}
"""
README = f"""\
# {NAME} {VERSION} for Xcode and Swift

A DEFLATE, zlib and gzip library: <https://github.com/ptweezy/{NAME}>

`{NAME}.xcframework` has the static library for macOS, iOS, tvOS, watchOS, visionOS, Mac Catalyst and the simulators. Add it to a
project in Xcode, or to a package:

    .binaryTarget(name: "{NAME}", path: "{NAME}.xcframework")

Then `import {NAME}` in Swift, `@import {NAME};` in Objective-C, or `#include <{NAME}/{NAME}.h>` in C. The header explains the
functions. It is under the MIT license or the Apache License 2.0, whichever you prefer.
"""


def library(platform, out):
    """The static library of a package"""
    command = [f"{ROOT}/ci/package.sh", platform, out]
    said = subprocess.run(command, check=True, stdout=subprocess.PIPE, text=True, env={**os.environ, "REUSE": "1"}).stdout
    with tarfile.open(said.split()[-1]) as t:
        data = t.extractfile(f"{NAME}-{VERSION}-{platform}/lib/lib{NAME}.a").read()
    # Rust says that its code for ARM64 needs watchOS 26, the first version that runs such programs. But Xcode makes them for
    # watchOS 9 and newer, and its linker would warn everybody. This changes the number in the object: LC_BUILD_VERSION (0x32) has
    # 24 bytes, the system (4) and the version. The library doesn't use anything of the system that is new.
    return data.replace(struct.pack("<4L", 0x32, 24, 4, 26 << 16), struct.pack("<4L", 0x32, 24, 4, 9 << 16))


def cpu(library):
    """Apple's numbers for the CPU, out of the first object in a static library"""
    at = 8
    while True:
        name, size = library[at : at + 16], int(library[at + 48 : at + 58])
        start = at + 60 + (int(name[3:]) if name.startswith(b"#1/") else 0)  # A long name is in front of the content.
        kind, *numbers = struct.unpack("<3L", library[start : start + 12])
        if kind in (0xFEEDFACE, 0xFEEDFACF):
            return numbers
        at += 60 + size + size % 2


def join(libraries):
    """One file with the library for several CPUs, as lipo makes it. (There is no lipo that is the same on all computers.)"""
    if len(libraries) == 1:
        return libraries[0]
    head, body, start = struct.pack(">2L", 0xCAFEBABE, len(libraries)), b"", 8 + 24 * len(libraries)
    for data in libraries:
        head += struct.pack(">5L", *cpu(data), start + len(body), len(data), 3)  # each starts at a multiple of 2^3
        body += data + bytes(-len(data) % 8)
    return head.ljust(start, b"\0") + body


def main():
    if len(sys.argv) > 2 or sys.argv[1:2] == ["--help"]:
        sys.exit(__doc__)
    out = os.path.abspath((sys.argv[1:] or [f"{ROOT}/target/packages"])[0])
    folder = f"{ROOT}/target/package/xcframework"
    framework = f"{folder}/{NAME}.xcframework"
    shutil.rmtree(folder, ignore_errors=True)
    about = []
    for system, variant, platforms in LIBRARIES:
        identifier = f"{system}-{'_'.join(platforms)}{f'-{variant}' if variant else ''}"
        # With the header in a folder of its own, an app can have several such libraries. Otherwise, Xcode finds that all of
        # them want to put a file with the name module.modulemap into the same place.
        headers = f"{framework}/{identifier}/Headers/{NAME}"
        os.makedirs(headers)
        shutil.copyfile(f"{ROOT}/capi/include/{NAME}.h", f"{headers}/{NAME}.h")
        with open(f"{headers}/module.modulemap", "w") as f:
            f.write(MODULE_MAP)
        with open(f"{framework}/{identifier}/lib{NAME}.a", "wb") as f:
            f.write(join([library(platform, out) for platform in platforms.values()]))
        about.append({
            "BinaryPath": f"lib{NAME}.a", "HeadersPath": "Headers", "LibraryIdentifier": identifier, "LibraryPath": f"lib{NAME}.a",
            "SupportedArchitectures": list(platforms), "SupportedPlatform": system,
            **({"SupportedPlatformVariant": variant} if variant else {}),
        })
    with open(f"{framework}/Info.plist", "wb") as f:
        plistlib.dump({"AvailableLibraries": about, "CFBundlePackageType": "XFWK", "XCFrameworkFormatVersion": "1.0"}, f)
    for name in "LICENSE-MIT", "LICENSE-APACHE":
        shutil.copyfile(f"{ROOT}/{name}", f"{folder}/{name}")
    with open(f"{folder}/README.md", "w") as f:
        f.write(README)
    archive = f"{out}/{NAME}-{VERSION}-apple.xcframework.zip"
    subprocess.run([f"{ROOT}/ci/bundle.py", "xcframework", folder, archive], check=True)


if __name__ == "__main__":
    main()
