#!/usr/bin/env python3
"""test.py - tests the scripts in this folder, the referee and bench/setup.sh with made-up times, versions and libraries, in a few seconds:
do they say that something got slower or is missing, and only then? The job "Plan" runs it before everything else. It needs
Python, Git and bash."""
import contextlib, io, json, math, os, random, re, shutil, subprocess, sys, tempfile, unittest
from pathlib import Path
from unittest import mock

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent)]
import compare, count, others, plan, referee, size  # noqa: E402


class Folder(unittest.TestCase):
    """Each test has a folder of its own."""

    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.at = Path(temporary.name)


def timed(longer=lambda case, file, process: 1, sizes=(1000, 1000), code=("a", "b"), ns=1):
    """What compare.py starts, with made-up results. `longer` says how many times as long the new version takes, and every process adds its
    own noise to that. `sizes` are those of the output, or a function that says them for a case and a file, and `code` is the machine code,
    of the new version and the old one. The old one takes `ns` for each byte."""
    chance = random.Random(1)

    def bench(run, seconds, process, to):
        out = {}
        for case in [f"CRC-32, {run.title}", f"Adler-32, {run.title}"] if run.name[0] == "k" else [run.title]:
            every = chance.gauss(0, 0.005)
            times = {f: math.log(longer(case, f, process)) + every + chance.gauss(0, 0.005) for f in "abcd"}
            made = lambda f: dict(zip(("new", "old"), sizes(case, f) if callable(sizes) else sizes))
            out[case] = {f: compare.File(t, 10**6, {"new": math.exp(t) * ns * 1e6, "old": ns * 1e6}, made(f)) for f, t in times.items()}
        return out

    return {
        "check_data": lambda: None, "prepare": lambda old: old, "build_both": lambda versions, to: None, "link": lambda *args: "",
        "corpus": lambda pattern: [pattern], "bench": bench, "code_of": lambda version, source, to: code[version == "old"], "cpu": lambda: ("Test CPU", False),
        "levels_and_modes": lambda versions, to: ({0: (0, 9000), 1: (1, 200)}, ["c", "d", "k"], ""),
    }  # fmt: skip


class Compare(Folder):
    def compare(self, *args, old="OLD", **made_up):
        """(exit code, table and list of what is worse) of compare.py, with the results that timed() makes up"""
        with mock.patch.multiple(compare, **timed(*args, **made_up)), mock.patch.object(sys, "argv", ["compare.py", "-o", str(self.at), old]):
            with contextlib.redirect_stdout(io.StringIO()), self.assertRaises(SystemExit) as end:
                compare.main()
        return int(end.exception.code), (self.at / "compare.md").read_text()

    def test_same(self):
        code, text = self.compare()
        self.assertEqual(code, 0, text)
        self.assertNotIn("slower", text)
        self.assertIn("| Level 1, 1 KB |", text)

    def test_same_code(self):
        code, text = self.compare(lambda *_: 2, code=("a", "a"))
        self.assertEqual(code, 0)
        self.assertIn("nothing to measure", text)

    def test_slower(self):
        code, text = self.compare(lambda case, file, process: 1.05 if case == "Level 1, 64 bytes" else 1)
        self.assertEqual(code, 1, text)
        self.assertEqual(text.count("**slower**"), 1, text)
        self.assertRegex(text, r"\n- Level 1, 64 bytes: takes [45]\.\d% more time, and the limit is 3%\.\n")
        self.assertIn("ci/performance/compare.py -c 'c1-64' OLD\n", text)

    def test_on_purpose(self):
        """After a push that writes another commit into `since`, nothing fails that is slower. Nothing else gets away with it."""
        for folder, commit in ("new", "b" * 40), ("other", "a" * 40), ("same", "b" * 40):
            (self.at / folder / "ci/performance").mkdir(parents=True)
            (self.at / folder / "ci/performance/since").write_text(f"# {folder}\n{commit}\n")
        for event, kind, old, code in [
            ("push", "branch", "other", 0),
            ("push", "branch", "same", 1),
            ("push", "branch", "has none", 1),
            ("push", "tag", "other", 1),
            ("pull_request", "branch", "other", 1),
            ("schedule", "branch", "other", 1),
        ]:
            env = {"GITHUB_EVENT_NAME": event, "GITHUB_REF_TYPE": kind}
            with self.subTest(**env, old=old), mock.patch.dict(os.environ, env), mock.patch.object(compare, "ROOT", str(self.at / "new")):
                failed, text = self.compare(lambda *_: 1.05, old=str(self.at / old))
                self.assertEqual(failed, code, text)
                self.assertIn("**slower**", text)
                self.assertEqual(compare.MEANT in text, not code, text)

    def test_one_file(self):
        code, text = self.compare(lambda case, file, process: 1.1 if (case, file) == ("Decompression, 1 MB", "b") else 1)
        self.assertEqual(code, 1, text)
        self.assertRegex(text, r"\n- Decompression, 1 MB, b: takes (9|10)\.\d% more time, and the limit is 6%\.\n")

    def test_a_little(self):
        self.assertEqual(self.compare(lambda *_: 1.015)[0], 0)

    def test_one_cycle(self):
        # 8% are 0.26 ns with 64 bytes, and 4 ns with 1 KB.
        for case, worse in (("Level 1, 64 bytes", 0), ("Level 1, 1 KB", 1)):
            code, text = self.compare(lambda name, file, process: 1.08 if name == case else 1, ns=0.05)
            self.assertEqual((code, text.count("**slower**")), (worse, worse), text)

    def test_faster(self):
        code, text = self.compare(lambda *_: 0.9)
        self.assertEqual(code, 0)
        self.assertIn(" faster |", text)

    def test_disturbed(self):
        """Something else was running during the first look, or during a few processes."""
        self.assertEqual(self.compare(lambda case, file, process: 1.2 if process in compare.FIRST_LOOK else 1)[0], 0)
        self.assertEqual(self.compare(lambda case, file, process: 1.5 if process % 6 == 0 else 1)[0], 0)
        self.assertEqual(compare.Time([0, 0, 0.5, 0, 0, 0, 0.4, 0]).more, 0)

    def test_larger(self):
        code, text = self.compare(sizes=(1002, 1000))
        self.assertEqual(code, 1)
        self.assertIn("- Level 0, 64 bytes: the output is 0.2% larger, and the limit is 0.1%.", text)
        self.assertEqual(self.compare(sizes=(990, 1000))[0], 0)

    def test_only_one(self):
        old = ["level 0", "level 1", "compression"]
        self.assertEqual(compare.only_one({"new": old, "old": old}), "")
        text = compare.only_one({"new": [*old, "level 2", "decompression in pieces"], "old": old})
        self.assertEqual(text, "Only the new version has level 2, decompression in pieces, so that isn't compared.\n")
        self.assertIn("Only the old version has level 1", compare.only_one({"new": ["level 0", "compression"], "old": old}))

    def test_same_levels(self):
        same = {n: n for n in range(9)}
        self.assertEqual(compare.same_levels(range(11), range(10)), same | {10: 9})
        self.assertEqual(compare.same_levels(range(10), range(11)), same | {9: 10})
        self.assertEqual(compare.same_levels(range(11), range(9)), same)
        self.assertEqual(compare.same_levels(range(11), range(11)), same | {9: 9, 10: 10})

    def test_slow_levels(self):
        """They get fewer files, and fewer processes."""
        (self.at / "corpus/s1").mkdir(parents=True)
        for name in "abcdefghijkl":
            (self.at / "corpus/s1" / name).touch()
        data = lambda *args: (compare.data_for(*args)[0], "".join(path[-1] for path in compare.data_for(*args)[1]))
        with mock.patch.object(compare, "DATA", str(self.at)):
            self.assertEqual([data(64, 200), data(1024, 200), data(262144, 200)], [(size, "abcdefghijkl") for size in (16384, 262144, 262144)])
            self.assertEqual([data(1024, 1), data(262144, 7), data(262144, 0.1)], [(20480, "abcdefghijkl"), (262144, "acegik"), (262144, "aei")])

        def bench(run, seconds, process, to):
            clock[0] += 100 if run.name == "slow" else 0.1
            return {run.name: {}}

        clock = [0]
        runs = [compare.Run(name, "", [], "") for name in ("slow", "fast")]
        fakes = {"bench": bench, "link": lambda *args: "", "time": mock.Mock(monotonic=lambda: clock[0])}
        with mock.patch.multiple(compare, **fakes), contextlib.redirect_stdout(io.StringIO()):
            results = compare.measure(runs, {"new": "", "old": ""}, compare.FIRST_LOOK, 10, "")
        self.assertEqual({case: len(r.processes) for case, r in results.items()}, {"slow": compare.LEAST, "fast": len(compare.FIRST_LOOK)})

    def test_old_build(self):
        """Nothing that was built from another version is left when Cargo starts, because it could take it for this one's."""
        (self.at / "build.old/release").mkdir(parents=True)
        left = []
        cargo = lambda command, cwd, env: left.append(os.path.exists(env["CARGO_TARGET_DIR"]))
        with mock.patch.multiple(compare, sh=cargo, name_of=lambda source: "zmash"):
            compare.build("old", ".", str(self.at))
        self.assertEqual(left, [False])

    def test_read(self):
        """The CPU's clock changes all the time, and the fastest round of one version was with a higher clock."""
        clock = [1, 2, 1, 3, 2, 1.5, 0.5]
        times = {"new": [1050 * c for c in clock], "old": [1000 * c for c in clock]}
        times["old"][6] = 1000
        line = lambda version, last: "\t".join(["", "c", "raw", version, "1", "-", "file", "64", "1", "64", "32", last]) + "\n"
        path = self.at / "raw.tsv"
        path.write_text("".join(line(v, f"{min(t)}\t0\t7\t{','.join(map(str, t))}") for v, t in times.items()))
        run = compare.Run("c1-64", "", "", "Level 1")
        self.assertAlmostEqual(compare.read(run, path)["Level 1"]["file"].longer, math.log(1.05))
        path.write_text(line("new", "FAILED\t-\t0"))
        with self.assertRaisesRegex(SystemExit, "new: wrong output in Level 1, file"):
            compare.read(run, path)


class Size(Folder):
    def size(self, bytes, heap, meant, used=90000):
        """The exit code of size.py: `bytes` of code, where 100 are allowed, a `heap` that had 9000 bytes, whether that is on purpose, and what is
        in `used`, which was 90000 bytes"""
        fakes = {
            "limits": lambda: {"cpu": 100}, "code": lambda *args: bytes, "programs": lambda *args: (1, 2, 3), "start_times": lambda to: (1, 2),
            "memory": lambda versions, to, sizes: {("d", 0, 1 << 20): {"new": (heap, 0, used), "old": (9000, 0, 90000)}},
        }  # fmt: skip
        tools = {"check_data": lambda: None, "prepare": lambda old: old, "build": lambda *args: 1, "on_purpose": lambda versions: meant}
        with mock.patch.multiple(size, **fakes), mock.patch.multiple(compare, **tools):
            with mock.patch.object(sys, "argv", ["size.py", "OLD", str(self.at)]), contextlib.redirect_stdout(io.StringIO()):
                with self.assertRaises(SystemExit) as end:
                    size.main()
        return int(end.exception.code)

    def test_fails(self):
        self.assertEqual([self.size(100, 9000, False), self.size(101, 9000, False), self.size(100, 11000, False)], [0, 1, 1])
        self.assertEqual([self.size(100, 9000, False, used) for used in (98192, 110000)], [0, 1])

    def test_on_purpose(self):
        """More memory can be on purpose. A limit that is too low can't, because the nights would fail then."""
        self.assertEqual([self.size(100, 11000, True), self.size(101, 9000, True), self.size(101, 11000, True)], [0, 1, 1])


class Referee(Folder):
    OLD = "b" * 40

    def judge(self, *args, fails=None, missing=None, bytes=(5000, 5000), heap=(100000, 100000), used=(90000, 90000), lines=(165, 165), **made_up):
        """(exit code, text for the pull request, what it prints) of the referee. A command with `fails` in it fails, and so does one with
        `missing`, a tool that isn't there. Of each pair, the first one is the new version's: bytes of code, memory that it asks for and
        that is in use, lines of unsafe code. The rest is for timed()."""
        ran = []

        def run(command, **_):
            ran.append(" ".join(command))
            return subprocess.CompletedProcess(command, any(x and x in ran[-1] for x in (fails, missing)), "What it says", "")

        changed = ".github/ISSUE_TEMPLATE/a.yml .github/actions/a.yml Cargo.toml src/deflate/tests.rs src/lib.rs src/mem.rs tests/README.md tests/all/sizes.txt"
        answers = {"merge-base": self.OLD, "rev-parse": "a" * 40, "rev-list": "2", "diff": changed.replace(" ", "\n")}
        sizes = {
            "limits": lambda: {"x86_64-test": 6000, "aarch64-test": 6000, "third": 6000}, "installed": lambda: ["x86_64-test", "aarch64-test"],
            "llvm_size": lambda: "llvm-size", "code": lambda source, platform, to: bytes[source == self.OLD],
            "memory": lambda versions, to, sizes: {("c", 1, 1 << 20): {"new": (heap[0], 0, used[0]), "old": (heap[1], 0, used[1])}},
        }  # fmt: skip
        fakes = {
            "ROOT": str(self.at), "LINUX": True, "git": lambda *args: answers.get(args[0], ""), "platform": mock.Mock(**{"libc_ver.return_value": ("glibc", ""), "system.return_value": "Linux"}),
            "subprocess": mock.Mock(run=run), "shutil": mock.Mock(), "unsafe": mock.Mock(crate=lambda source: {"mem": {"lines": lines[source == self.OLD]}}, total=lambda modules: dict.fromkeys(("lines", "blocks", "functions", "traits"), modules["mem"]["lines"])),
        }  # fmt: skip
        out = io.StringIO()
        with mock.patch.multiple(referee, **fakes), mock.patch.multiple(size, **sizes), mock.patch.multiple(compare, MAC=False, **timed(**made_up)):
            with mock.patch.object(sys, "argv", ["referee.py", *args]), contextlib.redirect_stdout(out), self.assertRaises(SystemExit) as end:
                referee.main()
        text = self.at / "target/referee.md"
        self.ran = ran
        return end.exception.code, text.read_text() if text.exists() else "", out.getvalue()

    def assert_verdict(self, verdict, judged):
        code, text, printed = judged
        self.assertEqual((code, printed.splitlines()[-1]), (referee.CODES[verdict], f"Verdict: {verdict}"), printed)
        self.assertTrue(text.startswith(f"The referee says: **{verdict}**\n"), text)
        return text

    def test_no_gain(self):
        text = self.assert_verdict("no gain", self.judge())
        self.assertIn("Better:\n\n- nothing\n\nWorse:\n\n- nothing\n", text)
        self.assertIn("`rustup target add third`", text)
        self.assertIn("builds or judges it: `.github/actions/a.yml`, `Cargo.toml`, `src/deflate/tests.rs`, `tests/all/sizes.txt`\n", text)
        self.assertIn("\n- Tests and speed on other kinds of CPUs\n", text)
        self.assertIn("\n- Whether the unsafe code in `src/mem.rs` is still sound\n", text)
        self.assertIn("\nAll 4 are as large as before.\n", text)
        self.assertIn("other kinds of CPUs. On this one, the code that gets timed is the same", self.assert_verdict("no gain", self.judge(code=("a", "a"))))
        self.assertIn(f"(2 commits) beside `{'b' * 12}`, on", text)
        self.assertIn(f"beside `{'a' * 12}` (named by hand), on", self.judge(self.OLD)[1])

    def test_win(self):
        text = self.assert_verdict("a win", self.judge(longer=lambda case, file, process: 0.9 if case == "Level 1, 1 KB" else 1))
        self.assertRegex(text, r"\n- Level 1, 1 KB: takes (9|10)\.\d% less time\.\n")
        self.assertEqual(text.count("less time."), 1, text)
        self.assertIn("**faster**", text)

    def test_other_wins(self):
        for better, change in {
            "Level 0, 64 bytes: the output is 0.2% smaller.": {"sizes": (998, 1000)},
            "The code for x86_64-test has 64 bytes less.": {"bytes": (4936, 5000)},
            "Level 1: heap, stack": {"used": (60000, 90000)},
            "Level 1, files of 1 MB: the output is 0.2% smaller.": {"sizes": lambda case, file: (998 if "files" in case else 1000, 1000)},
            "Level 0, 1 MB of other kinds of data, c: the output is 0.6% smaller.": {"sizes": lambda case, file: (9940, 10000) if "kinds" in case and file == "c" else (10**6, 10**6)},
            "Only 160 lines are unsafe code, instead of 165.": {"lines": (160, 165)},
            "% less time on average.": {"longer": lambda *_: 0.985},
        }.items():
            with self.subTest(better):
                self.assertIn(better, self.assert_verdict("a win", self.judge(**change)))
        for almost, change in {
            "60 bytes of code": {"bytes": (4940, 5000)},
            "10 KB in use": {"used": (80000, 90000)},
            "10 KB asked for": {"heap": (90000, 100000)},
            "0.5% of all times": {"longer": lambda *_: 0.995},
            "2.5% of one": {"longer": lambda case, file, process: 0.975 if case == "Level 1, 1 KB" else 1},
            "4 lines of unsafe code": {"lines": (161, 165)},
            "a case with smaller output, and a bit more in all others": {"sizes": lambda case, file: (9980 if case == "Level 1, 1 KB" else 10009, 10000)},
            "whole files with smaller output, and a bit more in all others": {"sizes": lambda case, file: (9980 if case == "Level 1, files of 1 MB" else 10009, 10000)},
            "a few bytes of a small file": {"sizes": lambda case, file: (990, 1000) if "MB" in case and file == "c" else (10**6, 10**6)},
        }.items():
            with self.subTest(almost):
                self.assert_verdict("no gain", self.judge(**change))

    def test_base(self):
        """After a forced push, what main had before isn't part of the change."""
        env = {**os.environ, "GIT_CONFIG_GLOBAL": os.devnull, **{f"GIT_{who}_{what}": "test" for who in ("AUTHOR", "COMMITTER") for what in ("NAME", "EMAIL")}}

        def git(folder, *commands):
            for command in commands:
                subprocess.run(["git", "-C", self.at / folder, *command.split()], check=True, capture_output=True, env=env)

        commit = "commit -q --allow-empty -m "
        (self.at / "main").mkdir()
        git("main", "init -q -b main", commit + "1", commit + "2")
        git("", "clone -q main branch")
        git("branch", commit + "mine")
        git("main", "reset -q --hard HEAD~1", commit + "3")
        git("branch", "fetch -q")
        with mock.patch.object(referee, "ROOT", str(self.at / "branch")):
            self.assertEqual(referee.left_main(), referee.git("rev-parse", "HEAD~1"))
            self.assertIn("` (1 commit) beside `", referee.Referee(referee.left_main()).report())

    def test_only_the_first_look(self):
        """The best of many noisy cases always looks like a win."""
        for longer in 0.8, 1.2:
            text = self.assert_verdict("no gain", self.judge(longer=lambda case, file, process: longer if process in compare.FIRST_LOOK else 1))
            self.assertIn("Better:\n\n- nothing\n\nWorse:\n\n- nothing\n", text)

    def test_trade(self):
        slower = {"longer": lambda case, file, process: 1.1 if case == "Level 1, 1 KB" else 1}
        self.assertIn("more time", self.assert_verdict("a trade", self.judge(bytes=(4000, 5000), **slower)))
        self.assertIn("more time", self.assert_verdict("no gain", self.judge(**slower)))
        self.assertIn("lines are unsafe", self.assert_verdict("a trade", self.judge(sizes=(990, 1000), lines=(170, 165))))
        # The files that compare.py times get smaller, and others get larger, or only one of them does.
        for file, said in ("abcd", "data: the output is 0.4% larger"), ("d", "data, d: the output is 0.9% larger"):
            sizes = lambda case, f: ((10040 if len(file) > 1 else 10090) if "kinds" in case and f in file else 9970, 10000)
            self.assertIn(said, self.assert_verdict("a trade", self.judge(sizes=sizes)))
        self.assertIn("its limit is 6000", self.assert_verdict("no gain", self.judge(bytes=(6001, 5000))))
        self.assertIn("- The shared library is too large: What it says.\n", self.assert_verdict("no gain", self.judge(fails="size.sh")))

    def test_broken(self):
        text = self.assert_verdict("broken", self.judge(longer=lambda *_: 0.5, fails="cargo test"))
        self.assertIn("- Tests: `cargo test --release` fails\n", text)
        self.assertNotIn("Better", text)
        wrong = lambda *_: sys.exit("new: wrong output in Level 1, file")
        self.assertIn("- new: wrong output in Level 1, file\n", self.assert_verdict("broken", self.judge(longer=wrong)))
        self.assertEqual(self.judge(longer=lambda *_: sys.exit("old: wrong output in Level 1, file"))[0], 3)
        text = self.assert_verdict("broken", self.judge(longer=lambda *_: sys.exit(f"This has failed, in {self.at}: cargo build")))
        self.assertIn("- This has failed, in this checkout: cargo build\n", text)

    def test_missing_tool(self):
        text = self.assert_verdict("a win", self.judge(longer=lambda *_: 0.9, missing="cargo clippy --version"))
        self.assertIn("Not checked here:\n\n- Lints. To get it: `rustup component add clippy`\n", text)
        self.assertNotIn("cargo clippy --all-targets -- -D warnings", self.ran)
        self.assertIn("cargo test --release", self.ran)

    def test_quick(self):
        """It only measures what is chosen, and writes nothing. The names of one's own files stay out of what gets published."""
        for options in ("-q", "-c", "^c1-1024$"), ("-c", "^c1-1024$"):
            code, text, printed = self.judge(*options, longer=lambda *_: 0.9, lines=(160, 165))
            self.assertEqual((code, text, self.ran), (0, "", []), printed)
            self.assertIn("| Level 1, 1 KB |", printed)
            self.assertNotRegex(printed, "Level 1, 64 bytes|whole files|unsafe")
            self.assertIn("\nVerdict: a win, as far as this quick look goes.", printed)
        code, text, printed = self.judge("-s", longer=lambda *_: 0.9, lines=(160, 165))
        self.assertEqual((code, text, [c for c in self.ran if "size.sh" not in c]), (0, "", []), printed)
        self.assertRegex(printed, r"(?s)All 4 are as large as before.*\| x86_64-test \|.*Better:\n\n- Only 160 lines")
        self.assertNotRegex(printed, "less time|MB/s")
        for name in "secret.fastq", "private.bam":
            (self.at / name).write_bytes(b"ACGT" * 50000)
        code, text, printed = self.judge("-f", str(self.at / "secret.fastq"), str(self.at / "private.bam"))
        self.assertIn("| Decompression, own files in blocks of 64 KB |", text)
        self.assertNotRegex(text + printed, "secret|private")
        self.assertEqual((self.at / "target/performance/own/262144/own2").stat().st_size, 200000)
        self.assertEqual(self.judge("-f", str(self.at / "nothing"))[0], 3)


class Help(unittest.TestCase):
    def test_help(self):
        """argparse takes a % in the text for something else."""
        for script in "../referee.py", "compare.py", "count.py", "../emulators/run.py":
            with self.subTest(script):
                r = subprocess.run([sys.executable, HERE / script, "-h"], capture_output=True, text=True)
                self.assertIn(f"{Path(script).name} ", r.stdout, r.stderr)


class Plan(Folder):
    def setUp(self):
        super().setUp()
        (self.at / "ci/performance").mkdir(parents=True)
        shutil.copy(HERE / "plan.py", self.at / "ci/performance")
        shutil.copy(HERE.parent / "nights.py", self.at / "ci")
        self.git("init", "-q", "-b", "main")
        self.commits = [self.commit("first")]
        (self.at / plan.SINCE).write_text(f"# why\n{self.commits[0]}\n")
        self.git("remote", "add", "origin", ".")
        self.commits += [self.commit(name) for name in ("second", "third")]

    def git(self, *args):
        name = ["-c", "user.name=Test", "-c", "user.email=nobody", "-c", "commit.gpgsign=false"]
        return subprocess.run(["git", *name, *args], cwd=self.at, check=True, capture_output=True, text=True).stdout.strip()

    def commit(self, name):
        self.git("add", "-A")
        self.git("commit", "-q", "--allow-empty", "-m", name)
        return self.git("rev-parse", "HEAD")

    def run_plan(self, *args, at=".", **env):
        """What plan.py prints, or what it says if it fails"""
        settings = "ONLY", "OLD", "OTHERS", "EVENT", "BEFORE", "GITHUB_REF_TYPE", "GITHUB_WORKFLOW"
        clean = {k: v for k, v in os.environ.items() if k not in settings}
        done = subprocess.run([sys.executable, "ci/performance/plan.py", *args], cwd=self.at / at, env={**clean, **env}, capture_output=True, text=True)
        return done.stderr if done.returncode else done.stdout.strip()

    def old(self, **env):
        """The version to compare with"""
        return self.run_plan("--old", **env)

    def jobs(self, **env):
        """The names of the jobs"""
        said = dict(line.split("=", 1) for line in self.run_plan(**env).splitlines())
        self.assertEqual(set(said), set(plan.JOBS))
        return {job["name"] for jobs in said.values() for job in json.loads(jobs)}

    def test_push(self):
        self.assertEqual(self.old(EVENT="push", BEFORE=self.commits[0]), self.commits[0])  # two commits at once
        self.assertEqual(self.old(EVENT="push", BEFORE="0" * 40), self.commits[1])  # a new branch

    def test_workflow(self):
        """After a push, the workflow doesn't ask plan.py. What it does then is a part of what there is."""
        text = (HERE.parents[1] / ".github/workflows/performance.yml").read_text()
        (jobs,) = re.findall(r"^ *'(\[\{.*\}\])'\) \}\}$", text, re.M)
        jobs = {job["name"]: job["machine"] for job in json.loads(jobs)}
        self.assertEqual(jobs, {name: plan.JOBS["compare"][name] for name in ("compare-x86_64", "compare-aarch64")})
        # Some steps are only for one of the jobs.
        self.assertEqual(set(re.findall(r"matrix\.name == '(.*?)'", text)), {"compare-x86_64"})

    def test_forced_push(self):
        """A fresh checkout doesn't have the version from before, because it isn't part of any branch now."""
        self.git("reset", "-q", "--hard", self.commits[1])
        self.git("config", "uploadpack.allowAnySHA1InWant", "true")  # as on GitHub
        for i, how in enumerate([dict(EVENT="push", BEFORE=self.commits[2]), dict(EVENT="workflow_dispatch", OLD=self.commits[2])]):
            self.git("clone", "-q", "--no-local", ".", f"checkout{i}")
            self.assertEqual(self.old(at=f"checkout{i}", **how), self.commits[2])
        self.git("clone", "-q", "--no-local", ".", "own")
        with mock.patch.object(compare, "ROOT", str(self.at / "own")):
            self.assertTrue(os.path.exists(f"{compare.prepare(self.commits[2])}/{plan.SINCE}"))
        self.assertFalse((self.at / "own/.git/shallow").exists())  # Git would cut the history off there from then on.

    def test_pull_request(self):
        self.git("checkout", "-q", "-b", "change", self.commits[0])
        self.commit("change")
        self.git("checkout", "-q", "main")
        self.git("merge", "-q", "--no-ff", "-m", "merged", "change")
        self.assertEqual(self.old(EVENT="pull_request"), self.commits[2])

    def test_nightly(self):
        self.assertEqual(self.jobs(OTHERS="true"), {name for kind in plan.JOBS.values() for name in kind})
        self.assertEqual(self.old(EVENT="schedule"), self.commits[0])
        self.git("tag", "v1.0.0", self.commits[1])
        self.assertEqual(self.old(EVENT="schedule"), self.commits[1])  # The release is newer.
        (self.at / plan.SINCE).write_text(self.commits[2])
        self.commit("since")
        self.assertEqual(self.old(EVENT="schedule"), self.commits[2])  # The commit in the file is.
        self.git("tag", "v1.1.0")
        self.assertEqual(self.old(EVENT="push", GITHUB_REF_TYPE="tag"), self.commits[2])  # not with the release itself

    def test_only(self):
        self.assertEqual(self.jobs(ONLY="mac"), {"compare-mac"})
        self.assertEqual(self.jobs(ONLY="nothing like this", OTHERS="true"), set())
        self.assertEqual(self.old(EVENT="workflow_dispatch", OLD="main~1"), self.commits[1])
        self.assertIn("There is no version nonsense", self.old(EVENT="workflow_dispatch", OLD="nonsense"))


class Table(Folder):
    def machine(self, name, cpu, speed, more=""):
        """What others.py leaves on a machine. Another library does 100 MB/s there."""
        folder = self.at / "results" / name
        folder.mkdir(parents=True)
        (folder / "machine.txt").write_text(f"Architecture: x86_64\nModel name: {cpu}\n{more}")
        (folder / "libraries.tsv").write_text(f"{others.OURS}\t1.0\t1\traw\tc d\nlibdeflate\t2.0\t1\traw\tc d\n")
        line = lambda lib, speed: ["", "d", "raw", lib, 6, "zlib", "file", 1024, 1024, 10**6, 500000, 10**9 / speed, 10**9 / speed, 9]
        (folder / "d-1024.1.tsv").write_text("".join("\t".join(map(str, line(*x))) + "\n" for x in ((others.OURS, speed), ("libdeflate", 100))))

    def test_cpus(self):
        """Every kind of CPU stands for itself, and of two machines with the same one, only one counts."""
        self.machine("x86_64", "Slow CPU", 50)
        self.machine("x86_64-new", "Slow CPU", 300)
        self.machine("x86_64-other", "Slow CPU", 200, "Features: avx2 avx512bw\n")
        others.table(str(self.at / "results"), str(self.at))
        text = (self.at / "others.markdown").read_text()
        self.assertIn("| 1 KB | Slow CPU | 50 | **0.50 loss** |", text)
        self.assertIn("|  | Slow CPU with AVX-512 | 200 | 2.00 win |", text)
        self.assertNotIn("3.00 win", text)
        self.assertIn("| Test | Slow CPU | Slow CPU with AVX-512 |", (self.at / "others.md").read_text())


class Setup(Folder):
    """bench/setup.sh, with stand-ins for Git, the compilers and the test data. BAD says what doesn't work: "get" or "build" for
    any version of one of the libraries, chromium, "get-HEAD" or "build-HEAD" for its newest one, "merge" for the pull requests
    of libdeflate and ISA-L, or "corpus"."""

    GIT = """#!/bin/bash
[ "$1" != init ] || { mkdir -p "$3/.git/info" "$3/lib/x86"; exec touch "$3/lib/x86/cpu_features.h"; }
if [ "$1" != -C ]; then # Only the pull requests are merged in this way.
	[ "$1" != merge ] || [ "$BAD" = merge ] || awk -v name="${PWD##*/}" '$2 == name && $3 ~ /^http/ { print $4 }' "${0%/*}/../bench/setup.sh" >version
	[ "$1" != rev-parse ] || cat version
	exit 0
fi
cd "$2" 2>/dev/null; name=${2##*/}; shift 2
case $1 in
rev-parse) cat version 2>/dev/null;;
fetch) [[ $name != chromium || " get get-$6 " != *" ${BAD:-nothing} "* ]] && echo "$6" >version;;
esac
"""
    BUILD = """#!/bin/bash
src=$1 tag=$3; shift 3
for name in "$@"; do
	has=$(cat "$src/$name/version" 2>/dev/null)
	if [[ $name = chromium && ( -z $has || " build build-$has " == *" ${BAD:-nothing} "* ) ]]; then echo "FAIL $tag $name: error"; else echo "ok   $tag $name"; fi
done
"""

    def run_setup(self, *names, bad="", **env):
        """(whether it fails, what it says, {folder: version})"""
        shutil.rmtree(self.at, ignore_errors=True)
        files = {"bin/git": self.GIT, "bin/sleep": "#!/bin/bash\n", "bench/build_libraries.sh": self.BUILD}
        files["bench/corpus.py"] = "import os, sys\nsys.exit(os.environ['BAD'] == 'corpus')\n"
        for name, text in files.items():
            (self.at / name).parent.mkdir(parents=True, exist_ok=True)
            (self.at / name).write_text(text)
            (self.at / name).chmod(0o755)
        shutil.copy(HERE.parent.parent / "bench/setup.sh", self.at / "bench")
        env = {"PATH": f"{self.at}/bin:{os.environ['PATH']}", "BAD": bad, "TAGS": "gcc", **env}
        done = subprocess.run(["bash", self.at / "bench/setup.sh", self.at / "data", *names], env=env, capture_output=True, text=True)
        return done.returncode != 0, done.stdout + done.stderr, {p.parent.name: p.read_text().strip() for p in self.at.glob("data/libraries/src/*/version")}

    def test_missing(self):
        """A library that isn't there would be missing in the results, and nobody would know. But no machine can build all."""
        self.assertEqual(self.run_setup("zlib", "chromium")[0], False)
        for bad, missing in {"get": "chromium, gcc/chromium", "build": "gcc/chromium", "corpus": "corpus.py"}.items():
            for names in ["zlib", "chromium"], ["all"]:
                fails, text, _ = self.run_setup(*names, bad=bad)
                self.assertEqual(fails, names != ["all"] or bad == "corpus", (names, text))
                self.assertIn(f"not everything could be downloaded and built: {missing}\n", text)

    def test_newest(self):
        for bad in "", "get-HEAD", "build-HEAD":
            fails, text, versions = self.run_setup("all", bad=bad, NEWEST="1")
            self.assertEqual((fails, "not everything" in text), (False, False), text)
            self.assertEqual((versions["zlib"], versions["chromium"]), ("HEAD", "2ca6c6d74020a2b02b80741c68843ff121490186" if bad else "HEAD"))
            self.assertEqual(versions["libdeflate"], "dev")  # That branch has more than the main one.
            self.assertNotEqual(versions["libdeflate-prs"], "HEAD")  # It has pull requests for one version, and stays what it is.

    def test_merged(self):
        """A library with pull requests only counts if the merge gives exactly the version that the results are from."""
        for name, folder in ("libdeflateprs", "libdeflate-prs"), ("isal", "isa-l"):
            for bad in "", "merge":
                fails, text, versions = self.run_setup("zlib", name, bad=bad)
                self.assertEqual((fails, folder in versions), (bad != "", bad == ""), text)


class Others(Folder):
    def measure(self, crashes=(), wrong=()):
        """What others.py says about zmash if some libraries crash, or are wrong. c-max.2 always works."""

        def main():
            to, name = sys.argv[sys.argv.index("-o") + 1], "x86_64"
            libs = ["zmash", *others.run.libraries()]
            (Path(to) / name).mkdir(parents=True, exist_ok=True)
            for part in 1, 2:
                if part == 2 or not set(crashes) & set(libs):
                    lines = [f"x86_64\tc\traw\t{lib}\t6\t{'FAILED' if lib in wrong else '1.0'}\t-\n" for lib in libs]
                    (Path(to) / name / f"c-max.{part}.tsv").write_text("".join(lines))
            sys.exit(bool(set(crashes) & set(libs)))

        shutil.rmtree(self.at / "x86_64", ignore_errors=True)
        with mock.patch.object(others.run, "main", main), mock.patch.object(others.run, "libraries", lambda: ["ect", "zlib"]):
            with mock.patch.object(sys, "argv", []), contextlib.redirect_stdout(io.StringIO()) as printed:
                return others.measure("x86_64", str(self.at), ["c-max"]), printed.getvalue()

    def test_who_was_it(self):
        """A crash takes the results of all libraries with it. It only counts if it was ours."""
        self.assertFalse(self.measure()[0])
        problem, printed = self.measure(crashes=["ect"])
        self.assertFalse(problem)
        self.assertIn("missing in the tables: c-max.1\n", printed)
        self.assertFalse((self.at / "x86_64/c-max.1.tsv").exists())  # The table must not take this for a win.
        self.assertIn("fails without the other libraries", self.measure(crashes=["zmash"])[0])

    def test_new_test(self):
        tests = others.run.tests()
        new = {"cs-new": others.run.Test("-m cs", like="cs-64k")}
        with mock.patch.object(others.run, "tests", lambda: tests | new):
            for cpu in "x86_64", "aarch64":
                chosen = others.chosen(cpu)
                self.assertEqual({*tests, *new} - {*chosen, *others.run.UNTIMED}, set(), "The file `others` doesn't say who takes part.")
                self.assertEqual(chosen["cs-new"], chosen["cs-64k"])

    def test_nobody_else(self):
        """Without the other libraries, everything would be a win."""
        (self.at / "libraries/out/gccn").mkdir(parents=True)
        for file in "isal.so", "libdeflate.so", "zlib-ng.so":
            (self.at / "libraries/out/gccn" / file).touch()
        self.assertEqual(others.not_built(self.at, ["gccn"]), ["zlib"])
        (self.at / "libraries/out/gccn/zlib.so").touch()
        self.assertEqual(others.not_built(self.at, ["gccn"]), [])

    def test_wrong(self):
        self.assertFalse(self.measure(wrong=["ect"])[0])
        self.assertIn("zmash was wrong 2 times", self.measure(wrong=["zmash"])[0])
        self.assertIn("zmash was wrong 2 times", self.measure(wrong=["zmash"], crashes=["ect"])[0])

    def test_count(self):
        """What a called function needs counts for that function only."""
        (self.at / "callgrind.out").write_text("fn=(1) one\n12 100\n+3 20\ncfn=(2) two\ncalls=1 5\n* 5000\n15 3\n\nfn=(2)\n5 5000\n")
        self.assertEqual(count.functions(self.at / "callgrind.out"), {"one": 123, "two": 5000})

    def test_limits(self):
        limits = size.limits()
        self.assertEqual(len(limits), 5)
        self.assertTrue(all(20_000 < n < 1_000_000 for n in limits.values()), limits)


if __name__ == "__main__":
    unittest.main()
