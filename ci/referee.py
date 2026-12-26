#!/usr/bin/env python3
"""referee.py [-q] [-s] [-c REGEX] [BASE] [-f FILE...] - says whether a change makes zmash better, and writes target/referee.md, the text for
the pull request.

It compares this checkout, with everything in it that isn't committed yet, with BASE: a commit, or if none is named, the one where this
branch has left origin/main. In the end, there is one verdict:

  a win     something is better, and nothing is worse     exit code 0
  a trade   something is better, and something is worse             1
  no gain   nothing is better                                       1
  broken    a test or a rule fails                                  2
            (3: the referee can't do its work, and says why)

What counts      Better                                              Worse
  time           3% less in a case, 6% less for one of its files,    as much more
                 or 1% less on average of all cases
  output         0.1% smaller in a case, 0.5% for a whole file,      as much larger
                 and not larger on average
  code           64 bytes less for x86-64 or 64-bit ARM, and         more than its limit
                 more for no platform
  memory         5% and 16 KB less for a level or decompression      5% and 16 KB more, or 5% and 1 KB more that is asked for
  unsafe code    5 lines less, and not in more places                more lines

A time only counts if a second look says the same, and it is more than three times the standard error there.

To try something out, without rules and tests:
  -q           only speed and output size
  -c REGEX     the same, but only the cases with such a name, in about a minute: d- is decompression, c1-64 level 1 with 64 bytes,
               k- checksums
  -s           only what is exact, on a busy computer, too: output size of whole files, code size, memory and unsafe code

  -f FILE...   files of your own, such as FASTQ, take part, too, in decompression and at all levels. Their names stay out of the report,
               so say there what they are

Everything together takes 5 to 10 minutes on a PC, and longer on a small computer. It needs Linux or macOS, Rust, a C compiler, and test
data ("bench/setup.sh ~/bench-data zlib", which needs CMake). It installs nothing. What this computer can't check is in the report, and
GitHub's machines do it for every pull request."""
import argparse, os, platform, re, shutil, subprocess, sys, time

sys.dont_write_bytecode = True
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path[:0] = [f"{ROOT}/ci/performance", f"{ROOT}/bench"]
import compare, size, unsafe  # noqa: E402

LINUX = sys.platform == "linux"
CODES = {"a win": 0, "a trade": 1, "no gain": 1, "broken": 2}
LESS_UNSAFE = 5  # Fewer lines than this can be the same code, written in another way.
JUDGES = re.compile(r"(tests|ci|bench|fuzz|\.github(?!/ISSUE_TEMPLATE)|\.cargo)/.*(?<!\.md)$|src/(.*/)?tests\.rs$|(.*/)?[^/]+\.toml$")


def git(*args):
    r = subprocess.run(["git", *args], cwd=ROOT, capture_output=True, text=True)
    return r.stdout.strip() if r.returncode == 0 else ""


def left_main():
    """The commit where this branch has left main. If main has got another history since then, only --fork-point finds it."""
    return git("merge-base", "--fork-point", "origin/main", "HEAD") or git("merge-base", "HEAD", "origin/main")


def give_up(why):
    print(f"The referee can't do its work: {why}")
    sys.exit(3)


class Referee:
    def __init__(self, base, cases="", own=(), named=False):
        self.base, self.cases, self.own, self.named, self.to = base, cases, own, named, f"{ROOT}/target/performance"
        self.broken, self.better, self.worse, self.unchecked, self.tables = [], [], [], [], []
        self.versions = {"new": ROOT, "old": ""}

    def step(self, name, work):
        """Does a part of the work, which returns a word about it, and says how long that took"""
        print(f"{name}: ", end="", flush=True)
        start = time.monotonic()
        said = work()
        print(f"{said} ({time.monotonic() - start:.0f} s)", flush=True)

    def rule(self, name, command, needs="", get=""):
        """A command that has to work. If the command `needs` doesn't, a tool is missing, and `get` is how to install it."""

        def work():
            if needs and subprocess.run(needs.split(), cwd=ROOT, capture_output=True).returncode:
                self.unchecked.append(f"{name}. To get it: `{get}`")
                return "not checked"
            r = subprocess.run(command.split(), cwd=ROOT, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, errors="replace")
            with open(f"{ROOT}/target/referee.log", "a") as f:
                f.write(f"\n$ {command}\n{r.stdout}")
            if r.returncode == 0:
                return "fine"
            self.broken.append(f"{name}: `{command}` fails")
            return "\n".join(["it fails. The end of target/referee.log:", *r.stdout.splitlines()[-40:], ""])

        self.step(name, work)

    def rules(self):
        """What GitHub's machines check first, as far as it needs nothing special"""
        clippy = "cargo clippy --version", "rustup component add clippy"
        self.rule("Format", "cargo fmt --all --check", "cargo fmt --version", "rustup component add rustfmt")
        self.rule("Lints", "cargo clippy --all-targets -- -D warnings", *clippy)
        self.rule("Lints of the C library", "cargo clippy -p zmash-capi -- -D warnings", *clippy)
        self.rule("Commits", f"python3 ci/commits.py {self.base}..HEAD")
        self.rule("Documentation, links, spelling", f"python3 ci/exhaustive/promises.py documentation links unsafe spelling{' c functions' * LINUX}")
        if not LINUX:
            self.unchecked.append("The examples in C, and the functions of the C library: this needs Linux")
        self.rule("Tests", "cargo test --release")

    def speed(self):
        """Time and size of the output. What seems better gets a second look, too."""
        options = argparse.Namespace(cases=self.cases, seconds=None, anyway=False)
        text, worse, better = compare.compare(options, self.versions, self.to, True, self.own)
        self.tables.append(("Speed and output size", text))
        self.worse += [what for _, what in worse]
        self.better += [what for _, what in better]
        if git("diff", "--name-only", self.base, "--", "src", "capi", "Cargo.toml", ".cargo"):
            same = ". On this one, the code that gets timed is the same as before" * ("nothing to measure" in text)
            self.unchecked.append(f"Tests and speed on other kinds of CPUs{same}")
        return "done"

    def exact(self, build):
        """What is the same every time, also on a busy computer"""
        if build:
            os.makedirs(f"{self.to}/raw", exist_ok=True)
            compare.build_both(self.versions, self.to)
        limit = subprocess.run([f"{ROOT}/bench/size.sh"], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
        if limit.returncode:
            self.worse.append(f"The shared library is too large: {limit.stdout.strip().splitlines()[-1]}.")
        parts = [size.output_table(self.versions, self.to)]
        if LINUX and size.llvm_size():
            there = size.installed()
            parts.append(size.code_table(self.versions, self.to, there))
            if missing := " ".join(p for p in size.limits() if p not in there):
                self.unchecked.append(f"Size of the code for some platforms. To get them: `rustup target add {missing}`")
        else:
            self.unchecked.append("Size of the code for all platforms" + (". To get what it needs: `rustup component add llvm-tools`" if LINUX else ": this needs Linux"))
        if platform.libc_ver()[0] == "glibc":
            parts.append(size.memory_table(self.versions, self.to, "1024,4096,65536,0", False))
        else:
            self.unchecked.append("Memory: this needs Linux with glibc")
        for _, worse, better in parts:
            self.worse += worse
            self.better += better
        self.tables.append(("Output for whole files, size of the code, and memory", "\n".join(text for text, _, _ in parts)))
        return "done"

    def unsafe_code(self):
        modules = unsafe.crate(ROOT)
        new, old = unsafe.total(modules), unsafe.total(unsafe.crate(self.versions["old"]))
        places = lambda n: n["blocks"] + n["functions"] + n["traits"]
        if new["lines"] > old["lines"]:
            self.worse.append(f"{new['lines']} lines are unsafe code, instead of {old['lines']}.")
        elif new["lines"] <= old["lines"] - LESS_UNSAFE and places(new) <= places(old):
            self.better.append(f"Only {new['lines']} lines are unsafe code, instead of {old['lines']}.")
        changed = git("diff", "--name-only", self.base).splitlines()
        if touched := [f"`src/{name}.rs`" for name, n in modules.items() if n["lines"] and f"src/{name}.rs" in changed]:
            self.unchecked.append(f"Whether the unsafe code in {', '.join(touched)} is still sound")
        return f"{new['lines']} lines"

    def measure(self, speed, exact):
        try:
            self.versions["old"] = compare.prepare(self.base)
            if speed:
                self.step("Speed and output size", self.speed)
            if exact:
                self.step("Output for whole files, size of the code, and memory", lambda: self.exact(not speed))
                self.step("Unsafe code", self.unsafe_code)
        except SystemExit as e:
            why = str(e.code)
            if not why.startswith("new: wrong output") and f"in {ROOT}: cargo " not in why:
                give_up(why)
            self.broken.append(why.replace(ROOT, "this checkout"))  # The report gets published, and the names of folders can be private.
            print("it fails")

    def verdict(self):
        return "broken" if self.broken else "a trade" if self.better and self.worse else "a win" if self.better else "no gain"

    def report(self):
        """The text for the pull request"""
        changes = " and changes that aren't committed" if git("status", "--porcelain") else ""
        commits = git("rev-list", "--count", f"{self.base}..HEAD")  # If these are far too many, the base is a wrong one.
        files = git("diff", "--name-only", self.base).splitlines() + git("ls-files", "--others", "--exclude-standard").splitlines()
        judges = sorted(f for f in files if JUDGES.match(f))
        system = "macOS" if compare.MAC else platform.system()
        lines = [f"The referee says: **{self.verdict()}**", ""]
        lines += [f"`{git('rev-parse', 'HEAD')[:12]}` ({commits} commit{'s' * (commits != '1')}{changes}) beside `{self.base[:12]}`{' (named by hand)' * self.named}, on {compare.cpu()[0]} ({system})", ""]
        for title, them in ("Broken", self.broken), ("Better", self.better), ("Worse", self.worse), ("Not checked here", self.unchecked):
            if them or title in ("Better", "Worse") and not self.broken:
                lines += [f"{title}:", "", *(f"- {x}" for x in them or ["nothing"]), ""]
        if judges:
            lines += [f"This change also touches what builds or judges it: {', '.join(f'`{f}`' for f in judges)}", ""]
        for title, text in self.tables:
            lines += [f"<details><summary>{title}</summary>", "", text, "</details>", ""]
        return "\n".join(lines)


def main():
    p = argparse.ArgumentParser(usage=__doc__.replace("%", "%%"))
    p.add_argument("base", nargs="?")
    p.add_argument("-q", dest="speed", action="store_true")
    p.add_argument("-s", dest="exact", action="store_true")
    p.add_argument("-c", dest="cases", default="")
    p.add_argument("-f", dest="own", nargs="+", default=[])
    o = p.parse_args()
    if missing := [tool for tool in ("cargo", "rustc", "cc", "git") if not shutil.which(tool)]:
        give_up(f"it needs {', '.join(missing)}.")
    base = git("rev-parse", "--verify", "--quiet", f"{o.base}^{{commit}}") if o.base else left_main()
    if not base:
        give_up(f"there is no commit {o.base}." if o.base else "there is no origin/main. Name the commit to compare with: ci/referee.py BASE")
    if lost := [f for f in o.own if not os.path.isfile(f) or not os.path.getsize(f)]:
        give_up(f"there is nothing in {', '.join(lost)}.")
    if not git("diff", "--stat", base) and not git("ls-files", "--others", "--exclude-standard"):
        give_up(f"this checkout is the same as {base[:12]}, so there is nothing to compare.")
    try:
        compare.check_data()
    except SystemExit as e:
        give_up(e.code)
    os.makedirs(f"{ROOT}/target", exist_ok=True)
    open(f"{ROOT}/target/referee.log", "w").close()
    # Whoever chooses a part gets no text for a pull request: the verdict would look like one about everything.
    quick = o.speed or o.exact or bool(o.cases)
    speed, exact = o.speed or bool(o.cases) or not quick, o.exact or not quick
    referee, start = Referee(base, o.cases, o.own, base != left_main()), time.monotonic()
    if speed and (load := os.getloadavg()[0]) > 1:
        print(f"Other programs keep {load:.1f} cores busy. That can disturb the times.")
    if not quick:
        referee.rules()
    if referee.broken:
        referee.unchecked.append("Speed, output size, code size and memory, because something is broken")
    else:
        referee.measure(speed, exact)
    text = referee.report()
    if not quick:
        with open(f"{ROOT}/target/referee.md", "w") as f:
            f.write(text)
    for _, table in referee.tables * quick:
        print(f"\n{table}")
    print("\n" + text.partition("<details>")[0].partition("\n\n")[2].strip())
    print(f"\nThis took {(time.monotonic() - start) / 60:.1f} minutes." + ("" if quick else " The text for the pull request is target/referee.md."))
    print(f"Verdict: {referee.verdict()}" + (", as far as this quick look goes. Without options, everything is checked." if quick else ""))
    sys.exit(CODES[referee.verdict()])


if __name__ == "__main__":
    main()
