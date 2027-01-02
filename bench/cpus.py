#!/usr/bin/env python3
"""cpus.py - makes the tables and pictures that compare CPUs, from the numbers of cpus.sh.

  cpus.py add NAME RAW...   adds up what cpus.sh printed on a machine, and keeps it in bench/cpus/NAME.tsv, and the compression of each file of 1 MB
                            in bench/cpus/files/NAME.tsv. NAME is one of CPUS below
  cpus.py add dna NAME RAW...
                            keeps what "cpus.sh dna" printed on a machine, its numbers with sequencing data, in bench/cpus/dna/NAME.tsv
  cpus.py add files RAW...  keeps what "cpus.sh files" printed, the size of the output for each file, in bench/smallest.tsv
  cpus.py add memory RAW... keeps what "cpus.sh memory" printed in bench/memory.tsv, for each test the largest number of all files
  cpus.py add sizes KIND RAW
                            keeps what sizes.py printed on Linux in bench/sizes.tsv, for libraries with their own settings. KIND is one of KINDS below
  cpus.py                   writes RESULTS.md, the marked parts of README.md, docs/design.md and docs/targets.md, and the pictures docs/average*.svg,
                            docs/cpus*.svg, docs/levels*.svg, docs/memory*.svg and docs/sizes*.svg

For a new version: run cpus.sh on every machine, add its numbers, run this again. "What to improve next" then has a new order and new goals, and so have the targets.
"""
import math, re, statistics, sys
from collections import Counter, defaultdict
from pathlib import Path
from xml.sax.saxutils import escape

ROOT = Path(__file__).resolve().parent.parent
DATA = ROOT / "bench/cpus"
CPUS = {  # in the order of the columns: name, its design, what it is, SIMD
    "zen5": ("Ryzen 7 9800X3D", "Zen 5", "desktop", "AVX-512"),
    "zen5-server": ("EPYC 9V45", "Zen 5", "server", "AVX-512"),
    "zen4": ("EPYC 9V74", "Zen 4", "server", "AVX-512"),
    "zen3": ("EPYC 7763", "Zen 3", "server", "AVX2"),
    "alderlake": ("Core i5-12400T", "Alder Lake", "desktop", "AVX2"),
    "granite": ("Xeon 6975P-C", "Granite Rapids", "server", "AVX-512"),
    "emerald": ("Xeon 8573C", "Emerald Rapids", "server", "AVX-512"),
    "icelake": ("Xeon 8370C", "Ice Lake", "server", "AVX-512"),
    "coffeelake": ("Core i7-8700B", "Coffee Lake", "Mac mini", "AVX2"),
    "m4": ("Apple M4", "M4", "Mac mini", "NEON"),
    "m1": ("Apple M1", "M1", "MacBook Air", "NEON"),
    "v3": ("Neoverse V3", "V3", "server", "NEON"),
    "n2": ("Neoverse N2", "N2", "server", "NEON"),
    "pi5": ("Cortex-A76", "A76", "Raspberry Pi 5", "NEON"),
    "pi4": ("Cortex-A72", "A72", "Raspberry Pi 4", "NEON"),
}
# One of each kind, for the tables on the design page
SOME = "zen5", "zen4", "alderlake", "granite", "m4", "n2", "pi5"
US = "zmash"
NAMES = {"ect": "ECT", "zopfli": "Zopfli", "zultra": "Zultra", "7zip": "7-Zip", "isa-l": "ISA-L", "libdeflate+PRs": "libdeflate + PRs", "crc32fast+simd-adler32": "crc32fast, simd-adler32", "crc-fast": "crc-fast", "dougallj": "dougallj's zlib"}
WIN, SAME = 1.03, 1.001  # less than 3% can come from where the code lies in memory; 0.1% more output still counts as the same size
SIZES = {64: "64 bytes", 256: "256 bytes", 1024: "1 KB", 4096: "4 KB", 65536: "64 KB", 0: "1 MB", -64: "1 to 64 bytes", -1024: "1 to 1024 bytes"}
LEVELS = range(1, 11)
# Sequencing data. In place of a size, its tests have a file of dna.py, the size of its blocks (0: one piece), and which library has made them
DNA = {
    (file, size, maker): f"{kind}, {how}"
    for file, kind in (("aligned.bam", "BAM"), ("hiseq.fastq", "HiSeq FASTQ"), ("novaseq.fastq", "NovaSeq FASTQ"))
    for size, maker, how in ((65280, "-", "blocks of 64 KB"), (65280, "zlib", "blocks of 64 KB from zlib -6"), (65280, "libdeflate", "blocks of 64 KB from libdeflate -6"), (0, "zlib", "one piece from zlib -6"))
}

# The rows of the picture: (group, name, test, size, level or checksum)
ROWS = (
    [("Decompression", SIZES[s] if s else "Files of 1 MB", "d", s, None) for s in (0, 65536, 4096, 1024, 256, 64)]
    + [("Decompression in pieces", f"Pieces of {SIZES[s]}", "s", s, None) for s in (65536, 4096, 1024)]
    + [("Compression, files of 1 MB", f"Level {n}", "c", 0, n) for n in LEVELS]
    + [("Compression, small inputs", f"{SIZES[s]}, level {n}", "c", s, n) for n in (1, 8, 9, 10) for s in (4096, 1024, 256, 64)]
    + [("Checksums", f"{name}, {SIZES[s]}", "k", s, k) for k, name in enumerate(("CRC-32", "Adler-32")) for s in (0, 1024, 64, -1024, -64)]
)
# Those with sequencing data aren't in it, but in tables of their own. Only some CPUs have numbers for them.
DNA_ROWS = [("Decompression", DNA[s], "d", s, 6) for s in DNA if s[2] != "-"] + [("Compression", f"{DNA[s]}, level {n}", "c", s, n) for s in DNA if s[2] == "-" for n in LEVELS]


def known(data):
    """The rows that one of these CPUs has a number for"""
    return [row for row in ROWS if any(beside(numbers, *row[2:]) for numbers in data.values())]


def add(name, files):
    """Adds up the lines of cpus.sh, with the median time of all processes that did the same. What wasn't measured stays as it is, so the slowest
    of the other libraries don't have to be timed again for each version of this one"""
    same, sums, files_alone, cpu = defaultdict(list), defaultdict(lambda: [0, 0, 0]), {}, ""
    for file in files:
        for line in open(file, errors="replace"):
            r = line.rstrip("\n").split("\t")
            if r[0] == "cpu":
                cpu = r[1]
            if len(r) < 13 or r[0][:1] not in ("c", "d", "s", "k"):
                continue
            # test machine mode format library level maker file size pieces bytes compressed-bytes best median rounds
            if r[12] == "FAILED":
                sys.exit(f"cpus.py: wrong output: {line}")
            # In pieces, what counts is their size, which is behind the s. The files are whole.
            key = r[0][0], int(r[0][1:] or r[8]), r[4], int(r[5])
            same[(key, *r[2:12])].append(float(r[12]))
    # Several processes do the same. If the system stops one of them for a moment, that doesn't change the median.
    for (key, *_, file, _, _, size, packed), times in same.items():
        values = int(size), int(packed), statistics.median(times)
        for i, value in enumerate(values):
            sums[key][i] += value
        if key[:2] == ("c", 0):
            files_alone[(Path(file).name, *key[2:])] = values
    if not sums:
        sys.exit("cpus.py: no numbers in " + " ".join(files))
    alone = DATA / f"files/{name}.tsv"
    if (DATA / f"{name}.tsv").exists():
        first, _, *old = (DATA / f"{name}.tsv").read_text().splitlines()
        for test, size, lib, level, *values in (line.split("\t") for line in old):
            key = test, int(size), lib, int(level)
            if key not in sums:
                if first != f"# {cpu}":
                    sys.exit(f"cpus.py: {name} is {first[2:]}, not {cpu}")
                sums[key] = list(map(int, values))
    lines = [f"# {cpu}", "test\tsize\tlibrary\tlevel\tbytes\tcompressed\tns"]
    lines += ["\t".join(map(str, (*key, a, b, round(c)))) for key, (a, b, c) in sorted(sums.items())]
    (DATA / f"{name}.tsv").write_text("\n".join(lines) + "\n")
    if alone.exists():
        for file, lib, level, *values in (line.split("\t") for line in alone.read_text().splitlines()[1:]):
            files_alone.setdefault((file, lib, int(level)), tuple(map(int, values)))
    lines = ["file\tlibrary\tlevel\tbytes\tcompressed\tns"]
    lines += ["\t".join(map(str, (*key, a, b, round(c)))) for key, (a, b, c) in sorted(files_alone.items())]
    alone.parent.mkdir(exist_ok=True)
    alone.write_text("\n".join(lines) + "\n")


def add_files(files):
    """Keeps the size of the output of each file. What wasn't measured stays as it is, except for other levels of this library"""
    sizes, kept = {}, ROOT / "bench/smallest.tsv"
    for raw in files:
        for line in open(raw, errors="replace"):
            r = line.rstrip("\n").split("\t")
            if len(r) >= 13 and r[0][:1] == "f":
                if r[12] == "FAILED":
                    sys.exit(f"cpus.py: wrong output: {line}")
                sizes[f"{r[0][1:]}/{r[7]}", int(r[10]), r[4], int(r[5])] = int(r[11])
    own = any(lib == US for _, _, lib, _ in sizes)
    if kept.exists():
        for file, size, lib, level, packed in (line.split("\t") for line in kept.read_text().splitlines()[1:]):
            if lib != US or not own:
                sizes.setdefault((file, int(size), lib, int(level)), int(packed))
    lines = ["file\tbytes\tlibrary\tlevel\tcompressed"] + ["\t".join(map(str, (*key, sizes[key]))) for key in sorted(sizes, key=lambda key: (key[0][:3] != "s1/", key))]
    kept.write_text("\n".join(lines) + "\n")


def add_memory(files):
    """Keeps the largest numbers of all files, and the size of their output together"""
    most, count = defaultdict(lambda: [0, 0, 0, 0]), defaultdict(int)
    for raw in files:
        for line in open(raw, errors="replace"):
            r = line.rstrip("\n").split("\t")
            if r[0] == "m" and len(r) == 9:
                name, mode, level, size, *numbers, output = r[1:]
                key = mode, int(size), name, int(level)
                most[key] = [*(max(a, int(b)) for a, b in zip(most[key], numbers)), most[key][3] + int(output)]
                count[key] += 1
            elif "FAILED" in line:
                sys.exit(f"cpus.py: {line}")
    if not most:
        sys.exit("cpus.py: no numbers in " + " ".join(files))
    if len({n for n in count.values()}) != 1:
        sys.exit("cpus.py: some of the files are missing for " + ", ".join(map(str, [k for k, n in count.items() if n != max(count.values())][:5])))
    lines = ["mode\tsize\tlibrary\tlevel\theap\tstack\tused\toutput"] + ["\t".join(map(str, (*key, *most[key]))) for key in sorted(most)]
    (ROOT / "bench/memory.tsv").write_text("\n".join(lines) + "\n")


def add_sizes(kind, file):
    path = ROOT / "bench/sizes.tsv"
    old = path.read_text().splitlines()[1:] if path.exists() else []
    new = [f"{kind}\t{line[4:]}" for line in Path(file).read_text().splitlines() if line.startswith("own\t")]
    lines = [line for line in old if not line.startswith(f"{kind}\t")] + sorted(new)
    path.write_text("\n".join(["kind\tlibrary\twhole\tcompresses\tdecompresses\tboth", *lines]) + "\n")


def add_dna(name, files):
    """Keeps the median time of all processes that did the same with sequencing data"""
    same, cpu, first = defaultdict(list), "", (DATA / f"{name}.tsv").read_text().split("\n")[0]
    for raw in files:
        for line in open(raw, errors="replace"):
            r = line.rstrip("\n").split("\t")
            if r[0] == "cpu":
                cpu = r[1]
            if len(r) >= 13 and r[0] in ("nc", "nd"):
                if r[12] == "FAILED":
                    sys.exit(f"cpus.py: wrong output: {line}")
                same[r[0][1], r[7], int(r[8]), r[6], r[4], int(r[5]), r[10], r[11]].append(float(r[12]))
    if not same:
        sys.exit("cpus.py: no numbers in " + " ".join(files))
    if first != f"# {cpu}":
        sys.exit(f"cpus.py: {name} is {first[2:]}, not {cpu}")
    lines = ["test\tfile\tsize\tmaker\tlibrary\tlevel\tbytes\tcompressed\tns"]
    lines += ["\t".join(map(str, (*key, round(statistics.median(same[key]))))) for key in sorted(same)]
    (DATA / "dna").mkdir(exist_ok=True)
    (DATA / f"dna/{name}.tsv").write_text("\n".join(lines) + "\n")


def load(name):
    """{(test, size): {(library, level): (MB/s, ratio)}}. For checksums, the level says which one it is, and ratio is 1. In place of the size
    can be the name of a file, or one of DNA"""
    out, alone, dna = defaultdict(dict), DATA / f"files/{name}.tsv", DATA / f"dna/{name}.tsv"
    for line in (DATA / f"{name}.tsv").read_text().splitlines()[2:]:
        test, size, lib, level, a, b, ns = line.split("\t")
        out[test, int(size)][lib, int(level)] = 1000 * int(a) / int(ns), int(a) / int(b) if test == "c" else 1
    for line in alone.read_text().splitlines()[1:] if alone.exists() else ():
        file, lib, level, a, b, ns = line.split("\t")
        out["c", file][lib, int(level)] = 1000 * int(a) / int(ns), int(a) / int(b)
    for line in dna.read_text().splitlines()[1:] if dna.exists() else ():
        test, file, size, maker, lib, level, a, b, ns = line.split("\t")
        out[test, (file, int(size), maker)][lib, int(level)] = 1000 * int(a) / int(ns), int(a) / int(b) if test == "c" else 1
    return out


def complete(data):
    """Only the CPUs on which all libraries were timed. On the others, the fastest one may be missing, so they don't count in averages"""
    libs = {c: {lib for lib, _ in numbers["c", 0]} for c, numbers in data.items()}
    return {c: data[c] for c in data if libs[c] == set().union(*libs.values())}


def files_in(data):
    """The names of the files that some CPU has numbers for, one by one"""
    return sorted({size for numbers in data.values() for _, size in numbers if isinstance(size, str)})


def called(lib, level=None):
    return NAMES.get(lib, lib) + (f" -{level}" if level is not None else "")


def beside(numbers, test, size, level):
    """How many times as fast as the best other library, which one that is, and our own (MB/s, ratio). For compression: the fastest level of
    all whose output is as small. (inf, None, ...) if there is none"""
    them = numbers[test, size]
    own = next((v for (lib, l), v in them.items() if lib == US and level in (None, l)), None)
    if not own:
        return None
    others = [(v[0], lib, l) for (lib, l), v in them.items() if lib != US and (l == level if test == "k" else v[1] * SAME >= own[1])]
    if not others:
        return math.inf, None, own
    best = max(others)
    return own[0] / best[0], called(best[1], best[2] if test == "c" else None), own


def frontier(them, of):
    """The levels that no other level of these libraries beats on both speed and size, from the fastest"""
    levels = sorted(((*v, lib, l) for (lib, l), v in them.items() if of(lib)), reverse=True)
    out, best = [], 0
    for speed, ratio, lib, l in levels:
        if ratio > best:
            out.append((speed, ratio, lib, l))
            best = ratio
    return out


def others_ahead(them, least=1):
    """The best settings of the others that are at least so many times as fast as everything of ours whose output is as small, or at most 0.1%
    larger: [(factor, library, level, ratio, our level)]. What has no output of ours that is as small isn't in here"""
    out = []
    for speed, ratio, lib, l in frontier(them, lambda lib: lib != US):
        own = [(v[0], level) for (who, level), v in them.items() if who == US and v[1] * SAME >= ratio]
        if ratio > 1.01 and own and max(own)[0] * least < speed:
            out.append((max(own)[0] / speed, lib, l, ratio, max(own)[1]))
    return out


def mbs(x):
    return f"{x:,.0f}" if x >= 9.95 else f"{x:.1f}" if x >= 0.95 else f"{x:.2f}"


def times(x):
    return "smallest" if x == math.inf else ">100×" if x > 100 else f"{x:.1f}×" if x >= 9.95 else f"{x:.2f}×" if x >= 0.1 else f"{x:.2g}×"


def marked(f):
    """Losses are bold"""
    return f"**{times(f)}**" if f < 1 / WIN else times(f)


# ---- what to improve next


def in_words(group, name, test, size):
    """A row of ROWS, where the name of its group isn't above it"""
    what = f"{group.split(',')[0]}, {name[0].lower() + name[1:] if name[0] in 'FL' else name}"
    return what + (", files of 1 MB" if test == "c" and size == 0 else "")


def leads(data):
    """How many times as fast zmash is as the best other library, the worst CPU first: {what: [(factor, cpu, which library that is)]}"""
    out = defaultdict(list)
    for cpu, numbers in data.items():
        for group, name, test, size, level in ROWS + DNA_ROWS:
            x = beside(numbers, test, size, level)
            if x and x[0] < math.inf:
                out[in_words(group, name, test, size)].append((x[0], cpu, x[1]))
        # The other way round: the best levels of the others that are faster than everything of ours that is as small
        for size in (0, 4096, 1024, 256, 64, *files_in(data), *DNA):
            behind = [(f, cpu, f"{called(lib, l)}, ratio {ratio:.2f}") for f, lib, l, ratio, _ in others_ahead(numbers["c", size], WIN)]
            if behind:
                what = f"`{size}` alone" if isinstance(size, str) else DNA.get(size) or (SIZES[size] if size else "files of 1 MB")
                out[f"Compression, {what}: others are faster, with larger output"].append(min(behind))
    return {what: sorted(them) for what, them in out.items()}


def goal(factor):
    """Twice as fast as the fastest library. That's zmash itself wherever it is faster than the best other one, so its own numbers raise the goal"""
    return 2 * max(1, factor)


def improve(data):
    kinds = {"Losses: another library is faster": [], "Ties: within 3% of the best other library": [], "Wins: zmash itself is the library to beat": []}
    for what, them in sorted(leads(data).items(), key=lambda x: x[1][0][0]):
        f = them[0][0]
        kinds[list(kinds)[0 if f < 1 / WIN else 1 if f <= WIN else 2]].append((what, them))
    out, k = [], 0
    for title, tests in kinds.items():
        if not tests:
            continue
        lines = ["| | What | Where it is worst | Now | Goal | Best other library there | Next weakest |", "|---:|---|---|---:|---:|---|---|"]
        for what, ((f, cpu, who), *more) in tests:
            k += 1
            others = ", ".join(f"{CPUS[c][0]} {times(x)}" for x, c, _ in more[:2]) or "-"
            lines.append(f"| {k} | {what} | {CPUS[cpu][0]} | **{times(f)}** | {times(goal(f))} | {who} | {others} |")
        text = "\n".join(lines)
        out.append(f"### {title}\n\n{text}" if "Wins" not in title else f"### {title}\n\n<details><summary>{len(tests)} of them</summary>\n\n{text}\n\n</details>")
    return "\n\n".join(out)


def to_beat(data):
    """How often zmash itself is the best of all libraries whose output is as small, and which other ones are the best of the others"""
    fast = lambda test, sizes, levels: [(x[0], re.sub(r" -\d+$", "", x[1])) for d in data.values() for size in sizes for l in levels if (x := beside(d, test, size, l)) and x[1]]
    less = [(least[0] / kb, called(least[1])) for them in in_use().values() for (lib, _), (kb, output) in them.items() if lib == US and (least := as_small(them, output))]
    rows = [
        ("Speed of compression", fast("c", SIZES, LEVELS)), ("Speed of decompression", fast("d", SIZES, [None])),
        ("Speed of compression, sequencing data", fast("c", DNA, LEVELS)), ("Speed of decompression, sequencing data", fast("d", DNA, [None])), ("Memory", less),
    ]  # fmt: skip
    often = lambda them: ", ".join(f"{who} {n / len(them):.0%}" for who, n in Counter(who for _, who in them).most_common(3))
    return table(
        ["The library to beat", "is zmash itself", "is another one", "The best of the others, most often"],
        [[what, f"{sum(f >= 1 for f, _ in them)} of {len(them)} cases", str(sum(f < 1 for f, _ in them)), often(them)] for what, them in rows],
    )


# ---- the targets for contributors


def weakest(data, count=26):
    """The tests with the smallest lead on some CPU, or with none, and what the next step would be: to be ahead, or a tenth more of a lead"""
    where = lambda cpu: CPUS[cpu][0] + ("" if CPUS[cpu][1] in CPUS[cpu][0] else f" ({CPUS[cpu][1]})")
    rows = []
    for group, name, test, size, level in ROWS + DNA_ROWS:
        them = sorted((x[0], c, x[1]) for c, d in data.items() if (x := beside(d, test, size, level)) and x[0] < math.inf)
        if them:
            (f, cpu, who), more = them[0], ", ".join(f"{CPUS[c][0]} {times(f)}" for f, c, _ in them[1:3])
            aim = max(WIN, f + 0.1)
            rows.append((f, [in_words(group, name, test, size).replace(", Pieces", ", pieces"), where(cpu), f"**{times(f)}**", who, f"{times(aim)}: {1 - f / aim:.0%} less time", more]))
    rows = [row for _, row in sorted(rows)[:count]]
    return table(["What", "Weakest on", "Now", "Beside", "A clear success there", "Next weakest"], rows, 6)


def in_use():
    """{(mode, size): {(library, level): (KB in use, bytes of output)}} of all libraries"""
    tests = defaultdict(dict)
    for mode, size, lib, level, _, stack, used, output in (line.split("\t") for line in (ROOT / "bench/memory.tsv").read_text().splitlines()[1:]):
        tests[mode, int(size)][lib, int(level)] = (int(used) + int(stack)) / 1024, int(output)
    return tests


def as_small(them, output):
    """(KB, library, level) of the one that has the least in use, of all others whose output is as small, or None"""
    return min(((kb, lib, l) for (lib, l), (kb, other) in them.items() if lib != US and other <= output * SAME), default=None)


def hungriest(count=10):
    """Where zmash has the most in use beside the least of the others. Of levels that need the same, only the first one is in here"""
    rows, seen, tests = [], set(), in_use()
    for mode, size, name in MEMORY + [("d" + mode[1:], size, name) for mode, size, name in MEMORY]:
        for (lib, level), (kb, output) in sorted(tests[mode, size].items()):
            least = as_small(tests[mode, size], output) if lib == US else None
            if least and kb > least[0] * WIN and (mode, size, kb) not in seen:
                seen.add((mode, size, kb))
                what, level = ("Decompression", None) if mode[0] == "d" else (f"Level {level}", least[2])
                rows.append((kb / least[0], [f"{what}, {name}", f"**{kb:,.0f}**", f"{least[0]:,.0f}", called(least[1], level), f"{(kb + least[0]) / 2:,.0f}"]))
    rows = [row for _, row in sorted(rows, reverse=True)[:count]]
    return table(["KB in use", "Now", "Least of the others", "Which one", "A clear success: half of the difference"], rows)


def limits_and_unsafe():
    """How large the code may be, and where there is unsafe code"""
    sys.path[:0] = [str(ROOT / "ci/performance"), str(ROOT / "bench")]
    import size, unsafe

    modules = unsafe.crate(ROOT)
    total, limits = unsafe.total(modules), ", ".join(f"{n:,} for `{platform}`" for platform, n in size.limits().items())
    where = ", ".join(f"{-n} in `{name}`" for n, name in sorted((-n["lines"], name) for name, n in modules.items() if n["lines"]))
    return f"The limits in bytes are {limits}. {total['lines']} lines are unsafe code: {where}."


# ---- tables


def table(head, rows, left=1):
    return "\n".join(["| " + " | ".join(head) + " |", "|" + "|".join(["---"] * left + ["---:"] * (len(head) - left)) + "|"] + ["| " + " | ".join(r) + " |" for r in rows])


def factors(data):
    rows, last = [], None
    for group, name, test, size, level in known(data):
        if group != last:
            rows.append([f"**{group}**"] + [""] * len(data))
            last = group
        cells = [beside(d, test, size, level) for d in data.values()]
        rows.append([name] + [marked(x[0]) if x else "-" for x in cells])
    return table(["Times as fast as the best other library"] + [CPUS[c][0] for c in data], rows)


def all_levels(data, only=None):
    """MB/s of every level of every library, sorted by the size of the output"""
    ratios = {}
    for d in data.values():  # those of the first CPU that has this level
        for key, (_, ratio) in d["c", 0].items():
            ratios.setdefault(key, ratio)
    rows = []
    for key, ratio in sorted(ratios.items(), key=lambda x: x[1]):
        if only and key not in only and key[0] != US:
            continue
        name = f"{called(key[0])}, level {key[1]}"
        cells = [mbs(d["c", 0][key][0]) if key in d["c", 0] else "-" for d in data.values()]
        bold = "**" if key[0] == US else ""
        rows.append([f"{bold}{name}{bold}", f"{ratio:.3f}"] + [c if c == "-" else f"{bold}{c}{bold}" for c in cells])
    return table(["MB/s", "Ratio"] + [CPUS[c][0] for c in data], rows)


def by_file(data):
    """Compression, one file at a time: the worst case for each file and CPU, and then all settings of the others that are ahead somewhere"""
    worst, ahead = [], defaultdict(dict)
    for file in files_in(data):
        cells = []
        for cpu, numbers in data.items():
            them = numbers["c", file]
            for f, lib, l, ratio, level in others_ahead(them):
                ahead[file, lib, l][cpu] = f, ratio, level
            f = min((x[0] for x in others_ahead(them, 0)), default=None)
            cells.append("-" if f is None else marked(f))
        worst.append([f"`{file}`"] + cells)
    rows = []
    for (file, lib, l), them in sorted(ahead.items(), key=lambda x: (x[0][0], -next(iter(x[1].values()))[1])):
        cell = lambda x: "" if not x else f"{times(x[0])} ({x[2]})"
        rows.append([f"`{file}`", called(lib, l), f"{next(iter(them.values()))[1]:.2f}"] + [cell(them.get(c)) for c in data])
    return worst, rows


def files_alone(data):
    parts = []
    for _, name, those in both(data):
        parts.append(table(["The worst case of each file"] + [CPUS[c][0] for c in those], by_file(those)[0]))
    head = ["File", "Faster setting", "Ratio"] + [CPUS[c][0] for c in data]
    rows = by_file(data)[1]
    parts.append(f"<details><summary>All {len(rows)} settings that are faster somewhere, and zmash's level in brackets</summary>\n\n{table(head, rows, 2)}\n\n</details>")
    return "\n\n".join(parts)


def small(data):
    """Ratio and MB/s of a few levels for small inputs, on one CPU of each kind"""
    cpus, sizes, rows = [c for c in ("zen5", "alderlake", "m4") if c in data], (64, 256, 1024, 4096), []
    for lib, level in [(US, 1), (US, 3), (US, 8), (US, 9), (US, 10), ("libslz", 1), ("libdeflate+PRs", 1), ("libdeflate+PRs", 6), ("libdeflate+PRs", 12), ("sirocco", 6), ("zenflate", 26), ("lastpng-deflate", 6), ("zlib-turbo", 12), ("ferroflate", 10), ("zopfli", 15), ("ect", 9)]:
        numbers = [[data[c]["c", size].get((lib, level)) for c in cpus] for size in sizes]
        if not any(x for them in numbers for x in them):
            continue
        cells = [f"{x[0][1]:.2f}: " + ", ".join(mbs(speed) for speed, _ in x) if all(x) else "-" for x in numbers]
        rows.append([f"**{called(lib)}, level {level}**" if lib == US else f"{called(lib)}, level {level}"] + cells)
    return table(["Ratio: MB/s on " + ", ".join(CPUS[c][0] for c in cpus)] + [SIZES[s] for s in sizes], rows, 5)


def smallest():
    """The size of the output for each file, beside the smallest one of all other libraries"""
    by, sizes = defaultdict(dict), {}
    for file, size, lib, level, packed in (line.split("\t") for line in (ROOT / "bench/smallest.tsv").read_text().splitlines()[1:]):
        by[file][lib, int(level)], sizes[file] = int(packed), int(size)
    top = max(level for them in by.values() for lib, level in them if lib == US)
    rows, more = [], []
    for file, them in by.items():
        own = them[US, top]
        best, who = min((v, called(*key)) for key, v in them.items() if key[0] != US)
        more.append((own / best - 1, file.split("/")[1]))
        rows.append([file.split("/")[1], f"{sizes[file] / own:.3f}", f"{own:,}", f"{best:,}", who, f"**{more[-1][0]:+.2%}**" if own > best else f"{more[-1][0]:+.2%}"])
    larger = sorted(x for x in more if x[0] > 0)
    # Each setting of the others that has all files, beside our highest level: how much larger or smaller its output is in total
    totals = lambda key: sum(them[key] for them in by.values()) if all(key in them for them in by.values()) else None
    own = totals((US, top))
    others = sorted((total / own - 1, called(*key)) for key in {k for them in by.values() for k in them if k[0] != US} if (total := totals(key)))
    mean = math.exp(sum(math.log(1 + x) for x, _ in more) / len(more)) - 1
    words = f"With {len(rows) - len(larger)} of {len(rows)} files, no other library's output is smaller. On average, the output is {abs(mean):.2%} {'smaller' if mean < 0 else 'larger'} than the best of all others for each file"
    words += f", and at most {larger[-1][0]:.2%} larger ({larger[-1][1]})." if larger else "."
    smaller, rest = [x for x in others if x[0] < 0], [x for x in others if x[0] >= 0]
    words += " In total over all files, " + (f"level {top}'s output is larger than that of {', '.join(f'{name} (by {-x:.2%})' for x, name in smaller)}, and smaller than that of all other settings" if smaller else f"level {top}'s output is smaller than that of every other setting")
    words += f", by {rest[0][0]:.2%} ({rest[0][1]}) to {rest[-1][0]:.2%} ({rest[-1][1]})." if rest else "."
    return words + "\n\n" + table(["File", "Ratio", f"zmash, level {top}", "Smallest other output", "Made by", "Difference"], rows)


def decoding(data, size):
    libs = {lib for d in data.values() for lib, _ in d["d", size]}
    mean = lambda lib: -sum(math.log(d["d", size][k][0]) for d in data.values() for k in d["d", size] if k[0] == lib)
    speed = lambda d, lib: next((v[0] for (who, _), v in d["d", size].items() if who == lib), None)
    rows = []
    for lib in sorted(libs, key=lambda lib: (lib != US, mean(lib))):
        bold = "**" if lib == US else ""
        rows.append([f"{bold}{called(lib)}{bold}"] + [f"{bold}{s:,.0f}{bold}" if (s := speed(d, lib)) else "-" for d in data.values()])
    return table(["MB/s"] + [CPUS[c][0] for c in data], rows)


def sequencing(data, which):
    """MB/s with sequencing data, and in brackets how many times as fast that is as the best other library"""
    data = {c: d for c, d in data.items() if (DATA / f"dna/{c}.tsv").exists()}
    head, rows = ["MB/s"] + ["Ratio"] * (which == "c") + [CPUS[c][0] for c in data], []
    for _, name, test, size, level in DNA_ROWS:
        if test != which or test == "c" and level in (5, 7, 10):  # 5 makes the same output as 6 here, 7 almost, and nothing in this test is as small as 10
            continue
        kind = f"**{name.split(',')[0]}**"
        if kind not in [row[0] for row in rows]:
            rows.append([kind] + [""] * (len(head) - 1))
        them = [beside(d, test, size, level) for d in data.values()]
        what = [f"{'Blocks' if size[1] else 'One piece'}, {size[2]}"]
        if test == "c":  # The first levels have other code on ARM, and so another ratio
            what = [f"Level {level}", "&nbsp;/&nbsp;".join(dict.fromkeys(f"{x[2][1]:.2f}" for x in them if x))]
        rows.append(what + [f"{mbs(x[2][0])}&nbsp;({marked(x[0])})" if x else "-" for x in them])
    return table(head, rows)


MEMORY = [("c", 1024, "1 KB"), ("c", 4096, "4 KB"), ("c", 65536, "64 KB"), ("c", 1048576, "1 MB"), ("cs", 1048576, "1 MB in pieces of 64 KB"), ("cm", 10000, "100 messages of 100 bytes")]


def memory():
    """KB in use, of each library and level, and beside our levels the least of all others whose output is as small"""
    tests, parts = in_use(), []
    for kind, columns in ("Compression", MEMORY), ("Decompression", [("d" + mode[1:], size, name) for mode, size, name in MEMORY if mode != "cm"]):
        rows = []
        keys = {key for mode, size, _ in columns for key in tests[mode, size]}
        largest = {key: max(tests[mode, size][key][0] for mode, size, _ in columns if key in tests[mode, size]) for key in keys}
        for lib, level in sorted(keys, key=lambda key: (key[0] != US, key[1] if key[0] == US else 0, min(v for k, v in largest.items() if k[0] == key[0]), key)):
            cells = []
            for mode, size, _ in columns:
                them = tests[mode, size]
                if (lib, level) not in them:
                    cells.append("-")
                    continue
                kb, output = them[lib, level]
                least = (as_small(them, output) or [None])[0] if lib == US else None
                cells.append(f"{kb:,.0f}" if lib != US else f"{kb:,.0f} (-)" if least is None else f"**{kb:,.0f}** ({least:,.0f})" if kb > least * WIN else f"{kb:,.0f} ({least:,.0f})")
            rows.append(((lib, [level]), cells))
        # Levels of a library that need the same get one row.
        short = []
        for (lib, levels), cells in rows:
            if short and short[-1][0][0] == lib and short[-1][1] == cells:
                short[-1][0][1].append(levels[0])
            else:
                short.append(((lib, levels), cells))
        lines = []
        for (lib, levels), cells in short:
            name = called(lib) if kind == "Decompression" else called(lib, levels[0]) + (f" to -{levels[-1]}" if len(levels) > 1 else "")
            lines.append([f"**{name}**" if lib == US else name] + cells)
        parts.append(table([f"{kind}, KB in use"] + [name for _, _, name in columns], lines))
    return "\n\n".join(parts)


def machines(data):
    return table(["CPU", "Design", "Kind", "SIMD"], [list(CPUS[c]) for c in data], 4)


# ---- pictures. Each one comes for a light and a dark page

THEMES = {
    "": dict(back="#ffffff", ink="#191919", soft="#5f5f5f", grid="#e4e4e4", us="#257de0", other="#8a8a8a", second="#f47230", third="#00b894", fourth="#821a78",
             win=("#dcebfc", "#b6d5f8", "#84b9f3", "#2370cd"), tie="#ececec", loss="#f6b3ae", deep="#ffffff"),
    "-dark": dict(back="#0d1117", ink="#efefef", soft="#a8a8a8", grid="#2b3038", us="#338ced", other="#8a8a8a", second="#e76624", third="#00a888", fourth="#a04aa2",
                  win=("#12304f", "#17467a", "#1b64be", "#9dc8f7"), tie="#30343b", loss="#a33a3a", deep="#0d1117"),
}  # fmt: skip
FONT = "system-ui, -apple-system, 'Segoe UI', sans-serif"


def svg(width, height, title, theme, body):
    style = f"text {{ font: 14px {FONT}; fill: {theme['ink']} }} .soft {{ fill: {theme['soft']}; font-size: 12.5px }} .bold {{ font-weight: 600 }}"
    return (
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width} {height}" width="{width}" height="{height}" role="img"><title>{escape(title)}</title>'
        f'<style>{style}</style><rect width="{width}" height="{height}" fill="{theme["back"]}"/>{"".join(body)}</svg>\n'
    )


def text(x, y, words, anchor="start", kind="", more=""):
    return f'<text x="{x:.1f}" y="{y:.1f}" text-anchor="{anchor}"' + (f' class="{kind}"' if kind else "") + f"{more}>{escape(words)}</text>"


def cell_color(f, theme):
    if f < 1 / WIN:
        return theme["loss"], theme["ink"]
    if f <= WIN:
        return theme["tie"], theme["ink"]
    k = 0 if f < 1.5 else 1 if f < 2.5 else 2 if f < 5 else 3
    return theme["win"][k], theme["deep"] if k == 3 else theme["ink"]


def grid(data, theme):
    names, wide, high = 190, 96, 27
    width, y = max(names + wide * len(data) + 12, 790), 100
    body, x = [], names
    kinds = [("slower", 0.5), ("tie", 1), ("up to 1.5×", 1.2), ("1.5 to 2.5×", 2), ("2.5 to 5×", 3), ("5× and more", 9)]
    for words, f in kinds:
        body += [f'<rect x="{x}" y="12" width="16" height="16" rx="3" fill="{cell_color(f, theme)[0]}"/>', text(x + 22, 25, words, kind="soft")]
        x += 38 + 7 * len(words)
    for i, c in enumerate(data):
        name, design, kind, _ = CPUS[c]
        at = names + wide * (i + 0.5)
        first, last = name.split(" ", 1) if " " in name else (name, "")
        if last.startswith("7 "):  # Ryzen 7
            first, last = first + " 7", last[2:]
        body += [text(at, 56, first, "middle", "bold"), text(at, 73, last, "middle", "bold"), text(at, 90, design if design not in name else kind, "middle", "soft")]
    last = None
    for group, name, test, size, level in known(data):
        if group != last:
            y += 30
            body.append(text(12, y - 8, group, kind="bold"))
            last = group
        body.append(text(names - 12, y + 18, name, "end"))
        for i, d in enumerate(data.values()):
            x = beside(d, test, size, level)
            at = names + wide * i
            if x:
                fill, ink = cell_color(x[0], theme)
                body.append(f'<rect x="{at + 1}" y="{y + 1}" width="{wide - 2}" height="{high - 2}" rx="3" fill="{fill}"/>')
                body.append(text(at + wide / 2, y + 18, times(x[0]), "middle", "bold" if x[0] < 1 / WIN else "", f' style="fill: {ink}"'))
        y += high
    return svg(width, y + 14, "How many times as fast zmash is as the best other library, for each task and CPU", theme, body)


# How each library looks in the charts with lines: color, shape. The four colors can be told apart in all pairs, also by people who are color-blind.
OTHERS = "sirocco", "zenflate", "lastpng-deflate", "zlib-turbo"  # only small dots, which all look the same: others are faster with output as small
LOOKS = {"libdeflate+PRs": ("second", "circle"), "ferroflate": ("fourth", "down"), "isa-l": ("third", "triangle"), "zlib-ng": ("other", "diamond"),
         "zlib": ("other", "square"), **dict.fromkeys(OTHERS, ("other", "circle")),
         "ect": ("other", "circle"), "zopfli": ("other", "circle"), "libslz": ("other", "circle")}  # fmt: skip
NAMED = "ect", "zopfli", "libslz"  # have their names beside their points. The legend has the others


def mark(shape, x, y, color, theme, r=4.5):
    look = f'fill="{color}" stroke="{theme["back"]}" stroke-width="1.5"'
    if shape == "circle":
        return f'<circle cx="{x:.1f}" cy="{y:.1f}" r="{r}" {look}/>'
    a = r + 1
    corners = {"triangle": ((0, -a), (a, a * 0.8), (-a, a * 0.8)), "down": ((0, a), (a, -a * 0.8), (-a, -a * 0.8)), "diamond": ((0, -a - 0.5), (a + 0.5, 0), (0, a + 0.5), (-a - 0.5, 0)), "square": ((-r, -r), (r, -r), (r, r), (-r, r))}[shape]
    return f'<polygon points="{" ".join(f"{x + dx:.1f},{y + dy:.1f}" for dx, dy in corners)}" {look}/>'


# The charts with lines: the size of each one, its margins, the height of what is above all of them, and the ratios from left to right
W, H, LEFT, RIGHT, TOP, BOTTOM, HEAD = 540, 590, 62, 24, 118, 50, 72
R0, R1 = 2.4, 2.965
OUTPUT = "Level, and times as fast as the best other library with output as small:"


def boxes(words, factors, theme):
    """The row above a chart: what each box is about, and how many times as fast zmash is there"""
    wide, out = (W - RIGHT - LEFT) / len(factors), [text(LEFT, 45, words, kind="soft")]
    for n, (name, f) in enumerate(factors):
        fill, ink = cell_color(f, theme)
        at = LEFT + wide * n
        out.append(f'<rect x="{at + 1:.1f}" y="54" width="{wide - 2:.1f}" height="40" rx="3" fill="{fill}"/>')
        out.append(text(at + wide / 2, 70, name, "middle", "bold", f' style="fill: {ink}"'))
        out.append(text(at + wide / 2, 87, times(f), "middle", "soft", f' style="fill: {ink}{"; font-size: 10px" if f == math.inf else ""}"'))
    return out


def speed_scale(theme, speeds, lines):
    """Where a speed is in a chart, and what shows that"""
    s0, s1 = 0.7 * min(speeds), 1.5 * max(speeds)
    s1 = max([s1] + [1.05 * s for s in lines if s1 <= s < 2 * max(speeds)])  # a line just above the chart belongs to it
    py = lambda s: H - BOTTOM - math.log(s / s0) / math.log(s1 / s0) * (H - TOP - BOTTOM)
    out = [text(0, 0, "MB/s: faster →", "middle", "soft", f' transform="translate(14 {(TOP + H - BOTTOM) / 2}) rotate(-90)"')]
    for s in lines:
        if s0 < s < s1:
            out += [f'<path d="M{LEFT} {py(s):.1f}H{W - RIGHT}" stroke="{theme["grid"]}"/>', text(LEFT - 8, py(s) + 4, f"{s:,}", "end", "soft")]
    return py, out


def ratio_scale(theme, words, places):
    """The names below a chart, each with a line above it"""
    out = [text((LEFT + W - RIGHT) / 2, H - 10, words, "middle", "soft")]
    for x, name in places:
        out += [f'<path d="M{x:.1f} {TOP}V{H - BOTTOM}" stroke="{theme["grid"]}"/>', text(x, H - BOTTOM + 19, name, "middle", "soft")]
    return out


def line(points, color, wide=2):
    return [f'<polyline fill="none" stroke="{color}" stroke-width="{wide}" points="{" ".join(f"{x:.1f},{y:.1f}" for x, y in points)}"/>'] if len(points) > 1 else []


def drawn(lib, points, theme):
    """A library in a chart: its points with a line, or only small dots"""
    color, shape = LOOKS.get(lib, ("us", "circle"))
    if lib in OTHERS:
        return [mark(shape, x, y, theme[color], theme, 3) for x, y in points]
    return line(points, theme[color], 3 if lib == US else 2) + [mark(shape, x, y, theme[color], theme, 5.5 if lib == US else 4.5) for x, y in points]


def level_chart(them, speeds, theme, away):
    """Speed and size of the output of every level, with a line for each library. What is too far to the left goes into `away`"""
    px = lambda r: LEFT + (r - R0) / (R1 - R0) * (W - LEFT - RIGHT)
    py, g = speed_scale(theme, speeds, (0.1, 1, 10, 100, 1000))
    g += ratio_scale(theme, "Ratio: smaller output →", [(px(r), f"{r:.1f}") for r in (2.4, 2.5, 2.6, 2.7, 2.8, 2.9)])
    by = defaultdict(list)
    for (lib, l), (speed, ratio) in them.items():
        if ratio >= R0:
            by[lib].append((l, px(ratio), py(speed)))
        else:
            away[lib, l].append(ratio)
    top = min(("isa-l", "zlib-ng"), key=lambda lib: min((y for l, _, y in by.get(lib, []) if l == 1), default=H))
    for lib in [lib for lib in reversed(LOOKS) if lib in by]:
        points = sorted(by[lib])
        g += drawn(lib, [p[1:] for p in points], theme)
        for l, x, y in points if lib not in OTHERS else ():
            if lib in ("ect", "zopfli"):
                near = abs(by["ect"][0][2] - by["zopfli"][0][2]) < 14 if len(by["ect"]) == len(by["zopfli"]) == 1 else False
                g.append(text(x - 10, y + 5 + (0 if not near else -4 if lib == "ect" else 5), called(lib), "end", "soft"))
            elif lib == "libdeflate+PRs" and l >= 10:  # They are almost above each other
                g.append(text(x - 9, y + 4 + (l - 11) * 4, str(l), "end", "soft"))
            elif (lib, l) not in (("libdeflate+PRs", 8), ("ferroflate", 5)):  # where the next level is almost the same
                above = lib == "libdeflate+PRs" and l < 9 or lib == "ferroflate" and l not in (7, 8, 9) or lib == top and l == 1  # where fewer other lines are
                g.append(text(x, y + (-9 if above else 18), str(l), "middle", "soft"))
    own = sorted(by[US])
    g += drawn(US, [p[1:] for p in own], theme)
    return g + [text(x + (9 if l >= 9 else 3), y - 10, str(l), "middle", "bold") for l, x, y in own]


def size_chart(by_size, theme):
    """Speed of decompression for each size of the data, with a line for each library"""
    level, wide = 6, (W - RIGHT - LEFT) / len(by_size)
    px = lambda n: LEFT + wide * (n + 0.5)
    libs = [lib for lib in (*reversed(LOOKS), US) if all((lib, level) in them for them in by_size.values())]
    py, g = speed_scale(theme, [them[lib, level][0] for them in by_size.values() for lib in libs], (100, 200, 500, 1000, 2000))
    g += ratio_scale(theme, "Size of the data", [(px(n), SIZES[s]) for n, s in enumerate(by_size)])
    for lib in libs:
        points = [(px(n), py(them[lib, level][0])) for n, them in enumerate(by_size.values())]
        if lib == "sirocco":  # mostly the best other one here, so it has a line and its name
            g += [*line(points, theme["other"], 1), text(points[0][0], points[0][1] - 9, called(lib), "middle", "soft")]
        g += drawn(lib, points, theme)
    return g


def panel(i, name, about, parts):
    parts = [text(LEFT, 24, name, kind="bold"), text(W - RIGHT, 24, about, "end", "soft"), *parts]
    return f'<g transform="translate({i % 2 * W} {HEAD + i // 2 * H})">{"".join(parts)}</g>'


def legend(theme, note, away, libs):
    """What is above all charts: the libraries, and a note. libs: all that the charts have"""
    x, out = LEFT, []
    for lib in [US] + [lib for lib in LOOKS if lib in libs and lib not in (*NAMED, *OTHERS)] + [lib for lib in OTHERS if lib in libs][:1]:
        color, shape = LOOKS.get(lib, ("us", "circle"))
        words = called(lib) if lib not in OTHERS else ", ".join(called(lib) for lib in OTHERS if lib in libs)
        out += [mark(shape, x + 6, 20, theme[color], theme, 5 if lib not in OTHERS else 3), text(x + 18, 25, words, kind="bold" if lib == US else "")]
        x += 44 + 7.4 * len(words)
    size = lambda r: f"{min(r):.2f}" if f"{min(r):.2f}" == f"{max(r):.2f}" else f"{min(r):.2f} to {max(r):.2f}"
    left_out = [f"{called(lib, l)} (ratio {size(r)})" for (lib, l), r in sorted(away.items())]
    if left_out:
        note += f": {' and '.join([*filter(None, [', '.join(left_out[:-1])]), left_out[-1]])}"
    return [*out, text(LEFT, 50, f"The numbers are levels. {note}. “Smallest”: no other library's output is as small.", kind="soft")]


def level_lines(data, theme, which):
    """Speed and size of the output: one chart for each CPU, and above it how zmash does at each level"""
    speeds, away = [v[0] for c in which for v in data[c]["c", 0].values() if v[1] >= R0], defaultdict(list)
    charts = []
    for i, c in enumerate(which):
        name, design, kind, _ = CPUS[c]
        parts = boxes(OUTPUT, [(str(l), beside(data[c], "c", 0, l)[0]) for l in LEVELS], theme) + level_chart(data[c]["c", 0], speeds, theme, away)
        charts.append(panel(i, name, ", ".join(w for w in (design, kind) if w not in name), parts))
    head = legend(theme, "Left of the charts", away, {lib for c in which for lib, _ in data[c]["c", 0]})
    return svg(2 * W, HEAD + (len(which) + 1) // 2 * H, "Speed and size of the output of every level, zmash beside other libraries", theme, head + charts)


def average_lines(data, theme):
    """The same for the average of all CPUs, and beside it the speed of decompression. All averages are geometric means"""
    mean = lambda xs: math.exp(sum(map(math.log, xs)) / len(xs))
    all_cpus, sizes, away = list(data.values()), (64, 256, 1024, 4096, 65536, 0), defaultdict(list)
    numbers = lambda *of: {k: tuple(mean([d[of][k][i] for d in all_cpus]) for i in (0, 1)) for k in all_cpus[0][of] if all(k in d[of] for d in all_cpus)}

    def factor(*of):
        """How many times as fast as what is best on each CPU"""
        them = [beside(d, *of)[0] for d in all_cpus]
        return mean([f for f in them if f < math.inf] or [math.inf])

    them = numbers("c", 0)
    parts = boxes(OUTPUT, [(str(l), factor("c", 0, l)) for l in LEVELS], theme) + level_chart(them, [v[0] for v in them.values() if v[1] >= R0], theme, away)
    charts = [panel(0, f"Compression, average of {len(data)} CPUs", "files of 1 MB", parts)]
    parts = boxes("Size, and times as fast as the best other library:", [(SIZES[s], factor("d", s, None)) for s in sizes], theme)
    charts.append(panel(1, f"Decompression, average of {len(data)} CPUs", "streams of zlib -6", parts + size_chart({s: numbers("d", s) for s in sizes}, theme)))
    return svg(2 * W, HEAD + H, AVERAGE, theme, legend(theme, "Left of the first chart", away, {lib for lib, _ in [*them, *numbers("d", 0)]}) + charts)


def lowest_first(theme, values):
    """Where a number of KB is in a chart, and what shows that"""
    s0, s1 = 0.7 * min(values), 1.4 * max(values)
    py = lambda s: H - BOTTOM - math.log(s / s0) / math.log(s1 / s0) * (H - TOP - BOTTOM)
    out = [text(0, 0, "← KB in use: less", "middle", "soft", f' transform="translate(14 {(TOP + H - BOTTOM) / 2}) rotate(-90)"')]
    for s in (n * 10**k for k in range(6) for n in (1, 2, 5)):
        if s0 < s < s1 and (s1 / s0 < 130 or str(s)[0] == "1"):
            out += [f'<path d="M{LEFT} {py(s):.1f}H{W - RIGHT}" stroke="{theme["grid"]}"/>', text(LEFT - 8, py(s) + 4, f"{s:,}", "end", "soft")]
    return py, out


def memory_by_level(them, whole, ratios, theme):
    """Memory in use and ratio of every level, with a line for each library. whole: the bytes of input behind the sizes of the output"""
    r0, r1 = 2 * ratios[0] - ratios[1] if whole > 1 << 20 else ratios[0] - 0.005, ratios[-1] + 0.065 if whole > 1 << 20 else ratios[-1] + 0.03
    px, by = lambda r: LEFT + (r - r0) / (r1 - r0) * (W - LEFT - RIGHT), defaultdict(list)
    shown = {(lib, l): (kb, whole / output) for (lib, l), (kb, output) in them.items() if (lib == US or lib in LOOKS) and whole / output >= r0}
    py, g = lowest_first(theme, [kb for kb, _ in shown.values()])
    g += ratio_scale(theme, "Ratio: smaller output →", [(px(r), f"{r:g}") for r in ratios])
    for (lib, l), (kb, r) in shown.items():
        by[lib].append((l, px(r), py(kb)))
    marks, words, taken = [], [], []
    for lib in [lib for lib in (US, *NAMED, *(lib for lib in LOOKS if lib not in NAMED)) if lib in by]:  # What comes first is on top
        points, own = sorted(by[lib]), lib == US
        marks[:0] = drawn(lib, [p[1:] for p in points], theme)
        for l, x, y in points[:1] + points[:0:-1] if lib not in OTHERS else ():
            if lib in NAMED:
                words.append(text(x - 10, y + 4, called(lib), "end", "soft"))
                taken += [(x - 10 - 13 * n, y + 4) for n in range(4)]
                continue
            y += -10 if own else 18
            if all(abs(x - a) >= 13 or abs(y - b) >= 12 for a, b in taken):  # where no other number is in the way, and no point of zmash
                taken.append((x, y))
                words.append(text(x, y, str(l), "middle", "bold" if own else "soft"))
        taken += [(x, y + 4) for _, x, y in points if own]
    g += marks + words
    least = {l: as_small(them, output) for (lib, l), (_, output) in them.items() if lib == US and l in LEVELS}
    return boxes("Level, and times less memory than others with output as small:", [(str(l), least[l][0] / them[US, l][0] if least[l] else math.inf) for l in LEVELS], theme) + g


def memory_by_size(tests, theme):
    """Memory in use of decompressors, with a line for each library"""
    names = [("d" + mode[1:], size, name if mode == "c" else "in pieces") for mode, size, name in MEMORY if mode != "cm"]
    columns = [(name, {lib: kb for (lib, _), (kb, _) in tests[mode, size].items() if lib == US or lib in LOOKS}) for mode, size, name in names]
    px = lambda n: LEFT + (W - RIGHT - LEFT) / len(columns) * (n + 0.5)
    py, g = lowest_first(theme, [kb for _, them in columns for kb in them.values()])
    g += ratio_scale(theme, "Size of the data (in pieces: 1 MB in pieces of 64 KB)", [(px(n), name) for n, (name, _) in enumerate(columns)])
    for lib in (*reversed(LOOKS), US):
        points = [(px(n), py(them[lib])) for n, (_, them) in enumerate(columns) if lib in them]
        g += drawn(lib, points, theme)
        if lib == "libslz":
            g.append(text(points[0][0], points[0][1] - 10, called(lib), "middle", "soft"))
    return boxes("Size, and times less memory than the best other library:", [(name, min(kb for lib, kb in them.items() if lib != US) / them[US]) for name, them in columns], theme) + g


def memory_lines(theme):
    tests, files, big = in_use(), 12, (2.5, 2.6, 2.7, 2.8, 2.9)
    small = f"4 KB. Left of the chart: zmash -1 (ratio {files * 4096 / tests['c', 4096][US, 1][1]:.2f})"
    charts = [
        ("Compression, all at once", "files of 1 MB", memory_by_level(tests["c", 1 << 20], files << 20, big, theme)),
        ("Compression in pieces of 64 KB", "files of 1 MB", memory_by_level(tests["cs", 1 << 20], files << 20, big, theme)),
        ("Compression, small data", small, memory_by_level(tests["c", 4096], files * 4096, (2.1, 2.15, 2.2, 2.25, 2.3), theme)),
        ("Decompression", "streams of zlib -6", memory_by_size(tests, theme)),
    ]
    head = legend(theme, "", {}, {lib for test in tests.values() for lib, _ in test})[:-1]
    head.append(text(LEFT, 50, "Lower is better. The numbers are levels. Below 1×, zmash needs more. “Smallest”: no other library's output is as small. x86-64, without input and output.", kind="soft"))
    return svg(2 * W, HEAD + 2 * H, MEMORY_WORDS, theme, head + [panel(i, *c) for i, c in enumerate(charts)])


# The charts of binary sizes: a column for each kind of CPU. The longest bar, where bars begin, and how high each one is
KINDS = {"x86-64": "x86-64", "arm64": "64-bit ARM"}
LONGEST, BARS, BAR = 300, 130, 25


def size_bars(name, sizes, theme):
    """KB of each library, the smallest first"""
    px, bottom = lambda s: BARS + s / LONGEST * (W - RIGHT - BARS - 40), 48 + BAR * len(sizes)
    out = [text(BARS, 24, name, kind="bold")]
    for s in range(0, LONGEST + 1, 50):
        out += [f'<path d="M{px(s):.1f} 44V{bottom}" stroke="{theme["grid"]}"/>', text(px(s), bottom + 17, str(s), "middle", "soft")]
    for n, (size, lib) in enumerate(sorted((v / 1000, k) for k, v in sizes.items())):
        y, end, own = 48 + BAR * n, px(min(size, LONGEST)), "bold" if lib == US else ""
        color = theme[LOOKS.get(lib, ("us" if own else "other",))[0]]
        out += [text(BARS - 10, y + 15, called(lib), "end", own), f'<path d="M{BARS} {y + 3}H{end - 4:.1f}a4 4 0 0 1 4 4v7a4 4 0 0 1 -4 4H{BARS}z" fill="{color}"/>']
        if size > LONGEST:
            out.append(f'<path d="M{end - 22:.1f} {y + 20}l8 -19" stroke="{theme["back"]}" stroke-width="4"/>')
        out.append(text(end + 7, y + 15, f"{size:.0f}", kind=own or "soft"))
    return out


def binary_sizes(theme):
    files, sizes = {"isal": "isa-l", "libdeflate-prs": "libdeflate+PRs"}, defaultdict(dict)
    for kind, lib, *numbers in (line.split("\t") for line in (ROOT / "bench/sizes.tsv").read_text().splitlines()[1:]):
        if numbers[0] != "-":
            sizes[kind][files.get(lib, lib)] = int(numbers[0])
    out = [text(LEFT, 25, "Size in KB (1,000 bytes): smaller is better", kind="bold")]
    out.append(text(LEFT, 47, "Each library with its own compiler settings, on Linux. A bar with a cut is longer than the scale.", kind="soft"))
    for i, (kind, cpu) in enumerate(KINDS.items()):
        out.append(f'<g transform="translate({i * W} 62)">{"".join(size_bars(f"The whole library, {cpu}", sizes[kind], theme))}</g>')
    return svg(2 * W, 139 + BAR * max(len(sizes[kind]) for kind in KINDS), SIZE_WORDS, theme, out)


MEMORY_WORDS = "Memory in use of every level and of decompression, for zmash and other libraries"
SIZE_WORDS = "Binary size of zmash and other libraries"
AVERAGE = "Average of all CPUs: speed and ratio of every level, and speed of decompression for each size, of zmash and other libraries"


def both(data):
    """The CPUs of each kind, for pictures and tables that are narrow enough to read"""
    arm = [c for c in data if CPUS[c][3] == "NEON"]
    return [("x86", "x86-64", {c: d for c, d in data.items() if c not in arm}), ("arm", "64-bit ARM", {c: data[c] for c in arm})]


def picture(name, words, up="", dark=None):
    return f'<picture><source media="(prefers-color-scheme: dark)" srcset="{dark or up}{name}-dark.svg"><img alt="{words}" src="{up}{name}.svg"></picture>'


def fill(path, parts):
    """Puts each part between its marks: <!-- cpus.py NAME --> and <!-- end -->"""
    page = path.read_text()
    for name, words in parts.items():
        page, n = re.subn(rf"(<!-- cpus\.py {name} -->\n).*?(<!-- end -->)", lambda m: f"{m[1]}{words}\n{m[2]}", page, flags=re.S)
        if n != 1:
            sys.exit(f"cpus.py: {path.name} has the marks of {name} {n} times")
    path.write_text(page)


def main():
    if sys.argv[1:2] == ["add"] and len(sys.argv) > 3 and sys.argv[2] in ("files", "memory"):
        return (add_files if sys.argv[2] == "files" else add_memory)(sys.argv[3:])
    if sys.argv[1:3] == ["add", "dna"] and len(sys.argv) > 4 and sys.argv[3] in CPUS:
        return add_dna(sys.argv[3], sys.argv[4:])
    if sys.argv[1:3] == ["add", "sizes"] and len(sys.argv) == 5 and sys.argv[3] in KINDS:
        return add_sizes(*sys.argv[3:])
    if sys.argv[1:2] == ["add"] and len(sys.argv) > 3 and sys.argv[2] in CPUS:
        return add(sys.argv[2], sys.argv[3:])
    if sys.argv[1:]:
        sys.exit(__doc__)
    data = {c: load(c) for c in CPUS if (DATA / f"{c}.tsv").exists()}
    full = complete(data)
    first = [c for c in ("zen5", "alderlake", "m4", "n2") if c in data]
    rest = [c for c in data if c not in first]
    for kind, theme in THEMES.items():
        for cpus, _, those in both(data):
            (ROOT / f"docs/cpus-{cpus}{kind}.svg").write_text(grid(those, theme))
        for name, which in ("levels", first), ("levels-more", rest):
            (ROOT / f"docs/{name}{kind}.svg").write_text(level_lines(data, theme, which))
        (ROOT / f"docs/average{kind}.svg").write_text(average_lines(full, theme))
        (ROOT / f"docs/memory{kind}.svg").write_text(memory_lines(theme))
        (ROOT / f"docs/sizes{kind}.svg").write_text(binary_sizes(theme))
    some = {("libslz", 1), ("isa-l", 0), ("isa-l", 1), ("isa-l", 3), ("zlib-ng", 1), ("zlib", 6), ("libdeflate+PRs", 1), ("ect", 9), ("zopfli", 15)} | {("libdeflate+PRs", l) for l in (2, 5, 6, 7, 9, 10, 12)}
    some |= {("sirocco", l) for l in (1, 6, 9)} | {("zenflate", l) for l in (9, 15, 30)} | {("lastpng-deflate", l) for l in (1, 2, 6)}
    some |= {("zlib-turbo", l) for l in (1, 6, 12)} | {("zflate", l) for l in (1, 6, 12)} | {("ferroflate", l) for l in (1, 4, 7, 9, 10)}
    grid_words, lines_words = "How many times as fast zmash is as the best other library, for each task and CPU", "Speed and ratio of every level of zmash and other libraries, with a chart for each CPU"
    grids = lambda up: "\n\n".join(f"**{name}**\n\n{picture(f'cpus-{cpus}', f'{grid_words}, {name}', up)}" for cpus, name, _ in both(data))
    few = {c: data[c] for c in SOME if c in data}
    those = f"all {len(data)} CPUs" if len(full) == len(data) else f"the {len(full)} CPUs on which all of these libraries were timed"
    average = f"The average of {those}, in which each one counts the same (geometric mean):\n\n"
    parts = {
        "cpus": grids(""), "levels": picture("levels", lines_words), "level table": all_levels(few, some),
        "decoding table": decoding(few, 0), "machines": machines(data), "small table": small(data),
    }  # fmt: skip
    fill(ROOT / "docs/design.md", parts)
    parts = {
        "average": average + picture("average", AVERAGE, "docs/"), "goals": to_beat(full), "improve": improve(data), "cpus": grids("docs/"), "factors": "\n\n".join(factors(those) for _, _, those in both(data)), "levels": picture("levels", lines_words, "docs/") + "\n\n" + picture("levels-more", lines_words, "docs/"),
        "level table": all_levels(data), "files": files_alone(data), "smallest": smallest(), "memory": picture("memory", MEMORY_WORDS, "docs/") + "\n\n" + memory(), "decoding table": decoding(data, 0), "small decoding table": "\n\n".join(f"{SIZES[s]}:\n\n{decoding(data, s)}" for s in (64, 1024, 4096)), "machines": machines(data),
        "sequencing decoding table": sequencing(data, "d"), "sequencing level table": sequencing(data, "c"),
    }  # fmt: skip
    fill(ROOT / "RESULTS.md", parts)
    fill(ROOT / "docs/targets.md", {"weakest": weakest(data), "hungriest": hungriest(), "limits": limits_and_unsafe()})
    # crates.io shows the README, too, and there, the address of a picture for dark mode has to be complete.
    there = "docs/", "https://raw.githubusercontent.com/ptweezy/zmash/main/docs/"
    fill(ROOT / "README.md", {"average": average + picture("average", AVERAGE, *there), "levels": picture("levels", lines_words, *there), "memory": picture("memory", MEMORY_WORDS, *there), "sizes": picture("sizes", SIZE_WORDS, *there)})


if __name__ == "__main__":
    main()
