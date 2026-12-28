#!/usr/bin/env python3
"""compare.py [OPTION...] OLD - times this checkout beside another version of the library, and fails if it has become slower
or its output larger.

OLD is a commit, or a folder with another checkout. The test data and zlib have to be in $BENCH_DATA (~/bench-data), where
`bench/setup.sh ~/bench-data zlib` puts them. README.md in this folder says how it works, and what it can and can't see.

  -c REGEX  only what has such a name, for example 'd-|c1-64' (decompression, and level 1 with 64 bytes), or k- for checksums
  -t SEC    how long the first look may take. What seems slower is measured again after that. Default: 5 seconds for each
            case, and at most 240
  -n        measure, even if the machine code is the same
  -o DIR    for the table (compare.md) and all numbers. Default: target/performance
"""
import argparse, atexit, collections, concurrent.futures, functools, glob, hashlib, itertools, math, os, platform, random, re, shlex, shutil, statistics, subprocess, sys, tempfile, time

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
DATA = os.path.expanduser(os.environ.get("BENCH_DATA", "~/bench-data"))
MAC = sys.platform == "darwin"
SO = "dylib" if MAC else "so"
STREAMS = f"{DATA}/libraries/out/{'clang' if MAC else 'gcc'}/zlib.{SO}:6"  # who has compressed what gets decompressed

# How many processes time each case, if there is time for them, and at least. README.md says how these numbers were found.
FIRST_LOOK, SECOND_LOOK, LEAST = range(1, 9), range(9, 21), 4
# How much more time is too much, for all files of a case together and for one of them, in the first look and in the second.
SEEMS_SLOWER, SLOWER = (0.02, 0.05), (0.03, 0.06)
SURE = 3  # In the second look, it also has to be so many times its standard error.
MOMENT = 0.4  # ns for each message: less than that is about one cycle, and never too much.
SAME_SIZE = 0.001  # so much more output still counts as the same size, like in bench/results.py
# For ci/referee.py, the same limits also say what is faster, and so much more or less time counts if it is the average of so many cases.
# Otherwise, one gain could hide a small loss everywhere else.
TOGETHER, MANY = 0.01, 20
MEANT = "This push sets a new reference (ci/performance/since), so what is worse than before doesn't fail here."

# Added to the C library of a copy, so that a CPU with AVX-512 can also run the code for those without. It has to be possible
# to turn off what cpu.rs calls AVX512.
LIMITED = """
#[used]
#[cfg_attr(target_os = "linux", unsafe(link_section = ".init_array"))]
static LIMIT: extern "C" fn() = limit;
extern "C" fn limit() {
    NAME_rs::internals::limit_cpu_features(!(MASK))
}
"""


def sh(command, **more):
    try:
        return subprocess.run(command, check=True, text=True, **more)
    except subprocess.CalledProcessError as e:
        sys.exit(f"This has failed with exit code {e.returncode}, in {more.get('cwd', os.getcwd())}: {shlex.join(command)}")


# ---- What is measured


class Run:
    """One call of bench: options, files, and what to call the case that comes out of it"""

    def __init__(self, name, options, files, title, code=""):
        self.name, self.options, self.files, self.title, self.code = name + code, options, files, title, code


def corpus(pattern):
    return sorted(glob.glob(f"{DATA}/corpus/{pattern}"))


def check_data():
    if not corpus("s1/mozilla") or not os.path.exists(STREAMS.rpartition(":")[0]):
        sys.exit(f"The test data or zlib is missing. This gets them: bench/setup.sh {DATA} zlib")


def data_for(size, speed):
    """(bytes of each file, files) for a level that does `speed` MB/s. If it is so slow that a round with both versions takes
    longer than a tenth of a second, it gets less of each file, and if a piece of `size` bytes is still too much, fewer files.
    Otherwise, a process would only have the time for one round, and on a machine that is shared with others, one says little."""
    files, enough = corpus("s1/*"), 0.05e6 * speed
    bytes = max(1, min(262144 // size, 256, int(enough / max(1, len(files)) / size))) * size
    n = min(len(files), max(3, int(enough / bytes)))
    return bytes, [files[i * len(files) // n] for i in range(n)]


def own_runs(files, levels, to, code=""):
    """The same for files that somebody has named. It takes 1 MB from the middle of each for decompression, and 256 KB for the levels. The
    copies are called own1, own2 and so on, because the table gets published, and the names of the files can be private."""
    cut = {}
    for size in 1 << 20, 1 << 18:
        os.makedirs(f"{to}/own/{size}", exist_ok=True)
        cut[size] = [f"{to}/own/{size}/own{i}" for i in range(1, len(files) + 1)]
        for path, copy in zip(files, cut[size]):
            with open(path, "rb") as f, open(copy, "wb") as out:
                f.seek(max(0, os.path.getsize(path) - size) // 2)
                out.write(f.read(size))
    yield Run("d-own", f"-m d -S {STREAMS}", cut[1 << 20], "Decompression, own files", code)
    if all(os.path.getsize(path) >= 65280 for path in files):  # as in BAM files, and in FASTQ files from bgzip
        yield Run("d-own-65280", f"-m d -s 65280 -S {STREAMS}", cut[1 << 20], "Decompression, own files in blocks of 64 KB", code)
    for level, (old, _) in levels.items():
        yield Run(f"c{level}-own", f"-m c -L new={level} -L old={old}", cut[1 << 18], f"Level {level}, own files", code)


def runs(levels, modes, code=""):
    """For what both versions have, see levels_and_modes. code: "" for the code that this CPU gets, or "-avx2" """
    for size, text in {64: "64 bytes", 1024: "1 KB", 16384: "16 KB"}.items():
        yield Run(f"d-{size}", f"-m d -s {size} -B {min(65536, 256 * size)} -S {STREAMS}", corpus("s1/*"), f"Decompression, {text}", code)
    yield Run("d-1m", f"-m d -S {STREAMS}", corpus("s1/*"), "Decompression, 1 MB", code)
    yield Run("dn-1024", f"-m d -n -s 1024 -B 262144 -S {STREAMS}", corpus("s1/*"), "Decompression, 1 KB, with a new decompressor each time", code)
    yield Run("d-kinds", f"-m d -S {STREAMS}", corpus("g1/*"), "Decompression, 1 MB of other kinds of data", code)
    if "ds" in modes:
        for size, text in {65536: "64 KB", 4096: "4 KB"}.items():
            yield Run(f"ds-{size}", f"-m ds -k {size},{size} -S {STREAMS}", corpus("s1/*"), f"Decompression in pieces of {text}", code)
    for size, text in {64: "64 bytes", 256: "256 bytes", 4096: "4 KB", 0: "1 MB"}.items():
        yield Run(f"k-{size}", f"-m k -s {size} -B 262144", corpus("s1/mozilla"), text, code)  # two cases, see read()
    for level, (old, speed) in levels.items():
        for size, text in {64: "64 bytes", 1024: "1 KB", 262144: "256 KB"}.items():
            bytes, files = data_for(size, speed)
            options = f"-m c -L new={level} -L old={old} -s {size} -B {bytes}"
            yield Run(f"c{level}-{size}", options, files, f"Level {level}, {text}", code)
        if level % 5 != 1:
            continue  # Two levels are enough for the rest: most of the work is done by the same code as above.
        bytes, files = data_for(1024, speed)
        options = f"-m c -n -L new={level} -L old={old} -s 1024 -B {bytes}"
        yield Run(f"cn{level}-1024", options, files, f"Level {level}, 1 KB, with a new compressor each time", code)
        if "cs" in modes:
            options = f"-m cs -k 65536,65536 -L new={level} -L old={old}"
            yield Run(f"cs{level}-65536", options, data_for(1 << 20, speed)[1], f"Level {level} in pieces of 64 KB", code)


File = collections.namedtuple("File", "longer bytes best sizes")  # best and sizes: {version: ns, or compressed bytes}


def read(run, path):
    """{case: {file: File}} from what bench has printed. `longer` is the logarithm of how many times as long the new version
    takes. Both had their turns right after each other, so the CPU's clock and other programs mostly affect both or neither."""
    lines = collections.defaultdict(lambda: collections.defaultdict(dict))
    with open(path) as f:
        for line in f:
            _, _, _, version, level, _, file, _, _, bytes, packed, best, _, _, *times = line.rstrip("\n").split("\t")
            case = f"{('CRC-32', 'Adler-32')[int(level)]}, {run.title}" if run.name[0] == "k" else run.title
            case += ", with AVX2" if run.code else ""
            if best == "FAILED":
                sys.exit(f"{version}: wrong output in {case}, {file}. bench has said more about it above.")
            lines[case][file][version] = [float(t) for t in times[0].split(",")], float(best), int(packed), int(bytes)
    out = collections.defaultdict(dict)
    for case, files in lines.items():
        for file, v in files.items():
            longer = statistics.median(math.log(new / old) for new, old in zip(v["new"][0], v["old"][0]))
            out[case][file] = File(longer, v["new"][3], {k: v[k][1] for k in v}, {k: v[k][2] for k in v})
    return out


# ---- Building


@functools.cache
def outside():
    """A folder for the sources of other versions. Cargo takes settings from .cargo/config.toml in all folders above, so inside
    of this checkout, they would also get those of this version."""
    folder = tempfile.mkdtemp(prefix="versions-")
    atexit.register(shutil.rmtree, folder, ignore_errors=True)
    return folder


def prepare(old):
    """A folder with the other version"""
    if os.path.isdir(old):
        return os.path.abspath(old)
    git = lambda *args: subprocess.run(["git", *args], cwd=ROOT, stderr=subprocess.DEVNULL).returncode == 0
    # After a forced push, the version before it isn't part of any branch, but it can still be fetched.
    if not git("cat-file", "-e", f"{old}^{{commit}}") and not git("fetch", "-q", "origin", old):
        sys.exit(f"There is no folder and no version {old}.")
    folder = f"{outside()}/old"
    os.makedirs(folder)
    archive = sh(["git", "archive", "--format=tar", f"{old}^{{commit}}"], cwd=ROOT, stdout=subprocess.PIPE, encoding="latin-1").stdout
    sh(["tar", "-x", "-C", folder], input=archive, encoding="latin-1")
    return folder


def reference(source):
    """The commit that the nights compare a version with"""
    with open(f"{source}/ci/performance/since") as f:
        return next(line.split()[0] for line in f if line.strip() and line[0] != "#")


def on_purpose(versions):
    """Whether this is the run for a push that writes another commit into `since`. This says that what is worse has to be like that."""
    if os.environ.get("GITHUB_EVENT_NAME") != "push" or os.environ.get("GITHUB_REF_TYPE") == "tag":
        return False
    try:
        return reference(versions["new"]) != reference(versions["old"])
    except FileNotFoundError:  # The old version has no such file.
        return False


def end(worse, versions):
    """Ends the program: it fails if something is worse than before, unless that is on purpose."""
    if worse and on_purpose(versions):
        print(f"::notice::{MEANT}")
        sys.exit(0)
    sys.exit(bool(worse))


def short(old):
    """What the tables call the other version"""
    return os.path.basename(os.path.abspath(old)) if os.path.isdir(old) else old[:12] if re.fullmatch("[0-9a-f]{40}", old) else old


def name_of(source):
    """The library's name in a version of it"""
    with open(f"{source}/capi/Cargo.toml") as f:
        return re.search(r'^\[lib\]\nname = "(\w+)"', f.read(), re.M)[1]


@functools.cache
def adapter(source):
    """What the C compiler gets for a version so that bench can call it. What an adapter does takes time, too, so all versions
    get the one of this checkout. Where that knows more than an old version can do, it has its own one."""
    for folder in ROOT, source:
        files = ["-include", f"{ROOT}/bench/library.h", f"-I{source}/capi/include", f"{folder}/bench/adapters/ad_{name_of(source)}.c"]
        if subprocess.run(["cc", "-Werror", "-fsyntax-only", *files], stderr=subprocess.DEVNULL).returncode == 0:
            break
    return files


def target(version, to):
    """Cargo's folder for a version. It gets deleted each time, so its name is one that nobody else would use."""
    return f"{to}/build.{version}"


def static_library(version, source, to):
    return f"{target(version, to)}/release/lib{name_of(source)}.a"


def with_adapter(version, source, to):
    """What the C compiler gets to make something of a version"""
    return [*adapter(source), static_library(version, source, to)]


@functools.cache
def rust_tool(path):
    """Where a program is that comes with Rust, such as LLVM's linker"""
    rustc = lambda *args: sh(["rustc", *args], stdout=subprocess.PIPE).stdout.strip()
    host = re.search(r"^host: (.*)", rustc("-vV"), re.M)[1]
    return f"{rustc('--print', 'sysroot')}/lib/rustlib/{host}/bin/{path}"


def build(version, source, to):
    """Makes the C library as everybody gets it, and returns how long that took."""
    # Cargo only looks at the times of the files. If these are old, it would take what it has built from another version.
    shutil.rmtree(target(version, to), ignore_errors=True)
    start = time.monotonic()
    # In its own folder, so that it gets its own settings (.cargo/config.toml)
    sh(["cargo", "build", "-q", "--release", "-p", f"{name_of(source)}-capi"], cwd=source, env={**os.environ, "CARGO_TARGET_DIR": target(version, to)})
    return time.monotonic() - start


def build_without_avx512(version, source, to):
    """Makes a copy of a version that uses AVX2 on CPUs with AVX-512, too, and builds it as VERSION-avx2"""
    copy = f"{outside()}/{version}-avx2"
    shutil.copytree(source, copy, ignore=lambda folder, names: [n for n in names if n in (".git", "target", "fuzz") or f"{folder}/{n}" == to])
    with open(f"{copy}/src/cpu.rs") as f:
        mask = re.search(r"AVX512: u32 = (.*);", f.read())
    if not mask:
        sys.exit(f"compare.py can't turn off AVX-512 any more: there is no AVX512 in src/cpu.rs of the {version} version.")
    with open(f"{copy}/capi/src/lib.rs", "a") as f:
        f.write(LIMITED.replace("MASK", mask[1]).replace("NAME", name_of(source)))
    build(f"{version}-avx2", copy, to)


def link(name, version, source, to, order):
    """Makes to/VERSION.ORDER.so, the library for bench, which calls it NAME. ORDER is a number for a random order of its
    functions, or 0 for the usual one."""
    file = f"{to}/{version}.{order}.{SO}"
    if MAC:
        flags = ["-dynamiclib", "-Wl,-exported_symbol,_library_get", "-Wl,-dead_strip"]
        if order:  # Apple's linker wants a list.
            symbols = subprocess.run(["nm", static_library(version, source, to)], stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True).stdout
            functions = sorted(set(re.findall(r" [tT] (\S+)$", symbols, re.M)))
            random.Random(order).shuffle(functions)
            with open(f"{file}.order", "w") as f:
                f.write("\n".join(functions))
            flags.append(f"-Wl,-order_file,{file}.order")
    else:
        flags = ["-shared", "-Wl,-Bsymbolic", "-Wl,--exclude-libs,ALL", "-Wl,--gc-sections"]
        flags += ["-fuse-ld=lld", f"-B{rust_tool('gcc-ld')}", *[f"-Wl,--shuffle-sections=.text.*={order}"] * (order > 0)]
    sh(["cc", "-O2", "-fPIC", "-fvisibility=hidden", f'-DRNAME="{name}"', *flags, *with_adapter(version, source, to), "-o", file])
    return file


def code_of(version, source, to):
    """A checksum of the machine code and its constants"""
    file = link("code", version, source, to, 0)
    if MAC:
        code = b"".join(subprocess.run(["otool", "-X", *which, file], check=True, stdout=subprocess.PIPE).stdout for which in (["-t"], ["-s", "__TEXT", "__const"]))
    else:
        sh(["objcopy", "-O", "binary", "--only-section=.text", "--only-section=.rodata", file, f"{to}/code"])
        with open(f"{to}/code", "rb") as f:
            code = f.read()
    return hashlib.sha256(code).hexdigest()


# ---- Measuring


def bench(run, seconds, number, to):
    """One process that times both versions with all files of a run. The number says in which order their functions are."""
    versions = ["new", "old"] if number % 2 else ["old", "new"]  # Who comes first also gets the first memory.
    libraries = ",".join(f"{to}/{v}{run.code}.{number}.{SO}" for v in versions)
    out = f"{to}/raw/{run.name}.{number}.tsv"
    pin = [] if MAC or not seconds else ["taskset", "-c", os.environ.get("CPU", "2")]  # Without a time, only the sizes count, on any core.
    with open(out, "w") as f:
        sh([*pin, f"{to}/bench", "-a", "-r", "100", "-T", f"{seconds:.2f}", *run.options.split(), "-R", libraries, "--", *run.files], stdout=f)
    return read(run, out)


class Time:
    """How much more time the new version takes, from the logarithms of what each process has found out: 0.03 for 3%"""

    def __init__(self, values):
        # The mean of the middle half. A process or two are often far off, and say nothing about the code.
        values = sorted(values)
        cut = len(values) // 4
        self.more = math.exp(statistics.mean(values[cut : len(values) - cut])) - 1
        self.error = statistics.stdev(values) / math.sqrt(len(values))


class Result:
    """What all processes have found out about a case"""

    def __init__(self, run):
        self.run, self.processes = run, []  # {file: File} of each

    def time(self):
        return Time(statistics.mean(f.longer for f in p.values()) for p in self.processes)

    def files(self):
        return {file: Time(p[file].longer for p in self.processes) for file in self.processes[0]}

    def moment(self, time):
        """How many ns more the new version takes for each message. Without end for whole files."""
        size, files = re.search(r"-s ([1-9]\d*)", self.run.options), self.processes[0].values()
        return time.more * sum(f.best["old"] for f in files) / sum(f.bytes for f in files) * int(size[1]) if size else math.copysign(math.inf, time.more)

    def slower(self, limits, sure=0, sign=1):
        """What takes too much time: [(text, Time, limit)], with everything together, or if that is fine, with single files. With the sign -1,
        what takes so much less"""
        too_much = lambda time, limit: sign * time.more > max(limit, sure * time.error) and sign * self.moment(time) > MOMENT
        if too_much(time := self.time(), limits[0]):
            return [("", time, limits[0])]
        return [(f", {file}", time, limits[1]) for file, time in self.files().items() if too_much(time, limits[1])]

    def faster(self, limits, sure=0):
        return self.slower(limits, sure, -1)

    def speed(self, version):
        """In MB/s"""
        files = self.processes[0]
        return sum(f.bytes for f in files.values()) / sum(statistics.median(p[file].best[version] for p in self.processes) for file in files) * 1000

    def size(self):
        """How much larger the new version's output is, or None if this isn't about compression"""
        total = lambda version: sum(f.sizes[version] for f in self.processes[0].values())
        return total("new") / total("old") - 1 if self.run.name[0] == "c" else None


def measure(todo, versions, numbers, seconds, to):
    """{case: Result}. Each number stands for a pass, in which every run gets a process. Where the functions lie in memory can
    make code a few percent faster or slower, and almost every change moves some, so they have another order in each pass."""
    with concurrent.futures.ThreadPoolExecutor() as pool:
        for code in {run.code for run in todo}:
            list(pool.map(lambda job: link(job[0], job[0] + code, versions[job[0]], to, job[1]), itertools.product(versions, numbers)))
    results, spent, each = {}, collections.Counter(), seconds / len(todo)
    for done, number in enumerate(numbers):
        for run in todo:
            if done >= LEAST and spent[run] > each:
                continue  # Slow levels get fewer processes.
            start = time.monotonic()
            for case, files in bench(run, each / len(numbers), number, to).items():
                results.setdefault(case, Result(run)).processes.append(files)
            spent[run] += time.monotonic() - start
    processes = sorted(len(r.processes) for r in results.values())
    print(f"{len(todo)} runs with {processes[0]} to {processes[-1]} processes took {sum(spent.values()):.0f} seconds.", flush=True)
    return results


# ---- The table


def percent(x):
    return f"{x * 100:+.1f}%"


def mb(x):
    return f"{x:,.0f}" if x >= 100 else f"{x:.3g}"


def verdict(result, slower, faster):
    size = result.size() or 0
    said = ["**slower**" if slower else "**faster**" if faster else "faster" if result.time().more < -SEEMS_SLOWER[0] else ""]
    said += ["**compresses worse**" if size > SAME_SIZE else "compresses better" if size < -SAME_SIZE else ""]
    return ", ".join(filter(None, said))


def table(results, slower, faster):
    lines = ["| | old, MB/s | new, MB/s | time | ± | worst file | output | |", "|---|---:|---:|---:|---:|---:|---:|---|"]
    for case, r in results.items():
        time, files = r.time(), r.files()
        worst = max(files, key=lambda file: files[file].more)
        cells = [case, mb(r.speed("old")), mb(r.speed("new")), percent(time.more), f"{time.error * 200:.1f}%"]
        cells += [f"{percent(files[worst].more)} {worst}" if len(files) > 1 else "", percent(r.size()) if r.size() else "", verdict(r, slower.get(case), faster.get(case))]
        lines.append(f"| {' | '.join(cells)} |")
    return "\n".join(lines) + "\n"


def cpu():
    """What the CPU is called, and whether the library uses AVX-512 on it"""
    if MAC:
        return sh(["sysctl", "-n", "machdep.cpu.brand_string"], stdout=subprocess.PIPE).stdout.strip(), False
    text = sh(["lscpu"], stdout=subprocess.PIPE, env={**os.environ, "LC_ALL": "C"}).stdout
    return re.search(r"^Model name: *(.*)", text, re.M)[1], "avx512_vbmi2" in text


MODES = {"d": "decompression", "ds": "decompression in pieces", "c": "compression", "cs": "compression in pieces", "k": "checksums"}


def same_levels(new, old):
    """{level of the new version: the level of the old one that belongs to it}. If a version has a level 9, its last one is the one with
    the smallest output. So these two belong together, whatever their numbers are."""
    new, old = ({"smallest" if n == max(levels) >= 9 else n: n for n in levels} for levels in (new, old))
    return {n: old[kind] for kind, n in new.items() if kind in old}


def levels_and_modes(versions, to):
    """Builds the program bench, and asks what both versions have: {level: (what it is in the old one, about how many MB/s)}, [mode],
    and a sentence about what only one of them has"""
    sh(["cc", "-std=gnu11", "-O2", f"{ROOT}/bench/bench.c", "-o", f"{to}/bench", "-ldl"])
    ask = lambda *args: sh([f"{to}/bench", *args], stdout=subprocess.PIPE).stdout.rstrip("\n").split("\t")
    all_levels, modes = {}, {}
    for v, source in versions.items():
        line = ask("-i", "-R", link(v, v, source, to, 0))
        all_levels[v], modes[v] = [int(x) for x in line[2].split(",")], line[4].split()
    same = same_levels(**all_levels)
    both = {"new": same, "old": same.values()}
    note = only_one({v: [f"level {x}" for x in all_levels[v] if x not in both[v]] + [MODES[x] for x in modes[v]] for v in versions})
    levels = {}
    for level, old in same.items():
        line = ask("-r", "1", "-L", f"new={level}", "-s", "4096", "-B", "65536", "-R", f"{to}/new.0.{SO}", "--", *corpus("s1/mozilla"))
        levels[level] = old, 1 if line[11] == "FAILED" else int(line[9]) / float(line[11]) * 1000
        if level != old:
            note += f"Level {level} is compared with level {old} of the old version. Both are the ones with the smallest output.\n"
    return levels, [x for x in MODES if x in modes["new"] and x in modes["old"]], note


def only_one(has):
    """What the table says about things that only one of two versions has"""
    out = ""
    for v, other in ("new", "old"), ("old", "new"):
        if alone := [x for x in has[v] if x not in has[other]]:
            out += f"Only the {v} version has {', '.join(alone)}, so that isn't compared.\n"
    return out


def build_both(versions, to):
    with concurrent.futures.ThreadPoolExecutor() as pool:
        list(pool.map(lambda v: build(v, versions[v], to), versions))


def compare(options, versions, to, both=False, own=()):
    """Returns the table, what is worse than before, and what is better: lists of (name of the run, text). ci/referee.py wants to know
    `both`, so it also gets measured again what seems faster: the best of many cases always does. `own` are more files."""
    os.makedirs(f"{to}/raw", exist_ok=True)
    for path in glob.glob(f"{to}/raw/*.tsv"):
        os.remove(path)
    build_both(versions, to)
    if not options.anyway and len({code_of(v, source, to) for v, source in versions.items()}) == 1:
        return "The machine code is the same as in the old version, so there is nothing to measure.\n", [], []
    levels, modes, note = levels_and_modes(versions, to)
    todo = []
    for code in ["", "-avx2"] if cpu()[1] else [""]:  # Most computers have no AVX-512, so what they get is timed, too.
        todo += [r for r in [*runs(levels, modes, code), *(own_runs(own, levels, to, code) if own else ())] if re.search(options.cases, r.name)]
    if not todo:
        sys.exit(f"Nothing has a name like {options.cases}.")
    if any(r.code for r in todo):
        with concurrent.futures.ThreadPoolExecutor() as pool:
            list(pool.map(lambda v: build_without_avx512(v, versions[v], to), versions))
    seconds = options.seconds or min(240, 5 * len(todo))
    results = measure(todo, versions, FIRST_LOOK, seconds, to)
    seems = {case: r.run for case, r in results.items() if r.slower(SEEMS_SLOWER) or both and r.faster(SEEMS_SLOWER)}
    slower, faster = {}, {}
    if seems:
        print("Once more:", "; ".join(seems), flush=True)
        todo = [r for r in todo if r in seems.values()]
        again = measure(todo, versions, SECOND_LOOK, min(seconds / 2, 30 * len(todo)), to)
        results.update((case, again[case]) for case in seems)
        slower = {case: said for case in seems if (said := results[case].slower(SLOWER, SURE))}
        faster = {case: said for case in seems if both and (said := results[case].faster(SLOWER, SURE))}

    wrong, better = [], []
    # Smaller output in one case only counts if it isn't paid for in others.
    smaller = sum(r.size() or 0 for r in results.values()) < 0
    for case, r in results.items():
        for file, time, limit in slower.get(case, []):
            wrong.append((r.run.name, f"{case}{file}: takes {time.more:.1%} more time, and the limit is {limit:.0%}."))
        if (r.size() or 0) > SAME_SIZE:
            wrong.append((r.run.name, f"{case}: the output is {r.size():.1%} larger, and the limit is {SAME_SIZE:.1%}."))
        better += [(r.run.name, f"{case}{file}: takes {-time.more:.1%} less time.") for file, time, _ in faster.get(case, [])]
        if (r.size() or 0) < -SAME_SIZE and smaller:
            better.append((r.run.name, f"{case}: the output is {-r.size():.1%} smaller."))
    if both and len(results) >= MANY:
        more = math.exp(statistics.mean(math.log(1 + r.time().more) for r in results.values())) - 1
        note += f"On average, all {len(results)} cases take {percent(more)} time.\n"
        if abs(more) > TOGETHER:
            (wrong if more > 0 else better).append(("", f"All {len(results)} cases: take {abs(more):.1%} {'more' if more > 0 else 'less'} time on average."))
    return f"Time is how much longer the new version takes, so less is better.\n{note}\n" + table(results, slower, faster), wrong, better


def main():
    p = argparse.ArgumentParser(usage=__doc__)
    p.add_argument("old")
    p.add_argument("-c", dest="cases", default="")
    p.add_argument("-t", dest="seconds", type=float)
    p.add_argument("-n", dest="anyway", action="store_true")
    p.add_argument("-o", dest="to", default=f"{ROOT}/target/performance")
    options = p.parse_args()
    check_data()
    to = os.path.abspath(options.to)
    versions = {"new": ROOT, "old": prepare(options.old)}
    text, wrong, _ = compare(options, versions, to)
    text = f"### Speed beside {short(options.old)}, on {cpu()[0]} ({platform.system()})\n\n{text}"
    if wrong:
        names = "|".join(dict.fromkeys(name for name, _ in wrong))
        text += "\n".join(["\nThis version is worse than the old one:\n", *(f"- {what}" for _, what in wrong), ""])
        text += f"""
To measure it on your own computer:

    bench/setup.sh ~/bench-data zlib
    ci/performance/compare.py -c '{names}' {options.old}

{MEANT if on_purpose(versions) else "If it has to be like that, ci/performance/README.md says what to do."}
"""
    print(text)
    with open(f"{to}/compare.md", "w") as f:
        f.write(text)
    end(wrong, versions)


if __name__ == "__main__":
    main()
