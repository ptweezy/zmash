#!/usr/bin/env python3
"""Collects the files of a release, and makes sure that they stay as they are.

files.py collect OUT [--all] FOLDER...   Copies all packages from these folders to OUT and checks them. It writes packages.json,
                                         which describes all of them, and SHA256SUMS. With --all, it fails if one is missing,
                                         or if there is one that ci/targets.py leaves out.
files.py seal OUT                        Prints one checksum for everything in OUT. In a workflow, it becomes the output "seal".
files.py check OUT SEAL                  Fails if anything in OUT has changed since then.

The packages are made in many jobs, and then many other jobs test them, some of them with code of other people. All jobs of a
run can replace its artifacts, but no job can change the output of another one. So the seal goes that way.
"""
import hashlib, json, os, posixpath, re, shutil, stat, subprocess, sys, tarfile, zipfile
from pathlib import Path

import version as versions

ROOT, NAME = versions.ROOT, versions.NAME
SUMS = "SHA256SUMS"
NOTES = "NOTES.md"  # the text of the release, not one of its files
MOST = 1000  # files of one release on GitHub

problems = []


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def fail_if_wrong():
    if problems:
        shown = problems[:40] + ([f"and {len(problems) - 40} more"] if len(problems) > 40 else [])
        sys.exit("\n".join(f"files.py: {p}" for p in shown))


def is_platform(target):
    """Whether this is one of Rust's platforms. Bundles (xcframework, android, wasm), the source and the crate have no "-" in their name."""
    return "-" in target


def contents(archive):
    """(names, what isn't a file or a folder, a function that reads a file) of an archive. A link is all right if it leads to
    something that is in the archive, too, like libx.so to libx.so.1."""
    if archive.suffix in (".zip", ".aar"):  # is_zipfile() only looks for four bytes, which can also be in a .tar.gz by chance.
        z = zipfile.ZipFile(archive)
        links = [i.filename for i in z.infolist() if stat.S_ISLNK(i.external_attr >> 16)]
        return z.namelist(), links, z.read
    t = tarfile.open(archive)
    names = {m.name for m in t.getmembers()}
    good = lambda m: m.isfile() or m.isdir() or m.issym() and posixpath.join(posixpath.dirname(m.name), m.linkname) in names
    return [m.name + "/" * m.isdir() for m in t.getmembers()], [m.name for m in t.getmembers() if not good(m)], lambda name: t.extractfile(name).read()


def look_into(archive, folder):
    """A package is one folder, with this version's header in it. None of its files can end up somewhere else."""
    try:
        names, others, read = contents(archive)
        problems.extend(f"{archive.name} has something that isn't a file, or a link to something else: {name!r}" for name in others)
        for name in names:
            if name.startswith("/") or ".." in name.split("/") or "\\" in name or ":" in name:
                problems.append(f"{archive.name} has a file with a strange path: {name!r}")
        if folder is None:
            return
        if others := sorted({name.split("/")[0] for name in names} - {folder}):
            problems.append(f"{archive.name} should only have the folder {folder}, but it has {others[:3]}, too")
        for name, original in (f"include/{NAME}.h", f"capi/include/{NAME}.h"), ("LICENSE-MIT", "LICENSE-MIT"), ("LICENSE-APACHE", "LICENSE-APACHE"):
            if f"{folder}/{name}" not in names:
                problems.append(f"{archive.name} has no {name}")
            elif read(f"{folder}/{name}").replace(b"\r\n", b"\n") != (ROOT / original).read_bytes().replace(b"\r\n", b"\n"):
                problems.append(f"{name} in {archive.name} isn't the one of this version")
    except (OSError, tarfile.TarError, zipfile.BadZipFile, EOFError, KeyError) as e:
        problems.append(f"{archive.name} can't be read: {e}")


def expected():
    """The platforms that there has to be a package for"""
    out = subprocess.run([ROOT / "ci/targets.py"], check=True, capture_output=True, text=True).stdout
    return {line.split("\t")[0]: line.split("\t")[1] for line in out.splitlines()}


def collect(out, folders, all_of_them):
    version, packages, described = versions.read(), {}, set()
    out.mkdir(parents=True)
    found = sorted(p for folder in folders for p in Path(folder).rglob("*") if p.is_file())
    for info in (p for p in found if p.suffix == ".json"):
        package = json.loads(info.read_text("utf-8"))
        name, target = package["archive"], package["target"]
        archive = info.with_name(name)
        described |= {info, archive}
        if not re.fullmatch(rf"{NAME}-{re.escape(version)}(-[A-Za-z0-9._-]+)?\.(tar\.gz|zip|aar|tgz|crate)", name):
            problems.append(f"{info} describes {name!r}, which isn't a name for something of version {version}")
        elif not archive.is_file():
            problems.append(f"{info} describes {name}, but that isn't there")
        elif name in packages:
            problems.append(f"{name} is there more than once, in {info.parent}, too")
        else:
            look_into(archive, f"{NAME}-{version}-{target}" if is_platform(target) else None)
            shutil.copyfile(archive, out / name)
            packages[name] = {**package, "bytes": archive.stat().st_size, "sha256": digest(archive)}
    problems.extend(f"nothing describes {p}" for p in found if p not in described)
    if all_of_them:
        have, wanted = {p["target"] for p in packages.values() if is_platform(p["target"])}, expected()
        problems.extend(f"there is no package for {t}" for t in wanted if t not in have)
        problems.extend(f"there is a package for {t}, but ci/targets.py leaves this platform out" for t in sorted(have) if t not in wanted)
    fail_if_wrong()
    listed = [packages[name] for name in sorted(packages)]
    (out / "packages.json").write_text(json.dumps(listed, indent=1) + "\n", "utf-8")
    write_sums(out)
    print(f"{len(packages)} packages, {sum(p['bytes'] for p in listed) / 1e6:.1f} MB")


def write_sums(out):
    names = sorted(p.name for p in out.iterdir() if p.name not in (SUMS, NOTES))
    (out / SUMS).write_text("".join(f"{digest(out / name)}  {name}\n" for name in names), "utf-8")
    if len(names) + 1 > MOST:
        sys.exit(f"files.py: these are {len(names) + 1} files, and a release on GitHub can only have {MOST}")


def seal(out):
    """The checksum of the list of checksums, and of the notes if they are there already"""
    texts = [(out / name).read_bytes() for name in (SUMS, NOTES) if (out / name).exists()]
    return hashlib.sha256(b"".join(texts)).hexdigest()


def check(out, right):
    if not re.fullmatch("[0-9a-f]{64}", right):
        sys.exit("files.py: there is no seal to compare with. Has the job that makes it failed?")
    if seal(out) != right:
        sys.exit(f"files.py: {SUMS} isn't the one that was made after the packages were built. Somebody or something has changed it.")
    sums = dict(reversed(line.split("  ", 1)) for line in (out / SUMS).read_text("utf-8").splitlines())
    there = {p.name for p in out.iterdir()} - {SUMS, NOTES}
    problems.extend(f"{name} is missing" for name in sums.keys() - there)
    problems.extend(f"{name} is new, and nobody knows where it comes from" for name in there - sums.keys())
    problems.extend(f"{name} has changed" for name in sorted(there & sums.keys()) if digest(out / name) != sums[name])
    fail_if_wrong()
    print(f"All {len(sums)} files are as they were.")


def main():
    args = sys.argv[1:]
    all_of_them = "--all" in args
    args = [a for a in args if a != "--all"]
    if args[:1] == ["collect"] and len(args) >= 3:
        collect(Path(args[1]), args[2:], all_of_them)
    elif args[:1] == ["seal"] and len(args) == 2:
        value = seal(Path(args[1]))
        print(value)
        if output := os.environ.get("GITHUB_OUTPUT"):
            with open(output, "a") as f:
                print(f"seal={value}", file=f)
    elif args[:1] == ["check"] and len(args) == 3:
        check(Path(args[1]), args[2])
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main()
