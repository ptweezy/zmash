#!/usr/bin/env python3
"""Writes what a release says about itself.

notes.py [--before PACKAGES.JSON] FILES [FOLDER...]

FILES has the packages, packages.json and SHA256SUMS (see files.py). The folders have what the tests have left there: *.jsonl
from ci/tested.sh, and *.md with tables of speeds. This adds to FILES
  NOTES.md       the text of the release: what is new, the common platforms, how to check a download, the speeds
  PLATFORMS.md   the list of all platforms, and what was tested on each
adds to packages.json how each platform was tested, and brings SHA256SUMS up to date. With the packages.json of the last release,
it also prints what that one had and this one hasn't, because a test that nobody runs any more doesn't fail.

Some of the tests run code of other people, so nothing that they have written is trusted here: it can say what it wants about
its own tests, but not put links or anything else into the notes.
"""
import json, re, sys
from pathlib import Path

import files, version as versions
from github import REPOSITORY, clean
from version import NAME

LIMIT = 125_000  # characters that GitHub allows in the text of a release
AGAIN = "ci/packages/README.md"  # says how to build a package again, so that it is the same

# The platforms that most people ask for. The others are in PLATFORMS.md.
COMMON = [
    ("Linux", "x86-64", "x86_64-unknown-linux-gnu"),
    ("Linux", "x86-64 with musl", "x86_64-unknown-linux-musl"),
    ("Linux", "ARM64", "aarch64-unknown-linux-gnu"),
    ("Linux", "ARM64 with musl", "aarch64-unknown-linux-musl"),
    ("Linux", "32-bit ARM", "armv7-unknown-linux-gnueabihf"),
    ("Linux", "32-bit x86", "i686-unknown-linux-gnu"),
    ("Linux", "RISC-V", "riscv64gc-unknown-linux-gnu"),
    ("Linux", "POWER", "powerpc64le-unknown-linux-gnu"),
    ("Linux", "IBM Z", "s390x-unknown-linux-gnu"),
    ("Windows", "x64", "x86_64-pc-windows-msvc"),
    ("Windows", "ARM64", "aarch64-pc-windows-msvc"),
    ("Windows", "32-bit x86", "i686-pc-windows-msvc"),
    ("Windows", "x64 with MinGW", "x86_64-pc-windows-gnu"),
    ("macOS", "Apple silicon", "aarch64-apple-darwin"),
    ("macOS", "Intel", "x86_64-apple-darwin"),
    ("Apple's systems", "for Xcode and Swift", "xcframework"),
    ("Android", "all CPUs, for Gradle", "android"),
    ("FreeBSD", "x86-64", "x86_64-unknown-freebsd"),
    ("WebAssembly", "browsers, Node.js", "wasm"),
    ("WebAssembly", "WASI", "wasm32-wasip1"),
    ("No operating system", "Cortex-M4F", "thumbv7em-none-eabihf"),
    ("No operating system", "RISC-V", "riscv32imac-unknown-none-elf"),
    ("Source", "", "source"),
]
UNTESTED = "source", "crate"  # what no test names, because all of them are about it
REAL, EMULATED, CODE, BUILT = "on a real CPU", "in an emulator", "only its code", "only built"
ELSEWHERE = "in a program for "  # another system: "in a program for Linux, AMD EPYC 7763"


def read_tests(folders, packages):
    """{target: [what tested.sh has written]}, and what was wrong with these files"""
    tests, strange = {}, []
    sums = {p["target"]: p["sha256"] for p in packages}
    for path in sorted(p for folder in folders for p in Path(folder).rglob("*.jsonl")):
        for number, line in enumerate(path.read_text("utf-8", "replace").splitlines(), 1):
            try:
                test = json.loads(line)
                target, how, what, where = (test[key] for key in ("target", "how", "what", "where"))
                if how not in ("native", "emulated", "untested"):
                    raise ValueError(f"what is {how!r}?")
            except (ValueError, KeyError, TypeError) as e:
                strange.append(f"{path}, line {number}: {clean(repr(e))}")
                continue
            if target in sums and test.get("sha256") not in (None, sums[target]):
                strange.append(f"{path}, line {number}: tested another file for {target} than the one in this release")
                continue
            entry = {"how": how, "what": clean(what), "where": clean(where)}
            if entry not in tests.setdefault(str(target), []):
                tests[str(target)].append(entry)
    return tests, strange


def best(tests):
    """The best that was done with a platform. Its library in a program for another system is less than that."""
    hows = {t["how"] if not t["where"].startswith(ELSEWHERE) else CODE for t in tests}
    return REAL if "native" in hows else EMULATED if "emulated" in hows else CODE if CODE in hows else BUILT


def in_words(tests, places=True):
    """all tests on a real CPU (Linux, AMD EPYC 7763); package in an emulator (Linux, QEMU)"""
    parts = []
    for how, words in ("native", REAL), ("emulated", EMULATED):
        whats = {}
        for t in tests:
            if t["how"] == how:
                whats.setdefault(t["what"], []).append(t["where"])
        for what in sorted(whats, key=lambda w: (w != "all tests", w != "package", w)):
            where = sorted({w for w in whats[what] if w and places})
            shown = "; ".join(where[:3]) + (f"; and {len(where) - 3} more" if len(where) > 3 else "")
            parts.append(f"{what} {words}" + (f" ({shown})" if shown else ""))
    return "; ".join(parts)


def less(before, packages):
    """What the last release had and this one hasn't: packages, and tests of them"""
    rank, now = {BUILT: 1, CODE: 2, EMULATED: 3, REAL: 4}, {p["target"]: p.get("tested") for p in packages}
    gone = [clean(p["target"]) for p in before if p["target"] not in now]
    worse = [f"{clean(p['target'])} ({clean(p['tested'])}, now {now[p['target']]})" for p in before
             if p["target"] in now and rank.get(p.get("tested"), 0) > rank.get(now[p["target"]], 0)]
    found = [f"There is no package for {', '.join(gone)}."] * bool(gone) + [f"These were tested better: {', '.join(worse)}."] * bool(worse)
    return f"Compared with version {clean(before[0]['version'])}: " + (" ".join(found) or "nothing is missing.")


def table(titles, rows, right=()):
    """A table that is easy to read as plain text, too. The columns in `right` have numbers."""
    widths = [max(len(str(r[i])) for r in [titles, *rows]) for i in range(len(titles))]
    if len(titles) - 1 not in right:
        widths[-1] = len(titles[-1])  # Nothing comes after the last column, so its lines can end where they want.
    line = lambda r: "| " + " | ".join(str(c).rjust(w) if i in right else str(c).ljust(w) for i, (c, w) in enumerate(zip(r, widths))) + " |"
    rule = "|" + "|".join("-" * (w + 1) + (":" if i in right else "-") for i, w in enumerate(widths)) + "|"
    return "\n".join([line(titles), rule, *map(line, rows)]) + "\n"


def size(n):
    return f"{n / 1000:,.0f} KB" if n >= 10_000 else f"{n / 1000:.1f} KB"


def code_size(package):
    n = package.get("code")
    return f"{n:,}" if isinstance(n, int) else ""


def speeds(folders):
    """The tables that the performance tests have made, first the one that compares with other libraries (performance-table).
    Links, pictures, HTML and names of people don't get through."""
    texts = []
    paths = [p for folder in folders for p in Path(folder).rglob("*.md")]
    for path in sorted(paths, key=lambda p: ("performance-table" not in p.parts, p)):
        text = path.read_text("utf-8", "replace").strip()
        if text and not text.startswith("#"):
            job = next((part for part in path.parts if part.startswith("performance-")), path.stem)
            text = f"# {job.removeprefix('performance-')}\n\n{text}"
        lines = [re.sub(r"[<>\[\]!\\]|://|www\.|@(?=\w)|```", " ", line.rstrip())[:10_000] for line in text.splitlines()]
        lines = ["#" * max(3, len(line) - len(line.lstrip("#"))) + " " + line.lstrip("# ") if line.startswith("#") else line for line in lines]
        texts.append("\n".join(lines))
    return "\n\n".join(t for t in texts if t)


def write(out, folders, before=None):
    version = versions.read()
    packages = json.loads((out / "packages.json").read_text("utf-8"))
    tests, strange = read_tests(folders, packages)
    by_target = {p["target"]: p for p in packages}
    platforms = [p for p in packages if files.is_platform(p["target"])]
    for p in packages:
        if p["target"] not in UNTESTED:
            p["tested"] = best(tests.get(p["target"], []))
    (out / "packages.json").write_text(json.dumps(packages, indent=1) + "\n", "utf-8")
    counts = {how: sum(p["tested"] == how for p in platforms) for how in (REAL, EMULATED, CODE, BUILT)}
    in_all = f"{len(platforms)} platforms: {counts[REAL]} were tested on real CPUs, {counts[EMULATED]} in emulators, "
    in_all += f"of {counts[CODE]} only the code in programs for other systems, " if counts[CODE] else ""
    in_all += f"and {counts[BUILT]} were only built."

    rows = lambda some: [
        [p["target"], clean(p.get("about") or ""), size(p["bytes"]), code_size(p), p["tested"], in_words(tests.get(p["target"], []))] for p in some
    ]
    titles = ["Platform", "", "Package", "Code", "Tested", "What was tested, and where"]
    bundles = [p for p in packages if p["target"] not in UNTESTED and p not in platforms]
    compilers = sorted({clean(p["rustc"]) for p in packages if p.get("rustc")})
    (out / "PLATFORMS.md").write_text(
        f"# Platforms of {NAME} {version}\n\n{in_all} They were built with {' and '.join(compilers)}.\n\n"
        "The names and descriptions are those of Rust's targets. \"All tests\" are the ones in `tests/`, and \"package\" means that the packed C\n"
        "library was used by two test programs. The code is the size in bytes of the machine code and the constants.\n\n"
        f"\"{CODE.capitalize()}\" means that we don't have the system itself. So the static library was tested in a program for another system with the\n"
        "same kind of CPU. That shows whether its code is right, but not whether the tools of the system itself can use the package.\n\n"
        + table(titles, rows(platforms), right=(2, 3))
        + ("\nThese are for more than one platform:\n\n" + table(["Bundle", *titles[1:]], rows(bundles), right=(2, 3)) if bundles else ""), "utf-8")
    files.write_sums(out)

    base = f"https://github.com/{REPOSITORY}/releases/download/v{version}"
    # A bundle is for several platforms, so its line says what was tested.
    tested = lambda t: (not files.is_platform(t) and in_words(tests.get(t, []), places=False)) or by_target[t].get("tested", "")
    common = [
        [system, cpu, f"[{by_target[t]['archive']}]({base}/{by_target[t]['archive']})", size(by_target[t]["bytes"]), tested(t)]
        for system, cpu, t in COMMON if t in by_target
    ]
    new = (versions.changes(version) or versions.changes() or ("", ""))[1]
    if old := versions.before(version):
        new += f"\n\n[All changes since {old}](https://github.com/{REPOSITORY}/compare/v{old}...v{version})"
    use = ["- **C and C++:** each package has a header, a static library and mostly a shared one, and files for pkg-config and CMake."]
    for target, words in (
        ("crate", "**Rust:** `cargo add {name}@{version}`. The crate on [crates.io](https://crates.io/crates/{name}/{version}) is the same file as [{archive}]({url})."),
        ("xcframework", '**Swift:** `.binaryTarget(name: "{name}", url: "{url}", checksum: "{sha256}")` in `Package.swift`'),
        ("android", '**Android:** [{archive}]({url}) is a Prefab package. In Gradle, `implementation(files("{archive}"))` adds it, with '
         "`buildFeatures {{ prefab = true }}`. Then CMake finds it with `find_package({name} REQUIRED CONFIG)`."),
        ("wasm", "**JavaScript:** `npm install {url}`"),
    ):
        if p := by_target.get(target):
            use.append("- " + words.format(name=NAME, version=version, url=f"{base}/{p['archive']}", archive=p["archive"], sha256=p["sha256"]))
    missing = [f"- {t['what']} ({target}): {t['where'] or 'no reason given'}" for target in sorted(tests) for t in tests[target] if t["how"] == "untested"]
    example = common[0][2][1:].split("]")[0] if common else f"{NAME}-{version}-x86_64-unknown-linux-gnu.tar.gz"
    parts = [
        new,
        "## Packages\n\n" + table(["System", "", "Package", "Size", "Tested"], common, right=(3,))
        + f"\nThese are the common ones. In all, there are {in_all} [PLATFORMS.md]({base}/PLATFORMS.md) lists them all, and says what was tested where.",
        "## Using it\n\n" + "\n".join(use),
        "## Checking a download\n\n```sh\n"
        "sha256sum -c --ignore-missing SHA256SUMS    # it isn't damaged (on a Mac: shasum -a 256 -c --ignore-missing SHA256SUMS)\n"
        f"gh attestation verify {example} \\\n"
        f"    --repo {REPOSITORY} --signer-workflow {REPOSITORY}/.github/workflows/release.yml --source-ref refs/tags/v{version}\n"
        "```\n\nThe second one needs [GitHub's command line tool](https://cli.github.com). It checks that the release workflow of this repository has\n"
        "built the file from the source of this version.",
    ]
    if (versions.ROOT / AGAIN).is_file():
        parts[-1] += f" You can also build it again yourself, and get the same bytes: [here is how](https://github.com/{REPOSITORY}/blob/v{version}/{AGAIN})."
    if missing:
        parts.append("## Not tested this time\n\n" + "\n".join(missing))
    speed = speeds(folders)
    parts.append("## Speed\n\n" + (speed or "It wasn't measured for this version."))
    text = "\n\n".join(parts) + "\n"
    if len(text) > LIMIT:
        (out / "SPEED.md").write_text(f"# Speed of {NAME} {version}\n\n{speed}\n", "utf-8")
        files.write_sums(out)
        parts[-1] = f"## Speed\n\nThese tables are too long for this place: [SPEED.md]({base}/SPEED.md)"
        text = "\n\n".join(parts) + "\n"
    (out / files.NOTES).write_text(text, "utf-8")
    print(in_all)
    if before:
        print(less(json.loads(Path(before).read_text("utf-8")), packages))
    unknown = sorted(set(tests) - set(by_target))
    if unknown:
        print("Tested, but not in this release:", ", ".join(map(clean, unknown)))
    if strange:
        sys.exit("\n".join(f"notes.py: {s}" for s in strange[:40]))


def main():
    args = sys.argv[1:]
    before = args[1] if args[:1] == ["--before"] and len(args) > 2 else None
    if before:
        args = args[2:]
    if not args or args[0].startswith("-"):
        sys.exit(__doc__)
    write(Path(args[0]), args[1:], before)


if __name__ == "__main__":
    main()
