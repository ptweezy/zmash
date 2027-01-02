#!/usr/bin/env python3
"""Tests the scripts that make a release, with a made-up one for 320 platforms and a made-up GitHub.

test.py [NAME...]    takes half a minute, and needs Python, bash, git, jq and GitHub's tool gh. Nothing leaves this computer.
"""
import contextlib, datetime, http.server, io, json, os, re, shutil, stat, subprocess, sys, tarfile, tempfile, threading, unittest, zipfile
from hashlib import sha256
from pathlib import Path
from unittest import mock
from urllib.parse import parse_qsl, urlsplit

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import files, night, notes, repeat, version as versions  # noqa: E402

NAME, VERSION = versions.NAME, versions.read()
HEADER = f"capi/include/{NAME}.h"
COMMIT = "a" * 40
LOG = "# Changes\n\n## Unreleased\n\nThe first version.\n"  # not the real one, because these tests also run in the commit of a release


def stop(function, *args):
    """What a function says when it ends the program"""
    files.problems.clear()
    with contextlib.redirect_stdout(io.StringIO()):
        try:
            function(*args)
        except SystemExit as e:
            return str(e.code)
    return None


class Folder(unittest.TestCase):
    """Each test has a folder of its own."""

    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.at = Path(temporary.name)
        files.problems.clear()

    def run_with(self, gh, command, **env):
        """(exit code, what it says, what it writes into $GITHUB_OUTPUT) of a program, with another program in the place of gh"""
        bin = self.at / "bin"
        bin.mkdir(exist_ok=True)
        (bin / "gh").write_text(f"#!{sys.executable}\n" + gh)
        (bin / "gh").chmod(0o755)
        github = {"GITHUB_REPOSITORY": "o/r", "GITHUB_SHA": COMMIT, "GITHUB_OUTPUT": str(self.at / "output"), "GITHUB_STEP_SUMMARY": ""}
        (self.at / "output").write_text("")
        done = subprocess.run(command, env={**os.environ, "PATH": f"{bin}:{os.environ['PATH']}", "AT": str(self.at)} | github | env, capture_output=True, text=True)
        return done.returncode, done.stdout + done.stderr, (self.at / "output").read_text()


class Version(Folder):
    def setUp(self):
        super().setUp()
        for f in "Cargo.toml", "Cargo.lock", "capi/Cargo.toml", HEADER, "fuzz/Cargo.toml", "fuzz/Cargo.lock", "ci/release/version.py":
            (self.at / f).parent.mkdir(parents=True, exist_ok=True)
            shutil.copy(versions.ROOT / f, self.at / f)
        (self.at / "CHANGELOG.md").write_text(LOG)

    def run_it(self, *args):
        done = subprocess.run([sys.executable, self.at / "ci/release/version.py", *args], capture_output=True, text=True)
        return done.returncode, done.stdout + done.stderr

    def test_every_place_counts(self):
        self.assertEqual(self.run_it(), (0, VERSION + "\n"))
        for f in "Cargo.toml", "Cargo.lock", "capi/Cargo.toml", HEADER, "fuzz/Cargo.lock":
            old = (self.at / f).read_text()
            (self.at / f).write_text(old.replace(f'"{VERSION}"', '"9.8.7"', 1))
            code, said = self.run_it("--check")
            self.assertEqual(code, 1, f)
            self.assertIn(f"9.8.7 in {f}\n", said)
            (self.at / f).write_text(old)

    def test_new_version(self):
        self.assertEqual(self.run_it("--set", "99.0.0-rc.1")[0], 0)
        self.assertEqual(self.run_it("--check", "v99.0.0-rc.1"), (0, "99.0.0-rc.1\n"))
        self.assertIn('version = "0.0.0"', (self.at / "fuzz/Cargo.toml").read_text())  # never gets released
        self.assertRegex((self.at / "CHANGELOG.md").read_text(), r"## Unreleased\n\n## 99\.0\.0-rc\.1 \(\d{4}-\d\d-\d\d\)\n\n[^#\n]")
        self.assertIn("a section for 99.0.0-rc.1 already", self.run_it("--set", "99.0.0-rc.1")[1])

    def test_the_first_version(self):
        """It can be the one that is there already."""
        for args in ["init", "-q"], ["add", "-A"]:
            subprocess.run(["git", *args], cwd=self.at, check=True)
        self.assertEqual(self.run_it("--set", VERSION), (0, "Changed: CHANGELOG.md\n"))
        self.assertEqual(self.run_it("--check", f"v{VERSION}"), (0, VERSION + "\n"))

    def test_the_version_before(self):
        for v in "98.0.0", "99.0.0-rc.1", "99.0.0-rc.2", "99.0.0":
            self.run_it("--set", v)
        program = "import version as v; print(*map(v.before, ('99.0.0', '99.0.0-rc.2', '99.0.0-rc.1', '98.0.0', '97.0.0')))"
        done = subprocess.run([sys.executable, "-c", program], cwd=self.at / "ci/release", capture_output=True, text=True)
        self.assertEqual(done.stdout, "98.0.0 99.0.0-rc.1 98.0.0 None None\n", done.stderr)

    def test_other_places(self):
        (self.at / "docs").mkdir()
        for name, text in ("README.md", f"Version {VERSION} is the first.\n"), ("other.md", f"4{VERSION} is something else.\n"), ("docs/releasing.md", f"{VERSION} is an example.\n"):
            (self.at / name).write_text(text)
        for args in ["init", "-q"], ["add", "-A"]:
            subprocess.run(["git", *args], cwd=self.at, check=True)
        code, said = self.run_it("--set", "99.0.0")
        self.assertTrue(said.endswith(f"These lines still say {VERSION}. Should they?\nREADME.md:1:Version {VERSION} is the first.\n"), said)

    def test_tags(self):
        self.assertIn(f"CHANGELOG.md says nothing about {VERSION}", self.run_it("--check", f"v{VERSION}")[1])
        self.run_it("--set", "99.0.0")
        self.assertIn("The tag for it would be v99.0.0.", self.run_it("--check", "v99.0.1")[1])
        self.assertIn("The tag for it would be v99.0.0.", self.run_it("--check", "99.0.0")[1])
        log = self.at / "CHANGELOG.md"
        log.write_text(log.read_text().replace("## Unreleased\n", "## Unreleased\n\n- One more thing\n"))
        self.assertIn('still has something under "Unreleased"', self.run_it("--check", "v99.0.0")[1])
        self.run_it("--set", "99.0.1")
        self.assertEqual(self.run_it("--check", "v99.0.1"), (0, "99.0.1\n"))
        self.run_it("--set", "99.0.2")  # nothing is new in it
        self.assertIn("CHANGELOG.md says nothing about 99.0.2", self.run_it("--check", "v99.0.2")[1])

    def test_strange_versions(self):
        for v in "1.2", "1.2.3.4", "1.2.3-rc1", "1.2.3-dev", "$(id)", "1.2.3\n", "":
            self.assertEqual(self.run_it("--set", v)[0], 1, v)


def make_package(folder, target, version=VERSION, change=None, links={"lib/library.so": "library.so.1"}):
    """A package like those of ci/package.sh, but with a library that is only a few bytes. `change` can change its files."""
    name = f"{NAME}-{version}-{target}"
    inside = {f: (versions.ROOT / f).read_bytes() for f in ("LICENSE-MIT", "LICENSE-APACHE", "README.md")}
    inside |= {f"include/{NAME}.h": (versions.ROOT / HEADER).read_bytes(), "lib/library.a": target.encode() * 50, "lib/library.so.1": b"shared"}
    inside = {f"{name}/{f}": data for f, data in inside.items()}
    if change:
        change(inside, name)
    folder.mkdir(parents=True, exist_ok=True)
    archive = folder / (name + (".zip" if "windows" in target else ".tar.gz"))
    if archive.suffix == ".zip":
        with zipfile.ZipFile(archive, "w") as z:
            for f, data in inside.items():
                z.writestr(f, data)
    else:
        with tarfile.open(archive, "w:gz") as t:
            for f, data in inside.items():
                entry = tarfile.TarInfo(f)
                entry.size = len(data)
                t.addfile(entry, io.BytesIO(data))
            for f, to in links.items():
                entry = tarfile.TarInfo(f"{name}/{f}")
                entry.type, entry.linkname = tarfile.SYMTYPE, to
                t.addfile(entry)
    info = {"target": target, "version": version, "archive": archive.name, "rustc": "rustc 1.100.0", "code": 40000 + len(target), "about": "A made-up platform (kernel 4.1+, `x` 2.36+)"}
    (folder / f"{name}.json").write_text(json.dumps(info))
    return archive


class GitHub:
    """The part of GitHub that has to do with releases. The real program gh talks to it: it takes this for a proxy, and for the
    host github.localhost, it uses no encryption."""

    API = "http://api.github.localhost/repos/o/r/"

    def __init__(self, releases=(), commit=COMMIT, tag=True, fail=0, damage=0, hidden=0):
        self.lock, self.calls, self.next_id = threading.Lock(), [], 100
        self.releases, self.commit, self.tag = list(releases), commit, tag
        self.fail, self.damage, self.hidden = fail, damage, hidden  # so many calls fail, uploads arrive damaged, lists lack the draft

    @contextlib.contextmanager
    def serve(self):
        """The variables that make gh use this instead of the real one"""
        with http.server.ThreadingHTTPServer(("127.0.0.1", 0), Handler) as server:
            server.github, server.handle_error = self, lambda *args: None  # gh doesn't always wait for the last answer.
            threading.Thread(target=server.serve_forever, args=[0.05], daemon=True).start()
            proxy = f"http://127.0.0.1:{server.server_port}"
            yield {"GH_HOST": "github.localhost", "GH_TOKEN": "x", "GH_NO_UPDATE_NOTIFIER": "1", "HTTP_PROXY": proxy, "HTTPS_PROXY": proxy, "NO_PROXY": ""}
            server.shutdown()

    def release(self, **fields):
        """What GitHub says about a release"""
        self.next_id += 1
        return {
            "id": self.next_id, "url": f"{self.API}releases/{self.next_id}", "html_url": "https://github.localhost/draft", "name": "", "body": "",
            "upload_url": f"http://uploads.github.localhost/repos/o/r/releases/{self.next_id}/assets{{?name,label}}", "assets": [], "prerelease": False,
            "created_at": "2026-12-25T00:00:00Z", "published_at": None, "author": {"login": "somebody"}} | fields

    def asset(self, name, digest, state="uploaded"):
        self.next_id += 1
        return {"id": self.next_id, "url": f"{self.API}releases/assets/{self.next_id}", "name": name, "digest": digest, "state": state}

    def answer(self, method, url, data):
        """(status, JSON, address of the next page) for one call"""
        self.calls.append((method, url.path))
        if self.fail:
            self.fail -= 1
            return 502, {"message": "a bad connection"}, None
        query, what = dict(parse_qsl(url.query)), url.path.removeprefix("/repos/o/r/")
        if url.path == "/graphql":
            asked = json.loads(data)
            tag = asked["variables"]["tagName"]
            if "ref(" in asked["query"]:
                return 200, {"data": {"repository": {"ref": {"id": "x"} if self.tag and tag.startswith("refs/tags/v") else None}}}, None
            found = [{"databaseId": r["id"], "isDraft": r["draft"]} for r in self.releases if r["tag_name"] == tag]
            return 200, {"data": {"repository": {"release": found[0] if found else None}}}, None
        if what.startswith("commits/refs/tags/v"):
            return 200, {"sha": self.commit}, None
        if what.startswith("commits/tags/v"):  # This works for the tags that "git tag" makes, but not for those of "git tag -a".
            return 422, {"message": "No commit found for SHA: " + what.removeprefix("commits/")}, None
        if what == "releases" and method == "POST":
            self.releases.append(self.release(**json.loads(data)))
            return 201, self.releases[-1], None
        if what == "releases":
            self.hidden -= (hide := bool(self.releases) and self.hidden > 0)
            return 200, [] if hide else self.releases, None
        number = re.fullmatch(r"releases/(?:assets/)?(\d+)(?:/assets)?", what)
        number = number and int(number[1])
        for release in self.releases:
            if release["id"] == number and what.endswith("/assets") and method == "POST":
                damaged, self.damage = self.damage > 0, max(self.damage - 1, 0)
                if query["name"] in [a["name"] for a in release["assets"]]:
                    return 422, {"message": "already_exists"}, None
                release["assets"].append(self.asset(query["name"], "sha256:" + sha256(data + b"?" * damaged).hexdigest()))
                return 201, release["assets"][-1], None
            if release["id"] == number and what.endswith("/assets"):
                page, size = int(query.get("page", 1)), int(query.get("per_page", 30))
                more = f"{self.API}{what}?per_page={size}&page={page + 1}" if len(release["assets"]) > page * size else None
                return 200, release["assets"][(page - 1) * size : page * size], more
            if release["id"] == number:
                if method == "PATCH":
                    release.update(json.loads(data))
                return 200, release, None
            if method == "DELETE" and number in [a["id"] for a in release["assets"]]:
                release["assets"] = [a for a in release["assets"] if a["id"] != number]
                return 204, None, None
        return 404, {"message": "Not Found"}, None


class Handler(http.server.BaseHTTPRequestHandler):
    protocol_version, wbufsize = "HTTP/1.1", -1

    def do_GET(self):
        data = self.rfile.read(int(self.headers.get("Content-Length", 0)))
        with self.server.github.lock:
            status, answer, more = self.server.github.answer(self.command, urlsplit(self.path), data)
        text = b"" if answer is None else json.dumps(answer).encode()
        self.send_response(status)
        for name, value in ("Content-Type", "application/json"), ("Content-Length", len(text)), ("Link", more and f'<{more}>; rel="next"'):
            if value is not None:
                self.send_header(name, str(value))
        self.end_headers()
        self.wfile.write(text)

    do_POST = do_PATCH = do_DELETE = do_GET

    def log_message(self, *args):
        pass


class Release(Folder):
    """A release for 320 platforms, from jobs that make 30 packages each"""

    @classmethod
    def setUpClass(cls):
        super().setUpClass()
        common = [t for _, _, t in notes.COMMON if "-" in t]
        cls.targets = common + [f"cpu{i}-unknown-system" for i in range(320 - len(common))]
        cls.made = tempfile.TemporaryDirectory()
        cls.built = Path(cls.made.name, "built")
        for i, target in enumerate(cls.targets):
            make_package(cls.built / f"packages-{i // 30}", target)
        source = cls.built / "source"
        source.mkdir()
        with tarfile.open(source / f"{NAME}-{VERSION}.tar.gz", "w:gz") as t, tarfile.open(source / f"{NAME}-{VERSION}.crate", "w:gz") as crate:
            crate.add(versions.ROOT / "Cargo.toml", f"{NAME}-{VERSION}/Cargo.toml")
            t.add(versions.ROOT / "README.md", f"{NAME}-{VERSION}/README.md")
        for target, end in ("source", "tar.gz"), ("crate", "crate"):
            (source / f"{target}.json").write_text(json.dumps({"target": target, "version": VERSION, "archive": f"{NAME}-{VERSION}.{end}"}))

    @classmethod
    def tearDownClass(cls):
        cls.made.cleanup()

    def setUp(self):
        super().setUp()
        self.files, self.results = self.at / "files", self.at / "results"
        self.results.mkdir()
        self.enterContext(mock.patch.object(files, "expected", lambda: {t: "" for t in self.targets}))
        (self.at / "CHANGELOG.md").write_text(LOG)
        self.enterContext(mock.patch.object(versions, "LOG", self.at / "CHANGELOG.md"))

    def collect(self, *folders):
        return stop(files.collect, self.files, folders or [self.built], True)

    def tested(self, *lines, job="tested-x"):
        (self.results / job).mkdir(exist_ok=True)
        with open(self.results / job / "x.jsonl", "a") as f:
            for line in lines:
                print(line if isinstance(line, str) else json.dumps(line), file=f)

    def write_notes(self):
        self.assertIsNone(self.collect())
        problem = stop(notes.write, self.files, [self.results])
        return problem, (self.files / "NOTES.md").read_text(), (self.files / "PLATFORMS.md").read_text()

    # files.py

    def test_all_is_well(self):
        self.assertIsNone(self.collect())
        self.assertEqual(len(list(self.files.iterdir())), 320 + 2 + 2)
        self.assertIsNone(stop(files.check, self.files, files.seal(self.files)))
        subprocess.run(["sha256sum", "-c", "--quiet", "SHA256SUMS"], cwd=self.files, check=True)

    def test_a_tar_that_looks_like_a_zip(self):
        archive = make_package(self.at / "new", "new-unknown-linux")
        archive.write_bytes(archive.read_bytes() + b"PK\5\6" + bytes(18))
        self.assertIsNone(stop(files.collect, self.files, [self.built, self.at / "new"], False))

    def test_every_change_is_noticed(self):
        self.assertIsNone(self.collect())
        seal, victim = files.seal(self.files), self.files / f"{NAME}-{VERSION}-x86_64-unknown-linux-gnu.tar.gz"
        good, sums = victim.read_bytes(), (self.files / "SHA256SUMS").read_text()
        victim.write_bytes(good[:-1] + bytes([good[-1] ^ 1]))
        self.assertIn(f"{victim.name} has changed", stop(files.check, self.files, seal))
        files.write_sums(self.files)  # somebody who changes a package can change its checksum, too
        self.assertIn("SHA256SUMS isn't the one", stop(files.check, self.files, seal))
        (self.files / "SHA256SUMS").write_text(sums)
        victim.unlink()
        self.assertIn(f"{victim.name} is missing", stop(files.check, self.files, seal))
        victim.write_bytes(good)
        (self.files / "extra.zip").write_bytes(b"x")
        self.assertIn("extra.zip is new", stop(files.check, self.files, seal))
        (self.files / "extra.zip").unlink()
        self.assertIsNone(stop(files.check, self.files, seal))
        self.assertIn("SHA256SUMS isn't the one", stop(files.check, self.files, "0" * 64))
        self.assertIn("no seal to compare with", stop(files.check, self.files, ""))  # the output of a job that has failed
        (self.files / "NOTES.md").write_text("The text")
        seal = files.seal(self.files)
        (self.files / "NOTES.md").write_text("Another text")
        self.assertIsNotNone(stop(files.check, self.files, seal))

    def test_wrong_packages(self):
        def header(inside, name):
            inside[f"{name}/include/{NAME}.h"] += b"\n#include <evil.h>\n"

        def outside(inside, name):
            inside["../../.bashrc"] = b""

        def second_folder(inside, name):
            inside["other/file"] = b""

        def no_license(inside, name):
            del inside[f"{name}/LICENSE-MIT"]

        for change, says in (header, f"include/{NAME}.h in"), (outside, "a strange path"), (second_folder, "only have the folder"), (no_license, "no LICENSE-MIT"):
            for target in "new-unknown-linux", "new-pc-windows-msvc":
                make_package(self.at / change.__name__ / target, target, change=change)
                self.assertIn(says, self.collect(self.built, self.at / change.__name__ / target))
                shutil.rmtree(self.files)
        for i, link in enumerate(("/etc/passwd", "../../other", "missing.so")):
            make_package(self.at / f"link{i}", "new-unknown-linux", links={"lib/library.so": link})
            self.assertIn("a link to something else", self.collect(self.built, self.at / f"link{i}"))
            shutil.rmtree(self.files)
        archive = make_package(self.at / "linkz", "new-pc-windows-msvc")
        link = zipfile.ZipInfo(f"{NAME}-{VERSION}-new-pc-windows-msvc/link")
        link.external_attr = (stat.S_IFLNK | 0o777) << 16
        with zipfile.ZipFile(archive, "a") as z:
            z.writestr(link, "/etc/passwd")
        self.assertIn("a link to something else", self.collect(self.built, self.at / "linkz"))
        shutil.rmtree(self.files)
        make_package(self.at / "gone", "new-unknown-linux").unlink()
        self.assertIn("but that isn't there", self.collect(self.built, self.at / "gone"))
        shutil.rmtree(self.files)
        make_package(self.at / "old", "new-unknown-linux", version="0.0.9")
        self.assertIn("isn't a name for something of version", self.collect(self.built, self.at / "old"))
        shutil.rmtree(self.files)
        damaged = make_package(self.at / "damaged", "new-unknown-linux")
        damaged.write_bytes(damaged.read_bytes()[:200])
        self.assertIn("can't be read", self.collect(self.built, self.at / "damaged"))

    def test_bundles(self):
        for target, end in ("xcframework", "apple.xcframework.zip"), ("android", "android.aar"), ("wasm", "js.tgz"):
            make_package(self.at / "bundles", "x")  # only its name isn't one of a platform
            for old in (self.at / "bundles").glob("*-x.*"):
                old.unlink()
            name = f"{NAME}-{VERSION}-{end}"
            if end.endswith("tgz"):
                with tarfile.open(self.at / "bundles" / name, "w:gz") as t:
                    t.add(versions.ROOT / "README.md", "package/README.md")
            else:
                with zipfile.ZipFile(self.at / "bundles" / name, "w") as z:
                    z.writestr("a/file", "x")
            (self.at / "bundles" / name.replace(end, target + ".json")).write_text(json.dumps({"target": target, "version": VERSION, "archive": name}))
        self.assertIsNone(self.collect(self.built, self.at / "bundles"))
        self.tested({"target": "android", "how": "native", "what": "programs for x86", "where": "Linux"}, {"target": "wasm", "how": "untested", "what": "Deno", "where": "?"})
        self.assertIsNone(stop(notes.write, self.files, [self.results]))
        platforms = (self.files / "PLATFORMS.md").read_text()
        self.assertIn("320 platforms: ", platforms)
        self.assertRegex(platforms, r"\n\nThese are for more than one platform:\n\n\| Bundle +\|.*\n.*\n\| android +\|.*\| programs for x86 on a real CPU \(Linux\) \|\n")
        self.assertRegex((self.files / "NOTES.md").read_text(), r"\| Android .*\| programs for x86 on a real CPU \|\n(.*\n)*\| WebAssembly +\| browsers.*\| only built \|\n")
        for end in "apple.xcframework.zip", "android.aar", "js.tgz":
            self.assertRegex((self.files / "NOTES.md").read_text(), rf"\| \[{NAME}-{VERSION}-{end}\]\(https://[^)]*-{end}\) +\| +\S+ KB \| ")
        text = (self.files / "NOTES.md").read_text()
        url = f"https://github.com/{notes.REPOSITORY}/releases/download/v{VERSION}/{NAME}-{VERSION}-"
        sha256 = files.digest(self.files / f"{NAME}-{VERSION}-apple.xcframework.zip")
        self.assertIn(f'`.binaryTarget(name: "{NAME}", url: "{url}apple.xcframework.zip", checksum: "{sha256}")`', text)
        self.assertIn(f"`npm install {url}js.tgz`", text)
        self.assertIn(f'`implementation(files("{NAME}-{VERSION}-android.aar"))`', text)
        self.assertIn("`buildFeatures { prefab = true }`", text)

    def test_too_few_or_too_many(self):
        make_package(self.at / "wrong", "m68k-unknown-none-elf")
        self.assertEqual(self.collect(self.built, self.at / "wrong"), "files.py: there is a package for m68k-unknown-none-elf, but ci/targets.py leaves this platform out")
        shutil.rmtree(self.files)
        self.assertIn("there is no package for cpu12-unknown-system", stop(files.collect, self.files, [self.built / "packages-0"], True))
        shutil.rmtree(self.files)
        self.assertIsNone(stop(files.collect, self.files, [self.built / "packages-0"], False))  # a rehearsal with a few
        shutil.rmtree(self.files)
        make_package(self.at / "again", self.targets[0])
        self.assertIn("is there more than once", self.collect(self.built, self.at / "again"))
        shutil.rmtree(self.files)
        (self.at / "again" / "notes.txt").write_text("?")
        self.assertIn("nothing describes", self.collect(self.at / "again"))
        with mock.patch.object(files, "MOST", 300):
            shutil.rmtree(self.files)
            self.assertIn("a release on GitHub can only have 300", self.collect())

    # notes.py

    def test_notes(self):
        self.tested(
            {"target": "x86_64-unknown-linux-gnu", "how": "native", "what": "all tests", "where": "Linux, AMD EPYC 7763 64-Core Processor"},
            {"target": "x86_64-unknown-linux-gnu", "how": "emulated", "what": "package", "where": "Linux, QEMU"},
            {"target": "s390x-unknown-linux-gnu", "how": "emulated", "what": "package", "where": "Linux, QEMU"},
            {"target": "x86_64-unknown-linux-gnu", "how": "untested", "what": "AVX-512", "where": "no machine had it"},
            {"target": "x86_64-unknown-linux-gnu", "how": "untested", "what": "AVX-512", "where": "no machine had it"},
            {"target": "x86_64-something-else", "how": "native", "what": "package", "where": ""},
        )
        (self.results / "performance.md").write_text("# Decompression\n\n| | MB/s |\n|---|---:|\n| this library | 1,234 |\n")
        problem, text, platforms = self.write_notes()
        self.assertIsNone(problem)
        self.assertIn("320 platforms: 1 were tested on real CPUs, 1 in emulators, and 318 were only built.", " ".join(text.split()))
        row = next(line for line in platforms.splitlines() if line.startswith("| x86_64-unknown-linux-gnu "))
        self.assertRegex(row, r"\| on a real CPU +\| all tests on a real CPU \(Linux, AMD EPYC 7763 64-Core Processor\); package in an emulator \(Linux, QEMU\) ")
        self.assertRegex(text, r"\| Linux +\| IBM Z +\| \[[^\]]*-s390x-unknown-linux-gnu.tar.gz\]\(https://[^)]*\) +\| +\S+ KB \| in an emulator +\|")
        self.assertRegex(text, r"\| macOS +\| Intel +\| .* \| only built +\|")
        self.assertEqual(text.count("- AVX-512 (x86_64-unknown-linux-gnu): no machine had it\n"), 1)
        self.assertNotIn("| this library | 1,234 |", text)
        self.assertIn("| this library | 1,234 |", (self.files / "SPEED.md").read_text())
        self.assertEqual(platforms.count("\n| "), 320 + 1)
        self.assertIn("They were built with rustc 1.100.0.", platforms)
        self.assertNotIn("All changes since", text)
        self.assertIn(f"`cargo add {NAME}@{VERSION}`. The crate on [crates.io](https://crates.io/crates/{NAME}/{VERSION}) is the same file as "
                      f"[{NAME}-{VERSION}.crate](https://github.com/{notes.REPOSITORY}/releases/download/v{VERSION}/{NAME}-{VERSION}.crate).", text)
        self.assertNotIn("npm install", text)  # There is no such bundle this time.
        self.assertLess(len(text), 20_000)
        shown = re.sub(r"<details>\n<summary><b>.*</b></summary>\n\n[\s\S]*?\n\n</details>\n", "", text)
        self.assertEqual(text.count("<details>"), 3)
        self.assertNotIn("|", shown)  # What is new, and the rest after a click
        self.assertIn("  PLATFORMS.md\n", (self.files / "SHA256SUMS").read_text())
        self.assertNotIn("NOTES.md", (self.files / "SHA256SUMS").read_text())
        self.assertIsNone(stop(files.check, self.files, files.seal(self.files)))

    def test_how_to_build_it_again(self):
        for path, there in ("ci/README.md", True), ("ci/nothing.md", False):
            with mock.patch.object(notes, "AGAIN", path):
                problem, text, _ = self.write_notes()
            self.assertIsNone(problem)
            self.assertEqual(f"[build it yourself](https://github.com/{notes.REPOSITORY}/blob/v{VERSION}/{path})" in text, there)
            shutil.rmtree(self.files)

    def test_only_its_code(self):
        elsewhere = {"what": "static library", "where": "in a program for Linux, QEMU"}
        self.tested({"target": "s390x-unknown-linux-gnu", "how": "emulated", **elsewhere}, {"target": "i686-unknown-linux-gnu", "how": "native", **elsewhere},
                    {"target": "x86_64-unknown-linux-gnu", "how": "native", **elsewhere}, {"target": "x86_64-unknown-linux-gnu", "how": "emulated", "what": "package", "where": ""})
        problem, text, platforms = self.write_notes()
        self.assertIsNone(problem)
        self.assertIn("0 were tested on real CPUs, 1 in emulators, of 2 only the code in programs for other systems, and 317 were only built.", platforms)
        self.assertRegex(platforms, r"\n\| s390x-unknown-linux-gnu .*\| only its code +\| static library in an emulator \(in a program for Linux, QEMU\) \|\n")
        self.assertRegex(text, r"\| Linux +\| 32-bit x86 .*\| only its code +\|")
        self.assertLess(platforms.count(" "), 60_000)  # The long line with the tests of x86-64 doesn't make all others longer.

    def test_tests_can_only_speak_for_themselves(self):
        evil = 'fine | [package.zip](https://evil.example/x) <img src=x onerror=alert(1)> `` @somebody a@evil.example www.evil.example\n# Title ![x](ftp://evil.example)\n```'
        self.tested({"target": "aarch64-apple-darwin", "how": "native", "what": evil, "where": evil}, {"target": "evil", "how": "untested", "what": evil, "where": evil})
        (self.results / "performance.md").write_text(evil + "\n<script>\n[a]: https://evil.example\n")
        _, text, platforms = self.write_notes()
        for page in text, platforms:
            page = page.replace(f"https://github.com/{notes.REPOSITORY}", "").replace("https://cli.github.com", "").replace("https://crates.io/", "")
            page = page.replace("```sh\nsha256sum", "").replace(f"/tags/v{VERSION}\n```\n", "")  # the commands for checking a download
            for bad in "://", "<img", "<script", "](http", "![", "[package.zip]", "\n# Title", "@somebody", "@evil", " www.", "```":
                self.assertNotIn(bad, page)
        self.assertEqual(platforms.count("\n| "), 320 + 1)

    def test_wrong_notes(self):
        self.tested({"target": "aarch64-apple-darwin", "how": "native", "what": "package", "where": "", "sha256": "0" * 64})
        self.assertIn("tested another file for aarch64-apple-darwin than the one in this release", self.write_notes()[0])
        shutil.rmtree(self.files)
        self.tested("this isn't JSON", {"target": "x"}, {"target": "x", "how": "probably", "what": "", "where": ""}, job="tested-y")
        problem = self.write_notes()[0]
        for line in 1, 2, 3:
            self.assertIn(f"x.jsonl, line {line}: ", problem)

    def test_same_file(self):
        self.assertIsNone(self.collect())
        archive = self.files / f"{NAME}-{VERSION}-aarch64-apple-darwin.tar.gz"
        env = {**os.environ, "TESTED": str(self.results)}
        subprocess.run([versions.ROOT / "ci/tested.sh", "aarch64-apple-darwin", "native", 'the\t"pack\nage"', "macOS \\ M1", archive], env=env, check=True)
        shutil.rmtree(self.files)
        problem, _, platforms = self.write_notes()
        self.assertIsNone(problem)
        self.assertIn("the package on a real CPU (macOS M1)", platforms)

    def test_tables_of_speeds(self):
        for job, name, text in (
            ("performance-compare-arm", "compare.md", "Nothing has changed."), ("performance-compare-x86", "target/compare.md", "# Slower by 1%\n\n1.2 GB/s\n"),
            ("performance-size", "size.md", " \n"), ("performance-table", "others.md", f"### Beside other libraries\n\n{'word ' * 1000}end\n"),
        ):
            path = self.results / job / name
            path.parent.mkdir(parents=True)
            path.write_text(text)
        _, text, _ = self.write_notes()
        self.assertRegex(text, r"\n\[Speed beside other libraries\]\(https://\S*/SPEED\.md\) · \[All 320 platforms\]\(https://\S*/PLATFORMS\.md\)\n")
        tables = f"### Beside other libraries\n\n{'word ' * 1000}end\n\n### compare-arm\n\nNothing has changed.\n\n### Slower by 1%\n\n1.2 GB/s\n"
        self.assertEqual((self.files / "SPEED.md").read_text(), f"# Speed of {NAME} {VERSION}\n\n{tables}")
        self.assertIn("  SPEED.md\n", (self.files / "SHA256SUMS").read_text())

    def test_less_than_before(self):
        mac, linux, windows = "aarch64-apple-darwin", "x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc"
        self.tested({"target": linux, "how": "native", "what": "package", "where": ""}, {"target": mac, "how": "emulated", "what": "package", "where": ""})
        self.write_notes()
        now = json.loads((self.files / "packages.json").read_text())
        self.assertEqual({p["target"]: p.get("tested") for p in now if p["target"] in (mac, linux, windows, "source", "crate")},
                         {mac: "in an emulator", linux: "on a real CPU", windows: "only built", "source": None, "crate": None})
        old = self.at / "before.json"
        for more, says in (
            ({}, "nothing is missing."),
            ({mac: "on a real CPU", windows: "in an emulator", linux: "in an emulator", "z80-unknown-cpm": "on a real CPU"},
             f"There is no package for z80-unknown-cpm. These were tested better: {mac} (on a real CPU, now in an emulator), {windows} (in an emulator, now only built)."),
        ):
            before = {p["target"]: p.get("tested") for p in now} | more
            old.write_text(json.dumps([{"target": target, "tested": how, "version": "0.0.9"} for target, how in before.items()]))
            done = subprocess.run([HERE / "notes.py", "--before", old, self.files, self.results], check=True, capture_output=True, text=True)
            self.assertIn(f"Compared with version 0.0.9: {says}\n", done.stdout)

    def test_changes_since(self):
        with mock.patch.object(versions, "before", lambda version: "0.0.9"):
            _, text, _ = self.write_notes()
        self.assertIn(f"\n[All changes since 0.0.9](https://github.com/{notes.REPOSITORY}/compare/v0.0.9...v{VERSION}) · ", text)

    def test_no_speeds(self):
        _, text, _ = self.write_notes()
        self.assertIn("\nSpeed: not measured · [All 320 platforms](", text)
        self.assertFalse((self.files / "SPEED.md").exists())

    # publish.sh

    def publish(self, *options, github, tag=f"v{VERSION}", seal=None, scripts=HERE):
        """(exit code, what it says) of publish.sh"""
        env = {"GH_CONFIG_DIR": str(self.at / "gh"), "GITHUB_REPOSITORY": "o/r", "GITHUB_SHA": COMMIT, "GITHUB_STEP_SUMMARY": "", "PAUSE": "0"}
        command = [scripts / "publish.sh", *options, tag, self.files, files.seal(self.files) if seal is None else seal]
        with github.serve() as gh:
            done = subprocess.run(command, env=os.environ | env | gh, capture_output=True, text=True)
        return done.returncode, done.stdout + done.stderr

    def check_draft(self, github):
        (release,) = github.releases
        self.assertEqual((release["draft"], release["tag_name"], release["name"]), (True, f"v{VERSION}", f"{NAME} {VERSION}"))
        self.assertEqual(release["body"], (self.files / "NOTES.md").read_text())
        wanted = {p.name: "sha256:" + files.digest(p) for p in self.files.iterdir() if p.name != "NOTES.md"}
        self.assertEqual({a["name"]: a["digest"] for a in release["assets"]}, wanted)
        self.assertEqual(len(wanted), 320 + 2 + 3)

    def test_publish(self):
        self.write_notes()
        github = GitHub()
        code, said = self.publish("-n", github=github)
        self.assertEqual((code, github.calls), (0, []), said)
        self.assertIn("325 files", said)
        github = GitHub(releases=[{"id": 1, "tag_name": f"v{versions.NEVER}", "draft": False, "html_url": "", "assets": []}])  # another one
        code, said = self.publish(github=github)
        self.assertEqual(code, 0, said)
        github.releases.pop(0)
        self.check_draft(github)

    def test_publish_an_early_version(self):
        self.write_notes()
        tree = self.at / "tree"
        for f in "ci", "capi", "fuzz":
            shutil.copytree(versions.ROOT / f, tree / f, ignore=shutil.ignore_patterns("target", "build"))
        for f in "Cargo.toml", "Cargo.lock", "CHANGELOG.md":
            shutil.copy(versions.ROOT / f, tree / f)
        for version, early in ("99.0.0-rc.1", True), ("99.0.0", False):
            subprocess.run([tree / "ci/release/version.py", "--set", version], check=True, capture_output=True)
            github = GitHub()
            code, said = self.publish(tag=f"v{version}", scripts=tree / "ci/release", github=github)
            self.assertEqual((code, [r["prerelease"] for r in github.releases]), (0, [early]), said)

    def test_publish_with_a_bad_connection(self):
        self.write_notes()
        github = GitHub(fail=3, damage=2)
        code, said = self.publish(github=github)
        self.assertEqual(code, 0, said)
        self.check_draft(github)
        self.assertIn("Round 2: ", said)

    def test_publish_with_a_slow_list(self):
        self.write_notes()
        github = GitHub(hidden=3)
        code, said = self.publish(github=github)
        self.assertEqual(code, 0, said)
        self.check_draft(github)
        code, said = self.publish(github=GitHub(hidden=100))
        self.assertEqual(code, 1)
        self.assertIn("GitHub doesn't list it", said)

    def test_publish_continues(self):
        self.write_notes()
        code, said = self.publish(github=GitHub(fail=1000))
        self.assertNotEqual(code, 0)
        github = GitHub()
        half = [github.asset("packages.json", None, "starter"), github.asset("PLATFORMS.md", "sha256:" + files.digest(self.files / "PLATFORMS.md"))]
        github.releases = [github.release(tag_name=f"v{VERSION}", draft=True, assets=list(half))]
        code, said = self.publish(github=github)
        self.assertEqual(code, 0, said)
        self.check_draft(github)
        self.assertIn(half[1], github.releases[0]["assets"])  # what was there already hasn't been sent again

    def test_publish_refuses(self):
        self.write_notes()
        make = lambda **fields: GitHub().release(tag_name=f"v{VERSION}", draft=True, **fields)
        for says, change in {
            "is published already": {"github": GitHub(releases=[make() | {"draft": False}])},
            "more than one release": {"github": GitHub(releases=[make(), make() | {"id": 8}])},
            "but the packages were built from": {"github": GitHub(commit="b" * 40)},
            f"tag v{VERSION} doesn't exist": {"github": GitHub(tag=False)},  # Somebody has deleted it a moment ago.
            "isn't the one that was made": {"seal": "0" * 64},
            "no seal to compare with": {"seal": ""},
            "the tag is main, but this is version": {"tag": "main"},
        }.items():
            change = {"github": GitHub()} | change
            code, said = self.publish(**change)
            self.assertEqual(code, 1, says)
            self.assertIn(says, said)
            self.assertEqual({method for method, path in change["github"].calls if path != "/graphql"} - {"GET"}, set(), says)
        github = GitHub()
        github.releases = [github.release(tag_name=f"v{VERSION}", draft=True, assets=[github.asset("extra.zip", "sha256:" + "0" * 64)])]
        code, said = self.publish(github=github)
        self.assertEqual(code, 1)
        self.assertIn("> extra.zip", said)


class Upload(Folder):
    """upload.sh, with made-up programs in the place of gh, cargo and curl, and of the script that makes the crate"""

    TAG, CRATE = f"v{VERSION}", f"{NAME}-{VERSION}.crate"
    GH = """import os, shutil, sys
assert sys.argv[1:7] == ["release", "download", os.environ["TAG"], "-R", "o/r", "-p"] and sys.argv[8] == "-D", sys.argv
if not os.path.exists(os.environ["AT"] + "/released"): sys.exit("release not found")
shutil.copy(os.environ["AT"] + "/released", sys.argv[9] + "/" + sys.argv[7])
"""
    CARGO = """import hashlib, json, os, sys
at = os.environ["AT"]
open(at + "/uploads", "a").write(" ".join(sys.argv[1:]) + " with " + os.environ["CARGO_REGISTRY_TOKEN"] + "\\n")
if not os.environ.get("SLOW"):
    open(at + "/index", "a").write(json.dumps({"vers": os.environ["TAG"][1:], "cksum": hashlib.sha256(open(at + "/ours", "rb").read()).hexdigest()}) + "\\n")
"""
    CURL = """import os, sys
assert sys.argv[-1] == "https://index.crates.io/" + os.environ["PLACE"], sys.argv
print(open(os.environ["AT"] + "/index").read() + os.environ.get("STATUS", "200"), end="")
"""

    def setUp(self):
        super().setUp()
        for f in "Cargo.toml", "Cargo.lock", "capi/Cargo.toml", HEADER, "fuzz/Cargo.toml", "fuzz/Cargo.lock", "ci/release/version.py", "ci/release/upload.sh":
            (self.at / f).parent.mkdir(parents=True, exist_ok=True)
            shutil.copy(versions.ROOT / f, self.at / f)
        (self.at / "bin").mkdir()
        for path, text in ("bin/cargo", f"#!{sys.executable}\n" + self.CARGO), ("bin/curl", f"#!{sys.executable}\n" + self.CURL), \
                          ("bin/rustc", "#!/bin/sh\necho rustc 1.2.3\n"), ("ci/release/crate.sh", f'#!/bin/sh\nmkdir "$1" && cp "$AT/ours" "$1/{self.CRATE}"\n'):
            (self.at / path).write_text(text)
            (self.at / path).chmod(0o755)
        for f in "ours", "released":
            (self.at / f).write_bytes(b"the crate")
        self.index({"0.0.0": "another"})

    def index(self, versions):
        (self.at / "index").write_text("".join(json.dumps({"vers": v, "cksum": sum}) + "\n" for v, sum in versions.items()))

    def upload(self, *args, **env):
        """(exit code, what it says, the uploads that it has made)"""
        place = f"{NAME[:2]}/{NAME[2:4]}/{NAME}"
        code, said, _ = self.run_with(self.GH, [self.at / "ci/release/upload.sh", *(args or [self.TAG])], CARGO_REGISTRY_TOKEN="key", PAUSE="0", TAG=self.TAG, PLACE=place, **env)
        uploads = self.at / "uploads"
        return code, said, uploads.read_text().splitlines() if uploads.exists() else []

    def test_upload(self):
        code, said, uploads = self.upload("-n", self.TAG)
        self.assertEqual((code, uploads), (0, []), said)
        self.assertIn("crates.io doesn't have this version yet", said)
        for _ in range(2):  # The second time, it's there already.
            code, said, uploads = self.upload()
            self.assertEqual((code, uploads), (0, [f"publish -p {NAME} --no-verify with key"]), said)
            self.assertIn(f"crates.io has [{NAME} {VERSION}](https://crates.io/crates/{NAME}/{VERSION}), and it is the same file as in the release.", said)

    def test_the_first_upload(self):
        (self.at / "index").write_text("not found\n")
        code, said, uploads = self.upload("-n", self.TAG, STATUS="404")
        self.assertEqual((code, uploads), (0, []), said)

    def test_upload_refuses(self):
        self.assertIn("instead of the list of versions", self.refused(STATUS="503"))
        self.assertIn(f"the tag is v9.9.9, but this is version {VERSION}", self.refused("v9.9.9"))
        self.index({VERSION: "0" * 64})
        self.assertIn(f"crates.io has another {self.CRATE}", self.refused())
        (self.at / "released").write_bytes(b"another crate")
        self.assertIn("rustc 1.2.3 don't make the crate that the release has", self.refused())
        (self.at / "released").unlink()
        self.assertIn(f"has no {self.CRATE}, or isn't published", self.refused())

    def refused(self, *args, **env):
        code, said, uploads = self.upload(*args, **env)
        self.assertEqual((code, uploads), (1, []), said)
        return said

    def test_a_slow_list(self):
        code, said, uploads = self.upload(SLOW="1")
        self.assertEqual((code, len(uploads)), (1, 1), said)
        self.assertIn("doesn't list it yet", said)


class Night(Folder):
    MONDAY, SUNDAY = datetime.date(2026, 12, 28), datetime.date(2026, 12, 27)

    def decide(self, nights, today=MONDAY, commit="new"):
        """The nights are (commit, conclusion), the newest first. This one is number 50."""
        runs = [{"run_number": 49 - i, "head_sha": c, "conclusion": r, "status": "completed", "created_at": "2026-12-01T09:23:00Z", "html_url": f"https://x/{49 - i}"} for i, (c, r) in enumerate(nights)]
        run, seed, why = night.decide(runs, commit, 50, today)
        return run, seed

    def test_nights(self):
        mine = night.seed(50)
        self.assertEqual(self.decide([]), (True, mine))
        self.assertEqual(self.decide([("old", "success")]), (True, mine))
        self.assertFalse(self.decide([("new", "success"), ("old", "failure")])[0])
        self.assertEqual(self.decide([("new", "success")], self.SUNDAY), (True, mine))
        self.assertEqual(self.decide([("old", "failure"), ("new", "success")]), (True, mine))

    def test_after_a_failure(self):
        # The numbers are those of the first night that failed, even if it was canceled, or ran out of time later.
        self.assertEqual(self.decide([("new", "failure"), ("old", "success")]), (True, night.seed(49)))
        self.assertEqual(self.decide([("new", "cancelled"), ("new", "timed_out"), ("new", "failure"), ("new", "success")], self.SUNDAY), (True, night.seed(47)))
        # A night that somebody has started again, and that is still waiting, doesn't count.
        runs = [{"run_number": 49, "head_sha": "new", "conclusion": None, "status": "queued", "created_at": "", "html_url": ""}]
        self.assertEqual(night.decide(runs, "new", 50, self.MONDAY)[:2], (True, night.seed(50)))
        # and the mistake of a Sunday isn't forgotten on Monday, although nothing has changed since Saturday
        self.assertTrue(self.decide([("new", "failure"), ("new", "success"), ("new", "success")])[0])

    def test_as_a_program(self):
        nights = {"workflow_runs": [{"run_number": 49, "head_sha": COMMIT, "conclusion": "success", "status": "completed", "created_at": "", "html_url": "https://x"}]}
        gh = f"""import sys
assert sys.argv[1:] == ["api", "repos/o/r/actions/workflows/nightly.yml/runs?event=schedule&per_page=50"]
print({json.dumps(nights)!r})"""
        sunday = datetime.datetime.now(datetime.timezone.utc).weekday() == night.WEEKLY
        env = {"GITHUB_EVENT_NAME": "schedule", "GITHUB_RUN_NUMBER": "50"}
        code, said, output = self.run_with(gh, [HERE / "night.py"], **env)
        self.assertEqual((code, output), (0, f"run=true\nseed={night.seed(50)}\n" if sunday else "run=false\nseed=0\n"), said)
        code, said, output = self.run_with(gh, [HERE / "night.py"], **env, GITHUB_SHA="b" * 40)
        self.assertEqual((code, output), (0, f"run=true\nseed={night.seed(50)}\n"), said)
        # by hand
        env = {"GITHUB_EVENT_NAME": "workflow_dispatch", "GITHUB_RUN_NUMBER": "50"}
        for given, used in ("", night.seed(50)), ("17", 17):
            code, said, output = self.run_with("", [HERE / "night.py"], **env, SEED=given)
            self.assertEqual((code, output), (0, f"run=true\nseed={used}\n"), said)
        self.assertEqual(self.run_with("", [HERE / "night.py"], **env, SEED="17\nrun=true")[0], 1)

    def test_seeds(self):
        seeds = {night.seed(n) for n in range(1000)}
        self.assertEqual(len(seeds), 1000)
        self.assertGreater(min(abs(night.seed(n) - night.seed(n + 1)) for n in range(1000)), 1000)


class Repeat(Folder):
    """A run for which GitHub has no Mac"""

    NOTE = {"annotation_level": "failure", "message": "The job was not acquired by Runner of type hosted even after multiple attempts"}
    BUSY = {"annotation_level": "notice", "message": "Due to capacity constraints, jobs targeting macOS arm64 runners may experience longer queue times."}
    FINE = {"id": 1, "name": "ubuntu-24.04", "conclusion": "success", "runner_id": 1000121835, "steps": [{}] * 12}
    NO_MAC = {"id": 2, "name": "macos-15", "conclusion": "cancelled", "runner_id": 0, "steps": []}
    FAILED = {"id": 3, "name": "windows-2025", "conclusion": "failure", "runner_id": 1000121836, "steps": [{}] * 12}
    SKIPPED = {"id": 4, "name": "Notes", "conclusion": "skipped", "runner_id": 0, "steps": []}

    def decide(self, *jobs, notes={2: [NOTE, BUSY]}, newest=99, **changes):
        run = {"id": 99, "status": "completed", "conclusion": "failure", "run_attempt": 1, "event": "push", "workflow_id": 5, "head_branch": "a/b&c"} | changes

        def api(path):
            if path.startswith("check-runs/"):
                return notes.get(int(path.split("/")[1]), [])
            self.assertEqual(path, "actions/workflows/5/runs?event=push&branch=a%2Fb%26c&per_page=1")
            return {"workflow_runs": [{"id": newest}]}

        with mock.patch.object(repeat, "api", api), mock.patch.object(repeat, "api_list", lambda path, key: list(jobs)):
            return repeat.decide(run)

    def test_no_machine(self):
        self.assertEqual(self.decide(self.FINE, self.NO_MAC, self.SKIPPED), (True, "there was no machine for macos-15, and everything else is fine"))
        self.assertTrue(self.decide(self.FINE, self.NO_MAC, run_attempt=3)[0])
        self.assertIn("That is enough", self.decide(self.FINE, self.NO_MAC, run_attempt=4)[1])
        self.assertIn("a newer run", self.decide(self.NO_MAC, newest=100)[1])
        self.assertTrue(self.decide(self.NO_MAC, newest=100, event="schedule")[0])

    def test_as_a_program(self):
        """With --do, it starts the run again. Without it, it only says so."""
        run = {"id": 99, "status": "completed", "conclusion": "failure", "run_attempt": 1, "event": "schedule", "name": "Nightly", "run_number": 7, "html_url": "https://x"}
        gh = r'''import json, os, sys
at, call = os.environ["AT"], sys.argv[2]
open(at + "/calls", "a").write(" ".join(sys.argv[1:]) + "\n")
name = {"repos/o/r/actions/runs/99": "run", "repos/o/r/check-runs/2/annotations": "annotations"}.get(call) or "jobs" * ("/runs/99/jobs?" in call)
if name:
    data = json.load(open(f"{at}/{name}.json"))
    page = int(call.split("&page=")[1]) if name == "jobs" else 0
    print(json.dumps({"jobs": data[100 * page - 100 : 100 * page]} if page else data))
elif sys.argv[1:] != ["run", "rerun", "99", "--failed", "-R", "o/r"]:
    sys.exit("what is " + call)'''

        def try_it(jobs, *args):
            for name, data in ("run", run), ("jobs", jobs), ("annotations", [self.NOTE]):
                (self.at / f"{name}.json").write_text(json.dumps(data))
            (self.at / "calls").write_text("")
            code, said, _ = self.run_with(gh, [HERE / "repeat.py", *args])
            return code, said, (self.at / "calls").read_text().count("run rerun 99 --failed -R o/r\n")

        many = [self.FINE] * 100  # so that the others are on the second page
        text = "[Nightly 7, try 1](https://x): there was no machine for macos-15, and everything else is fine. Its failed jobs "
        self.assertEqual(try_it([*many, self.NO_MAC], "99"), (0, text + "would start again.\n", 0))
        self.assertEqual(try_it([*many, self.NO_MAC], "--do", "99"), (0, text + "start again.\n", 1))
        code, said, started = try_it([*many, self.NO_MAC, self.FAILED], "--do", "99")
        self.assertEqual((code, started), (0, 0), said)
        self.assertIn("somebody has to look at them: windows-2025. It isn't repeated.", said)
        self.assertNotEqual(try_it([], "--do", "99; id")[0], 0)

    def test_summaries(self):
        summary = self.FAILED | {"id": 5, "name": "Everything / Exhaustive tests / Summary"}
        self.assertTrue(self.decide(self.FINE, self.NO_MAC, summary)[0])
        self.assertTrue(self.decide(self.FINE, self.NO_MAC, summary | {"name": "Performance / Table"})[0])
        self.assertFalse(self.decide(self.FINE, summary)[0])
        self.assertFalse(self.decide(self.FAILED, self.NO_MAC, summary)[0])
        self.assertFalse(self.decide(self.NO_MAC, summary | {"name": "Summary of the tests"})[0])

    def test_names_from_a_pull_request(self):
        evil = self.NO_MAC | {"name": "x\n::set-output name=a::b [y](https://evil.example) <img src=x>"}
        said = self.decide(evil)[1]
        for bad in "\n", "::", "://", "[", "<":
            self.assertNotIn(bad, said)

    def test_never_a_test(self):
        for jobs in [self.FAILED], [self.FAILED, self.NO_MAC], [self.FAILED | {"conclusion": "timed_out"}], [self.FAILED | {"conclusion": "cancelled"}], [self.FINE]:
            self.assertFalse(self.decide(*jobs)[0], jobs)
        # A test can print what it wants. It still had a machine.
        self.assertFalse(self.decide(self.FAILED, notes={3: [self.NOTE]})[0])
        # Somebody has canceled a job that was waiting.
        self.assertFalse(self.decide(self.NO_MAC, notes={2: [self.BUSY]})[0])
        self.assertFalse(self.decide(self.NO_MAC, conclusion="cancelled")[0])


if __name__ == "__main__":
    unittest.main()
