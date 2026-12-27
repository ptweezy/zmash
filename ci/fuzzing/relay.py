#!/usr/bin/env python3
"""relay.py - fuzzing without an end, in public: one run takes over from the other. fuzzing.yml calls this on GitHub's machines.

  relay.py run LEDGER         repeats all findings in LEDGER, and then runs every fuzzer for its share of MINUTES (default: 5). It goes on from
                              the inputs in fuzz/build/*/corpus. What it did ends up in target/fuzzing: records.jsonl, findings/, corpus/
  relay.py start LEDGER       prints run and digest of the corpus that the next run on this kind of machine goes on from, if there is one
  relay.py digest FOLDER      the checksum of a corpus, as it is in the records
  relay.py record LEDGER FROM...  adds what these folders have (each is a target/fuzzing) to LEDGER, and writes its page anew
  relay.py page LEDGER        only writes the page
  relay.py --test             tests this script

LEDGER is a checkout of the branch "fuzzing": runs/MONTH/RUN-ATTEMPT.jsonl with a line for each fuzzer and each repeated finding,
findings/TARGET-CHECKSUM with the input itself, and README.md, which is made from both."""
import datetime, hashlib, json, os, pathlib, platform, random, re, shutil, subprocess, sys, tempfile, time, unittest

ROOT = pathlib.Path(__file__).resolve().parents[2]
OUT = ROOT / "target" / "fuzzing"
REPO = os.environ.get("GITHUB_REPOSITORY") or "ptweezy/zmash"
SHARES = {"decompress": 8, "pieces": 7, "compress": 7, "flushes": 7, "checksum": 1}  # of the time


def digest(folder):
    """Of the contents alone, in any order: the names say nothing that isn't in them."""
    sums = sorted(hashlib.sha256(f.read_bytes()).hexdigest() for f in pathlib.Path(folder).rglob("*") if f.is_file())
    return hashlib.sha256("\n".join(sums).encode()).hexdigest()


def machine():
    return {"x86_64": "x86_64", "aarch64": "arm64", "arm64": "arm64"}[platform.machine()]


def cpu():
    text = subprocess.run(["lscpu"], capture_output=True, text=True, env={**os.environ, "LC_ALL": "C"}).stdout
    names = re.findall(r"^ *Model name: *(.*)$", text, re.M)
    return names[0].strip() if names else "unknown"


def records(ledger):
    """All of them, the oldest first"""
    lines = [json.loads(l) for f in pathlib.Path(ledger).glob("runs/*/*.jsonl") for l in f.read_text().splitlines()]
    return sorted(lines, key=lambda r: (r["time"], r["machine"], r["target"]))


def start(ledger):
    """The run whose corpus is the newest for this machine, and {target: digest}"""
    mine = [r for r in records(ledger) if r["machine"] == machine() and r["kind"] == "fuzz"]
    if not mine:
        return None, {}
    run = mine[-1]["run"]
    return run, {r["target"]: r["corpus"] for r in mine if r["run"] == run}


def output(command, **env):
    """(exit code, what it printed), which is also shown at once"""
    lines = []
    child = subprocess.Popen(command, cwd=ROOT, env={**os.environ, **env}, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, errors="replace")
    for line in child.stdout:
        print(line, end="", flush=True)
        lines.append(line)
    return child.wait(), "".join(lines)


def run(ledger):
    shutil.rmtree(OUT, ignore_errors=True)
    (OUT / "findings").mkdir(parents=True)
    minutes = float(os.environ.get("MINUTES") or 5)
    git = subprocess.run(["git", "rev-parse", "HEAD"], cwd=ROOT, check=True, capture_output=True, text=True).stdout.strip()
    rust = subprocess.run(["rustc", "+" + (os.environ.get("NIGHTLY") or "nightly"), "--version"], capture_output=True, text=True).stdout.strip()
    common = {"run": os.environ.get("GITHUB_RUN_ID") or "local", "attempt": int(os.environ.get("GITHUB_RUN_ATTEMPT") or 1), "commit": git,
              "machine": machine(), "cpu": cpu(), "cores": os.cpu_count(), "compiler": rust}
    ok, expected = True, start(ledger)[1]

    def note(**more):
        with open(OUT / "records.jsonl", "a") as f:
            f.write(json.dumps({"time": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"), **common, **more}) + "\n")

    # A corpus is only used if it is the one in the record. Then everybody can check what each run has begun with.
    came = {}
    for target in SHARES:
        corpus = ROOT / "fuzz/build" / target / "corpus"
        if corpus.is_dir() and any(corpus.iterdir()):
            came[target] = digest(corpus)
            if common["run"] != "local" and came[target] != expected.get(target):
                print(f"{target}: the corpus isn't the one in the ledger, so this starts from the seeds.")
                shutil.rmtree(corpus)
                del came[target]

    failing, known = set(), sorted((pathlib.Path(ledger) / "findings").glob("*-*"))
    for target in SHARES:
        code, _ = output(["fuzz/run.sh", target, "0", "0"])
        if code:
            sys.exit(f"{target} can't be built.")
        for file in (f for f in known if f.name.split("-")[0] == target):
            env = {"ASAN_OPTIONS": "detect_leaks=0"} if machine() == "arm64" else {}
            code, _ = output([f"fuzz/build/{target}/fuzz", "-timeout=60", "-rss_limit_mb=4000", str(file.resolve())], **env)
            note(kind="repeat", target=target, finding=file.name, passed=code == 0)
            if code:
                failing.add(target)
            ok &= code == 0

    for target, share in SHARES.items():
        folder, seed = pathlib.Path(tempfile.mkdtemp()), random.SystemRandom().randrange(1, 1 << 32)
        begin = time.time()
        code, text = output(["ci/exhaustive/fuzz.sh", target], MINUTES=str(minutes * share / sum(SHARES.values())), KEEP=str(folder), FUZZ_SEED=str(seed))
        seconds = round(time.time() - begin)
        did = re.search(r"^Did: (\d+) inputs, (\d+) places", text, re.M)
        # One mistake makes many inputs fail, in every run until it is corrected. The smallest ones are enough.
        failed, found = sorted(folder.iterdir(), key=lambda f: (f.stat().st_size, f.name)), []
        for file in failed[:1 if target in failing else 3]:
            name = f"{target}-{hashlib.sha256(file.read_bytes()).hexdigest()[:16]}"
            shutil.copy(file, OUT / "findings" / name)
            found.append(name)
        corpus = ROOT / "fuzz/build" / target / "corpus"
        shutil.copytree(corpus, OUT / "corpus" / target / "corpus")
        note(kind="fuzz", target=target, seed=seed, seconds=seconds, inputs=int(did[1]) if did else 0, places=int(did[2]) if did else 0,
             began=came.get(target, "seeds"), corpus=digest(corpus), kept=sum(1 for f in corpus.iterdir()), passed=code == 0, findings=found, failed=len(failed))
        ok &= code == 0
    return ok


def record(ledger, folders):
    """Everything here comes from the job that runs the fuzzers, so only what looks as it should gets in."""
    ledger, lines = pathlib.Path(ledger), []
    for folder in map(pathlib.Path, folders):
        for line in (folder / "records.jsonl").read_text().splitlines():
            r = json.loads(line)
            if r["target"] not in SHARES or r["kind"] not in ("fuzz", "repeat") or not re.fullmatch(r"\d+|local", r["run"]):
                sys.exit(f"What is this? {line[:300]}")
            datetime.datetime.strptime(r["time"], "%Y-%m-%dT%H:%M:%SZ")
            lines.append(r)
        for file in (folder / "findings").glob("*"):
            if not re.fullmatch(r"[a-z]+-[0-9a-f]{16}", file.name) or file.is_symlink() or file.stat().st_size > 1 << 20:
                sys.exit(f"What is {file.name!r}?")
            (ledger / "findings").mkdir(exist_ok=True)
            shutil.copy(file, ledger / "findings" / file.name)
    if not lines:
        sys.exit("There is nothing to record.")
    to = ledger / "runs" / lines[0]["time"][:7] / f"{lines[0]['run']}-{lines[0]['attempt']}.jsonl"
    to.parent.mkdir(parents=True, exist_ok=True)
    to.write_text("".join(json.dumps(r) + "\n" for r in lines))
    page(ledger)
    print(to.relative_to(ledger))


def state(all_):
    """{finding: {"first": record, "open": whether it still fails somewhere, "fixed": the first commit where it doesn't any more}}"""
    found, last = {}, {}
    for r in all_:
        for name in r.get("findings", []):
            found.setdefault(name, {"first": r, "fixed": None})
            last[name, r["machine"]] = (False, r["commit"])
        if r["kind"] == "repeat" and r["finding"] in found:
            last[r["finding"], r["machine"]] = (r["passed"], r["commit"])
    for name, f in found.items():
        mine = [v for (n, _), v in last.items() if n == name]
        f["open"] = not all(passed for passed, _ in mine)
        if not f["open"]:
            failed = [i for i, r in enumerate(all_) if name in r.get("findings", []) or r.get("finding") == name and not r["passed"]]
            f["fixed"] = next(r["commit"] for r in all_[failed[-1] + 1:] if r.get("finding") == name and r["passed"])
    return found


def many(n):
    for unit, word in (10**12, "trillion"), (10**9, "billion"), (10**6, "million"):
        if n >= unit:
            return f"{n / unit:.1f} {word}"
    return f"{n:,}"


def chart(fuzz):
    """How many places in the code each fuzzer reaches, over the hours that it has run, with a small chart for each"""
    w, h, top = 170, 90, 40
    out = [f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {len(SHARES) * (w + 20)} {h + top + 30}" font-family="system-ui,sans-serif" font-size="12">',
           "<style>text{fill:#59636e}.b{fill:#1f2328;font-weight:600}path{fill:none;stroke-width:2}.x86_64{stroke:#2a78d6}.arm64{stroke:#c4501b}.a{stroke:#d1d9e0;stroke-width:1}"
           "@media(prefers-color-scheme:dark){text{fill:#9198a1}.b{fill:#f0f6fc}.x86_64{stroke:#5b9ff0}.arm64{stroke:#ef8a5a}.a{stroke:#3d444d}}</style>"]
    for i, target in enumerate(SHARES):
        lines = {m: [] for m in ("x86_64", "arm64")}
        for m, points in lines.items():
            hours = 0
            for r in fuzz:
                if r["target"] == target and r["machine"] == m and r["places"]:
                    hours += r["seconds"] / 3600
                    points.append((hours, r["places"]))
        every = [p for points in lines.values() for p in points]
        if not every:
            continue
        low, high, far = min(p for _, p in every), max(p for _, p in every), max(x for x, _ in every)
        span = f"{low:,} to {high:,}" if low < high else f"{high:,}"
        low = min(low, high - 10)
        out.append(f'<g transform="translate({i * (w + 20) + 5} 0)"><text class="b" y="14">{target}</text><text y="31">{span}</text>'
                   f'<path class="a" d="M0 {top + h}H{w}"/><text y="{top + h + 17}">0</text><text x="{w}" y="{top + h + 17}" text-anchor="end">{far:,.1f} h</text>')
        for m, points in lines.items():
            if points:
                at = [(x / far * w, top + h - (y - low) / (high - low) * (h - 4)) for x, y in points]
                out.append(f'<path class="{m}" d="M{at[0][0]:.1f} {at[0][1]:.1f}' + "".join(f"L{x:.1f} {y:.1f}" for x, y in at[1:]) + ('h.1" stroke-linecap="round"/>' if len(at) == 1 else '"/>'))
        out.append("</g>")
    return "\n".join(out + ["</svg>"]) + "\n"


def page(ledger):
    ledger, all_ = pathlib.Path(ledger), records(ledger)
    fuzz, link = [r for r in all_ if r["kind"] == "fuzz"], f"https://github.com/{REPO}"
    commit = lambda c: f"[{c[:8]}]({link}/commit/{c})"
    job = lambda r: f"[{r['run']}]({link}/actions/runs/{r['run']}/attempts/{r['attempt']})"
    found = state(all_)
    still = sum(f["open"] for f in found.values())
    broken = [r for r in fuzz if not r["passed"] and not r["findings"]]
    hours = sum(r["seconds"] * r["cores"] for r in fuzz) / 3600
    text = [f"# Fuzzing zmash, without an end\n",
            "The fuzzers make inputs that nobody would think of, and check after each one that zmash neither crashes nor gives a wrong result: every way "
            "through the code against each other, and against other libraries. A run takes about five hours on two machines, an x86-64 and an ARM one, "
            "and starts the next one at its end. This page and everything on this branch is written by "
            f"[the workflow]({link}/actions/workflows/fuzzing.yml), and not by hand.\n",
            "**This says how much was tested and what was found. It doesn't prove that there are no mistakes.**\n",
            "| | |\n|---|---|", f"| Inputs that failed | {len(found)}, of which {still} still fail |", f"| Inputs tested | {many(sum(r['inputs'] for r in fuzz))} |",
            f"| CPU time | {hours:,.0f} hours, with all cores counted |", f"| Runs | {len({(r['run'], r['attempt']) for r in fuzz})}, since {fuzz[0]['time'][:10]} |",
            f"| Versions tested | {len({r['commit'] for r in fuzz})}, the newest is {commit(fuzz[-1]['commit'])} |",
            f"| Last record | {fuzz[-1]['time'].replace('T', ' ').rstrip('Z')} UTC |", ""]
    text += ["## Places in the code that they reach\n", "Blue is x86-64, and orange is ARM. A line that stays level says that new inputs hardly get anywhere new. "
             "It can fall when the code changes.\n", '<img src="places.svg" alt="Places in the code that each fuzzer reaches, over the hours that it has run">\n']
    text += ["## Findings\n", "Several inputs can fail for the same reason. At most three are kept for each fuzzer and run, the smallest ones.\n"]
    if found:
        text += ["| Input | Found | In | On | Now |\n|---|---|---|---|---|"]
        for name, f in sorted(found.items(), key=lambda x: x[1]["first"]["time"], reverse=True):
            r = f["first"]
            text.append(f"| [{name}](findings/{name}) | {r['time'][:10]}, run {job(r)} | {commit(r['commit'])} | {r['cpu']} | "
                        + ("**fails**" if f["open"] else f"passes since {commit(f['fixed'])}") + " |")
        text += ["", "Every run repeats all of them first. To repeat one, in a checkout of zmash:\n", "```sh", "git fetch origin fuzzing", "git show FETCH_HEAD:findings/NAME >input",
                 "fuzz/run.sh TARGET 0 0   # builds it. The target is the first word of the name", "fuzz/build/TARGET/fuzz input", "```\n"]
    else:
        text.append("None so far.\n")
    if broken:
        text += [f"{len(broken)} times, a fuzzer ended early without an input that fails, the last time in run {job(broken[-1])}. Its log says why.\n"]
    text += ["## The last 40 records\n", "| Time (UTC) | Run | Version | CPU | Fuzzer | Minutes | Inputs | Places | Corpus | Result |\n|---|---|---|---|---|---:|---:|---:|---:|---|"]
    for r in fuzz[:-41:-1]:
        text.append(f"| {r['time'][:16].replace('T', ' ')} | {job(r)} | {commit(r['commit'])} | {r['cpu'].replace('|', ' ')} | {r['target']} | {r['seconds'] / 60:.0f} | {many(r['inputs'])} | {r['places']:,} | {r['kept']:,} | "
                    + ("passed" if r["passed"] else "**failed**") + " |")
    text += ["", "## How to check this\n",
             "- [`runs/`](runs) has a file for each run, with a line for each fuzzer: time, version, compiler, CPU, seed, inputs, and the checksums of the corpus at its start and end.",
             "- The history of this branch shows every change, and each run has a public log. GitHub deletes the logs after a while, and the records stay.",
             f"- GitHub signs each file: `gh attestation verify runs/MONTH/FILE -R {REPO}` says which workflow and version it comes from.",
             "- Each corpus is a file of its run for 90 days. `ci/fuzzing/relay.py digest FOLDER` has to give the checksum in the record, and `began` in one run is `corpus` in the one before, or `seeds`.",
             "- A finding can be repeated exactly, but not a whole run: several processes exchange what they find, and their timing differs each time.", ""]
    (ledger / "README.md").write_text("\n".join(text))
    (ledger / "places.svg").write_text(chart(fuzz))


class Test(unittest.TestCase):
    def setUp(self):
        self.d = pathlib.Path(tempfile.mkdtemp())
        self.n = 0

    def tearDown(self):
        shutil.rmtree(self.d)

    def folder(self, run, *lines, findings=()):
        f = self.d / f"from{run}"
        (f / "findings").mkdir(parents=True)
        for name in findings:
            (f / "findings" / name).write_bytes(b"x")
        base = {"attempt": 1, "commit": run * 40, "cpu": "A CPU", "cores": 4, "compiler": "rustc", "run": run}
        fuzz = {"kind": "fuzz", "seed": 1, "seconds": 60, "inputs": 10**6, "places": 100, "began": "seeds", "corpus": "c" + run, "kept": 3, "passed": True, "findings": []}
        with open(f / "records.jsonl", "w") as out:
            for l in lines:
                self.n += 1
                out.write(json.dumps({**base, **(fuzz if l.get("kind", "fuzz") == "fuzz" else {}), "machine": machine(), "target": "pieces", "time": f"2027-01-01T00:{self.n:02}:00Z", **l}) + "\n")
        return f

    def test_a_finding_and_its_end(self):
        name, ledger = "pieces-0123456789abcdef", self.d / "ledger"
        ledger.mkdir()
        record(ledger, [self.folder("1", {})])
        self.assertIn("None so far", (ledger / "README.md").read_text())
        record(ledger, [self.folder("2", {"passed": False, "findings": [name]}, findings=[name])])
        self.assertIn("1, of which 1 still fail", (ledger / "README.md").read_text())
        record(ledger, [self.folder("3", {"kind": "repeat", "finding": name, "passed": False})])
        self.assertTrue(state(records(ledger))[name]["open"])
        record(ledger, [self.folder("4", {"kind": "repeat", "finding": name, "passed": True}, {})])
        f = state(records(ledger))[name]
        self.assertEqual((f["open"], f["fixed"]), (False, "4" * 40))
        self.assertIn("passes since", (ledger / "README.md").read_text())
        self.assertEqual(start(ledger), ("4", {"pieces": "c4"}))
        # Fails again, and passes again
        record(ledger, [self.folder("5", {"kind": "repeat", "finding": name, "passed": False})])
        self.assertTrue(state(records(ledger))[name]["open"])
        record(ledger, [self.folder("6", {"kind": "repeat", "finding": name, "passed": True})])
        self.assertEqual(state(records(ledger))[name]["fixed"], "6" * 40)

    def test_fixed_on_one_machine_only(self):
        name = "pieces-0123456789abcdef"
        a, b = {"time": "1", "target": "pieces", "commit": "a", "machine": "arm64"}, {"time": "2", "target": "pieces", "commit": "b", "machine": "x86_64"}
        all_ = [{**a, "kind": "fuzz", "findings": [name]}, {**b, "kind": "repeat", "finding": name, "passed": True}]
        self.assertTrue(state(all_)[name]["open"])

    def test_strange_things_stay_out(self):
        for i, more in enumerate(({"target": "../x"}, {"run": "1/../2"}, {"kind": "else"})):
            with self.assertRaises(SystemExit):
                record(self.d / "l", [self.folder(str(i), more)])
        with self.assertRaises(SystemExit):
            record(self.d / "l", [self.folder("9", {}, findings=["README.md"])])

    def test_digest(self):
        a, b = self.d / "a", self.d / "b"
        for d, names in (a, "xy"), (b, "yx"):
            d.mkdir()
            for n, text in zip(names, "12"):
                (d / n).write_text(text)
        self.assertEqual(digest(a), digest(b))
        (a / "x").write_text("3")
        self.assertNotEqual(digest(a), digest(b))


if __name__ == "__main__":
    match sys.argv[1:]:
        case ["run", ledger]:
            sys.exit(0 if run(ledger) else 1)
        case ["start", ledger]:
            before, _ = start(ledger)
            print(f"run={before or ''}\nmachine={machine()}")
        case ["digest", folder]:
            print(digest(folder))
        case ["record", ledger, *folders]:
            record(ledger, folders)
        case ["page", ledger]:
            page(ledger)
        case ["--test"]:
            unittest.main(argv=sys.argv[:1])
        case _:
            sys.exit(__doc__)
