#!/usr/bin/env python3
"""size.py OLD [DIR] - how large the library's code is on several platforms, how much memory it needs, and how long it takes
to build, beside another version of it (a commit, or a folder with a checkout). Writes size.md in DIR (target/performance).

Fails if the code is larger than its limit, or if something needs more memory than before (see README.md). The limits are in `limits`,
and for the first two platforms in bench/size.sh. This needs Linux, rustup with the component llvm-tools and the platforms'
`core` (rustup target add), and the test data and zlib in $BENCH_DATA. `size.py --platforms` prints the platforms.
"""
import concurrent.futures, os, re, statistics, subprocess, sys, time, zlib

import compare
from compare import DATA, ROOT, STREAMS, percent, sh

sys.path.insert(0, f"{ROOT}/bench")
import sizes

MORE_MEMORY = 1.05  # how much more heap and stack is too much
PAGES = 4 * 4096  # What is in use comes in whole pages, so a few more or less say nothing.
CODE = re.compile(r"\.text|\.s?rodata|\.data\.rel\.ro|\.rdata|__text|__const|__literal|CODE|DATA")


def limits():
    """{platform: bytes}"""
    with open(f"{ROOT}/bench/size.sh") as f:
        out = {f"{cpu}-unknown-linux-gnu": int(n) for cpu, n in re.findall(r'"Linux (\w+)"\) limit=(\d+)', f.read())}
    with open(f"{ROOT}/ci/performance/limits") as f:
        for line in f:
            if line.strip() and line[0] != "#":
                platform, n = line.split()[:2]
                out[platform] = int(n)
    return out


def code(source, platform, to):
    """The bytes of machine code and constants in the static library, without what Rust adds for other programs"""
    name = compare.name_of(source)
    env = {**os.environ, "CARGO_TARGET_DIR": to}
    sh(["cargo", "rustc", "-q", "--release", "-p", f"{name}-capi", "--target", platform, "--crate-type", "staticlib"], cwd=source, env=env)
    size = compare.rust_tool("llvm-size")
    if not os.path.exists(size):
        sys.exit("size.py needs LLVM's tools: rustup component add llvm-tools")
    text = sh([size, "-A", "-d", f"{to}/{platform}/release/lib{name}.a"], stdout=subprocess.PIPE).stdout
    total = 0
    for part in re.split(r"\n(?=\S+.*\(ex )", text):  # one object after the other
        if re.match(rf"{name}[-.]", part):
            total += sum(int(n) for section, n in re.findall(r"^(\S+)\s+(\d+)\s+\d+$", part, re.M) if CODE.match(section))
    return total or sys.exit(f"There is no code in the library for {platform}")


def memory(versions, to):
    """{(mode, level): {version: (heap, stack, used)}} for all that the new version has. If the old one hasn't got that, there is None for it."""
    sh(["cc", "-O2", "-rdynamic", f"{ROOT}/bench/memory.c", "-o", f"{to}/memory", "-ldl", "-lpthread"])
    libraries = [compare.link(v, v, source, to, 0) for v, source in versions.items()]
    text = sh([f"{to}/memory", STREAMS, f"{DATA}/corpus/s1/mozilla", *libraries], stdout=subprocess.PIPE).stdout
    found = {v: {} for v in versions}
    for line in text.splitlines():
        version, mode, level, _, heap, stack, used, _ = line.split("\t")
        found[version][mode, int(level)] = int(heap), int(stack), int(used)
    levels = {v: {level for mode, level in found[v] if mode[0] == "c"} for v in versions}
    same = {0: 0} | compare.same_levels(**levels)  # Decompression has level 0 here.
    return {(mode, level): {"new": new, "old": found["old"].get((mode, same.get(level)))} for (mode, level), new in found["new"].items()}


def needs_more(new, old):
    """Whether the new version asks for more memory, or has more in use"""
    (heap, stack, used), (old_heap, old_stack, old_used) = new, old
    more = lambda new, old, few: new > max(old * MORE_MEMORY, old + few)
    return more(heap + stack, old_heap + old_stack, 1000) or more(used + stack, old_used + old_stack, PAGES)


def programs(version, source, to):
    """How much a small program grows that only compresses, only decompresses, or does both"""
    for k in range(4):
        sh(["cc", "-O2", "-static", "-Wl,--gc-sections", "-DNO_CSUM", f"-DPROGRAM={k}", *compare.with_adapter(version, source, to), "-o", f"{to}/{version}-program.{k}"])
    with open(f"{ROOT}/bench/bench.c", "rb") as f:
        return sizes.grown(f"{to}/{version}-program", f.read(), -15)


def run_time(program, stream, size):
    start = time.perf_counter()
    subprocess.run([program, "d", str(size)], input=stream, stdout=subprocess.DEVNULL, check=True)
    return time.perf_counter() - start


def start_times(to):
    """How many microseconds a program that decompresses 1 KB takes longer than one that does nothing"""
    data = b"".join(b"%d " % i for i in range(300))[:1024]
    packer = zlib.compressobj(6, zlib.DEFLATED, -15)
    stream = packer.compress(data) + packer.flush()
    all = [f"{to}/new-program.0", f"{to}/new-program.2", f"{to}/old-program.2"]
    times = [[run_time(p, stream, len(data)) for p in all] for _ in range(300)]
    nothing, new, old = (statistics.median(t) * 1e6 for t in zip(*times))
    return new - nothing, old - nothing


def rows(titles, lines):
    return "\n".join(f"| {' | '.join(map(str, r))} |" for r in [titles, ["---", *["---:"] * (len(titles) - 1)], *lines]) + "\n"


def main():
    if sys.argv[1:] == ["--platforms"]:
        return print(*limits())
    if not 2 <= len(sys.argv) <= 3:
        sys.exit(__doc__)
    compare.check_data()
    to = os.path.abspath(sys.argv[2] if sys.argv[2:] else f"{ROOT}/target/performance")
    os.makedirs(to, exist_ok=True)
    versions = {"new": ROOT, "old": compare.prepare(sys.argv[1])}
    wrong, worse, text = [], [], []

    seconds = {v: compare.build(v, source, to) for v, source in versions.items()}  # one after the other, because it is timed

    allowed = limits()
    with concurrent.futures.ThreadPoolExecutor(2) as pool:
        jobs = {(p, v): pool.submit(code, source, p, compare.target(v, to)) for v, source in versions.items() for p in allowed}
        got = {k: job.result() for k, job in jobs.items()}
    lines = []
    for p, limit in allowed.items():
        new, old = got[p, "new"], got[p, "old"]
        lines.append([p, f"{new:,}", f"{old:,}", percent(new / old - 1), f"{limit:,}"])
        if new > limit:
            wrong.append(f"The code for {p} has {new} bytes, and its limit is {limit}. Make it smaller, or raise the limit and say in the commit what that gains.")
    text.append("### Code and constants, in bytes\n\n" + rows(["", "new", "old", "", "limit"], lines))

    lines = []
    for (mode, level), v in memory(versions, to).items():
        what = {"d": "Decompression", "ds": "Decompression in pieces", "c": f"Level {level}", "cs": f"Level {level} in pieces", "cm": f"Level {level}, 100 messages of 100 bytes"}[mode]
        kb = lambda n: f"{n / 1024:.1f}"
        old = v["old"]
        lines.append([what, *map(kb, v["new"]), *(map(kb, old) if old else [""] * 3)])
        if old and needs_more(v["new"], old):
            worse.append(f"{what}: heap, stack and what is in use take {', '.join(map(kb, v['new']))} KB, and took {', '.join(map(kb, old))} before.")
    text.append("### Memory for a file of 1 MB, in KB\n\n" + rows(["", "heap, new", "stack, new", "in use, new", "heap, old", "stack, old", "in use, old"], lines))

    grown = {v: programs(v, source, to) for v, source in versions.items()}
    start = start_times(to)
    text.append("### Small programs that link it statically\n\n" + rows(["", "new", "old"], [
        ["A program that compresses grows by, in bytes", *(f"{grown[v][0]:,}" for v in versions)],
        ["One that decompresses", *(f"{grown[v][1]:,}" for v in versions)],
        ["One that does both", *(f"{grown[v][2]:,}" for v in versions)],
        ["It decompresses 1 KB and ends, in µs beside a program that does nothing", *(f"{t:.0f}" for t in start)],
        ["The compiler makes the C library in, in seconds", *(f"{seconds[v]:.1f}" for v in versions)],
    ]))

    text = "\n".join(text)
    print(text)
    with open(f"{to}/size.md", "w") as f:
        f.write(text)
    for w in wrong + worse:
        print(w)
    if wrong:
        sys.exit(1)
    compare.end(worse, versions)


if __name__ == "__main__":
    main()
