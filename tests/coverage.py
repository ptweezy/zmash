#!/usr/bin/env python3
"""Shows the code of the library that no test reaches, and why. not-reached.txt has the reasons. This fails if one is missing.

coverage.py [--toolchain T] [--llvm SUFFIX] [--conditions] [ARGUMENT of the test program...]
coverage.py [--toolchain T] [--llvm SUFFIX] [--conditions] --fuzz FUZZER...
    the same for the inputs of these fuzzers, which are in fuzz/build/*/corpus (see fuzz/run.sh)

It needs llvm-profdata and llvm-cov. They have to be at least as new as the compiler's LLVM, so another Rust may be needed:
--toolchain 1.98.1 uses that one, --llvm=-21 the programs whose names end like that. The arguments choose tests, for example
`compress::`. --conditions also shows which conditions have never been true, or never false. That is an unstable option of the
compiler. With any of these, nobody needs a reason.
"""
import argparse, concurrent.futures, glob, json, os, pathlib, platform, queue, re, shutil, subprocess, sys, time

HERE = pathlib.Path(__file__).resolve().parent.parent
FOLDER = HERE / "target/coverage"
# No test has to reach the inside of these: tests, what only runs if something is wrong, and what a constant leaves out on some platforms.
SKIP = re.compile(r"(pub(\(.*?\))? )?mod \w*tests?\b|(debug_)?assert\w*!|.*(\bcfg!\(|(\bif |\()!?[A-Z][A-Z_0-9]+( [!=<>]=? [\w:]+)? ({|=>|&&|\|\|))")


def run(cmd, env=None, **more):
    p = subprocess.run([str(c) for c in cmd], cwd=HERE, env={**os.environ, **(env or {})}, text=True, **more)
    if p.returncode:
        sys.exit(f"{cmd[0]} failed:\n{(p.stdout or '')[-5000:]}{(p.stderr or '')[-5000:]}")
    return p.stdout


def not_reached(segments, lines):
    """What has never run: number of a line -> first and last column"""
    parts = {}
    for this, following in zip(segments, segments[1:]):
        (line, column, count, has_count, _, is_gap), (end, end_column) = this[:6], following[:2]
        if count or not has_count or is_gap:
            continue
        for n in range(line, end + 1):
            first, last = column - 1 if n == line else 0, end_column - 1 if n == end else len(lines[n - 1])
            if re.search(r"\w", lines[n - 1][first:last]):
                old = parts.get(n, (first, last))
                parts[n] = min(first, old[0]), max(last, old[1])
    return parts


def function(code, n):
    """The name of the function that line `n` is in, or None if no test has to reach it"""
    name, indent, is_above = None, 1000, False
    for text in reversed(code[:n]):
        # rustfmt has written this: what a line is in begins with fewer spaces.
        now, text = len(text) - len(text.lstrip()), text.strip()
        is_above = is_above and text.startswith(("#", "//"))
        if is_above and text == "#[cfg(test)]":
            return None
        if not text or now >= indent or indent < 1000 and re.match(r"[])}{]|//|#|where$", text):
            continue
        # The list of a function's parameters ends where the function begins.
        indent, is_above = now + text.startswith(")"), True
        if SKIP.match(text):
            return None
        if not name and (m := re.search(r"\bfn (\$?\w+)|^macro_rules! (\w+)", text)):
            if "const fn" in text or "-> !" in text:
                return None  # The compiler runs most of the first ones, and nothing should run the others.
            name = m[1] or m[2]
    # What isn't in a function is an argument of a macro, which is named after its first one.
    return name or next((m[1] for text in reversed(code[:n]) if (m := re.match(r"\w+! \{ (\w+)", text))), "?")


def one_sided(branches):
    """Conditions that always had the same value: position -> that value"""
    counts = {}
    for *place, true, false in (b[:6] for b in branches):
        old = counts.get(tuple(place), (0, 0))
        counts[tuple(place)] = old[0] + true, old[1] + false
    return {place: true > 0 for place, (true, false) in counts.items() if (true > 0) != (false > 0)}


def unit_tests(program, arguments, env):
    """Each test in a process of its own that has one CPU. The threads of a process count in the same places in memory, so with more CPUs,
    they would wait for each other most of the time."""
    names = re.findall(r"^(.*): test$", run([program, "--list", *arguments], env, stdout=subprocess.PIPE), re.M)
    # Only Linux can do that.
    cpus = os.sched_getaffinity(0) if shutil.which("taskset") else [None] * os.cpu_count()
    free = queue.SimpleQueue()
    for cpu in cpus:
        free.put(cpu)

    def test(name):
        cpu, start = free.get(), time.time()
        run([*(["taskset", "-c", cpu] if cpu is not None else []), program, "--exact", name], env, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        free.put(cpu)
        return time.time() - start, name

    with concurrent.futures.ThreadPoolExecutor(len(cpus)) as pool:
        times = list(pool.map(test, names))
    if times:
        print("{} unit tests, the longest {:.0f} s: {}".format(len(times), *max(times)))


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--toolchain", default="")
    p.add_argument("--llvm", default="", help="the end of the names of LLVM's programs")
    p.add_argument("--conditions", action="store_true")
    p.add_argument("--fuzz", metavar="FUZZER", nargs="+", default=[])
    a, arguments = p.parse_known_args()
    tool = lambda name: shutil.which(name + a.llvm) or sys.exit(f"there is no {name}{a.llvm}")
    profdata, cov = tool("llvm-profdata"), tool("llvm-cov")

    shutil.rmtree(FOLDER / "profiles", ignore_errors=True)
    flags = ["-Cinstrument-coverage"]  # These are added to the settings in .cargo/config.toml.
    env = {"CARGO_TARGET_DIR": str(FOLDER),
           # The processes of a test add their numbers to one of a few files.
           "LLVM_PROFILE_FILE": str(FOLDER / "profiles/%8m.profraw"),
           "PATIENCE": "1000"}  # Everything takes about 20 times as long.
    if a.conditions:
        flags.append("-Zcoverage-options=branch")
        env["RUSTC_BOOTSTRAP"] = "1"
    cargo = ["cargo", *([f"+{a.toolchain}"] if a.toolchain else [])]
    build = ["-q", "--release", "--ignore-rust-version"]
    if a.fuzz:
        found = sorted(glob.glob("/usr/lib*/clang/*/lib/*/libclang_rt.fuzzer*.a") + glob.glob("/usr/lib/llvm-*/lib/clang/*/lib/*/libclang_rt.fuzzer*.a"))
        found = [f for f in found if platform.machine() in f and re.search(r"fuzzer(-\w+)?\.a$", f)]
        library = os.environ.get("FUZZER_LIB") or (found or sys.exit("there is no libFuzzer"))[-1]
        flags += [f"-Clink-arg={arg}" for arg in (library, "-lstdc++", "-lgcc", "-lm")]
        programs = [FOLDER / "release" / name for name in a.fuzz]
        for name, program in zip(a.fuzz, programs):
            run([*cargo, "build", *build, "--config", f"build.rustflags={flags}", "--manifest-path", "fuzz/Cargo.toml", "--bin", name], env)
            corpus = HERE / "fuzz/build" / name / "corpus"
            run([program, "-runs=0", corpus], env, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
            print(f"{len(list(corpus.iterdir()))} inputs of the fuzzer {name}")
    else:
        text = run([*cargo, "test", *build, "--config", f"build.rustflags={flags}", "--lib", "--test", "all", "--no-run", "--message-format=json"],
                   env, stdout=subprocess.PIPE)
        kinds = {m["executable"]: m["target"]["kind"] for m in map(json.loads, text.splitlines()) if m.get("executable")}
        programs = list(kinds)
        for program, kind in kinds.items():
            if kind == ["test"]:  # those in tests/, which start processes themselves
                print(run([program, *arguments], env, stdout=subprocess.PIPE, stderr=subprocess.PIPE).strip().splitlines()[-1])
            else:
                unit_tests(program, arguments, env)
    run([profdata, "merge", "-sparse", *(FOLDER / "profiles").glob("*.profraw"), "-o", FOLDER / "all.profdata"])
    objects = [programs[0], *(f"-object={program}" for program in programs[1:])]
    text = run([cov, "export", *objects, f"-instr-profile={FOLDER / 'all.profdata'}"], stdout=subprocess.PIPE)

    functions = {}
    for file in sorted(json.loads(text)["data"][0]["files"], key=lambda f: f["filename"]):
        path = pathlib.Path(os.path.normpath(HERE / file["filename"]))  # Some are src/../tests/util/...
        if not path.is_relative_to(HERE / "src") or path.name == "tests.rs":
            continue
        code = path.read_text().splitlines()
        found = []
        for n, (first, last) in not_reached(file["segments"], code).items():
            text, part = code[n - 1].strip(), code[n - 1][first:last].strip()
            if not re.match(r"unreachable!|missing\(\)", part):  # panics.txt has the reasons for these.
                found.append((n, text + (f"   <- {part}" if 2 * len(part) < len(text) else "")))
        for (n, first, end, last), value in one_sided(file.get("branches", [])).items():
            found.append((n, f"always {str(value).lower()}: {code[n - 1][first - 1 : last - 1 if n == end else None]}"))
        for n, text in sorted(found):
            if name := function(code, n):
                functions.setdefault(f"{path.relative_to(HERE / 'src')} {name}", []).append(f"{n:5}  {text}")
    needed = not (a.fuzz or a.conditions or arguments)
    lines = (HERE / "tests/not-reached.txt").read_text().splitlines() if needed else []
    known = dict(line.split(": ", 1) for line in lines if line.strip() and not line.startswith("#"))
    known = {**{name: known[file] for name in functions if (file := name.split()[0]) in known}, **known}
    new = functions.keys() - known.keys() if needed else ()
    for name in sorted(functions, key=lambda name: (name not in new, name)):
        print(f"\n{name}" + (f": {known[name]}" if name in known else ""), *functions[name], sep="\n")
    if gone := known.keys() - functions.keys() - {name.split()[0] for name in functions}:
        print(f"\nTests reach all of these functions of not-reached.txt, or they aren't for this CPU: {', '.join(sorted(gone))}")
    if new:
        sys.exit(f"\nNo test reaches some lines of {len(new)} functions, and nobody has said why: {', '.join(sorted(new))}\n"
                 "Write a test, or the reason into tests/not-reached.txt.")


if __name__ == "__main__":
    main()
