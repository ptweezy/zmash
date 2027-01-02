#!/usr/bin/env python3
"""results.py [OPTION...] [DIR] - writes a page of the full benchmark, and its pictures, from the numbers that run.py has collected in
DIR. RESULTS.md is another page, which cpus.py makes.

  -n NAME  the library that is compared with all others. Default: zmash
  -o FILE  where to write the page. Default: full.md in this checkout. The pictures go to docs/ beside it.
  -s DIR   the sources of the other libraries, to count their unsafe code. Default: $BENCH_DATA/libraries/src

DIR is $BENCH_DATA/results/COMMIT by default, like in run.py.
"""
import csv, datetime, getopt, glob, math, os, re, sys
from collections import defaultdict

import chart, run, unsafe

MACHINES = {"zen5": "Zen 5", "alderlake": "Alder Lake", "m4": "Apple M4", "m1": "Apple M1"}  # others go by their CPU's name
MAIN = {"libdeflate": "libdeflate", "isa-l": "ISA-L", "zlib": "zlib"}  # the most similar ones have columns of their own
BEST = "the best other"
BY_FILE = "d-whole", "d-made", "c-whole", "c-kinds", "c-full"  # tests with a table that has every file in it
FEW = 6  # tables with more rows than this have all machines in one line, and each for itself in a fold
WIN = 1.03  # less can come from where the linker happens to put a loop
SAME = 1.001  # up to 0.1% more output still counts as the same size
WHOLE = 1 << 30  # stands for the size of a whole file

SILESIA = "The complete files of the Silesia corpus: 5 to 51 MB each, 212 MB together."
FILES_1M = "1 MiB from the middle of each file of the Silesia corpus"
KINDS = "1 MiB each of other things that people compress, some of them unusual."
OLD = (
    "What x86 CPUs get that have nothing newer than SSE2, and more or less what all others get for which a library has no code "
    "of their own. The libraries only see such a CPU here (`bench -x 1`), but it is still this one that runs the code."
)
PIECES = "The files of 1 MB as streams: input and room for the output come in pieces of"
TESTS = {  # what they are called, and what one has to know about them
    "d-whole": ("files of 1 MB", f"{FILES_1M}, compressed by zlib -6, libdeflate -12, libdeflate -1 and ISA-L -1."),
    "d-full": ("large files", SILESIA),
    "d-kinds": ("other kinds of data", KINDS),
    "d-made": (
        "streams of many compressors",
        "The files of 1 MB again. Every compressor makes other kinds of blocks. ISA-L -10 is its fastest level with static "
        'codes. "shapes" are streams that are valid, but that no usual compressor makes: a single block (1), blocks of 100 '
        "symbols (2), no matches (3), codes of up to 15 bits (4), and a flush every 1000 bytes (5).",
    ),
    "d-one-block": ("one huge block", "The complete files of the Silesia corpus, each as a single block."),
    "d-zlib": ("zlib format", "With its header and Adler-32 checksum."),
    "d-gzip": ("gzip format", "With its header and CRC-32 checksum."),
    "d-new": (
        "with a new decompressor each time",
        "Programs that only call a library now and then also pay for making its context and for freeing it. In all other "
        "tests, one context does everything. Pieces of the files of 1 MB, compressed by zlib -6.",
    ),
    "ds-64k": ("in pieces of 64 KB", f"{PIECES} 64 KB."),
    "ds-4k": ("in pieces of 4 KB", f"{PIECES} 4 KB."),
    "c-whole": ("files of 1 MB", f"{FILES_1M}."),
    "c-full": ("large files", SILESIA),
    "c-kinds": ("other kinds of data", KINDS),
    "c-max": ("the smallest output", "The files of 1 MB, beside the compressors that take as long as they like."),
    "c-max-kinds": ("the smallest output, other kinds of data", KINDS),
    "c-max-1024": ("the smallest output, pieces of 1 KB", "From all over the files of 1 MB."),
    "c-new": ("1 KB with a new compressor each time", "What it takes to make its context and to free it counts, too."),
    "cs-64k": ("in pieces of 64 KB", f"{PIECES} 64 KB."),
    "cs-1k": (
        "messages of 1 KB",
        "The files of 1 MB, sent in parts of 1 KB. Behind each part is a flush, so that whoever gets it can use it at once.",
    ),
    "c-stored": (
        "level 0",
        "It only stores the data, without compressing it. With small pieces, a call takes a few nanoseconds, and then it "
        "matters where code and data happen to lie in memory: copies of the same library were up to a quarter apart.",
    ),
    "k-0": ("CRC-32", ""),
    "k-1": ("Adler-32", ""),
    "d-plain": ("old x86 CPUs", f"{OLD} Pieces of the files of 1 MB, compressed by zlib -6."),
    "c-plain": ("old x86 CPUs", f"{OLD} Pieces of 64 KB from the files of 1 MB."),
    "kplain-0": ("CRC-32, old x86 CPUs", OLD),
    "kplain-1": ("Adler-32, old x86 CPUs", OLD),
}
for mode in "dc":
    TESTS |= {f"{mode}-{s}": (f"{s} bytes" if s < 1024 else f"{s >> 10} KB", "") for s in run.SMALL}
AREAS = {  # the rows of the summary: what they are called, and which tests they are about
    "Decompression, 1 MB and more": ["d-whole", "d-full", "d-kinds", "d-made", "d-one-block"],
    "Decompression, 64 bytes to 64 KB": [*(f"d-{s}" for s in run.SMALL), "d-new"],
    "Decompression of zlib and gzip data": ["d-zlib", "d-gzip"],
    "Decompression in pieces": ["ds-64k", "ds-4k"],
    "Compression, 1 MB and more": ["c-whole", "c-full", "c-kinds"],
    "Compression, 64 bytes to 64 KB": [*(f"c-{s}" for s in run.SMALL), "c-new"],
    "Compression to the smallest output": ["c-max", "c-max-kinds", "c-max-1024"],
    "Compression in pieces": ["cs-64k", "cs-1k"],
    "Level 0, which only stores": ["c-stored"],
    "CRC-32 and Adler-32": ["k-0", "k-1"],
    "All of these on old x86 CPUs": ["d-plain", "c-plain", "kplain-0", "kplain-1"],
}
CRATES = {  # whose unsafe code is counted: where its sources are, and what it does
    "zlib-rs": ("zlib-rs/zlib-rs", "decoder, encoder, checksums"),
    "libz-rs-sys": ("zlib-rs/libz-rs-sys", "the C interface of zlib-rs"),
    "miniz_oxide": ("miniz_oxide/miniz_oxide", "decoder, encoder, Adler-32"),
    "zune-inflate": ("zune-image/crates/zune-inflate", "decoder"),
    "fdeflate": ("fdeflate", "decoder, encoder"),
    "sirocco": ("sirocco", "decoder, encoder"),
    "zenflate": ("zenflate", "decoder, encoder, checksums"),
    "lastpng-deflate": ("lastpng/deflate", "encoder"),
    "zflate": ("zflate", "decoder, encoder, checksums"),
    "ferroflate": ("ferroflate", "decoder, encoder"),
    "crc32fast": ("crc32fast", "CRC-32"),
    "simd-adler32": ("simd-adler32", "Adler-32"),
}
SETTINGS = {  # of sizes.py
    "own": "a C program, with each project's own settings",
    "O2": "a C program, with -O2 for all",
    "O3": "a C program, with -O3 for all",
    "rust": "a Rust program",
}
NOTHING, UNKNOWN = "not there yet", "not measured"
INTRO = {
    "Decompression": "MB/s are 1,000,000 bytes of output per second.",
    "Compression": "MB/s are 1,000,000 bytes of input per second. In brackets is the level of the other library: always its "
    "fastest one whose output isn't larger.",
    "Checksums": "MB/s are 1,000,000 bytes per second, for pieces of different sizes from all over a file of 1 MiB.",
    "Binary size": "What a library adds to a program, in KB of 1,000 bytes. A small static C program that only decompresses, only "
    "compresses, or does both gets larger by this much. What it can't reach is left out, but not the versions of the code for "
    'other CPUs, from which a library picks one at run time. "All of it" is the code and the read-only data in the complete '
    "shared library. In a C program, zlib-rs brings Rust's standard library along, and on Linux 7-Zip that of C++. The Rust "
    "program is what `cargo build --release` makes if nobody changes its settings, and its format is zlib.",
    "Memory": "The most KB of 1,000 bytes that a library needs for a file, with its context, but without the file and the room "
    "for the output: for all of it at once, or in pieces of 64 KB. Measured with a file of 1 MB (`mozilla`) by "
    "`bench/memory.c`. The levels are in brackets.",
    "Unsafe code": "Counted by `bench/unsafe.py`, without tests, comments and strings.",
}


# ---- Texts


def number(x):
    return f"{x:,.0f}" if x >= 100 or x == int(x) else f"{x:.1f}" if x >= 10 else f"{x:.2f}"


def times(x):
    return f"{x:.2f}" if x < 9.95 else f"{x:,.0f}"


def title_of(name):
    return {"c": "Compression, ", "d": "Decompression, ", "k": ""}[name[0]] + TESTS[name][0]


def outcome(x):
    return "loss" if x < 1 / WIN else "win" if x > WIN else "tie"


def verdict(x):
    return "win: none as small" if x == float("inf") else f"**{times(x)} loss**" if outcome(x) == "loss" else f"{times(x)} {outcome(x)}"


def mean(factors):
    """The geometric mean. Infinite ones, where nothing is as small, only count if there are no others."""
    logs = [math.log(f) for f in factors if f != float("inf")]
    return math.exp(sum(logs) / len(logs)) if logs else float("inf")


def spread(factors):
    """Many comparisons in a few words"""
    if len(set(factors)) == 1:
        return verdict(factors[0])
    many = {"loss": "losses", "tie": "ties", "win": "wins"}
    counts = [(o, sum(outcome(f) == o for f in factors)) for o in many]
    words = [f"{n} {o if n == 1 else many[o]}" for o, n in counts if n]
    if counts[0][1]:
        words[0] = f"**{words[0]}**"
    finite = sorted(f for f in factors if f != float("inf"))
    ends = list(dict.fromkeys(times(f) for f in (finite[:1] + finite[-1:])))
    text = f"{', '.join(words)}: {' to '.join(ends)}" + f", mean {times(mean(finite))}" * (len(ends) > 1)
    return text + ", or none as small" * (len(finite) < len(factors))


def together(factors):
    """The same comparison on several machines, in as few words as possible"""
    kinds = {outcome(f) for f in factors}
    low, high = times(min(factors)), times(max(factors))
    if len(kinds) > 1 or float("inf") in factors:
        return spread(factors)
    text = f"{low}{f' to {high}' * (low != high)} {kinds.pop()}"
    return f"**{text}**" if "loss" in text else text


def size_text(size):
    return "whole files" if size == WHOLE else f"{size} byte{'s' * (size > 1)}" if size < 1024 else f"{size >> 10} KB"


def listed(names):
    return ", ".join(names[:-1]) + " and " * (len(names) > 1) + names[-1]


def table(head, rows):
    lines = [head, ["---" if i == 0 or h in ("CPU", "compilers", "what it is") else "---:" for i, h in enumerate(head)], *rows]
    return "\n".join("| " + " | ".join(map(str, r)) + " |" for r in lines) + "\n"


def fold(title, text):
    return f"<details><summary>{title}</summary>\n\n{text}\n</details>\n"


# ---- Numbers


def load(folder, name):
    """All parts of a test together, in run.read's form"""
    d = defaultdict(dict)
    file, _, sum = name.partition("-") if name[0] == "k" else (name, "", "")
    for path in glob.glob(f"{folder}/{file}.[0-9]*.tsv"):
        for (lib, level), cells in run.read(path).items():
            if not sum:
                d[lib, level].update(cells)
            elif level == int(sum):
                d[lib, 0].update(cells)
    return d


def all_cases(d):
    return sorted(set().union(*d.values()))


class Row:
    """Our library at one level for some cases of a test on one machine, beside the most similar ones and the best of all
    others. Each of them takes part with its fastest level whose output isn't larger."""

    def __init__(self, d, us, cases, level=0):
        time, bytes, size = run.total({c: d[us, level][c] for c in cases})
        self.speed, self.ratio = bytes / time * 1000, bytes / size if size else 0
        others = {}
        for key, cells in d.items():
            if key[0] != us and all(c in cells for c in cases):
                t, _, s = run.total({c: cells[c] for c in cases})
                others[key] = t / time if s <= size * SAME else float("inf")
        self.against = {}  # {who: (how many times as fast we are, (library, level))}. Infinite: nothing of it is as small
        for who in [*MAIN, BEST]:
            own = {k: f for k, f in others.items() if who in (k[0], BEST)}
            if own:
                best = min(own, key=own.get)
                self.against[who] = own[best], best

    def factor(self):
        return self.against[BEST][0] if BEST in self.against else float("inf")

    def cell(self, who, level=False):
        if who not in self.against:
            return "-"
        factor, (lib, q) = self.against[who]
        name = f"{lib if who == BEST else ''}{f' -{q}' * level}".strip()
        return verdict(factor) + f" ({name})" * (bool(name) and factor != float("inf"))


def compare(data, us, group, level=0):
    """{row: {machine: Row}}, where group tells the row of a case (file, size, stream)"""
    rows = defaultdict(dict)
    for machine, d in data.items():
        groups = defaultdict(list)
        for c in all_cases(d):
            groups[group(c)].append(c)
        for row, cases in groups.items():
            if all(c in d.get((us, level), {}) for c in cases):
                rows[row][machine] = Row(d, us, cases, level)
    return rows


def best_others(d, us, main=False):
    """What the best levels of other libraries are up against: {(library, level): (MB/s, ratio, factor, our level)}. Best are
    those that no other one beats on both speed and size; the factor is that of our fastest level that is as small. main:
    all levels of the most similar ones, too."""
    cases = all_cases(d)
    full = {k: run.total(v) for k, v in d.items() if len(v) == len(cases)}
    out = {}
    best = run.frontier({k: v for k, v in full.items() if k[0] != us})
    for k in dict.fromkeys([*[k for lib in MAIN for k in sorted(full) if k[0] == lib and main], *best]):
        time, bytes, size = full[k]
        ours = min(((v[0], level) for (lib, level), v in full.items() if lib == us and v[2] <= size * SAME), default=(0, None))
        out[k] = bytes / time * 1000, bytes / size, ours[0] and time / ours[0], ours[1]
    return out


# ---- The section of a test


def has_levels(name):
    return name[0] == "c" and name != "c-stored"


def rows_of(name):
    """What the rows of a test's table are, and to which one a case belongs"""
    if name in ("d-whole", "d-made"):
        return "Stream", lambda c: c[2]
    if name[0] == "k" or name in ("d-zlib", "d-gzip", "d-new", "d-plain", "c-stored") or name[2:].isdigit():
        return "Size", lambda c: c[1] or WHOLE
    return "File", lambda c: c[0]


def comparisons(name, data, us):
    """All rows of a test's table: {row: {machine: Row}}"""
    if not has_levels(name):
        return compare(data, us, rows_of(name)[1])
    ours = sorted({level for d in data.values() for lib, level in d if lib == us and level})  # level 0 has a test of its own
    rows = {level: compare(data, us, lambda c: "all", level).get("all") for level in ours}
    return {level: by for level, by in rows.items() if by}


def worst(by):
    return min(row.factor() for row in by.values())


def in_order(kind, rows):
    """Sizes in their order, and all others by how badly they do"""
    return sorted(rows) if kind == "Size" else sorted(rows, key=lambda r: worst(rows[r]))


def name_of(kind, row):
    return size_text(row) if kind == "Size" else row


def beside_all(kind, rows):
    """A table with a line for each row and machine, and columns for the most similar ones and the best of all others"""
    lines = []
    for row in in_order(kind, rows):
        for i, (m, r) in enumerate(rows[row].items()):
            lines.append([name_of(kind, row) if i == 0 else "", MACHINES[m], number(r.speed), *(r.cell(who) for who in [*MAIN, BEST])])
    return table([kind, "CPU", "MB/s", *MAIN.values(), BEST], lines)


def beside_each(by, level=False):
    """The cells of a row with all machines in it: beside each library of MAIN, and beside the best of all others"""
    cells = []
    for who in [*MAIN, BEST]:
        against = [row.against[who] for row in by.values() if who in row.against]
        names = {f"{lib if who == BEST else ''}{f' -{q}' * level}".strip() for factor, (lib, q) in against if factor != float("inf")} - {""}
        cells.append(together([factor for factor, _ in against]) + f" ({' or '.join(sorted(names))})" * (0 < len(names) < 3) if against else "-")
    return cells


def speeds(name, data, us, rows):
    """All tables of a test without levels"""
    kind = rows_of(name)[0]
    if len(rows) <= FEW or len(data) == 1:
        text = beside_all(kind, rows) + "\n"
    else:
        lines = [[name_of(kind, row), *beside_each(rows[row])] for row in in_order(kind, rows)]
        text = table([kind, *MAIN.values(), BEST], lines) + "\n" + fold("Each CPU for itself, and MB/s", beside_all(kind, rows))
    if name in BY_FILE:
        text += fold("File by file", beside_all("File", compare(data, us, lambda c: c[0])))
    return text


def levels(name, data, us, rows):
    """All tables of a test with levels"""
    lines = [[level, f"{next(iter(by.values())).ratio:.3f}", *beside_each(by, True)] for level, by in rows.items()]
    text = table(["Level", "ratio", *MAIN.values(), BEST], lines) + "\n"

    for m, d in data.items():
        mine = {level: by[m] for level, by in rows.items() if m in by}
        lines = [[level, f"{r.ratio:.3f}", number(r.speed), *(r.cell(who, True) for who in [*MAIN, BEST])] for level, r in mine.items()]
        inside = table(["Level", "ratio", "MB/s", *MAIN.values(), BEST], lines)

        lines = []
        for (lib, level), (speed, ratio, factor, ours) in best_others(d, us, True).items():
            lines.append([f"{lib} -{level}", f"{ratio:.3f}", number(speed), f"{verdict(factor)} (-{ours})" if factor else "**loss: none as small**"])
        inside += f"\nThe other way round: the others' best levels, and the fastest one of {us} whose output is as small.\n\n"
        inside += table(["Library and level", "ratio", "MB/s", us], lines)

        if name in BY_FILE:
            files = {level: compare({m: d}, us, lambda c: c[0], level) for level in mine}
            order = sorted(set().union(*files.values()), key=lambda f: min(worst(r[f]) for r in files.values() if f in r))
            lines = [[f, *(verdict(r[f][m].factor()) if f in r else "-" for r in files.values())] for f in order]
            inside += "\nEvery file at every level, beside the best other.\n\n" + table(["File", *(f"-{level}" for level in files)], lines)
        text += fold(f"More for {MACHINES[m]}", inside)
    return text


def section_of(name, data, us, rows):
    title, words = TESTS[name]
    text = (levels if has_levels(name) else speeds)(name, data, us, rows)
    return f"### {title[0].upper()}{title[1:]}\n\n" + f"{words}\n\n" * bool(words) + text + "\n"


def small_sizes(data, us, rows):
    """d-64 to d-65536 have one table for all of them"""
    there = [name for name in (f"d-{s}" for s in run.SMALL) if name in data]
    if not there:
        return ""
    text = "### 64 bytes to 64 KB\n\nPieces from all over the files of 1 MB, compressed by zlib -6 and libdeflate -12.\n\n"
    return text + beside_all("Size", {size: by for name in there for size, by in rows[name].items()}) + "\n"


# ---- Pictures


def decompression(data, us):
    """How many times as fast as zlib they decompress streams of zlib -6, from small to large ones, for each machine"""
    sizes = {f"d-{s}": s for s in run.SMALL} | {"d-whole": 1 << 20}
    panels = {}
    for name, size in sizes.items():
        for m, row in compare(data.get(name, {}), us, lambda c: c[2]).get("zlib-6", {}).items():
            if "zlib" in row.against:
                lines = panels.setdefault(MACHINES[m], {who: [] for who in (us, *MAIN, BEST)})
                times_zlib = row.against["zlib"][0]
                lines[us].append((size, times_zlib))
                for who, (factor, _) in row.against.items():
                    lines[who].append((size, times_zlib / factor))
    title = f"Decompression with {us} and other libraries, compared with zlib"
    names = [us, *MAIN.values(), BEST]
    x_ticks = {s: size_text(s).replace(" bytes", " B") if s < 1 << 20 else "1 MB" for s in sizes.values()}
    return panels and chart.draw(title, "size of the output", "times as fast as zlib", panels, names, x_ticks, start=0)


def compression(data, us):
    """How fast they compress and how well at all levels, for each machine"""
    panels, labels = {}, {}
    for m, d in data.get("c-whole", {}).items():
        full = {k: run.total(v) for k, v in d.items() if len(v) == len(all_cases(d)) and k != (us, 0)}
        libs = [us, *MAIN, *sorted({lib for lib, _ in full} - {us, *MAIN})]
        levels = {lib: sorted(level for name, level in full if name == lib) for lib in libs}
        points = {k: (bytes / time * 1000, bytes / size) for k, (time, bytes, size) in full.items()}
        panels[MACHINES[m]] = {lib: [points[lib, level] for level in levels[lib]] for lib in libs}
        labels[MACHINES[m]] = {lib: {0: lib} for lib in libs[4:]} | {us: {levels[us].index(q): f"-{q}" for q in levels[us][:1] + levels[us][-1:]}}
    title = f"Speed and compression ratio of {us} and other libraries"
    return panels and chart.draw(title, "MB/s", "compression ratio", panels, [us, *MAIN.values(), "others"], labels=labels)


PICTURES = (
    ("Decompression", decompression, "How many times as fast as zlib each library decompresses what zlib -6 makes of the files of 1 MB, and of pieces of them."),
    ("Compression", compression, "All levels with the files of 1 MB: the farther up and to the right, the better."),
)


# ---- Summaries


def factors_of(names, rows):
    """All numbers of these tests: beside each library of MAIN, and beside the best of all others"""
    measured = [row for n in names for by in rows.get(n, {}).values() for row in by.values()]
    return [[row.against[who][0] for row in measured if who in row.against] for who in [*MAIN, BEST]]


def areas(rows):
    """The table on top, with the worst results first"""
    lines = []
    for title, names in AREAS.items():
        factors = factors_of(names, rows)
        if factors[-1]:
            lines.append((min(factors[-1]), [title, *(spread(f) if f else "-" for f in factors)]))
    return [line for _, line in sorted(lines, key=lambda x: x[0])]


def test_by_test(data, rows):
    """All tests, with all machines in one line"""
    lines = []
    for name in data:
        factors = factors_of([name], rows)
        lines.append((mean(factors[-1]), [title_of(name), *(spread(f) if f else "-" for f in factors)]))
    return [line for _, line in sorted(lines, key=lambda x: x[0])]


def by_cpu(machines, data, us, rows):
    """All tests on each machine, beside the best of all others"""
    lines = []
    for name, by in data.items():
        cells = {}
        for m, d in by.items():
            mine = {row: r[m].factor() for row, r in rows[name].items() if m in r}
            if has_levels(name):
                level = min(mine, key=mine.get)
                others = [o[2] for o in best_others(d, us).values()]
                cells[m] = mine[level], f"{verdict(mine[level])} (level {level}); beats {sum(f > WIN for f in others)} of {len(others)}"
            else:
                cells[m] = mean(mine.values()), verdict(mean(mine.values()))
        lines.append((min(f for f, _ in cells.values()), [title_of(name), *(cells[m][1] if m in cells else "-" for m in machines)]))
    return [line for _, line in sorted(lines, key=lambda x: x[0])]


def smallest(data, us):
    """Lines about who makes the smallest output, for the second table"""
    lines = []
    for name, what in (("c-max", "files of 1 MB"), ("c-max-kinds", "other kinds of data"), ("c-max-1024", "pieces of 1 KB")):
        if name not in data:
            continue
        d = next(iter(data[name].values()))
        n, best = len(all_cases(d)), {}  # {library: (ratio, level)}
        for (lib, level), cells in d.items():
            if len(cells) == n:
                _, bytes, size = run.total(cells)
                best[lib] = max(best.get(lib, (0, 0)), (bytes / size, level))
        mine = best.pop(us, (0, "none"))
        order = sorted(best, key=best.get, reverse=True)
        top = best[order[0]][0]
        word = "win" if mine[0] > top * SAME else "**loss**" if mine[0] * SAME < top else "tie"
        show = lambda lib: f"{best[lib][0]:.3f} (-{best[lib][1]})" if lib in best else "-"
        others = ", ".join(f"{lib} {show(lib)}" for lib in [lib for lib in order if lib not in MAIN][:2])
        lines.append([f"Best compression ratio, {what}", f"{mine[0]:.3f} (-{mine[1]})", *map(show, MAIN), others, word])
    return lines


def binary_sizes(folder, us, complete):
    """The section about binary sizes, and lines for the second table. A library that isn't complete can't win there."""
    text, short, names = "", [], {file: lib for lib, file in run.FILES.items()}
    for path in sorted(glob.glob(f"{folder}/*/sizes.1.tsv"), reverse=True):
        with open(f"{os.path.dirname(path)}/machine.txt") as f:
            cpu = "x86-64" if "x86_64" in f.read() else "ARM64"
        rows = defaultdict(dict)
        with open(path, newline="") as f:
            for settings, file, *sizes in csv.reader(f, delimiter="\t"):
                rows[settings][names.get(file, file)] = [int(x) if x.isdigit() else None for x in sizes]
        for settings, title in SETTINGS.items():
            if not (libs := rows[settings]):
                continue
            columns = {"a program that decompresses": 2, "compresses": 1, "does both": 3} | ({"all of it": 0} if settings != "rust" else {})
            order = sorted(libs, key=lambda lib: (libs[lib][2] or 1e9, libs[lib][1] or 0, lib))
            lines = [[lib, *(f"{x / 1000:.1f}" if x else "-" for x in (libs[lib][i] for i in columns.values()))] for lib in order]
            t = table(["Library", *columns], [[f"**{x}**" for x in line] if line[0] == us else line for line in lines])
            text += f"{cpu}, {title}:\n\n{t}\n" if settings in ("own", "rust") else fold(f"{cpu}, {title}", t)
        text += "\n"
        libs = {lib: v for lib, v in rows["own"].items()}
        for column, what in ((0, "KB of code and data in all"), (2, "KB added to a C program that decompresses"), (3, "KB added to one that also compresses")):
            size = {lib: v[column] for lib, v in libs.items() if v[column]}
            show = lambda lib: f"{size[lib] / 1000:.1f}" if lib in size else "-"
            smaller = [MAIN.get(lib, lib) for lib in sorted(size, key=size.get) if size[lib] < size.get(us, 0)]
            done = "win" if len(size) > 1 else UNKNOWN
            word = f"**loss** to {listed(smaller)}" if smaller else done if us in size and (complete or column == 2) else NOTHING
            others = ", ".join(f"{lib} {show(lib)}" for lib in sorted((lib for lib in size if lib not in [us, *MAIN]), key=size.get)[:2])
            short.append([f"{what}, {cpu}", *map(show, [us, *MAIN]), others, word])
    return text, short


def by_level(needs):
    """What the levels of a compressor need, from [(level, bytes)]. Levels that need about the same share a number."""
    ranges = []  # [first level, last level, most bytes]
    for level, size in sorted(needs):
        if ranges and abs(size / ranges[-1][2] - 1) < 0.05:
            ranges[-1][1:] = level, max(size, ranges[-1][2])
        else:
            ranges.append([level, level, size])
    levels = lambda a, b: f" (-{a}{f' to -{b}' * (b > a)})"
    return ", ".join(f"{number(size / 1000)}{levels(a, b) * (len(ranges) > 1)}" for a, b, size in ranges) or "-"


def memory(folder, us):
    """The section about memory"""
    lines, names = [], defaultdict(lambda: defaultdict(list))
    for path in sorted(glob.glob(f"{folder}/*/memory.1.tsv"), reverse=True)[:1]:  # it is about the same everywhere
        with open(path, newline="") as f:
            for lib, mode, level, _, heap, stack, _, _ in csv.reader(f, delimiter="\t"):
                names[lib][mode].append((int(level), int(heap) + int(stack)))
    for lib, needs in names.items():
        lines.append((needs["d"] or [(0, float("inf"))], [f"**{lib}**" if lib == us else lib, *(by_level(needs[mode]) for mode in ("d", "ds", "c", "cs"))]))
    return table(["Library", "to decompress", "in pieces", "to compress", "in pieces"], [line for _, line in sorted(lines)]) if lines else ""


def unsafe_code(sources, us, compresses):
    """The section about unsafe code, and a line for the second table"""
    crates = {us: unsafe.crate(run.ROOT), f"{us}'s C interface": unsafe.crate(f"{run.ROOT}/capi")}
    what = {us: "decoder, encoder, checksums" if compresses else "decoder, checksums"}
    for name, (folder, about) in CRATES.items():
        if os.path.isdir(f"{sources}/{folder}"):
            crates[name], what[name] = unsafe.crate(f"{sources}/{folder}"), about
    total = {name: unsafe.total(modules) for name, modules in crates.items()}
    part = {name: f"{number(n['lines'])} of {number(n['code'])}" for name, n in total.items()}
    head = ["Crate", "blocks", "functions", "traits", "lines in them, of all lines of code", "", "what it is"]
    lines = [[name, n["blocks"], n["functions"], n["traits"], part[name], f"{n['lines'] / n['code'] * 100:.1f}%", what.get(name, "")] for name, n in total.items()]
    text = table(head, lines) + "\n"
    modules = [[m, n["blocks"], n["functions"], n["traits"], n["lines"]] for m, n in crates[us].items() if n["lines"]]
    text += f"Where it is in {us}:\n\n" + table(["Module", "blocks", "functions", "traits", "lines"], modules)
    others = {name: n["lines"] for name, n in total.items() if "decoder" in what.get(name, "") and name != us}
    less = [name for name, n in others.items() if n < total[us]["lines"]]
    word = f"**loss** to {listed(less)}" if less else "win" if others else ""
    return text, [["Lines of unsafe code", part[us], *["in C"] * len(MAIN), ", ".join(f"{name} {part[name]}" for name in others), word]]


# ---- How it was measured


def machine_info(folder):
    """The CPU, its compilers and {library: version}, from what machine.sh and `bench -i` have said"""
    with open(f"{folder}/machine.txt") as f:
        lines = f.read().splitlines()
    cpu = next((line.split(": ", 1)[1] for line in lines if line.startswith("Model name:")), lines[0])
    cpu = re.sub(r"\((?:R|TM)\)|\d+th Gen |\d+-Core Processor| w/ .*", "", cpu).strip()
    compilers = [f"{m[1]} {m[2]}" for line in lines if (m := re.search(r"((?:Apple )?clang|gcc|rustc)\b.*?(\d+\.\d+\.\d+)", line))]
    with open(f"{folder}/libraries.tsv", newline="") as f:
        versions = {r[0]: r[1] for r in [*csv.reader(f, delimiter="\t")][::-1]}  # the first one counts
    return cpu, sorted(set(compilers), key=str.lower), versions


def look_through(folder, machines):
    """{library: [what it did wrong]}, and the fewest and the most rounds that a number is from"""
    failed, rounds = defaultdict(list), []
    for m in machines:
        for path in sorted(glob.glob(f"{folder}/{m}/[cdk]*.[0-9]*.tsv")):
            with open(path, newline="") as f:
                for r in csv.reader(f, delimiter="\t"):
                    if "FAILED" in r:
                        level = f"level {r[4]}" if r[1][0] == "c" else f"a stream of {r[5]} -{r[4]}"
                        failed[r[3]].append(f"{MACHINES[m]}, mode {r[1]}, {r[2]}, {level}, {r[6]}, size {r[7]}")
                    elif len(r) > 13 and r[13].isdigit():
                        rounds.append(int(r[13]))
    return failed, min(rounds, default=0), max(rounds, default=0)


def method(us, about, data, failed, low, high):
    took_part = sorted({lib for by in data.values() for d in by.values() for lib, _ in d if lib != us}, key=str.lower)
    versions = [[lib, *(a[2].get(lib, "-") for a in about.values())] for lib in [us, *took_part]]
    text = f"""{table(["", "CPU", "compilers"], [[MACHINES[m], a[0], ", ".join(a[1])] for m, a in about.items()])}
- Every library is a shared object with the same small interface. `bench/bench.c` calls them in turns, in another order in each round, and the best time of {low}{f" to {high}" * (high > low)} rounds counts. Everything runs on one core, and no other test or build runs at the same time.
- The others are compiled for exactly the CPU that they run on (`-march=native`), by gcc or clang, whichever makes them faster. {us} is the C library that everybody gets from `cargo build --release -p {us}-capi`, for any CPU. Only for the tests of plain code, the others are compiled for all CPUs, too.
- libdeflate is its newest source, with the faster decompression of its pull request #511. libdeflate+PRs is the same with all other open pull requests that make it faster (#478, #486, #501, #504, #505, #509, and #488 on Macs). No release has any of them.
- Every output is checked before anything is timed, by a strict decoder in the benchmark, and compressed data also by libdeflate, zlib and ISA-L.
- Not all libraries take part everywhere. `bench/run.py` picks the best ones for each test and machine from an earlier run with all of them (`bench/run_baseline.sh`).
"""
    if failed:
        wrong = ", ".join(f"{lib} ({len(cases)} time{'s' * (len(cases) > 1)})" for lib, cases in failed.items())
        text += f"- Some couldn't do everything, and have no number there: {wrong}. Most often, that is qpl-sw, which only follows matches up to 4 KB back.\n"
    return text + "\n" + fold("Versions of the libraries", table(["Library", *(MACHINES[m] for m in about)], versions))


# ---- The page


def document(us, folder, sources):
    """The page, and its pictures: {path: SVG}"""
    machines = sorted((os.path.basename(os.path.dirname(p)) for p in glob.glob(f"{folder}/*/machine.txt")), key=lambda m: (*MACHINES, m).index(m))
    if not machines:
        sys.exit(f"There are no results in {folder}")
    about = {m: machine_info(f"{folder}/{m}") for m in machines}
    for m in machines:
        MACHINES.setdefault(m, about[m][0])
    able = lambda name: any(run.library_can(name, f"{folder}/{m}", us) for m in machines)
    can_on = lambda name, m: run.library_can(name, f"{folder}/{m}", us) and run.machine_can(name, f"{folder}/{m}")

    data, rows, missing = {}, {}, []
    for name in [n for names in AREAS.values() for n in names]:
        d = {m: d for m in machines if (d := load(f"{folder}/{m}", name)) and any(k[0] == us for k in d)}
        if d:
            data[name], rows[name] = d, comparisons(name, d, us)
        left = [MACHINES[m] for m in machines if m not in d and can_on(name, m)]
        if left or not d and able(name):
            missing.append(title_of(name) + f" ({', '.join(left)})" * bool(d))
    absent = [title for title, names in AREAS.items() if not any(map(able, names))]

    sections, pictures = {"Decompression": "", "Compression": "", "Checksums": ""}, {}
    for title, draw, words in PICTURES:
        path = f"docs/{title.lower()}.svg"
        if picture := draw(data, us):
            pictures[path] = picture
            sections[title] = f"![{title}]({path})\n\n{words}\n\n"
    small = small_sizes(data, us, rows)
    for name, d in data.items():
        section = {"d": "Decompression", "c": "Compression", "k": "Checksums"}[name[0]]
        if name[2:].isdigit() and name[0] == "d":
            sections[section] += small
            small = ""
        else:
            sections[section] += section_of(name, d, us, rows[name])
    has_all_levels = max(run.levels_and_modes(f"{folder}/{machines[0]}", us)[0], default=0) >= 10
    sections["Binary size"], sizes = binary_sizes(folder, us, has_all_levels)
    sections["Memory"] = memory(folder, us)
    sections["Unsafe code"], code = unsafe_code(sources, us, able("c-whole"))
    missing += [title for title in ("Binary size", "Memory") if not sections[title]]

    failed, low, high = look_through(folder, machines)
    wrong = failed.pop(us, [])
    text = f"""# Results

How {us} does beside the best other libraries: speed, output size, binary size and unsafe code. `bench/results.py` writes this page from raw numbers, here those of version {os.path.basename(folder)}, on {datetime.date.today()}. [How they were measured](#how-this-was-measured) is at the end.

## Summary

The numbers say how many times as fast {us} is as another library that does the same work: 2.00 is twice as fast, and 0.50 is half as fast. More than {WIN} is a win, and less than {1 / WIN:.2f} a loss. For compression, the other library takes part with its fastest level whose output isn't larger. Each cell sums up the results of all machines ({", ".join(MACHINES[m] for m in machines)}), with their geometric mean. Everything together, beside the best of all others: {spread(factors_of(rows, rows)[-1])}.

{table(["Speed beside", *MAIN.values(), BEST], areas(rows))}
{table(["", us, *MAIN.values(), "the best others", ""], smallest(data, us) + sizes + code)}
"""
    if wrong:
        text += f"**{us} was wrong here:**\n\n" + "".join(f"- {f}\n" for f in wrong) + "\n"
    for what, names in (NOTHING, absent), (UNKNOWN, missing):
        text += f"{what.capitalize()}: {'; '.join(names)}.\n\n" * bool(names)
    words = "Each machine for itself, beside the best of all others: the geometric mean of a test's results."
    if able("c-whole"):
        words += f" For compression, it is the level that does worst, and how many of the best levels of all other libraries are slower than a level of {us} that makes the same or a smaller size."
    text += f"## Test by test\n\nEach line sums up a test on all machines, as in the summary.\n\n{table(['Test', *MAIN.values(), BEST], test_by_test(data, rows))}\n"
    text += f"{words}\n\n{table(['Test', *(MACHINES[m] for m in machines)], by_cpu(machines, data, us, rows))}\n"
    test = {"Decompression": "d-whole", "Compression": "c-whole", "Checksums": "k"}
    for title, body in sections.items():
        why = NOTHING if title in test and not able(test[title]) else UNKNOWN
        text += f"## {title}\n\n{INTRO[title]}\n\n{body or f'{why.capitalize()}.' + chr(10)}\n"
    return text + "## How this was measured\n\n" + method(us, about, data, failed, low, high), pictures


def main():
    try:
        options, args = getopt.gnu_getopt(sys.argv[1:], "n:o:s:")
    except getopt.GetoptError as e:
        sys.exit(f"{e}\n\n{__doc__}")
    options = dict(options)
    folder = args[0].rstrip("/") if args else os.path.expanduser(f"{run.DATA}/results/{run.commit()}")
    text, pictures = document(options.get("-n", "zmash"), folder, options.get("-s", os.path.expanduser(f"{run.DATA}/libraries/src")))
    page = os.path.abspath(options.get("-o", f"{run.ROOT}/full.md"))
    for path, content in {page: text, **pictures}.items():
        path = os.path.join(os.path.dirname(page), path)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "w") as f:
            f.write(content)


if __name__ == "__main__":
    main()
