#!/usr/bin/env python3
"""run.py [OPTION...] MACHINE[@HOST] [TEST...] - times zmash beside the best other libraries, test by test.

MACHINE is a name for the computer, such as zen5. Its baseline (run_baseline.sh) says which ones are the best, separately
for each test: the three fastest decoders, and any other one that is the fastest for some file; and all compressors and
levels that no other one beats on both speed and size, for all files together or for some file. libdeflate, ISA-L and zlib
always take part. TEST can be a pattern such as 'd-*'. Default: all tests.

The tests are cut into parts of about a minute. With BENCH_LOCK (see README.md), each part waits there for its turn, so
that other work gets in between. The results go to DIR/MACHINE/TEST.PART.tsv, and a part that has its file already is
skipped: the same command goes on where an interrupted one stopped. results.py makes a page of them.

  -o DIR   for the results. Default: $BENCH_DATA/results/COMMIT, with the last commit that changed the library
  -b DIR   the baseline, with a folder for each machine. Default: $BENCH_DATA/results
  -f       run parts again that have a result
  -q       for a quick look: only a third of the time for each test, with -qq a ninth, and so on
  -k       keep what the last run on this machine has built, because nothing has changed since then
  -j N     have N jobs in the queue at the same time instead of one. That is faster where many others wait, too
  -l       only show the parts, and who takes part

BENCH_DATA is the folder that setup.sh has made, by default ~/bench-data. With a HOST, everything happens there, in a copy
of this checkout. That needs the same folder there, and BENCH_JOB and BENCH_JOB_DIR (see README.md).

The names say what is measured: c and d are compression and decompression, cs and ds the same in pieces, k is checksums.
Behind that come the sizes or kinds of the inputs. In "new", every call gets a new context, which is part of the time, and
in "plain", x86 CPUs pretend to have nothing newer than SSE2. That only works on some of them, and needs libraries built
for all CPUs (build_libraries.sh with gcc and clang). "sizes" and "memory" are about the libraries themselves (sizes.py, memory.c).
"""
import csv, fnmatch, getopt, glob, os, re, shlex, shutil, subprocess, sys
from collections import defaultdict
from concurrent.futures import ThreadPoolExecutor

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DATA = re.sub(f"^{re.escape(os.path.expanduser('~'))}(?=/)", "~", os.environ.get("BENCH_DATA", "~/bench-data"))  # also on other hosts
SECONDS = 45  # for the rounds of a part, or of several small ones that share a job. Checking everything comes on top.

# For these, a first test says that clang makes the faster ones, and for all others gcc. Macs only have clang.
CLANG = {
    ("zen5", "c"): "miniz 7zip ect",
    ("zen5", "d"): "7zip aocl miniz zlib isal zlib-ng zlib-rs libdeflate libdeflate-prs",
    ("alderlake", "c"): "cloudflare dougallj miniz 7zip zopfli ect zultra",
    ("alderlake", "d"): "7zip aocl miniz zlib isal zlib-ng zlib-rs libdeflate libdeflate-prs chromium cloudflare",
}
# The builds of the first three need SSE4.2, and the fourth one needs AVX2. The last one finds AVX-512 although bench -x hides it.
NOT_PLAIN = "cloudflare", "dougallj", "lastpng-deflate", "klauspost", "chromium"
NO_FLUSH = ("lastpng-deflate",)  # can compress in pieces, but not send messages
LIKE = {"m1": "m4"}  # has no baseline of its own
UNTIMED = "sizes", "memory"  # don't time anything, so they needn't have the machine alone
SAME_SIZES = "alderlake", "m1"  # have the architecture of another machine, so those two give the same there
FILES = {  # of the libraries whose file has another name
    "isa-l": "isal", "libdeflate+PRs": "libdeflate-prs", "qpl-sw": "qpl",
    "zune-inflate": "zune", "crc-fast": "crcfast", "crc32fast+simd-adler32": "crc32fast",
}  # fmt: skip

MAIN = ["libdeflate", "isa-l", "zlib"]  # the most similar ones: they take part in everything that they can do
IN_MEMORY = [  # whose memory is measured
    *MAIN, "zlib-ng", "zlib-rs", "zlib-turbo", "miniz", "miniz_oxide", "sirocco", "zenflate", "lastpng-deflate", "zflate", "ferroflate",
    "libslz", "wuffs", "7zip", "zopfli", "ect",
]  # fmt: skip
SMALL = [64, 256, 1024, 4096, 16384, 65536]
KINDS = "[gn]1"  # g1 is what corpus.py makes, and n1 can have more files of your own
# Who makes streams for d-made, at which levels. ISA-L's level 10 is explained in its adapter, and "shapes" in its own.
MAKERS = {
    "zlib": [1, 9], "libdeflate": [1, 6, 12], "isa-l": [1, 3, 10], "zlib-ng": [1, 6], "libslz": [1], "7zip": [9],
    "zopfli": [15], "shapes": [1, 2, 3, 4, 5],
}  # fmt: skip


class Test:
    def __init__(self, options, corpus="s1", parts=1, seconds=SECONDS, rounds=25, like=None, everybody=False, plain=False):
        self.options, self.corpus, self.parts = options, corpus, parts
        self.seconds, self.rounds = seconds, rounds  # for each part: whatever is reached first
        self.like = like  # the baseline's test that says who is good at this, if it isn't the one with the same name
        self.everybody = everybody  # take part, because no test of the baseline says who is good at this
        self.plain = plain  # with the code for x86 CPUs that have nothing newer than SSE2


def tests():
    t = {}
    for s, seconds in zip(SMALL, [22, 12, 8, 8, 8, 8]):
        t[f"d-{s}"] = Test(f"-m d -s {s} -B 524288 -S zlib:6,libdeflate:12", seconds=seconds, rounds=50)
    t["d-whole"] = Test("-m d -S zlib:6,libdeflate:12,isa-l:1,libdeflate:1", seconds=17, rounds=50)
    t["d-kinds"] = Test("-m d -S zlib:6", KINDS, seconds=10, rounds=50)
    t["d-full"] = Test("-m d -S zlib:6", "silesia", parts=2, seconds=20)
    t["d-one-block"] = Test("-m d -S made/silesia/shapes-1", "silesia", parts=2, seconds=20, like="d-full")
    made = ",".join(f"made/s1/{m}-{level}" for m, levels in MAKERS.items() for level in levels)
    t["d-made"] = Test(f"-m d -S {made}", like="d-whole")
    for f in "zlib", "gzip":
        t[f"d-{f}"] = Test(f"-m d -f {f} -s 64,1024,65536,0 -B 524288 -S zlib:6", seconds=15, rounds=50, like="d-1024")
    t["d-new"] = Test("-m d -n -s 64,1024,65536 -B 524288 -S zlib:6", seconds=20, rounds=50, like="d-1024", everybody=True)
    t["ds-64k"] = Test("-m ds -k 65536,65536 -S zlib:6", seconds=5, rounds=50)
    t["ds-4k"] = Test("-m ds -k 4096,4096 -S zlib:6", seconds=5, rounds=50)
    t["k"] = Test("-m k -s 1,8,16,31,64,100,256,1000,4096,65536,0 -B 262144", "s1/mozilla", seconds=5, rounds=100)
    check = "-V libdeflate,zlib,isa-l"
    # CPUs remember a part of the data from round to round. With 256 KB of small pieces instead of 1 MB, that makes
    # libdeflate -1 9% faster on an M4, and zlib -1 not at all.
    for s, room, parts in zip(SMALL, [1 << 18] * 2 + [1 << 20] * 4, [2, 1, 2, 2, 3, 6]):
        t[f"c-{s}"] = Test(f"-m c -s {s} -B {room} {check}", parts=parts)
    t["c-whole"] = Test(f"-m c {check}", parts=6)
    t["c-kinds"] = Test(f"-m c {check}", KINDS, parts=7)
    t["c-full"] = Test(f"-m c {check}", "silesia", parts=6)
    t["c-max"] = Test(f"-m c {check}", parts=6)
    t["c-max-kinds"] = Test(f"-m c {check}", KINDS, parts=10, like="c-max")
    t["c-max-1024"] = Test(f"-m c -s 1024 -B 32768 {check}", like="c-max")
    t["c-new"] = Test(f"-m c -n -s 1024 -B 524288 {check}", seconds=30, like="c-1024")
    t["cs-64k"] = Test(f"-m cs -k 65536,65536 {check}", parts=3)
    t["cs-1k"] = Test(f"-m cs -k 1024,0 {check}", parts=3, like="cs-64k")
    t["c-stored"] = Test("-m c -s 64,4096,0 -B 1048576", seconds=5, rounds=50)
    t["d-plain"] = Test("-m d -s 64,1024,65536,0 -B 262144 -S zlib:6", seconds=20, like="d-1024", everybody=True, plain=True)
    t["c-plain"] = Test(f"-m c -s 65536 -B 262144 {check}", parts=2, like="c-65536", plain=True)
    t["kplain"] = Test(t["k"].options, t["k"].corpus, seconds=5, rounds=100, like="k", everybody=True, plain=True)
    t["sizes"] = t["memory"] = Test("")
    return t


def read(path):
    """The rows of a result, as {(library, level): {(file, size, stream): (ns, bytes, compressed bytes)}}"""
    d = defaultdict(dict)
    with open(path, newline="") as f:
        for r in csv.reader(f, delimiter="\t"):
            if len(r) >= 13 and r[11].replace(".", "").isdigit():
                decoder = r[1][0] == "d"  # what has a level there is the stream
                case = r[6], int(r[7]), f"{r[5]}-{r[4]}" if decoder else ""
                d[r[3], 0 if decoder else int(r[4])][case] = float(r[11]), int(r[9]), int(r[10])
    return d


def total(cells):
    return tuple(map(sum, zip(*cells.values())))


def frontier(entries):
    """The keys of {key: (time, _, size)} that no other one beats on both"""
    out, least = [], float("inf")
    for key, (_, _, size) in sorted(entries.items(), key=lambda e: (e[1][0], e[1][2])):
        if size < least:
            out.append(key)
            least = size
    return out


def best_compressors(d, margin=1.03):
    """The frontier for all files together, and whatever beats all of these for some file"""
    cases = set().union(*d.values())
    chosen = frontier({k: total(v) for k, v in d.items() if len(v) == len(cases)})
    for c in sorted(cases):
        for k in frontier({k: v[c] for k, v in d.items() if c in v}):
            time, _, size = d[k][c]
            if not any(c in d[q] and d[q][c][2] <= size and d[q][c][0] < time * margin for q in chosen):
                chosen.append(k)
    return chosen


def best_decoders(d, count=3, margin=1.03):
    cases = set().union(*d.values())
    chosen = sorted((k for k, v in d.items() if len(v) == len(cases)), key=lambda k: total(d[k])[0])[:count]
    for c in sorted(cases):
        k = min((k for k, v in d.items() if c in v), key=lambda k: d[k][c][0])
        if d[k][c][0] * margin < min((d[q][c][0] for q in chosen if c in d[q]), default=float("inf")):
            chosen.append(k)
    return chosen


def libraries(machine, name, test, baseline):
    """{library: levels} for a test, without levels where they don't matter"""
    if name in UNTIMED:
        return {lib: [] for lib in IN_MEMORY if name == "memory"}
    if name == "c-stored":
        return {lib: [0] for lib in ("zlib", "zlib-ng", "zlib-rs", "zlib-turbo", "libdeflate", "sirocco", "zenflate", "zflate", "ferroflate")}
    d = read(f"{baseline}/{LIKE.get(machine, machine)}/{test.like or name}.tsv")
    if test.plain:
        d = {k: v for k, v in d.items() if k[0] not in NOT_PLAIN}
    if name == "cs-1k":
        d = {k: v for k, v in d.items() if k[0] not in NO_FLUSH}
    if test.everybody:
        return {lib: [] for lib, _ in d}
    if name[0] == "k":  # the "levels" of checksums say which one it is
        chosen = [k for sum in (0, 1) for k in best_decoders({k: v for k, v in d.items() if k[1] == sum}, 2)]
    else:
        chosen = (best_compressors if name[0] == "c" else best_decoders)(d)
    cases = set().union(*d.values())
    # With every level that is worth using. In c-new, that goes for everybody: contexts cost each library something else, so
    # another level can be the best there than with one context for all pieces, which is all that the baseline knows about.
    for lib in dict.fromkeys([*MAIN, *(lib for lib, _ in chosen if name == "c-new")]):
        own = {k: total(v) for k, v in d.items() if k[0] == lib and len(v) == len(cases)}
        chosen += frontier(own) if name[0] == "c" else own
    levels = defaultdict(set)
    for lib, level in chosen:
        levels[lib] |= {level} if name[0] == "c" else set()
    return {lib: sorted(v) for lib, v in levels.items()}


def usual(new, old):
    """How fast the other libraries are now, compared with what they did in the baseline. Far from 1, something has
    disturbed one of the two."""
    factors = [
        old[k][c][0] / old[k][c][1] / (time / bytes)
        for k, cells in new.items() if k in old for c, (time, bytes, _) in cells.items() if c in old[k]
    ]  # fmt: skip
    return sorted(factors)[len(factors) // 2] if factors else None


# What the commands below use: the data and the builds of the other libraries, preferably those for exactly this CPU
SHELL = f"""set -eo pipefail; export PATH=$HOME/.cargo/bin:$PATH; D={DATA}; O=$D/libraries/out
if [ $(uname) = Darwin ]; then X=dylib G=clang C=clang PIN=; else X=so G=gcc C=clang PIN="taskset -c ${{CPU:-2}}"; fi
if [ -d $O/${{C}}n ]; then G=${{G}}n C=${{C}}n; fi
"""


def path_of(machine, lib, mode, plain=False):
    lib, clang = FILES.get(lib, lib), CLANG.get((machine, mode)) or CLANG.get(("zen5", mode), "")
    tag = "C" if lib in clang.split() else "G"
    return f"$O/${{{tag}%n}}/{lib}.$X" if plain else f"$O/${tag}/{lib}.$X"


def command(machine, name, test, part, chosen):
    """The shell command for one part. The folder it runs in has the library and the benchmark in target/run."""
    if name == "sizes":
        return "NASM_DIR=${NASM_DIR:-$D/tools} python3 bench/sizes.py $D/libraries/src target/sizes >target/run/sizes.1.tsv 2>target/run/sizes.1.err"
    if name == "memory":
        libs = " ".join(path_of(machine, lib, "c") for lib in chosen)
        return (
            "gcc -O2 -rdynamic bench/memory.c -ldl -lpthread -o target/run/memory; target/run/memory "
            f"{path_of(machine, 'zlib', 'c')}:6 $D/corpus/s1/mozilla target/run/zmash.$X {libs} >target/run/memory.1.tsv 2>target/run/memory.1.err"
        )
    words = test.options.split()
    for i, w in enumerate(words):
        if words[i - 1] == "-S":
            makers = [m.split(":") for m in w.split(",")]
            makers = [m for m in makers if m[1:] or os.path.isdir(os.path.expanduser(f"{DATA}/corpus/{m[0]}"))]  # not everybody has all
            words[i] = ",".join(f"{path_of(machine, m[0], 'c')}:{m[1]}" if m[1:] else f"$D/corpus/{m[0]}" for m in makers)
        elif words[i - 1] == "-V":
            words[i] = ",".join(path_of(machine, v, "c") for v in w.split(","))
    words += [f"-L {lib}={','.join(map(str, levels))}" for lib, levels in chosen.items() if levels]
    words += ["-L zmash=0"] * (name == "c-stored") + ["-x 1"] * test.plain
    libs = ["target/run/zmash.$X"] + [path_of(machine, lib, name[0], test.plain) for lib in chosen]
    files = f"$D/corpus/{test.corpus}" + ("" if "/" in test.corpus else "/*")
    return (
        f"$PIN target/run/bench -t {machine} -r {test.rounds} -T {test.seconds:g} {' '.join(words)}"
        f" -R {','.join(libs)} -- $(ls {files} | awk 'NR % {test.parts} == {part % test.parts}')"
        f" >target/run/{name}.{part}.tsv 2>target/run/{name}.{part}.err"
    )


RUN = f"{os.path.basename(ROOT)}-run"
built = RUN  # the folder on the other host that has the build


def run(host, what, script, shared=False, copy=False, fetch=()):
    """Runs a script under the machine's lock, in this checkout or in its copy on another host. Returns whether it worked,
    and the folder where the files to fetch are now."""
    script = SHELL + script
    label = f"{RUN}: {what}"
    if not host:
        lock = shlex.split(os.environ.get("BENCH_LOCK", ""))
        turn = [*lock, *["-s"] * shared, f"{os.uname().nodename.split('.')[0]}/{label}"] if lock else []
        return subprocess.run([*turn, "bash", "-c", script], cwd=ROOT).returncode == 0, ROOT
    job, copies, to = os.environ.get("BENCH_JOB"), os.environ.get("BENCH_JOB_DIR"), f"{ROOT}/target/run/{host}"
    if not job or not copies:
        sys.exit("run.py: for another host, BENCH_JOB and BENCH_JOB_DIR have to be set (see bench/README.md)")
    job = os.path.expanduser(job)
    if not copy:  # with several jobs in the queue, only one can be in the folder with the build
        script = f'B=$(cd {copies}/{built}; pwd); [ "$PWD" = "$B" ] || rsync -a --delete --exclude=.bench-job "$B/" ./\n{script}'
    start = [job, "start", host, *["-s"] * shared, *["--copy", ROOT] * copy, label, "--", script]
    id = subprocess.run(start, cwd=ROOT, stdout=subprocess.PIPE, text=True).stdout.strip()
    if not id:
        return False, to
    print(id, flush=True)
    done = subprocess.run([job, "wait", id, "-n", "20"], stdout=subprocess.PIPE, text=True)
    if done.returncode:
        print(done.stdout)
    subprocess.run([job, "fetch", id, *fetch, "--to", to], stdout=subprocess.DEVNULL)
    return done.returncode == 0, f"{to}/{id}"


BUILD = """
TAG=gcc; [ $X = so ] || TAG=clang
bash bench/build_libraries.sh $D/libraries/src target/run $TAG zmash; cp target/run/$TAG/zmash.$X target/run/
libraries=$(for f in $O/{$G,$C}/*.$X; do case ${f##*/} in (libkp.* | zmash* | '*'*) ;; (*) echo $f;; esac; done | sort -u | paste -s -d , -)
target/run/bench -i -R target/run/zmash.$X,$libraries >target/run/libraries.tsv
bash bench/machine.sh >target/run/machine.txt
"""


def make_streams(machine, host):
    """Puts the streams for d-made and d-one-block into the corpus. They are made here once, and all machines get the same:
    some compressors make something else on other CPUs."""
    made = os.path.expanduser(f"{DATA}/corpus/made")
    if not os.path.isdir(made):
        script = """
export NASM_DIR=${NASM_DIR:-$D/tools}; M=$D/corpus/made; rm -rf $M.new; mkdir -p $M.new
bash bench/build_libraries.sh $D/libraries/src target/run clang isal shapes
"""
        for corpus, makers in {"s1": MAKERS, "silesia": {"shapes": [1]}}.items():
            own = {m: f"target/run/clang/{FILES.get(m, m)}.$X" for m in ("isa-l", "shapes")}  # those in libraries/out may be missing or older
            paths = ",".join(f"{own.get(m) or path_of(machine, m, 'c')}:{level}" for m in makers for level in makers[m])
            script += f"target/run/bench -m d -w $M.new/{corpus} -S {paths} -- $D/corpus/{corpus}/*\n"
        if not run("", "streams for decoders, ~1 min", script + "mv $M.new $M", shared=True)[0]:
            sys.exit("The streams couldn't be made")
    if host:
        only = ["--include=*/", "--include=*.raw", "--exclude=*"]
        subprocess.run(["rsync", "-a", *only, made, f"{host}:{DATA.removeprefix('~/')}/corpus/"], check=True)


def time_them(machine, host, baseline, to, who, job):
    """Runs a job, which is a list of tests, and puts the results into the folder `to`. Returns whether it worked."""
    names = [f"{name}.{part}" for name, _, part in job]
    script = "; ".join(command(machine, name, test, part, who[name]) for name, test, part in job)
    what = f"{' '.join(names)}, ~{4 if 'sizes.1' in names else 1} min"
    for path in [] if host else [p for n in names for p in glob.glob(f"{ROOT}/target/run/{n}.*")]:
        os.remove(path)  # or the messages of an earlier run look like the reason if this one never starts
    ok, there = run(host, what, script, shared=job[0][0] in UNTIMED, fetch=[f"target/run/{n}.*" for n in names])
    for n in names:
        err = f"{there}/target/run/{n}.err"
        old = f"{baseline}/{LIKE.get(machine, machine)}/{n.rsplit('.', 1)[0]}.tsv"
        speed = usual(read(f"{there}/target/run/{n}.tsv"), read(old)) if ok and os.path.exists(old) and machine not in LIKE else None
        print(n, "is done" if ok else "has failed", f"(speed of the others, compared with the baseline: {speed:.2f})" if speed else "", flush=True)
        if os.path.exists(err):
            with open(err) as f:
                messages = sorted({line.rstrip()[:200] for line in f if line[:5] != "ok   "})
            print(*(m + "\n" for m in messages[:12]), sep="", end="", flush=True)
        if ok:
            shutil.move(f"{there}/target/run/{n}.tsv", f"{to}/{n}.tsv")
    if host:
        shutil.rmtree(there, ignore_errors=True)
    return ok


def commit():
    of = ["--", "src", "capi", "Cargo.toml", ".cargo"]
    if subprocess.run(["git", "diff", "--quiet", "HEAD", *of], cwd=ROOT).returncode:
        sys.exit("The library has changes that aren't committed. Commit them, or say with -o where the results go.")
    return subprocess.run(["git", "log", "-1", "--format=%h", *of], cwd=ROOT, stdout=subprocess.PIPE, text=True).stdout.strip()


def machine_can(name, folder):
    """Whether the machine has what a test needs. Only some x86 CPUs can pretend to be another one, memory.c needs Linux, and
    sizes.py makes static programs there."""
    with open(f"{folder}/machine.txt") as f:
        about = f.read()
    if name == "sizes":
        return "No static C library" not in about
    if name == "memory":
        return "Architecture:" in about
    return "plain" not in name or "cpuid_fault" in about


def levels_and_modes(folder, library="zmash"):
    """What a library has, from what `bench -i` has said"""
    with open(f"{folder}/libraries.tsv") as f:
        _, _, levels, _, modes = next(r for r in csv.reader(f, delimiter="\t") if r[0] == library)
    return [int(level) for level in levels.split(",") if level], modes.split()


def library_can(name, folder, library="zmash"):
    """Whether it has what a test needs. Level 0 alone doesn't compress."""
    levels, modes = levels_and_modes(folder, library)
    mode = "k" if name[0] == "k" else name.split("-")[0]
    return name in UNTIMED or mode in modes and (name[0] != "c" or name == "c-stored" or any(levels))


def main():
    try:
        options, args = getopt.gnu_getopt(sys.argv[1:], "o:b:fqkj:l")
    except getopt.GetoptError as e:
        sys.exit(f"{e}\n\n{__doc__}")
    quick = 3 ** options.count(("-q", ""))
    options = dict(options)
    if not args:
        sys.exit(__doc__)
    machine, _, host = args[0].partition("@")
    patterns = args[1:] or ["*"]
    baseline = options.get("-b", os.path.expanduser(f"{DATA}/results"))
    if not os.path.isdir(f"{baseline}/{LIKE.get(machine, machine)}"):
        sys.exit(f"There is no baseline for {machine} in {baseline}")
    to = f"{options.get('-o') or os.path.expanduser(f'{DATA}/results/{commit()}')}/{machine}"

    all_tests = tests()
    for name, test in all_tests.items():
        test.seconds /= 1 if name in UNTIMED else quick
    todo = [
        (name, test, part)
        for name, test in all_tests.items() if any(fnmatch.fnmatch(name, p) for p in patterns) and not (name in UNTIMED and machine in SAME_SIZES and name not in patterns)
        for part in range(1, test.parts + 1) if "-f" in options or not os.path.exists(f"{to}/{name}.{part}.tsv")
    ]  # fmt: skip
    who = {name: libraries(machine, name, test, baseline) for name, test, _ in todo}
    if "-l" in options:
        for name, libs in who.items():
            parts = " ".join(f"{n}.{part}" for n, _, part in todo if n == name)
            print(f"{parts}:", *(lib + ("-" + ",".join(map(str, levels)) if levels else "") for lib, levels in libs.items()))
        return
    if not todo:
        return print("Everything is there:", to)

    if "-k" not in options:
        ok, there = run(host, "build, ~1 min", BUILD, shared=True, copy=True, fetch=["target/run/libraries.tsv", "target/run/machine.txt"])
        if not ok:
            sys.exit("The build has failed")
        os.makedirs(to, exist_ok=True)
        for f in "libraries.tsv", "machine.txt":
            shutil.copy(f"{there}/target/run/{f}", to)
        if host:
            global built
            built = os.path.basename(there).rsplit(".", 1)[0]
            shutil.rmtree(there, ignore_errors=True)
    elif not os.path.exists(f"{to}/machine.txt"):
        sys.exit("There is no build to keep")
    for can, who_cannot in (library_can, "The library can't do these yet:"), (machine_can, "This machine can't do these:"):
        if missing := dict.fromkeys(t[0] for t in todo if not can(t[0], to)):
            print(who_cannot, *missing)
            todo = [t for t in todo if t[0] not in missing]
    if not todo:
        return print("Everything else is there:", to)
    if any("made/" in test.options for _, test, _ in todo):
        make_streams(machine, host)

    jobs = []
    for t in todo:
        if not (job := next((j for j in jobs if sum(test.seconds for _, test, _ in [*j, t]) <= SECONDS), None)):
            jobs.append(job := [])
        job.append(t)

    with ThreadPoolExecutor(int(options.get("-j", 1))) as pool:
        ok = [*pool.map(lambda job: time_them(machine, host, baseline, to, who, job), jobs)]
    sys.exit(not all(ok))


if __name__ == "__main__":
    main()
