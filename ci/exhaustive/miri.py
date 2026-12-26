#!/usr/bin/env python3
"""miri.py TARGET [FLAG...] - the small tests and the unit tests in Miri, on all cores: one process for each test and seed

TARGET    one of Rust's platforms. Miri can stand in for any of them, also for 32-bit and big-endian CPUs.
FLAG      for Miri, such as -Zmiri-tree-borrows
SEED      of the first round (default: 1). Miri itself uses it, too: for the addresses of memory, and for the order of threads.
MINUTES   After this, no test begins any more, and those that still run 5 minutes later get stopped. The seed chooses which
          come first, and a second round has the next seed. Without MINUTES, it is one round with all tests, which can take an hour.
LEAST     This part of the tests gets its turn in any case, and with the next seed, others do. So with 0.5, two runs have all of
          them. If more than a fifth of this part doesn't have a result in the end, too little was done, and this fails.
LONGEST   After so many seconds, a test gets stopped, so that a few long ones don't take all cores. Without this, it is a quarter
          of an hour, and such a test has failed, because nobody would know whether it ever passes.
CHECKS    of all references and values take up to three quarters of the time. "some" has them only for the tests of unsafe code, as
          tests/miri.sh does, and "none" for no test at all. Then Miri still finds what is outside of an allocation, or has no value.
CPU       that the program is compiled for, by its name in rustc, such as znver3: Miri doesn't choose between versions of the
          code while it runs. It doesn't know all instructions, so some tests may not work. The last line says which.
ONLY      the tests whose name has this pattern
NIGHTLY   the version of Rust (default: nightly), which needs the components miri and rust-src
"""
import collections, concurrent.futures, math, os, pathlib, random, re, shlex, signal, subprocess, sys, time

ROOT = pathlib.Path(__file__).resolve().parents[2]


def main():
    if len(sys.argv) < 2 or sys.argv[1].startswith("-"):
        sys.exit(__doc__)
    target, flags = sys.argv[1], sys.argv[2:]
    first, minutes = int(os.environ.get("SEED") or 1), float(os.environ.get("MINUTES") or 0)
    least, longest = float(os.environ.get("LEAST") or 0), int(os.environ.get("LONGEST") or 900)
    env = {"CARGO_PROFILE_TEST_OPT_LEVEL": "0"}  # Miri has no optimizations, and complains if it should.
    cpu = os.environ.get("CPU", "")
    cargo = ["cargo", "+" + os.environ.get("NIGHTLY", "nightly"), "miri", "test", "-q", "--target", target]
    if cpu:
        cargo += ["--config", f"build.rustflags=['-Ctarget-cpu={cpu}']"]

    # The flags for fewer checks, and which tests have all of them
    fast, checked = re.findall(r'^export (?:fast|checked)="(.+)"$', (ROOT / "tests/miri.sh").read_text(), re.M)
    checked = {"": ("",), "some": tuple(checked.split()), "none": ()}[os.environ.get("CHECKS", "")]

    def run(*arguments, name="", seed=first, limit=None):
        more = [] if name.startswith(checked) else fast.split()
        if name == "mem::tests::once" and target.startswith("aarch64"):
            more += ["-Zmiri-ignore-leaks"]  # Two threads can store a table at the same moment there. Then both stay, see src/mem.rs.
        settings = {**env, "SEED": str(seed), "MIRIFLAGS": " ".join(["-Zmiri-env-forward=SEED", f"-Zmiri-seed={seed}", *flags, *more])}
        # Every kind of build has its own folder, so that they don't replace each other.
        p = subprocess.Popen([*cargo, *arguments], cwd=ROOT, text=True, errors="replace", stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                             env={**os.environ, **settings, "CARGO_TARGET_DIR": str(ROOT / "target/miri" / cpu)}, start_new_session=True)
        try:
            text, _ = p.communicate(timeout=limit)
        except subprocess.TimeoutExpired:
            os.killpg(p.pid, signal.SIGKILL)  # with everything that Cargo has started
            p.communicate()
            return None, "", ""
        settings = " ".join(f"{k}={shlex.quote(v)}" for k, v in settings.items())
        return p.returncode, text, f"Again: {settings} {shlex.join([*cargo, *arguments])}"

    names = {}
    for program in ["--test all", "--lib"]:
        found = []
        for which in [], ["--ignored"]:
            code, text, again = run(*program.split(), "--", "--list", *which)
            found.append(set(re.findall(r"^(\S+): test$", text, re.M)))
            if code or not found[0]:
                sys.exit(f"Miri can't build the tests, or there are none:\n{text}\n{again}")
        names |= {name: program for name in found[0] - found[1] if re.search(os.environ.get("ONLY", ""), name)}

    # With LEAST, the order is always the same, and each run begins with what the one before it left out.
    count = math.ceil(least * len(names))
    order = random.Random(0 if count else first).sample(sorted(names), len(names))
    start = first * count % len(names)
    order = order[start:] + order[:start]
    due = set(order[:count])
    end = time.monotonic() + 60 * minutes if minutes else float("inf")
    begun, seconds, runs, failed, unknown, stopped, slow = set(), {}, collections.Counter(), [], {}, [], []

    def test(name, seed):
        # A second round doesn't wait for the slowest tests of the first one, so it leaves them out.
        if failed or name in unknown or name in begun and name not in seconds:
            return
        if (name in begun or name not in due) and time.monotonic() + seconds.get(name, 0) > end:
            return
        limit = longest if name in due - begun else min(longest, end + 300 - time.monotonic())
        begun.add(name)
        start = time.monotonic()
        code, text, again = run(*names[name].split(), "--", name, "--exact", name=name, seed=seed, limit=limit)
        if code is None:
            stopped.append(name)
            if limit == longest and not os.environ.get("LONGEST"):
                slow.append(name)
            print(f"stopped {time.monotonic() - start:4.0f} s  seed {seed}  {name}", flush=True)
            return
        seconds[name] = time.monotonic() - start
        passed = not code and "1 passed" in text
        instruction = None if passed else re.search(r"unsupported operation: can't call LLVM intrinsic `(?:llvm\.)?([^`]+)`", text)
        print(f"{'ok' if passed else '-' if instruction else 'FAILED':6} {seconds[name]:5.0f} s  seed {seed}  {name}", flush=True)
        if instruction:
            unknown[name] = instruction[1]
            return
        runs[seed] += 1
        if not passed:
            # The test prints a command of its own, for a normal build.
            failed.append(re.sub(r" Again: SEED=.*", "", text) + f"\n{again}")

    with concurrent.futures.ThreadPoolExecutor(os.cpu_count()) as pool:
        for seed in range(first, first + 1000 if minutes else first + 1):
            for name in order:
                pool.submit(test, name, seed)
    if later := sorted(set(names) - begun):
        print(f"\nNo turn this time for {len(later)} of the tests: {', '.join(later)}")
    print(f"Did: {len(seconds) - len(unknown)} of {len(names)} tests, {sum(runs.values())} runs, the longest {max(seconds.values(), default=0):.0f} s"
          + f"; stopped before their end: {', '.join(sorted(stopped))}" * bool(stopped)
          + f"; {len(unknown)} don't work, because Miri doesn't know {', '.join(sorted(set(unknown.values())))}" * bool(unknown))
    if slow:
        failed.append(f"These take more than {longest / 60:.0f} minutes, so nobody knows whether they pass: {', '.join(sorted(slow))}. "
                      "They have to do less in Miri: see small() in tests/util/harness.rs.")
    if not failed and (len(seconds) < 0.8 * count or not runs):
        failed.append("Too few of the tests have a result.")
    if failed:
        sys.exit("\n".join(failed))


main()
