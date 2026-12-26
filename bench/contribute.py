#!/usr/bin/env python3
"""contribute.py - what contribute.sh needs, and what takes in the numbers that others send.

  contribute.py core              prints the fastest core that this process may run on (Linux)
  contribute.py report RAW FILE   adds up what cpus.sh printed, shows how zmash does, and writes it all to FILE, for an issue
  contribute.py take NAME FILE    checks such a file, and keeps it as bench/cpus/NAME.tsv and bench/cpus/files/NAME.tsv
"""
import math, os, platform, re, subprocess, sys, tempfile
from pathlib import Path

sys.dont_write_bytecode = True
import cpus

TITLE = "zmash benchmark, format 1"
FORM = "https://github.com/ptweezy/zmash/issues/new?template=benchmark.yml"
HEADS = "test\tsize\tlibrary\tlevel\tbytes\tcompressed\tns", "file\tlibrary\tlevel\tbytes\tcompressed\tns"
LINES = r"[cdsk]\t-?\d{1,8}\t[\w+.-]{1,40}\t\d{1,2}(\t\d{1,15}){3}", r"[\w-]{1,20}\t[\w+.-]{1,40}\t\d{1,2}(\t\d{1,15}){3}"
SHOWN = [("Decompression", "d", None, (0, 65536, 4096, 1024)), *((f"Compression, level {n}", "c", n, (0, 4096, 1024)) for n in (1, 6, 9))]


def core():
    def speed(n):
        try:
            return int(Path(f"/sys/devices/system/cpu/cpu{n}/cpufreq/cpuinfo_max_freq").read_text())
        except (OSError, ValueError):
            return 0

    allowed = sorted(os.sched_getaffinity(0))
    # The first cores have the most to do for the system.
    return max(allowed, key=lambda n: (speed(n), n >= 2, -n))


def said(*command):
    try:
        # (In other languages, lscpu has other names for everything.)
        env = {**os.environ, "LC_ALL": "C"}
        return subprocess.run(command, capture_output=True, text=True, cwd=cpus.ROOT, env=env).stdout.strip()
    except OSError:
        return ""


def about():
    """What one has to know about the computer. Nothing here says whose it is."""
    cores = re.findall(r"^\s*Model name:\s*(.*)", said("lscpu"), re.M)
    # Only a compiler's name and version: in parentheses, some of them say from which server their source code came.
    compiler = re.sub(r"\([^()]*\)", "", said(os.environ.get("MAKER", "cc"), "--version").split("\n")[0])
    compiler = re.match(r"[\w .+-]*", " ".join(compiler.split()), re.A)[0].strip()
    changed = " with changes" if said("git", "status", "--porcelain", "--untracked-files=no") else ""
    return {
        "commit": said("git", "rev-parse", "HEAD") + changed,
        "system": f"{platform.system()} {platform.machine()}" + (" in WSL" if "microsoft" in platform.release().lower() else ""),
        "cores": ", ".join(dict.fromkeys(cores)) or said("sysctl", "-n", "machdep.cpu.brand_string"),
        "core": os.environ.get("CPU") or "-",
        "processes": os.environ.get("PROCESSES", "-"),
        "rustc": said("rustc", "--version"),
        "compiler": compiler,
    }


def load(folder, name):
    cpus.DATA = Path(folder)
    return cpus.load(name)


def show(numbers):
    """How many times as fast as the best other library, as text"""
    print("\nzmash beside the fastest other library, for compression of those whose output is as small:\n")
    for title, test, level, sizes in SHOWN:
        for size in sizes:
            found = cpus.beside(numbers, test, size, level)
            if found:
                what = f"{title}, {'files of 1 MB' if size == 0 else cpus.SIZES[size]}"
                print(f"  {what:<38}{'no other is as small' if found[0] == math.inf else f'{cpus.times(found[0]):>7}  {found[1]}'}")
    slow = []
    for group, name, test, size, level in cpus.ROWS:
        found = cpus.beside(numbers, test, size, level)
        if found and found[0] < 1 / cpus.WIN:
            slow.append((found[0], f"{group}: {name}", found[1]))
    print("\nWhere another one is faster:" if slow else "\nNo other library is more than 3% faster in any of these tests.")
    for factor, what, who in sorted(slow)[:8]:
        print(f"  {what:<52}{cpus.times(factor):>7}  {who}")


def report(raw, to):
    with tempfile.TemporaryDirectory() as folder:
        cpus.DATA = Path(folder)
        cpus.add("this", [raw])
        parts = [(Path(folder) / f"{sub}this.tsv").read_text().strip() for sub in ("", "files/")]
        show(load(folder, "this"))
    head = [TITLE, *(f"{key}: {value}" for key, value in about().items())]
    Path(to).write_text("\n".join([*head, "", parts[0], "", parts[1], ""]))
    print(f"\nEverything is in {Path(to).resolve()}\nTo add this CPU to the results, please put that text into this form:\n{FORM}")


def check(text):
    """The two tables in such a file. It comes from strangers, so every line has to look as it should"""
    text = text.replace("\r\n", "\n").strip()
    parts = re.split(r"\n\n+", text)
    if len(parts) != 3 or parts[0].split("\n")[0] != TITLE:
        sys.exit("contribute.py: this isn't a complete file from contribute.sh")
    cpu, *table = parts[1].split("\n")
    if not re.fullmatch(r"# [\w ().,@+/-]{2,80}", cpu, re.A):
        sys.exit(f"contribute.py: a strange name for a CPU: {cpu!r}")
    for (head, *lines), usual, line_is in zip((table, parts[2].split("\n")), HEADS, LINES):
        if head != usual or not lines:
            sys.exit(f"contribute.py: a strange head of a table: {head!r}")
        for line in lines:
            if not re.fullmatch(line_is, line, re.A) or line.endswith("\t0"):
                sys.exit(f"contribute.py: a strange line: {line!r}")
    return parts[1], parts[2]


def take(name, file):
    if not re.fullmatch(r"[a-z0-9-]{1,30}", name):
        sys.exit("contribute.py: NAME can have small letters, digits and '-'")
    text = Path(file).read_text()
    table, files = check(text)
    data = cpus.ROOT / "bench/cpus"
    if (data / f"{name}.tsv").exists():
        sys.exit(f"contribute.py: there is a {name} already")
    (data / f"{name}.tsv").write_text(table + "\n")
    (data / f"files/{name}.tsv").write_text(files + "\n")
    print(re.sub(r"[^\n -~]", "?", text.split("\n\n")[0]))
    show(load(data, name))
    if name not in cpus.CPUS:
        print(f'\nNow add a line for "{name}" to CPUS in bench/cpus.py, and run bench/cpus.py.')


if __name__ == "__main__":
    what, args = (sys.argv + [""])[1], sys.argv[2:]
    if what == "core" and not args:
        print(core())
    elif what in ("report", "take") and len(args) == 2:
        {"report": report, "take": take}[what](*args)
    else:
        sys.exit(__doc__)
