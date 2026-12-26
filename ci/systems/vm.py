#!/usr/bin/env python3
"""Tests the library on another operating system, in a virtual machine with QEMU.

vm.py NAME                          the package and all tests in Rust, for the platforms that images.jsonl lists as "targets",
                                    and only the package for those that it lists as "packages"
vm.py NAME COMMAND [FILE|FOLDER...] copies these files into a folder there, and runs the command in it with sh. For example:
                                    vm.py openbsd-8.0 'uname -a; cc --version; ls -R ci' ci
vm.py --list [REGEX]                the names of the machines
vm.py --update                      looks for the newest images, and prints a new images.jsonl. Try it before you use it.

The images come from the project anyvm.org, which installs each system from its official medium and adds a key for SSH. They
are checked against the SHA-256 in images.jsonl. That says that nothing has changed since they were tried, not that they are
harmless. So only test in there, and only on computers without secrets.

It needs qemu-system-*, zstd and ssh, and is only fast with KVM, for x86-64 on x86-64. VM_IMAGES is the folder for the images
(target/images), VM_MEMORY the most megabytes that a machine gets (4096, or what images.jsonl says), VM_CPUS the number of CPUs
(all, or 2 with emulation), and VM_MINUTES the time after which it gives up (60). SHARE, ROUNDS and SEED go along (see inside.sh).
"""
import contextlib, fcntl, hashlib, http.client, io, json, os, platform, re, shlex, shutil, socket, subprocess, sys, tarfile, time, urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
TABLE = Path(__file__).with_name("images.jsonl")
IMAGES = Path(os.environ.get("VM_IMAGES", ROOT / "target/images"))
NOT_THERE = 75  # the exit code of all scripts here if something can't be downloaded, so that nothing was tested


def table():
    return {row["name"]: row for row in map(json.loads, TABLE.read_text().splitlines())}


def fetch(url, sha256):
    """Downloads a file unless it is there already, and returns its path."""
    path = IMAGES / url.rsplit("/", 1)[1]
    IMAGES.mkdir(parents=True, exist_ok=True)
    for attempt in range(5):
        time.sleep(10 * attempt)
        try:
            if not path.exists():
                with urllib.request.urlopen(url, timeout=60) as r, open(path, "wb") as f:
                    shutil.copyfileobj(r, f, 1 << 20)
            with open(path, "rb") as f:
                if hashlib.file_digest(f, "sha256").hexdigest() == sha256:
                    return path
            problem, code = "has another SHA-256 than the one in images.jsonl", 1
        except (OSError, http.client.HTTPException) as e:
            problem, code = f"can't be downloaded: {e}", NOT_THERE
        print(f"{url} {problem}", flush=True)
        path.unlink(missing_ok=True)
    sys.exit(code)


def free_port():
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


# For each CPU: the end of QEMU's name, Ubuntu's packages, and what every machine of that kind needs. x86 gets its options below.
CPUS = {
    "x86_64": ("x86_64", "qemu-system-x86", []),
    "i386": ("i386", "qemu-system-x86", []),
    "aarch64": ("aarch64", "qemu-system-arm qemu-efi-aarch64", ["-bios", "/usr/share/qemu-efi-aarch64/QEMU_EFI.fd"]),
    "riscv64": ("riscv64", "qemu-system-riscv u-boot-qemu", ["-kernel", "/usr/lib/u-boot/qemu-riscv64_smode/uboot.elf"]),
    "powerpc64": ("ppc64", "qemu-system-ppc", []),
    "ppc64le": ("ppc64", "qemu-system-ppc", []),
}


def qemu(vm, disk, port, serial):
    """The command that starts the machine, and whether it uses the real CPU. What each system can cope with was mostly found out
    by those who make the images. On ARM, the firmware doesn't start with all that QEMU has ("max")."""
    program, _, options = CPUS[vm["arch"]]
    x86 = vm["arch"] in ("x86_64", "i386")
    kvm = x86 and platform.machine() == "x86_64" and os.access("/dev/kvm", os.W_OK)
    # Without "pmu=off", some systems try to use counters that aren't there, and stop while starting.
    cpu = vm.get("cpu") or ("host,migratable=no,pmu=off" if kvm else "max")
    if kvm and "AuthenticAMD" in Path("/proc/cpuinfo").read_text():
        # In a virtual machine inside a virtual machine, the registers of AVX-512 get lost now and then on these CPUs.
        cpu += "".join(f",-avx512{x}" for x in "f dq ifma cd bw vl vbmi vbmi2 vnni bitalg -vpopcntdq -bf16 -fp16 -vp2intersect".split())
    # Emulated CPUs wait for each other a lot. With as many as this computer has, some systems need forever to start.
    cpus = int(os.environ.get("VM_CPUS", os.cpu_count() if kvm else 2))
    drive = f"file={disk},format=qcow2,if="
    disks = {
        "virtio": ["-drive", drive + "none,id=disk", "-device", "virtio-blk-pci,drive=disk,bootindex=0"],
        "virtio-mmio": ["-drive", drive + "none,id=disk", "-device", "virtio-blk-device,drive=disk"],
        "sata": ["-drive", drive + "none,id=disk", "-device", "ich9-ahci,id=ahci", "-device", "ide-hd,bus=ahci.0,drive=disk"],
        "ide": ["-drive", drive + "ide"],
    }
    return [
        f"qemu-system-{program}", "-name", vm["name"], "-machine", f"{vm['machine']},accel={'kvm' if kvm else 'tcg'}", "-cpu", cpu,
        "-m", str(min(int(os.environ.get("VM_MEMORY", 1 << 30)), vm.get("memory", 4096)) // 256 * 256),  # PowerPC needs that.
        "-smp", str(min(cpus, vm.get("cpus", cpus))),
        *options, *disks[vm["disk"]], "-snapshot",
        "-netdev", f"user,id=net,ipv6=off,hostfwd=tcp:127.0.0.1:{port}-:22", "-device", vm["net"] + ",netdev=net", "-device", "virtio-rng-pci",
        "-rtc", f"base={vm.get('clock', 'utc')}", "-display", "none", "-monitor", "none", "-serial", f"file:{serial}",
        "-vga", "std" if x86 else "none",
    ], kvm


@contextlib.contextmanager
def alone():
    """Several of these can run at the same time, but they install and build one after the other."""
    (ROOT / "target").mkdir(exist_ok=True)
    with open(ROOT / "target/lock", "w") as f:
        fcntl.flock(f, fcntl.LOCK_EX)
        yield


def install(vm):
    """On GitHub's machines, QEMU is missing, and KVM isn't for everybody. Elsewhere, this is up to you."""
    program, packages, _ = CPUS[vm["arch"]]
    if shutil.which(f"qemu-system-{program}") and shutil.which("zstd") or not os.environ.get("CI"):
        return
    shell(f"ci/apt.sh --no-install-recommends {packages} ipxe-qemu zstd")
    if os.path.exists("/dev/kvm"):
        shell("sudo chmod 666 /dev/kvm")


def shell(command):
    subprocess.run(["bash", "-euc", command], cwd=ROOT, check=True)


def test(name):
    """Builds everything for this system, and runs it there."""
    vm = machine(name)
    targets, all_targets = vm["targets"], vm["targets"] + vm.get("packages", [])
    files = ["ci", "tests/capi.c", "tests/portable.c"]
    with alone():
        for target in all_targets:
            shell(f"REUSE=1 ci/package.sh {target}")
            files += [str(f.relative_to(ROOT)) for f in ROOT.glob(f"target/packages/zmash-*-{target}.*")]
        for target in targets:
            shell(f"[ -d target/tests/{target} ] || ci/systems/build-tests.sh {target}")
            files.append(f"target/tests/{target}")
    try:
        return run(name, f"ci/systems/inside.sh $HOW {' '.join(all_targets)}", files)
    except SystemExit as e:
        if e.code == NOT_THERE:
            for target in all_targets:
                shell(f"ci/tested.sh {target} untested {name} 'its image could not be downloaded'")
        raise


def machine(name):
    return table().get(name) or sys.exit(f"There is no {name} in images.jsonl.")


def run(name, command, files):
    vm = machine(name)
    with alone():
        install(vm)
    start = time.time()
    said = lambda what: print(f"[{name}, {time.time() - start:.0f} s] {what}", flush=True)
    parts = [fetch(url, sha256) for url, sha256 in vm["image"]]
    key = fetch(*vm["key"])
    key.chmod(0o600)
    disk = IMAGES / f"{name}.qcow2"
    if not disk.exists():
        with open(f"{disk}.new", "wb") as out:
            unpack = subprocess.Popen(["zstd", "-dc"], stdin=subprocess.PIPE, stdout=out)
            for part in parts:
                with open(part, "rb") as f:
                    while data := f.read(1 << 20):
                        unpack.stdin.write(data)
            unpack.stdin.close()
        unpack.wait() == 0 or sys.exit("zstd failed")
        os.rename(f"{disk}.new", disk)
    said("The image is there.")

    port, serial = free_port(), IMAGES / f"{name}.log"
    args, kvm = qemu(vm, disk, port, serial)
    process = subprocess.Popen(args)
    options = "StrictHostKeyChecking=no UserKnownHostsFile=/dev/null LogLevel=ERROR BatchMode=yes ServerAliveInterval=30 ServerAliveCountMax=20"
    ssh = ["ssh", "-F", "none", "-i", key, "-p", str(port), *(f"-o{option}" for option in options.split()), f"{vm.get('user', 'root')}@127.0.0.1"]
    try:
        limit = time.time() + (300 if kvm else 1200)
        while subprocess.run([*ssh[:1], "-o", "ConnectTimeout=10", *ssh[1:], "exit 0"], stdin=subprocess.DEVNULL, stderr=subprocess.DEVNULL).returncode:
            if process.poll() is not None or time.time() > limit:
                print(serial.read_text(errors="replace")[-5000:])
                sys.exit(f"{name} " + ("doesn't answer." if process.poll() is None else "has stopped.") + " Above is what it said last.")
            time.sleep(2)
        said(f"It answers, with {'KVM' if kvm else 'emulation'}.")
        if files:
            copy = subprocess.Popen([*ssh, "mkdir work && cd work && tar xf -"], stdin=subprocess.PIPE)
            with tarfile.open(fileobj=copy.stdin, mode="w|", format=tarfile.USTAR_FORMAT) as tar:
                for f in files:
                    tar.add(ROOT / f, f)
            copy.stdin.close()
            copy.wait() == 0 or sys.exit("The files can't be copied.")
            said("The files are there.")
        kind = vm.get("cpu", "" if kvm else "max").split(",")[0]
        cpu = re.search(r"model name\s*: (.*)", Path("/proc/cpuinfo").read_text())[1] if kvm else "QEMU"
        settings = {"HOW": "native" if kvm else "emulated", "CPU": cpu.strip() + (f" as {kind}" if kind else "")}
        settings |= {v: os.environ[v] for v in ("SHARE", "ROUNDS", "SEED") if v in os.environ}
        first = "".join(f"export {v}={shlex.quote(value)}\n" for v, value in settings.items())
        left = start + 60 * int(os.environ.get("VM_MINUTES", 60)) - time.time()
        try:
            code = subprocess.run([*ssh, "mkdir -p work && cd work && sh"], input=(first + command).encode(), timeout=max(left, 1)).returncode
        except subprocess.TimeoutExpired:
            sys.exit(f"{name} takes too long, so it gets stopped.")
        said(f"The command ends with exit code {code}.")
        back = subprocess.run([*ssh, "sh -c 'cd work && if [ -d target/tested ]; then tar cf - target/tested; fi'"], stdin=subprocess.DEVNULL, stdout=subprocess.PIPE)
        if back.stdout:
            with tarfile.open(fileobj=io.BytesIO(back.stdout)) as tar:
                for member in filter(tarfile.TarInfo.isfile, tar):
                    notes = ROOT / "target/tested" / os.path.basename(member.name)
                    notes.parent.mkdir(parents=True, exist_ok=True)
                    with open(notes, "ab") as f:  # There can be some already, from another system of the same kind.
                        f.write(tar.extractfile(member).read())
        return code
    finally:
        process.kill()
        process.wait()


def update():
    """Prints the table with the newest versions of the images. A new version of a system gets the settings of the old one."""
    def ask(url):
        with urllib.request.urlopen(url, timeout=60) as r:
            return json.load(r)

    for row in table().values():
        system = row["name"].split("-")[0]
        release = ask(f"https://api.github.com/repos/anyvm-org/{system}-builder/releases/latest")
        files = {a["name"]: [a["browser_download_url"], a["digest"].removeprefix("sha256:")] for a in release["assets"]}
        # The same kind of name with the highest numbers: freebsd-15.2, netbsd-11.1-i386. Some systems are there because they are old.
        numbers = lambda name: [int(n) for n in re.findall(r"\d+", name)]
        kind = re.escape(row["name"])
        if not row.get("old"):
            kind = re.sub(r"\d+", r"\\d+", kind)
        name = max((m[1] for m in (re.fullmatch(rf"({kind}(\.\d+)*)\.qcow2\.zst", f) for f in files) if m), key=numbers, default=row["name"])
        row |= {"name": name, "key": files[f"{name}-host.id_rsa"], "image": [files[f] for f in sorted(files) if f.startswith(f"{name}.qcow2.zst")]}
        print(json.dumps(row))


def main():
    args = sys.argv[1:]
    if args[:1] == ["--list"]:
        for name in table():
            if re.search((args[1:] or [""])[0], name):
                print(name)
    elif args == ["--update"]:
        update()
    elif args and not args[0].startswith("-"):
        sys.exit(run(args[0], args[1], args[2:]) if len(args) > 1 else test(args[0]))
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main()
