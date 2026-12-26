#!/usr/bin/env python3
"""mutants.py [OPTION of tests/mutants.py...] - mistakes on purpose: some more of them each night, chosen by SEED, for MINUTES

tests/mutants.py puts one mistake at a time into the library and shows those that no test finds. Many of these make no
difference to the results, only to the speed. harmless.txt has the ones that somebody has looked at. All others are listed at
the end, and in the file new-mistakes.md in the folder KEEP. That isn't a failure: each of them is either a gap in the tests, or
one more line for harmless.txt. But if the tests find less than half of all mistakes, something is wrong with them.

A mistake in the compressor often only makes its output larger. So the size of everything has to be exactly what it is now: the
test sizes_before writes that to tests/all/sizes.txt at the start, and at the end, the file is put back as it was.
"""
import collections, os, pathlib, platform, re, subprocess, sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
CPU = pathlib.Path("/proc/cpuinfo").read_text() if os.path.exists("/proc/cpuinfo") else ""
# Without the files that are only for the other kind of CPU, or for those with 32 bits: nothing of them gets into the library here.
FILES = "^(?!.*(%s|narrow))" % ("x86|avx|512" if platform.machine() in ("aarch64", "arm64") else "_arm|neon")


def lines_of(name):
    path = ROOT / name
    return [line.strip() for line in path.read_text().splitlines()] if path.exists() else []


def without_number(mistake):
    """Makes ("src/file.rs  if a < b {", "if a <= b {") of "src/file.rs:12  if a < b {  ->  if a <= b {", because the numbers of the
    lines change all the time. If a file has the same line more than once, the first part says which: "src/file.rs  break;  (no. 2)"."""
    name, number, before, after = re.fullmatch(r"(\S+?):(\d+)  (.*?)  ->  (.*)", mistake).groups()
    same = [i for i, line in enumerate(lines_of(name), 1) if line == before]
    which = f"  (no. {same.index(int(number)) + 1})" if len(same) > 1 else ""
    return f"{name}  {before}{which}", after


def needs_newer_cpu(mistake):
    """Whether it is in a function for AVX-512 or AVX-VNNI, and this CPU doesn't have that, so that no test can find it here"""
    name, number = re.match(r"(\S+?):(\d+)", mistake).groups()
    for line in reversed((ROOT / name).read_text().splitlines()[: int(number)]):
        if line.startswith("}"):
            return False  # the end of the function before
        if line.startswith(("simd_fn!", "#[target_feature")):
            return "avx512" in line and "avx512_vbmi2" not in CPU or "avxvnni" in line and "avx_vnni" not in CPU


def main():
    sizes = ROOT / "tests/all/sizes.txt"
    before = sizes.read_bytes() if sizes.exists() else None
    try:
        subprocess.run(["cargo", "test", "-q", "--release", "--test", "all", "sizes_before"], cwd=ROOT, check=True, stdout=subprocess.DEVNULL,
                       env={**os.environ, "UPDATE": "1"})
        find_mistakes()
    finally:
        if before is not None:
            sizes.write_bytes(before)


def find_mistakes():
    known = (ROOT / "ci/exhaustive/harmless.txt").read_text().splitlines()
    known = {line for line in known if line and not line.startswith("#")}
    seed = os.environ.get("SEED") or "1"
    command = [sys.executable, "-u", "tests/mutants.py", "--count", "1000000", "--seed", seed,
               "--minutes", os.environ.get("MINUTES") or "10", "--only", FILES, *sys.argv[1:]]
    lines = []
    # With all cases, the tests take minutes for each mistake. One of 11 finds nearly as many, and each night it is others.
    less = {"SHARE": f"{int(seed) % 11}/11", "SEEDS": "42"}
    p = subprocess.Popen(command, cwd=ROOT, env={**less, **os.environ, "EXACT": "1"}, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, errors="replace")
    for line in p.stdout:
        print(line, end="", flush=True)
        lines.append(line.rstrip("\n"))
        if line.startswith("0 possible mistakes"):
            p.kill()
            print("Did: nothing, because the library has no such code")
            return
    code = p.wait()
    count = collections.Counter(m[1] for line in lines if (m := re.match(r"(caught|MISSED|UNCLEAR) \S+:\d+  ", line)))
    missed = [line[7:] for line in lines if line.startswith("MISSED ")]
    not_here = [m for m in missed if needs_newer_cpu(m)]
    new = []
    for m in missed:
        line, after = without_number(m)
        # harmless.txt can have a mistake, or a line in which none makes a difference.
        if m not in not_here and line not in known and f"{line}  ->  {after}" not in known:
            new.append(f"{line}  ->  {after}")
    if code or not sum(count.values()):
        sys.exit(f"tests/mutants.py failed, or there was no time for a single mistake (exit code {code}).")
    print(f"Did: {sum(count.values()) - len(not_here)} mistakes: {count['caught']} found by the tests, "
          f"{len(missed) - len(new) - len(not_here)} known to make no difference, **{len(new)} that no test finds**"
          + f", {count['UNCLEAR']} unclear" * bool(count["UNCLEAR"])
          + f"; and {len(not_here)} in code for newer CPUs than this one" * bool(not_here))
    if new:
        print("No test finds these. Are they gaps in the tests, or do they belong in ci/exhaustive/harmless.txt?", *new, sep="\n  ")
        if os.environ.get("KEEP"):
            pathlib.Path(os.environ["KEEP"], "new-mistakes.md").write_text(
                "#### No test finds these mistakes\n\n```\n" + "\n".join(new) + "\n```\n")
    if sum(count.values()) >= 20 and count["caught"] < sum(count.values()) / 2:
        sys.exit("The tests find less than half of all mistakes, so something must be wrong with them.")
    split = {k: re.sub(r"  \(no\. \d+\)$", "", k.split("  ->  ")[0]).split("  ", 1) for k in sorted(known)}
    old = [k for k, (name, line) in split.items() if line not in lines_of(name)]
    if old:
        print("The library doesn't have these lines of harmless.txt any more:", *old, sep="\n  ")


if len(sys.argv) > 1 and sys.argv[1] in ("-h", "--help"):
    sys.exit(__doc__)
main()
