#!/usr/bin/env python3
"""run.py - tests that take long: the list of them, and what runs them. exhaustive.yml does that on GitHub's machines.

  run.py               lists the jobs
  run.py JOB...        runs these jobs on this computer, as far as it has the tools for them (see tools.sh)

For exhaustive.yml:
  run.py --plan        chooses the jobs, and a seed
  run.py --cpu JOB     whether this computer has the CPU that the job needs
  run.py --summary DIR makes one table of the results of all jobs, which are in DIR, and notes for a release (ci/tested.sh)

SEED  for all random numbers (default: a new one). A failure prints a command that repeats it.
WORK  so many times the usual time (default: 1)
ONLY  for --plan: a regular expression. Only jobs with a matching name are chosen.
"""
import collections, json, os, pathlib, platform, random, re, shutil, signal, subprocess, sys, threading, time

ROOT = pathlib.Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "ci"))
from nights import left_out  # noqa: E402

OUT = ROOT / "target" / "exhaustive"  # what is worth keeping: a folder for each job. The steps know theirs as KEEP.
JOBS = {}
BASH = shutil.which("bash")  # with its folder, because Windows has another one that it would find first


def job(name, machine, *steps, tools="", tested=None, cpu=""):
    """The machine is one of GitHub's, and the tools are those that tools.sh knows. `tested` has the first three arguments for
    ci/tested.sh. `cpu` is one of NEWER. Only some of the machines have it, so exhaustive.yml tries several of them."""
    JOBS[name] = {"machine": machine, "steps": steps, "tools": tools, "tested": tested, "cpu": cpu}


def once(title, command, minutes=1, **env):
    """A step that runs once. The minutes only say how long that takes, about."""
    return {"title": title, "command": command, "minutes": minutes, "env": env, "how": "once"}


def rounds(title, minutes, command, **env):
    """A step that runs again and again, each time with a new SEED, until so many minutes are over, times WORK."""
    return {"title": title, "command": command, "minutes": minutes, "env": env, "how": "rounds"}


def timed(title, minutes, command, **env):
    """A step that takes care of the time itself: MINUTES says how much it has."""
    return {"title": title, "command": command, "minutes": minutes, "env": env, "how": "timed"}


# What the jobs do. The tests are those in tests/ and fuzz/ (see tests/README.md). They try all sets of CPU features by themselves:
# everything that the CPU has, without the newest instructions, and so on. On GitHub, no job should take more than 20 minutes with
# the usual amount of work. Every night, it is three times as much, except for what ci/nights.py leaves out.
LINUX = {"x86_64": "ubuntu-24.04", "arm64": "ubuntu-24.04-arm"}
# What the library has code for and not every x86 machine has, with the names in /proc/cpuinfo: see src/cpu.rs
NEWER = {"AVX-512": ("avx512_vbmi2", "avx512_vnni", "vpclmulqdq"), "AVX-VNNI": ("avx_vnni",)}
TARGETS = {"x86_64": "x86_64-unknown-linux-gnu", "arm64": "aarch64-unknown-linux-gnu", "mac": "aarch64-apple-darwin",
           "windows": "x86_64-pc-windows-msvc", "windows-arm64": "aarch64-pc-windows-msvc"}
CARGO = "cargo test --release --test all"
ALL = "--lib --test all"  # with the unit tests in src/


def release(minutes):
    # With WORK=1, all tests take one or two minutes, but only a quarter of that is for random cases.
    return rounds("All tests, release build", minutes, f"cargo test --release {ALL} -- --nocapture", WORK="4")


def debug(minutes):
    return rounds("All tests, with debug assertions", minutes, f"cargo test {ALL} -- --nocapture")


def fewer(cpu, minutes):
    # All tests try all sets of features by themselves, but not each of them does so with everything that it has. The numbers are
    # in src/cpu.rs.
    sets = {"x86_64": {"only SSE2": 0, "AVX2, but not AVX-512 and AVX-VNNI": 30}, "arm64": {"only NEON": 0}}[cpu]
    return [rounds(f"As if the CPU had {what}", minutes / len(sets), f"cargo test --release {ALL} -- --nocapture", CPU_FEATURES=str(n))
            for what, n in sets.items()]


def one_cpu(title, minutes, cpu):
    # RUSTFLAGS would replace the library's own compiler settings. This adds to them.
    return rounds(title, minutes, f"""cargo test --release {ALL} --target-dir target/{cpu} --config "build.rustflags=['-Ctarget-cpu={cpu}']" -- --nocapture""")


def miri(title, minutes, arguments, **env):
    return timed(title, minutes, "ci/exhaustive/miri.py " + arguments, **env)


def c_library(name):
    return rounds("The C library", 3, f"cargo build -q --release -p zmash-capi; {CARGO} -- --nocapture", LIBRARY=f"target/release/{name}")


def output_from(compile):
    # The summary of all jobs compares the checksums that this prints, see same.py.
    return once("The output, to compare it with other platforms",
                f"cargo build -q --release -p zmash-capi; {compile} -o target/portable.exe; "
                'target/portable.exe 10240 | tee "$KEEP/$(basename "$KEEP").output"; '
                'echo "Did: $(grep -c checksum "$KEEP"/*.output) checksums of what the compressor makes of random data"')


OUTPUT = output_from("cc -O2 -Icapi/include tests/portable.c target/release/libzmash.a")
# These tests can do far more in the same time.
QUICK = rounds("More data to compress, more checksums", 3,
               f"cargo test --release {ALL} -- --nocapture compress:: flushes:: checksum:: deflate::tests:: --skip decompress::", WORK="20", SEEDS="1000")
# The compiler's counters make most tests take about 20 times as long.
# It always has the same random numbers, so that only a change can add something to the list.
COVERAGE = once("Code that no test reaches", "JUDGES= ci/exhaustive/coverage.sh", 12, WORK="0.3", SHARE="1/4", SEEDS="50", SEED="1")

for cpu, machine in LINUX.items():
    job(f"random-{cpu}", machine, release(4), debug(3), *fewer(cpu, 3), QUICK, c_library("libzmash.so"),
        one_cpu("Built for this CPU alone", 3, "native"), OUTPUT, tools="judges", tested=(TARGETS[cpu], "native", "all tests"))
# On a Mac, everything is built for Apple's CPUs anyway.
job("random-mac", "macos-15", release(5), debug(4), QUICK, c_library("libzmash.dylib"),
    one_cpu("Built for any ARM CPU", 3, "generic"), OUTPUT, tested=(TARGETS["mac"], "native", "all tests"))
for cpu, machine in ("windows", "windows-2025"), ("windows-arm64", "windows-11-arm"):
    job(f"random-{cpu}", machine, release(6), debug(4), QUICK, c_library("zmash.dll"),
        output_from("clang -O2 -Icapi/include tests/portable.c target/release/zmash.lib"), tools="zlib",
        tested=(TARGETS[cpu], "native", "all tests"))

# Every program in fuzz/src/bin is a fuzzer. The one for the decoder has a job of its own.
FUZZERS = [path.stem for path in sorted((ROOT / "fuzz/src/bin").glob("*.rs")) if path.stem != "decompress"]


def fuzzer(name, minutes):
    return timed(f"The fuzzer {name}", minutes, f"ci/exhaustive/fuzz.sh {name}")


def not_reached(*fuzzers):
    return once("What none of their inputs reaches", f"ci/exhaustive/coverage.sh {' '.join(fuzzers)}", 2)


for cpu, machine in LINUX.items():
    job(f"disk-{cpu}", machine,
        timed("Files on the disk of the runner", 15, "ci/exhaustive/disk.sh"),
        once("The test data of the benchmark", f"{CARGO} files::files -- --exact --ignored --nocapture", 2, CORPUS=os.path.expanduser("~/bench-data/corpus")),
        tools="judges", tested=(TARGETS[cpu], "native", "real files"))
    job(f"fuzz-decompress-{cpu}", machine, fuzzer("decompress", 14), not_reached("decompress"), tools="fuzzer coverage")
    job(f"fuzz-compress-{cpu}", machine, *(fuzzer(name, 3 if name == "checksum" else 11 / (len(FUZZERS) - 1)) for name in FUZZERS),
        not_reached(*FUZZERS), tools="fuzzer judges coverage")
    job(f"sanitizers-{cpu}", machine,
        once("The C library with programs in C", "ci/exhaustive/sanitizers.sh c", 2),
        rounds("AddressSanitizer", 4, "ci/exhaustive/sanitizers.sh address", WORK="0.3", SEEDS="100"),
        # These tests take so long with it that there would be no time for others.
        rounds("MemorySanitizer", 4, "ci/exhaustive/sanitizers.sh memory --skip decompress::small --skip exhaustive::stored_blocks "
               "--skip exhaustive::every_prefix_and_room --skip big::", WORK="0.3", SEEDS="100"),
        rounds("ThreadSanitizer", 2, "ci/exhaustive/sanitizers.sh thread interface::threads"), tools="src")
    # Each half takes 10 to 20 minutes on GitHub's ARM CPUs, and 30 to 45 on the others.
    for half, tests in enumerate(("exhaustive:: ends::", "--skip exhaustive:: --skip ends::"), 1):
        job(f"valgrind-{cpu}-{half}", machine, once("Valgrind", f"ci/exhaustive/sanitizers.sh valgrind {tests}", 40), tools="valgrind")
    job(f"limits-{cpu}", machine,
        timed("Sizes around 2^29, 2^31 and 2^32", 12, f"JOBS=0 {CARGO} limits:: -- --ignored --nocapture --test-threads=1"),
        *[timed("The same in 32 bits", 6, "JOBS=0 tests/i686.sh limits:: -- --ignored --nocapture --test-threads=1")] * (cpu == "x86_64"),
        tools="bits32" if cpu == "x86_64" else "", tested=(TARGETS[cpu], "native", "more than 4 GB in one piece"))

job("avx512", LINUX["x86_64"], release(3), debug(2), one_cpu("Built for this CPU alone", 1, "native"),
    rounds("AddressSanitizer", 2, "ci/exhaustive/sanitizers.sh address", WORK="0.3"),
    fuzzer("decompress", 2), fuzzer("compress", 2),
    timed("Mistakes on purpose in its code", 3, "ci/exhaustive/mutants.py --where _mm512"),
    COVERAGE, OUTPUT,
    tools="src coverage fuzzer judges", cpu="AVX-512", tested=(TARGETS["x86_64"], "native", "all tests with AVX-512"))

for cpu, machine in LINUX.items():
    job(f"mutants-{cpu}", machine, timed("Mistakes on purpose", 18, "ci/exhaustive/mutants.py"))

# Miri runs the code for one CPU at a time: Zen 3 has everything up to AVX2 and VPCLMULQDQ, and Zen 5 also AVX-512. The few lines for
# AVX-VNNI don't run in it. There isn't time for all tests, so each night it's others that run. What stands in for other CPUs has no
# unsafe code of its own, and is about results, so it does without the checks that take the most time.
X86, ARM = TARGETS["x86_64"], TARGETS["arm64"]
job("miri-x86_64", LINUX["x86_64"], miri("Small tests in Miri", 12, f"{X86} -Zmiri-symbolic-alignment-check -Zmiri-strict-provenance"), tools="miri")
job("miri-simd", LINUX["x86_64"],
    miri("Small tests in Miri with AVX2", 5, X86, CPU="znver3"),
    miri("Small tests in Miri with AVX-512", 4, X86, CPU="znver5"),
    # Miri doesn't know an instruction that all compression needs, nor those of the newer CPUs for Adler-32. On this CPU, two threads
    # can both store a table that all share, and both stay (see mem.rs). Miri would call that a leak.
    miri("Small tests in Miri for ARM", 4, f"{ARM} -Zmiri-ignore-leaks", CPU="cortex-a72", ONLY="^(checksum|inflate|mem|plain)::"), tools="miri")
# The other jobs check all values, which would take more than half of the time here.
job("miri-borrows", LINUX["x86_64"],
    miri("Small tests in Miri with tree borrows", 12, f"{X86} -Zmiri-tree-borrows -Zmiri-disable-validation", CPU="znver3"), tools="miri")
job("miri-others", LINUX["arm64"],
    miri("Small tests in Miri for 32 bits", 6, "i686-unknown-linux-gnu", CHECKS="none"),
    miri("Small tests in Miri for a big-endian CPU", 5, "s390x-unknown-linux-gnu", CHECKS="none"),
    miri("Small tests in Miri for one with 32 bits", 5, "powerpc-unknown-linux-gnu", CHECKS="none"), tools="miri")

for cpu, machine in LINUX.items():
    job(f"promises-{cpu}", machine,
        once("What the documentation says", "ci/exhaustive/promises.py"),
        once("Where the machine code can still panic", 'ci/exhaustive/panics.py | tee "$KEEP/panics.md"'),
        COVERAGE, tools="coverage")


def machine():
    """The kind of computer, for the tables, and what its CPU has of NEWER: "Linux, AMD EPYC 9V45", ["AVX-512", "AVX-VNNI"]"""
    text = subprocess.run([BASH, "bench/machine.sh"], cwd=ROOT, capture_output=True, text=True).stdout
    # Elsewhere, its first line has the name of the CPU.
    cpu = re.search(r"^Model name: *(.+)$" if platform.system() == "Linux" else r"\A(.+)$", text, re.M)
    cpu = re.sub(r"\(R\)|\(TM\)| CPU| \d+-Core Processor|,.*", "", cpu[1]).strip() if cpu else platform.machine()
    features = " ".join(re.findall(r"^Features:(.*)$", text, re.M)).split()
    return f"{platform.system().replace('Darwin', 'macOS')}, {cpu}", [name for name, all_of in NEWER.items() if set(all_of) <= set(features)]


def amount(lines):
    """What a step has done, from what it has printed: lines that start with "Did: ", or numbers of the tests"""
    did = [line[5:].strip() for line in lines if line.startswith("Did: ")]
    if did:
        return "; ".join(did)
    cases = [m.groups() for line in lines if (m := re.search(r": (\d+) cases, (\d+) checks, ", line))]
    passed = sum(int(m[1]) for line in lines if (m := re.match(r"test result: ok. (\d+) passed", line)))
    if cases:
        return "{:,} cases, {:,} checks".format(*(sum(int(c[k]) for c in cases) for k in (0, 1)))
    return f"{passed} test{'s' * (passed > 1)}" if passed else ""


def show(command, env):
    return " ".join([*(f"{k}='{v}'" if re.search(r"[^\w./,=+-]", v) else f"{k}={v}" for k, v in env.items()), command])


def kill(p):
    """Ends a command and everything that it has started"""
    if platform.system() == "Windows":
        subprocess.run(["taskkill", "/F", "/T", "/PID", str(p.pid)])
    else:
        os.killpg(p.pid, signal.SIGKILL)


def run_command(command, env, minutes):
    """Shows what the command prints. Returns its lines, and whether it worked. If something hangs, it ends after so many minutes."""
    lines = []
    p = subprocess.Popen([BASH, "-eo", "pipefail", "-c", command], cwd=ROOT, env={**os.environ, **env}, stdin=subprocess.DEVNULL,
                         stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, errors="replace", start_new_session=True)

    def stop():
        print(f"\nThis takes more than {minutes:.0f} minutes, so something must be wrong. It is stopped here.", flush=True)
        kill(p)

    timer = threading.Timer(60 * minutes, stop)
    timer.start()
    try:
        for line in p.stdout:
            print(line, end="", flush=True)
            lines.append(line)
        return lines, p.wait() == 0
    except KeyboardInterrupt:
        kill(p)
        raise
    finally:
        timer.cancel()


def run_step(step, seed, work, folder):
    start, limit = time.monotonic(), 60 * step["minutes"] * work
    lines, count, longest, again = [], 0, 0, []
    while True:
        env = {"SEED": str(seed + count), **step["env"]}  # Some steps have a seed of their own.
        if step["how"] == "timed":
            env["MINUTES"] = f"{step['minutes'] * work:g}"
        env.setdefault("WORK", "1")
        begin = time.monotonic()
        printed, passed = run_command(step["command"], {**env, "KEEP": folder.as_posix()}, 20 + 2 * limit / 60)
        if passed and not amount(printed):
            print("This has done nothing, so it doesn't count as passed. Has a test another name now?")
            passed = False
        lines += printed
        count += 1
        if not passed:
            # The tests print commands for a single case. They don't know how they were built, so the whole step is there, too.
            again = list(dict.fromkeys(line[line.index("Again: ") + 7:].strip() for line in printed if "Again: " in line))
            again = [*again[:4], show(step["command"], env) + "  # everything" * bool(again)]
            break
        longest = max(longest, time.monotonic() - begin)
        if step["how"] != "rounds" or time.monotonic() - start + longest > limit:
            break
    did = amount(lines)
    if step["how"] == "rounds":
        did += "; " * bool(did) + f"{count} round{'s' * (count > 1)}, seed{'s' * (count > 1)} {seed}" + f" to {seed + count - 1}" * (count > 1)
    return {"title": step["title"], "passed": passed, "seconds": round(time.monotonic() - start), "did": did, "again": again}


def table(results, first=None):
    """Markdown. Each of the results has a line for each of its steps."""
    text = f"| {first} | " if first else "| "
    text += "What | Result | Time | How much |\n" + "|---" * (5 if first else 4) + "|\n"
    for r in results:
        for i, s in enumerate(r["steps"]):
            text += f"| {r['job'] + '<br>' + r['machine'] if not i else ''} " * bool(first)
            text += f"| {s['title']} | {'passed' if s['passed'] else '**FAILED**'} | {s['seconds'] // 60}:{s['seconds'] % 60:02} | {s['did']} |\n"
    return text


def write_summary(text):
    print("\n" + text)
    if os.environ.get("GITHUB_STEP_SUMMARY"):
        with open(os.environ["GITHUB_STEP_SUMMARY"], "a") as f:
            f.write(text + "\n")


def run_job(name, seed, work):
    folder = OUT / name
    shutil.rmtree(folder, ignore_errors=True)
    folder.mkdir(parents=True)
    # Not the same random numbers in every job
    first = random.Random(f"{seed} {name}").randrange(1, 10**9)
    where, features = machine()
    result = {"job": name, "machine": where + (" with " + " and ".join(features) if features else ""), "features": features,
              "seed": seed, "work": work, "steps": []}
    print(f"{name} on {result['machine']}, SEED={seed} WORK={work:g}")
    for step in JOBS[name]["steps"]:
        if left_out(f"{name}: {step['title']}"):
            continue
        print(f"::group::{step['title']}" if os.environ.get("CI") else f"\n== {step['title']}", flush=True)
        result["steps"].append(run_step(step, first, work, folder))
        print("::endgroup::" if os.environ.get("CI") else "", flush=True)
    # Streams that something went wrong with
    for path in [*ROOT.glob("target/tmp/*-*.*"), *ROOT.glob("target/*/tmp/*-*.*")]:
        shutil.copy(path, folder)
    (folder / "result.json").write_text(json.dumps(result, indent=1))
    more = "\n".join(path.read_text() for path in sorted(folder.glob("*.md")))
    write_summary(f"### {name}\n\n{result['machine']}, seed {seed}\n\n{table([result])}\n{more}")
    failed = [s for s in result["steps"] if not s["passed"]]
    for s in failed:
        print(f"FAILED: {name}, {s['title']}. To repeat it:", *s["again"], sep="\n  ")
    return not failed


def plan(seed):
    work, only = float(os.environ.get("WORK") or 1), os.environ.get("ONLY") or ""
    chosen = {name: j for name, j in JOBS.items() if re.search(only, name) and not left_out(name)}
    jobs = []
    for name, j in chosen.items():
        minutes = sum(s["minutes"] * (1 if s["how"] == "once" else work) for s in j["steps"])
        jobs.append({"name": name, "machine": j["machine"], "tools": j["tools"], "timeout": min(350, round(30 + 2 * minutes))})
    # They start in this order, a few at once. If the longest ones were the last, all would take longer.
    jobs.sort(key=lambda j: -j["timeout"])
    print("jobs=" + json.dumps([j for j in jobs if not chosen[j["name"]]["cpu"]]))
    print("avx512=" + json.dumps(next((j for j in jobs if chosen[j["name"]]["cpu"]), None)))
    print(f"names={' '.join(chosen)}")
    print(f"seed={seed}")


def compare_output(folder):
    """What same.py says about the output of the compressor in all jobs, and whether it is all right"""
    outputs = list(folder.rglob("*.output"))
    if not outputs:
        return "", True
    p = subprocess.run([sys.executable, ROOT / "ci/exhaustive/same.py", folder], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    # They are needed again, beside those of the platforms that others have tested.
    (ROOT / "target/tested").mkdir(parents=True, exist_ok=True)
    for path in outputs:
        shutil.copy(path, ROOT / "target/tested")
    return "Output of the compressor: " + p.stdout.replace("Did: ", "").strip(), not p.returncode


def summary(folder):
    """The results of all jobs together. NAMES says which there should be, and NO_MACHINE which of them didn't get a machine with
    the right CPU. ci/tested.sh keeps what a release says about them."""
    results = {r["job"]: r for path in sorted(folder.rglob("result.json")) if (r := json.loads(path.read_text()))}
    names = os.environ.get("NAMES", " ".join(results)).split()
    no_machine = [n for n in os.environ.get("NO_MACHINE", "").split() if n in names and n not in results]
    lost = [n for n in names if n not in results and n not in no_machine]
    failed = [f"{n}, {s['title']}. To repeat it:\n  " + "\n  ".join(s["again"])
              for n in names if n in results for s in results[n]["steps"] if not s["passed"]]

    tested = [n for n in names if JOBS[n]["tested"] and n in results and all(s["passed"] for s in results[n]["steps"])]
    for n in tested:
        subprocess.run([ROOT / "ci/tested.sh", *JOBS[n]["tested"], results[n]["machine"]], check=True)
    # The code for newer CPUs ran in these jobs, if the machine had such a CPU.
    machines = [results[n]["features"] for n in tested if JOBS[n]["machine"] == LINUX["x86_64"]]
    not_tested = [feature for feature in NEWER if (machines or no_machine) and not any(feature in m for m in machines)]
    for feature in not_tested:
        subprocess.run([ROOT / "ci/tested.sh", X86, "untested", feature, "none of the machines that GitHub gave us had it"], check=True)
    output, same = compare_output(folder)
    if not same:
        failed.append(output)

    machines = collections.Counter(r["machine"] for r in results.values())
    text = [f"{len(names)} jobs, seed {os.environ.get('SEED')}. " + (f"**{len(failed)} failed.**" if failed else "" if lost else "Nothing failed.")]
    for feature in not_tested:
        text.append(f"**{feature}: not tested.** None of the machines that GitHub gave us had it.")
        print(f"::warning::{feature}: not tested. No machine had it.")
    if no_machine:
        text.append(f"These jobs have done nothing, because no machine had the right CPU: {', '.join(no_machine)}")
    if lost:
        text.append(f"**These ended without a result: {', '.join(lost)}**")
    text += [output] * bool(output)
    text.append("The machines: " + ", ".join(f"{count}x {m}" for m, count in machines.most_common()))
    text.append(table([results[n] for n in names if n in results], first="Job"))
    # Somebody has to look at these, although nothing has failed.
    text += [path.read_text() for path in sorted(folder.rglob("new-mistakes.md"))]
    write_summary("## Exhaustive tests\n\n" + "\n\n".join(text))
    for f in failed:
        print("FAILED:", f)
    return not failed and not lost


def main():
    args = sys.argv[1:]
    seed, work = int(os.environ.get("SEED") or time.time()), float(os.environ.get("WORK") or 1)
    if not args:
        for name, j in JOBS.items():
            print(f"{name:26} {j['machine']:18} {', '.join(s['title'] for s in j['steps'])}")
    elif args == ["--plan"]:
        plan(seed)
    elif len(args) == 2 and args[0] == "--cpu" and args[1] in JOBS:
        where, features = machine()
        found = not JOBS[args[1]]["cpu"] or JOBS[args[1]]["cpu"] in features
        print(where if found else f"::notice::{where} isn't the right CPU for {args[1]}. This job does nothing.", file=sys.stderr)
        print(f"found={'yes' if found else 'no'}")
    elif len(args) == 2 and args[0] == "--summary":
        sys.exit(not summary(pathlib.Path(args[1])))
    elif set(args) - set(JOBS):
        sys.exit(__doc__)
    else:
        sys.exit(not all([run_job(name, seed, work) for name in args]))


if __name__ == "__main__":
    main()
