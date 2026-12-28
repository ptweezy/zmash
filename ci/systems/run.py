#!/usr/bin/env python3
"""The tests on other operating systems and with other compilers: what there is, and what runs it.

run.py --list          each job, the machine that it runs on, and what it does there
run.py --plan          the same for the workflow systems.yml
run.py --packages      builds the packages that the jobs with Windows and macOS need, on Linux. The others build theirs.
run.py JOB             does everything in a job, one after the other. If something fails, it goes on with the next.
run.py --sum FOLDER    a table of what has been tested, from the notes that tested.sh has written

With ONLY=REGEX, only the jobs whose names match, and in the other jobs only what matches. The scripts beside this one can also
be called directly, such as ci/systems/vm.py openbsd-8.0. That is how to repeat what has failed.
"""
import collections, concurrent.futures, json, os, platform, re, shutil, subprocess, sys, time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "ci"))
from nights import left_out  # noqa: E402

NOT_THERE = 75  # the exit code of a script if something can't be downloaded, so that nothing was tested
# Images of Linux distributions: old and new versions, and those where everything is always new. (Two more old ones are among the
# emulators, because of their kernels.)
LINUX = """
    docker.io/library/debian:9 docker.io/library/debian:13 docker.io/library/debian:sid
    docker.io/library/ubuntu:14.04 docker.io/library/ubuntu:26.04 docker.io/library/ubuntu:devel
    docker.io/rockylinux/rockylinux:8 docker.io/library/almalinux:10
    docker.io/library/fedora:latest docker.io/library/fedora:rawhide
    docker.io/opensuse/leap:16.0 docker.io/opensuse/tumbleweed:latest
    docker.io/library/alpine:3.6 docker.io/library/alpine:latest docker.io/library/alpine:edge
    ghcr.io/void-linux/void-glibc:latest ghcr.io/void-linux/void-musl:latest
    docker.io/gentoo/stage3:latest docker.io/gentoo/stage3:musl docker.io/chimeralinux/chimera:latest cgr.dev/chainguard/wolfi-base:latest
    docker.io/library/amazonlinux:2 docker.io/library/amazonlinux:2023 """
LINUX_X86 = "docker.io/library/centos:6 docker.io/library/archlinux:latest docker.io/library/amazonlinux:1 docker.io/opensuse/leap:15.6"
COMPILERS = """
    gcc-4.8 gcc-4.9 gcc-5 gcc-6 gcc-7 gcc-8 gcc-9 gcc-10 gcc-11 gcc-12 gcc-13 gcc-14 gcc-15 gcc-16 gcc-17
    clang-3.5 clang-3.6 clang-3.7 clang-3.9 clang-4.0 clang-5.0 clang-6.0 clang-7 clang-8 clang-9 clang-10 clang-11 clang-12
    clang-13 clang-14 clang-15 clang-16 clang-17 clang-18 clang-19 clang-20 clang-21 clang-22 clang-23 zig """
COMPILERS_X86 = "gcc-4.4 gcc-4.6 gcc-4.7 clang-3.8 tcc pcc"
SIMULATORS = " aarch64-apple-ios-sim aarch64-apple-tvos-sim aarch64-apple-watchos-sim aarch64-apple-visionos-sim"
MSVC = {
    "x64": "x86_64-pc-windows-msvc", "x86": "i686-pc-windows-msvc",
    "arm64": "aarch64-pc-windows-msvc", "arm64ec": "arm64ec-pc-windows-msvc",
}
IMAGES = [json.loads(line) for line in Path(__file__).with_name("images.jsonl").read_text().splitlines()]


def machines(job):
    """The virtual machines of a job"""
    return " ".join(image["name"] for image in IMAGES if image["job"] == job)


# Name of the job: the machine, minutes until it is stopped, how many things it does at the same time, and what each script gets.
# On the fastest machines, a job takes a quarter to a third of these minutes, and on the slowest ones twice as long.
JOBS = {
    "windows-x86_64": ("windows-2025", 70, 1, {
        "windows.sh": "x86_64-pc-windows-msvc i686-pc-windows-msvc x86_64-win7-windows-msvc i686-win7-windows-msvc",
        "msvc.sh": "x64 x86"}),
    "windows-mingw": ("windows-2025", 80, 1, {
        "windows.sh": """
            x86_64-pc-windows-gnu i686-pc-windows-gnu x86_64-pc-windows-gnullvm x86_64-win7-windows-gnu i686-win7-windows-gnu
            x86_64-pc-cygwin"""}),
    "windows-arm64": ("windows-11-arm", 80, 1, {
        "windows.sh": """
            aarch64-pc-windows-msvc arm64ec-pc-windows-msvc aarch64-pc-windows-gnullvm x86_64-pc-windows-msvc i686-pc-windows-msvc""",
        "msvc.sh": "arm64 arm64ec"}),
    "mac-15": ("macos-15", 50, 1, {"apple.sh": "aarch64-apple-darwin" + SIMULATORS}),
    "mac-26": ("macos-26", 60, 1, {"apple.sh": "aarch64-apple-darwin aarch64-apple-ios-macabi x86_64-apple-darwin" + SIMULATORS}),
    "mac-x86_64": ("macos-15-intel", 90, 1, {
        "apple.sh": """
            x86_64-apple-darwin x86_64h-apple-darwin x86_64-apple-ios-macabi x86_64-apple-ios x86_64-apple-tvos
            x86_64-apple-watchos-sim"""}),
    "vm-bsd": ("ubuntu-26.04", 70, 2, {"vm.py": machines("vm-bsd")}),
    "vm-other": ("ubuntu-26.04", 70, 2, {"vm.py": machines("vm-other")}),
    # These are emulated, because GitHub has no machines with KVM for them.
    "vm-arm64": ("ubuntu-26.04", 90, 3, {"vm.py": machines("vm-arm64")}),
    "vm-riscv64": ("ubuntu-26.04", 90, 3, {"vm.py": machines("vm-riscv64")}),
    "vm-powerpc64": ("ubuntu-26.04", 110, 2, {"vm.py": machines("vm-powerpc64")}),
    "linux-x86_64": ("ubuntu-26.04", 60, 4, {"container.sh": LINUX + LINUX_X86}),
    "linux-arm64": ("ubuntu-26.04-arm", 50, 4, {"container.sh": LINUX}),
    "compilers-x86_64": ("ubuntu-26.04", 60, 4, {"compilers.sh": COMPILERS + COMPILERS_X86}),
    "compilers-arm64": ("ubuntu-26.04-arm", 50, 4, {"compilers.sh": COMPILERS}),
}


def chosen():
    """{job: [(script, what it gets), ...]}"""
    only = re.compile(os.environ.get("ONLY", ""))
    platforms = {image["name"]: image["targets"] + image.get("packages", []) for image in IMAGES}
    jobs = {}
    for name, (_, _, _, scripts) in JOBS.items():
        for script, things in scripts.items():
            for thing in things.split():
                if any(map(only.search, [name, thing, *platforms.get(thing, [])])) and not left_out(name, thing):
                    jobs.setdefault(name, []).append((script, thing))
    return jobs


def plan():
    jobs = [{"name": name, "machine": JOBS[name][0], "minutes": JOBS[name][1]} for name in chosen()]
    print("jobs=" + json.dumps(jobs))


def packages():
    needed = {MSVC.get(thing, thing) for things in chosen().values() for script, thing in things if script in ("windows.sh", "msvc.sh", "apple.sh")}

    def build(target):
        return target, subprocess.run(["ci/package.sh", target], cwd=ROOT, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)

    failed = []
    with concurrent.futures.ThreadPoolExecutor(os.cpu_count()) as pool:
        for target, done in pool.map(build, sorted(needed)):
            print(f"{'ok    ' if done.returncode == 0 else 'FAILED'} {target}", flush=True)
            if done.returncode:
                print(done.stdout)
                failed.append(target)
    if failed:
        sys.exit("To repeat what has failed:\n" + "\n".join(f"    ci/package.sh {target}" for target in failed))


def notes(folder):
    """All lines that tested.sh has written"""
    for path in sorted(Path(folder).rglob("*.jsonl")):
        yield from map(json.loads, path.read_text("utf-8").splitlines())


def summary(text):
    print(text)
    if path := os.environ.get("GITHUB_STEP_SUMMARY"):
        with open(path, "a", encoding="utf-8") as f:
            f.write(text + "\n")


def table(all_notes):
    """How many platforms passed what, and one line for each platform and place"""
    rows, in_rust, others, missing = collections.defaultdict(list), set(), set(), []
    for n in all_notes:
        if n["how"] == "untested":
            missing.append(f"**Not tested:** `{n['target']}`, {n['what']}: {n['where']}\n")
            continue
        whats = rows[n["target"], n["how"], n["where"]]
        if n["what"] not in whats:
            whats.append(n["what"])
        (in_rust if " tests" in n["what"] else others).add(n["target"])
    lines = [f"The tests in Rust have passed for {len(in_rust)} platforms, and only others for {len(others - in_rust)} more.\n", *missing]
    lines += ["| Platform | Passed | On |", "|---|---|---|"]
    for (target, how, where), whats in sorted(rows.items()):
        lines.append(f"| `{target}` | {', '.join(sorted(whats, key=len))} | {'emulated: ' * (how == 'emulated')}{where.strip()} |")
    return "\n".join(lines) if rows or missing else "Nothing has passed."


def run(name):
    _, minutes, at_once, _ = JOBS[name]
    # A container or virtual machine that hangs is stopped before GitHub stops the whole job. So the log shows how far it got.
    end = time.time() + 60 * (minutes - 10)

    def one(script, thing):
        # On Windows, this has to be Git's bash and not the one of its Linux subsystem.
        command = [sys.executable, "-u"] if script.endswith(".py") else [shutil.which("bash")]
        start = time.time()
        env = {"VM_MINUTES": str(max(1, round((end - start) / 60)))} | os.environ
        # What runs alone shows its output at once.
        output = {} if at_once == 1 else {"stdout": subprocess.PIPE, "stderr": subprocess.STDOUT}
        p = subprocess.run([*command, f"ci/systems/{script}", thing], cwd=ROOT, env=env, **output)
        return p.returncode, time.time() - start, p.stdout

    todo, rows, codes = chosen().get(name, []), [], []
    with concurrent.futures.ThreadPoolExecutor(at_once) as pool:
        for (script, thing), (code, seconds, output) in zip(todo, pool.map(one, *zip(*todo))):
            if output:
                print(f"::group::{script} {thing}", flush=True)
                sys.stdout.buffer.write(output)
                print("::endgroup::")
            result = {0: "ok", NOT_THERE: "**not tested**"}.get(code, "**failed**")
            print(f"######## {script} {thing}: {result.strip('*')} after {seconds:.0f} s, with exit code {code}", flush=True)
            rows.append(f"| `{script} {thing}` | {result} | {seconds:.0f} s |")
            if code == NOT_THERE:
                print(f"::warning::{script} {thing} wasn't tested, because something could not be downloaded.")
            codes.append(code)
    summary(f"### {name}\n\n" + "\n".join(["| | | |", "|---|---|---|", *rows]) + "\n")
    if name.startswith("compilers") and 0 in codes:
        what = f"the header with {codes.count(0)} kinds and versions of compilers"
        subprocess.run([ROOT / "ci/tested.sh", f"{platform.machine()}-unknown-linux-gnu", "native", what], check=True)
    summary(table(notes(ROOT / "target/tested")) + "\n")
    # What can't be downloaded is somebody else's mistake, and the table says it. But if nothing at all has passed, the job fails.
    failed = [f"    ci/systems/{script} {thing}" for (script, thing), code in zip(todo, codes) if code and (code != NOT_THERE or 0 not in codes)]
    if failed:
        summary("\n".join(["To repeat what has failed:", "", *failed]))
        sys.exit(1)


def main():
    args = sys.argv[1:]
    if args == ["--plan"]:
        plan()
    elif args == ["--packages"]:
        packages()
    elif args == ["--list"]:
        for name, things in chosen().items():
            print(f"{name} ({JOBS[name][0]}):", *(f"    {script} {thing}" for script, thing in things), sep="\n")
    elif len(args) == 2 and args[0] == "--sum":
        summary("### What was tested\n\n" + table(notes(args[1])))
    elif len(args) == 1 and args[0] in JOBS:
        run(args[0])
    else:
        sys.exit(__doc__)


main()
