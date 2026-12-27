#!/usr/bin/env python3
"""Tests the library on other CPUs, in emulators. platforms.txt says which and how, README.md explains it.

run.py [--job JOB] [REGEX]            tests the platforms with a name like this, or whose job has such a name; several at a time
run.py --list [--job JOB] [REGEX]     shows them
run.py --install [--job JOB] [REGEX]  installs what they need, on one of GitHub's machines
run.py --plan [REGEX]                 their jobs, for emulators.yml
run.py --summary FOLDER               all results of a run in one table, and whether the compressor makes the same everywhere

Environment variables:
  PART=17      which part of the tests to begin with (see README.md). A number for the run is best, so that each one tests
               something else.
  PARTS=79     how many parts there are. Each platform runs one of them, so fewer parts take longer. 1: all of the tests.
  REUSE=1      tests the packages in target/packages, and only builds those that are missing
"""
import argparse, collections, concurrent.futures, glob, hashlib, json, os, re, shlex, signal, subprocess, sys, threading, time, traceback

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
sys.path.insert(0, os.path.join(ROOT, "ci"))
from nights import left_out  # noqa: E402

BARE = os.path.join(HERE, "bare")
WORK = os.path.join(ROOT, "target", "emulators")
TOOLS = os.path.join(WORK, "tools")
TESTED = os.environ.get("TESTED", os.path.join(ROOT, "target", "tested"))  # where ci/tested.sh writes, too
ON_GITHUB = "GITHUB_ACTIONS" in os.environ


class Failed(Exception):
    pass


class Job:
    def __init__(self, name, machine, *needs):
        self.name, self.machine, self.needs = name, machine, needs


class Platform:
    def __init__(self, job, number, several, name, tests, compiler, emulator, features=None, flags=""):
        self.job, self.number = job, number
        self.name, self.tests, self.compiler, self.features, self.flags = name, tests, compiler, features, flags.split()
        if tests not in ("all", "cpu", "package", "foreign", "bare"):  # or it would get too few tests, and nobody would notice
            sys.exit(f"platforms.txt: what is '{tests}', the tests for {name}?")
        self.place, self.emulator = re.fullmatch(r"(?:([^:]+): )?(.*)", emulator).groups()
        self.without = ()  # the first letters of instructions that it mustn't use
        if features and features.startswith("without "):
            self.features, self.without = None, tuple(features.split()[1:])
        self.cpu = (re.findall(r"-cpu (\S+)", self.emulator) or [""])[0]
        special = [self.place or self.cpu or "real CPU", *self.flags, *(["with nothing else"] if self.without else [])]
        self.id = self.name + (f" ({' '.join(special)})" if several or self.place else "")
        self.folder = os.path.join(WORK, re.sub(r"[^\w.-]+", "-", self.id).strip("-"))
        self.log = self.folder + ".log"
        self.done = []  # what passed, for the summary
        self.error = None
        self.seconds = 0
        self.sees = self.features  # the features of the CPU that the library sees, or None if that isn't known
        self.output = {}  # numbers that say what the compressor has made
        self.memory = {}  # {what: [bytes of heap, bytes of stack]}, from programs without an operating system


def read_table():
    """The platforms, and {tool: [address, SHA-256]}"""
    job, found, tools = None, [], {}
    with open(os.path.join(HERE, "platforms.txt")) as f:
        text = re.sub(r"#.*", "", f.read())
    for line in re.sub(r"\n[ \t]+(?=\S)", " ", text).splitlines():
        if line.startswith("job "):
            job = Job(*line.split()[1:])
        elif line.startswith("tool "):
            _, name, *tools[name] = line.split()
        elif line.startswith("cpu "):
            model, *columns = (c.strip() for c in line[4:].split("|"))
            _, name, _, compiler, emulator, *_ = found[-1]
            found.append((job, name, "cpu", compiler, re.sub(r"-cpu \S+", "-cpu " + model, emulator), *columns))
        elif line.strip():
            names, *columns = (c.strip() for c in line.split("|"))
            found += [(job, name, *columns) for name in names.split()]
    times = collections.Counter(name for _, name, *_ in found)
    return [Platform(job, number, times[name] > 1, name, *columns) for number, (job, name, *columns) in enumerate(found)], tools


def run(p, command, minutes=10, tries=8, **env):
    """Runs this with its output in the platform's log, and returns the output. Raises Failed if it fails."""
    shown = " ".join([f"{k}={shlex.quote(v)}" for k, v in env.items()] + [shlex.quote(c) for c in command])
    with open(p.log, "a+", errors="replace") as log:
        log.write(f"$ {shown}\n")
        log.flush()
        start, begin = log.seek(0, os.SEEK_END), time.time()
        try:
            child = subprocess.Popen(command, cwd=ROOT, env={**os.environ, **env}, stdin=subprocess.DEVNULL, stdout=log, stderr=log,
                                     start_new_session=True)
        except FileNotFoundError:
            reason = "is for another system" if os.path.exists(command[0]) else "isn't installed"
            raise Failed(f"{shown}\n  {command[0]} {reason}.") from None
        try:
            code = child.wait(60 * minutes)
        except subprocess.TimeoutExpired:
            os.killpg(child.pid, signal.SIGKILL)
            child.wait()
            code = f"it was stopped after {minutes} minutes"
        log.seek(start)
        output = log.read()
        if (seconds := time.time() - begin) > 5:
            log.write(f"({seconds:.0f} s)\n")
    # Now and then, QEMU ends itself with this when a 32-bit program gets and gives back a lot of memory, and with threads that do that
    # at the same time, twice in a row, too. So that gets more tries.
    if code != 0 and tries > 1 and "page_find_range_empty: Assertion" in output:
        return run(p, command, minutes, tries - 1, **env)
    if code != 0:
        raise Failed(f"{shown}\n  {'exit code ' if isinstance(code, int) else ''}{code}")
    return output


def ready():
    """The platforms for which rustup has a standard library"""
    if not hasattr(ready, "list"):
        lines = subprocess.run(["rustup", "target", "list"], check=True, capture_output=True, text=True).stdout.splitlines()
        ready.list = {line.split()[0] for line in lines}
    return ready.list


def compiler(p):
    """The compiler and its options as one program, because Cargo and CMake want one without options"""
    path = os.path.join(p.folder, "cc")
    command = p.compiler.replace("ci/emulators/", HERE + "/").split()
    files = [a for a in command if a.endswith(".c")]
    program, *options = [a for a in command if a not in files]
    drop = []
    if program.endswith("gcc"):  # rustc wants its own linker, which doesn't know everything that is in GNU's start files.
        drop = ["-fuse-ld=lld"]
    if program == "zig":  # It doesn't know these options for other linkers, which rustc gives it, and doesn't need them.
        drop = ["-Wl,-melf_i386", "-Wl,--fix-cortex-a53-843419", "-Wl,--no-rosegment"]
        options.append("-O2")  # Without it, programs in C check themselves, with a library that Zig would have to build first.
    if program == "emcc":  # With this, it calls one more optimizer, which doesn't know everything that rustc makes.
        drop = ["-O2"]
    if "-Wl,-z,execstack" in options:  # rustc says the opposite later, and the last one counts.
        drop.append("-Wl,-z,noexecstack")
    with open(path, "w") as f:
        f.write("#!/bin/sh\n")
        if drop:
            f.write(f'for a; do shift; case $a in {" | ".join(drop)}) ;; *) set -- "$@" "$a";; esac; done\n')
        if "$lld" in p.compiler:
            f.write("lld=$(rustc --print sysroot)/lib/rustlib/x86_64-unknown-linux-gnu/bin/gcc-ld/ld.lld\n")
        if "-android" in p.compiler and is_static(p):  # rustc leaves out this library, and Android's C library needs it.
            f.write(f'set -- "$@" "$({program} -print-libgcc-file-name)"\n')
        if files:  # They belong to every program, but not to an object file.
            f.write(f'case " $* " in *" -c "*) ;; *) set -- "$@" {" ".join(files)};; esac\n')
        f.write(f'exec {" ".join([program, *options])} "$@"\n')
    os.chmod(path, 0o755)
    return path


def choose(p):
    """Without an emulator, if this machine's CPU can run such programs"""
    native, _, emulator = p.emulator.partition(" or ")
    if native != "-" or not emulator:
        return
    program = os.path.join(p.folder, "try")
    with open(program + ".c", "w") as f:
        f.write("int main(void) { return 0; }\n")
    run(p, [compiler(p), program + ".c", "-o", program])
    try:
        run(p, [program], 1)
        p.emulator = "-"
    except (Failed, OSError):
        p.emulator = emulator
    with open(p.log, "a") as log:
        log.write("This CPU can run it.\n" if p.emulator == "-" else "This CPU can't run it, so this needs an emulator.\n")


def native(p):
    """Whether its programs run on this machine's CPU"""
    return p.emulator == "-" or bool(p.place) and not p.name.startswith("wasm")


def where(p):
    """The system and the CPU, for the list of all platforms"""
    if native(p):
        return f"{p.place or 'Linux'}, {this_cpu()}"
    if p.place:
        return p.place
    machine = (re.findall(r"-M (\S+)", p.emulator) or [""])[0]
    cpu = (p.cpu or machine or "any CPU") + (" without its extensions" if p.without else "")
    system = "Linux" if p.tests != "bare" else "UEFI" if "uefi" in p.name else "no operating system"
    return f"{system}, {cpu} in QEMU"


def kind(p):
    """The library has four ways to look for matches, and each has an output of its own. Returns which one this platform gets."""
    if re.match("aarch64|arm64", p.name) and not re.search("_be|softfloat", p.name) or "-Ctarget-feature=+simd128" in p.flags:
        return "with NEON"  # WebAssembly's SIMD is nearly the same.
    # Those without an operating system are built without SSE2, and in SGX, programs can't ask what the CPU can do.
    if p.name.startswith("x86_64") and p.tests != "bare" and "sgx" not in p.name:
        if p.sees is None:  # The tests haven't said it, so this is a program for this computer.
            with open("/proc/cpuinfo") as f:
                p.sees = f.read().upper()
        if "AVX2" in p.sees.split():
            return "with AVX2"
    return "with x86-64, but no AVX2" if p.name.startswith("x86_64") else "without x86-64 and NEON"


def this_cpu():
    text = subprocess.run(["lscpu"], capture_output=True, text=True, env={**os.environ, "LC_ALL": "C"}).stdout
    return (re.findall(r"^Model name: *(.*)", text, re.M) or [os.uname().machine])[0]


building = collections.defaultdict(threading.Lock)
built = {}  # packages and programs with tests. Several CPUs and places can have the same.


def package(p):
    """Builds the package for this platform, if necessary, and returns its file name and the folder with what is in it."""
    with building[p.name]:
        if p.flags:  # Nobody else gets such a package.
            archive = run(p, ["ci/package.sh", p.name, os.path.join(p.folder, "package")], FLAGS=" ".join(p.flags)).splitlines()[-1]
        else:
            if p.name not in built:
                built[p.name] = run(p, ["ci/package.sh", p.name], REUSE=os.environ.get("REUSE", "")).splitlines()[-1]
            archive = built[p.name]
    run(p, ["tar", "-C", p.folder, "-xzf", archive])
    (folder,) = glob.glob(os.path.join(p.folder, "zmash-*"))
    return archive, folder


def how(p):
    return "native" if native(p) else "emulated"


def portable(p, output):
    """Looks at what tests/portable.c has printed. It has the same data on all platforms."""
    made = re.findall(r"^Output of .*|The compressor made \d+ bytes", output, re.M)
    if "All fine." not in output or not made:
        raise Failed("the program has ended too early")
    fewer = re.search(r", levels up to \d+", made[0])  # The smallest computers don't have the memory for all of them.
    p.output["portable.c" + (fewer[0] if fewer else "")] = "; ".join(sorted(set(made)))
    lines = [line + "\n" for line in made if line.startswith("Output")]
    if lines and p.tests == "bare":  # ci/test-package.sh does this for the others. ci/exhaustive/same.py reads it.
        os.makedirs(TESTED, exist_ok=True)
        with open(os.path.join(TESTED, p.name + ".output"), "w") as f:
            f.writelines(lines)


def test_package(p, archive, unpacked):
    """The programs in C, with the package. If its system isn't at hand, they are for Linux."""
    options = ["-e", p.emulator] if p.emulator != "-" else []
    ways = [["-f"]] if p.tests == "foreign" else [[]]
    if p.tests == "all" and is_static(p) and os.path.exists(os.path.join(unpacked, "lib", "libzmash.so")):
        ways.append(["-f"])  # A program without the system's loader can only load it like a foreign one.
    log = {}
    if p.without:  # QEMU writes down all instructions that it runs, for each program in a file of its own.
        log = dict(QEMU_LOG="in_asm", QEMU_LOG_FILENAME=os.path.join(p.folder, "instructions-%d"))
    with building["package " + p.name]:  # Its folder has only the platform's name.
        for way in ways:
            portable(p, run(p, ["ci/test-package.sh", *options, *way, "-n", "100", "-w", where(p), archive],
                            CC=compiler(p), HOW=how(p), **log))
    p.done.append("package" + (" in programs for Linux" if p.tests == "foreign" else ""))
    if p.without:
        check_instructions(p)


def check_instructions(p):
    """Looks for instructions that the library was told not to use"""
    code = b""
    for path in glob.glob(os.path.join(p.folder, "instructions-*")):
        with open(path) as f:
            code += bytes.fromhex("".join(re.findall(r"^OBJD-T: ([\da-f]+)", f.read(), re.M)))
    path = os.path.join(p.folder, "code")
    with open(path, "wb") as f:
        f.write(code)
    command = ["aarch64-linux-gnu-objdump", "-D", "-b", "binary", "-m", "aarch64", path]
    text = subprocess.run(command, check=True, capture_output=True, text=True).stdout
    names = collections.Counter(re.findall(r"^ *[\da-f]+:\t[\da-f]+ \t(\w+)", text, re.M))
    if names["ldr"] < 1000:
        raise Failed("QEMU hasn't written down what it runs")
    if wrong := {n: names[n] for n in names if n.startswith(p.without)}:
        raise Failed(f"the library uses instructions of an extension, although it was told that this CPU has none: {wrong}")
    p.done.append(f"no {'/'.join(p.without)} among {sum(names.values())} instructions")


def test_bare(p, archive, unpacked):
    """The package, with a program that needs no operating system"""
    library = os.path.join(unpacked, "lib", "libzmash.a")
    program = disk = os.path.join(p.folder, "program")
    emulator = shlex.split(p.emulator)
    if "uefi" in p.name:
        # The firmware looks for a file with this name.
        name = {"x86_64": "X64", "i686": "IA32", "aarch64": "AA64"}[p.name.split("-")[0]]
        program = os.path.join(disk, "EFI", "BOOT", f"BOOT{name}.EFI")
        os.makedirs(os.path.dirname(program), exist_ok=True)
        link = ["-fuse-ld=lld", "-Wl,-entry:efi_main", "-Wl,-subsystem:efi_application"]
    elif p.name.startswith("wasm"):
        link = ["-Wl,--no-entry", "-Wl,--export=bare_main", "-Wl,--import-undefined", "-Wl,-z,stack-size=65536",
                "-Wl,--initial-memory=134217728"]
    elif "apple" in p.name:
        link = ["-fuse-ld=lld", "-Wl,-e,_start", "-Wl,-no_fixup_chains"]
    else:
        link = ["-Wl,-z,noexecstack", f"-Wl,-T,{BARE}/bare.ld"]
        if "gcc" not in p.compiler:
            link.append("-fuse-ld=lld")
        elif "ilp32" not in p.name:  # Its library doesn't have this kind, which needs nothing of it.
            link.append("-lgcc")
    run(p, [compiler(p), "-std=c11", "-O2", "-Wall", "-Wextra", "-ffreestanding", "-fno-builtin", "-nostdlib",
            "-DFREESTANDING", "-DROUNDS=100", "-I" + BARE, f"-I{unpacked}/include",
            f"{BARE}/start.c", f"{BARE}/bare.c", "tests/portable.c", library, *link, "-o", program])
    if re.search("ilp32|64_32", p.name):
        run(p, [f"{BARE}/wide.py", program, program])
    if "-system-" in emulator[0]:
        emulator[1:1] = ["-display", "none", "-no-reboot", "-net", "none"]
        if not re.search("x86|i386|loongarch", emulator[0]):
            emulator[1:1] = ["-semihosting-config", "enable=on,target=native"]
    output = run(p, [a.replace("{}", disk) for a in emulator], 5)
    portable(p, output)
    p.memory = {what: [int(heap), int(stack)] for what, heap, stack in re.findall(r"^  (.+): (\d+) bytes, and (\d+) of", output, re.M)}
    # Some of these platforms do have a system, such as NuttX and Fuchsia.
    foreign = "" if re.search("none|uefi|wasm", p.name) else "in a program for "
    if not p.flags:
        run(p, ["ci/tested.sh", p.name, how(p), "package", foreign + where(p), archive])
    p.done.append("package" + (" in a program without a system" if foreign else ""))


def shared_library(p, unpacked):
    """The packed shared library. If the package has none, one is made of the static library."""
    packed = os.path.join(unpacked, "lib", "libzmash.so")
    if os.path.exists(packed):
        return packed
    made = os.path.join(p.folder, "libzmash.so")
    run(p, [compiler(p), "-shared", "-Wl,--whole-archive", f"{unpacked}/lib/libzmash.a", "-Wl,--no-whole-archive", "-o", made])
    return made


def is_static(p):
    """Whether its programs contain the C library, so that they can't load the shared library"""
    return "wasm" in p.name or "-static" in p.compiler.split()


def build_tests(p):
    """Builds the tests in Rust, and returns the program."""
    key = " ".join(["tests", p.name, *(["static"] if is_static(p) else []), *p.flags])
    with building[key]:
        if key not in built:
            # Each has its own folder, because Cargo doesn't build for two platforms at the same time in one.
            env = {"CARGO_TARGET_DIR": os.path.join(WORK, "cargo", re.sub(r"[^\w.-]+", "-", key))}
            flags, options = list(p.flags), []
            if not p.name.startswith("wasm"):  # Rust can link these on its own.
                env["CARGO_TARGET_" + re.sub(r"[-.]", "_", p.name.upper()) + "_LINKER"] = compiler(p)
                flags.append(f"-Ctarget-feature={'+' if is_static(p) else '-'}crt-static")
                if p.compiler.startswith("zig"):  # It has its own C library, and doesn't need the one that comes with Rust.
                    flags.append("-Clink-self-contained=no")
            if flags:  # Cargo adds these to the library's own settings. Variables for flags would take their place.
                options += ["--config", f"build.rustflags={json.dumps(flags)}"]
            if p.name not in ready():
                # The compiler is the stable one, and this allows it to build its standard library, which has to unwind for tests.
                env.update(RUSTC_BOOTSTRAP="1", CARGO_PROFILE_RELEASE_PANIC="unwind")
                options += ["-Zbuild-std=std,test"]
                if "mipsisa" in p.name:  # For these CPUs, this crate can only be compiled in many small pieces.
                    options += ["--config", "profile.release.package.compiler_builtins.codegen-units=10000"]
            command = ["cargo", "test", "--release", "--no-run", "--test", "all", "--target", p.name, *options]
            output = run(p, [*command, "--message-format=json-render-diagnostics"], 15, **env)
            messages = [json.loads(line) for line in output.splitlines() if line.startswith("{")]
            (built[key],) = [m["executable"] for m in messages if m.get("executable")]
    return built[key]


def which_part(p, half=0):
    """Which part of the tests in Rust this platform gets, and how many there are. The second time, with the shared library, it's
    another one."""
    parts = int(os.environ.get("PARTS", 79))
    return (int(os.environ.get("PART", 0)) + p.number + half * parts // 2) % parts, parts


def all_tests(p, half=0, **env):
    """All tests in Rust, but only a part of the cases of each, and at least one"""
    part, parts = which_part(p, half)
    emulator = shlex.split(p.emulator) if p.emulator != "-" else []
    program = build_tests(p)
    # One test after the other, all in the same process. So the last lines say where it was when it ended too early.
    settings = dict(JOBS="0", ZLIB="none", RUST_TEST_THREADS="1", **env)
    # Two fast ones first: which CPU the library sees, and some of the compressor's output.
    output = run(p, [*emulator, program, "cpu::features", "plain::fingerprints", "--exact", "--nocapture"], 5, **settings)
    (p.output["the tests in Rust"],) = re.findall(r"fingerprints: (.*)", output)
    if not half:  # A packed shared library doesn't say what it sees.
        (p.sees,) = re.findall(r"^CPU features: (.*)", output, re.M)
        if p.features not in (None, p.sees):
            raise Failed(f'the library sees a CPU with "{p.sees}", but {p.cpu} should have "{p.features}"')
    # The first one starts this program again, which the emulator doesn't do. The second one is like cpu::features, but it doesn't
    # expect a CPU with BMI2 and without AVX. And those in tests/all/big.rs have more than 4 GB, which takes half an hour in an
    # emulator, so only real CPUs get them (test.yml). header_for_c reads a file, which has nothing to do with the CPU, and on 32-bit
    # RISC-V, that crashes: Rust's crate libc has less room for what musl's stat() writes, because its times still have 32 bits.
    skip = ["itself::accidents_are_reported", "interface::cpu_features", "big::", "interface::header_for_c"]
    if half:  # This one tells the library which kind of CPU it should see. A packed one doesn't listen.
        skip.append("compress::sizes_before")
    if not os.path.exists(os.path.join(ROOT, "tests", "all", "big.rs")):
        raise Failed("run.py leaves out the tests in tests/all/big.rs, but there is no such file")
    runs = [[]]
    if p.name.startswith("mips") and "64" not in p.name:
        # A program only has 1 GB for new memory there, and QEMU 8 ends itself soon after all of that has been in use once. So each test
        # gets a process of its own.
        names = re.findall(r"^(\S+): test$", run(p, [*emulator, program, "--list"], 5, **settings), re.M)
        runs = [[name, "--exact"] for name in names if not any(s in name for s in skip)]
    tests = checks = 0
    for which in runs:
        output = run(p, [*emulator, program, "--nocapture", *which, *(a for name in skip for a in ("--skip", name))], 40,
                     SHARE=f"{part}/{parts}", **settings)
        tests += sum(map(int, re.findall(r"^test result: ok\. (\d+) passed", output, re.M)))
        checks += max(map(int, re.findall(r"^checks: (\d+)", output, re.M)), default=0)
    if not tests or not checks:  # also if a failure hasn't made it into the exit code
        raise Failed("the tests haven't passed, or didn't check anything")
    p.done.append(f"{tests} tests, {checks} checks")


def test(p):
    start = time.time()
    os.makedirs(p.folder, exist_ok=True)
    open(p.log, "w").close()
    try:
        choose(p)
        if p.tests != "cpu":
            archive, unpacked = package(p)
            if p.tests == "bare":
                test_bare(p, archive, unpacked)
            else:
                test_package(p, archive, unpacked)
        if p.tests in ("all", "cpu"):
            all_tests(p)
            run(p, ["ci/tested.sh", p.name, how(p), "all tests", where(p)])
        if p.tests == "all" and not is_static(p):
            all_tests(p, half=1, LIBRARY=shared_library(p, unpacked))
            run(p, ["ci/tested.sh", p.name, how(p), "all tests with the shared library", where(p), archive])
    except Failed as e:
        p.error = str(e)
    except Exception:  # a mistake in this script, or a file is missing
        p.error = traceback.format_exc()
    p.seconds = time.time() - start
    return p


def show(p):
    """The log of a platform, folded up, and one line about it"""
    with open(p.log, errors="replace") as f:
        lines = [line for line in f if not re.match(r"\{|\n|checks: \d+$|.*TCG doesn't support", line)]
    lines = [re.sub(r"\x1b\[[\d;=]*[A-Za-z]", "", line) for line in lines]  # what the firmware of UEFI does with a terminal
    print(f"::group::{p.id}" if ON_GITHUB else f"== {p.id}")
    print("".join(lines), end="")
    if ON_GITHUB:
        print("::endgroup::")
    print(f"{'FAILED' if p.error else 'ok'}: {p.id}, {', '.join(p.done) or 'nothing'}, {p.seconds:.0f} s", flush=True)
    return "".join(lines)


def different(results):
    """The compressor has to make the same on all platforms of a kind. Returns what is wrong."""
    seen = collections.defaultdict(lambda: collections.defaultdict(list))
    for r in results:
        for program, output in r["output"].items():
            seen[f"{r['kind']} ({program})"][output].append(r["id"])
    lines = []
    for what, outputs in seen.items():
        if len(outputs) > 1:
            lines.append(f"The compressor doesn't make the same everywhere {what}:")
            lines += [f"  {output}: {', '.join(names)}" for output, names in outputs.items()]
    return "\n".join(lines)


def memory(results):
    """A table that says how much memory the library takes on small chips"""
    small = [r["memory"] for r in results if r["memory"]]
    if not small:
        return ""
    lines = ["| Memory without an operating system | Heap | Stack |", "|---|---:|---:|"]
    for what in small[0]:
        sizes = [sorted({m[what][i] for m in small if what in m}) for i in range(2)]
        lines.append(f"| {what} | " + " | ".join(f"{s[0]:,}" + (f" to {s[-1]:,}" if len(s) > 1 else "") for s in sizes) + " |")
    return "\n".join([*lines, ""])


def report(results):
    """Writes a table of these results where GitHub shows it"""
    lines = ["| Platform | Where | Passed | Seconds |", "|---|---|---|---:|"]
    for r in results:
        passed = ("**failed** after " if r["error"] else "") + (", ".join(r["done"]) or "nothing")
        lines.append(f"| `{r['id']}` | {r['where']} | {passed} | {r['seconds']} |")
    if path := os.environ.get("GITHUB_STEP_SUMMARY"):
        with open(path, "a") as f:
            f.write("\n".join([*lines, "", memory(results), different(results), ""]))


def summary(folder):
    """The results of all jobs together"""
    results = []
    for path in sorted(glob.glob(os.path.join(folder, "**", "*.results"), recursive=True)):
        with open(path) as f:
            results += json.load(f)
    results.sort(key=lambda r: r["id"])
    report(results)
    failed = [r["id"] for r in results if r["error"]]
    platforms = {r["name"] for r in results}
    print(f"{len(results) - len(failed)} of {len(results)} tests of {len(platforms)} platforms are fine.")
    if failed:
        print("These have failed: " + ", ".join(failed))
    if wrong := different(results):
        print(wrong)
    elif results:
        kinds = sorted(collections.Counter(r["kind"] for r in results).items())
        print("The compressor made the same on all with the same kind of CPU: " + ", ".join(f"{n} {what}" for what, n in kinds) + ".")
    sys.exit(1 if failed or wrong or not results else 0)


def attempt(command, needed=True):
    """Tries this up to three times, because downloads fail or get stuck now and then. It should take a minute at most."""
    print("$", " ".join(command), flush=True)
    # rustup gives up by itself when nothing comes any more. If something else stops it, it doesn't know what it has left behind, and
    # the next try fails because of that.
    limit = [] if command[0] == "rustup" else ["timeout", "300"]
    for wait in 10, 60, 0:
        code = subprocess.run([*limit, *command], stdout=subprocess.DEVNULL).returncode
        if code == 0:
            return
        print("run.py: this " + ("was stopped after 5 minutes" if code == 124 else f"has failed with exit code {code}"), flush=True)
        time.sleep(wait)
    if needed:
        sys.exit(1)


def script(need):
    """The command for a need that isn't a package, but has a script, such as "android:35" """
    name, _, options = need.partition(":")
    path = f"ci/emulators/{name}.sh"
    return [path, "start", *filter(None, options.split(","))] if os.path.exists(os.path.join(ROOT, path)) else None


def install(wanted, tools):
    needs = sorted({name for p in wanted for name in p.job.needs})
    if not ON_GITHUB:
        sys.exit("run.py: only GitHub's machines get anything installed. These platforms need " + " ".join(needs))
    if len(machines := {p.job.machine for p in wanted}) > 1:
        sys.exit("run.py: these platforms need different machines: " + " ".join(sorted(machines)))
    attempt(["rustup", "component", "add", "rust-src", "llvm-tools"])
    if names := sorted({p.name for p in wanted} & ready()):
        attempt(["rustup", "target", "add", *names])
    if names := [n for n in needs if n not in tools and not script(n)]:
        subprocess.run(["ci/apt.sh", "--no-install-recommends", *names], cwd=ROOT, check=True)
    for command in filter(None, map(script, needs)):
        attempt(command, needed=False)  # Without this, only the platforms fail that need it.
    for name in needs:
        if name in tools:
            address, checksum = tools[name]
            folder = os.path.join(TOOLS, name)
            file = os.path.join(folder, name + (".tar" if ".tar." in address else ""))  # Some are only a program.
            os.makedirs(folder, exist_ok=True)
            attempt(["curl", "-sSfL", "--retry", "3", "-o", file, address])
            with open(file, "rb") as f:
                if hashlib.file_digest(f, "sha256").hexdigest() != checksum:
                    sys.exit(f"run.py: {address} isn't the file that it should be")
            if file.endswith(".tar"):
                attempt(["tar", "-C", folder, "-xf", file])
            else:
                os.chmod(file, 0o755)


def main():
    parser = argparse.ArgumentParser(usage=__doc__)
    modes = parser.add_mutually_exclusive_group()
    for mode in "list", "install", "plan", "summary":
        modes.add_argument("--" + mode, action="store_true")
    parser.add_argument("--job")
    parser.add_argument("regex", nargs="?", default="")
    args = parser.parse_args()
    if args.summary:
        return summary(args.regex)
    table, tools = read_table()
    wanted = [p for p in table if args.job in (None, p.job.name) and any(re.search(args.regex, s) for s in (p.id, p.name, p.job.name))
              and not left_out(p.job.name, p.name, p.id)]
    if args.plan:
        print("jobs=" + json.dumps([{"name": j.name, "machine": j.machine} for j in dict.fromkeys(p.job for p in wanted)]))
        return
    if not wanted:
        sys.exit("run.py: no platform has such a name")
    if args.list:
        for p in wanted:
            print(p.job.name, p.id, p.tests, p.compiler, p.emulator, sep="\t")
        return
    if args.install:
        return install(wanted, tools)

    os.makedirs(WORK, exist_ok=True)
    android = glob.glob(os.path.join(os.environ.get("ANDROID_NDK_LATEST_HOME", "-"), "toolchains/llvm/prebuilt/*/bin"))
    # Most of the archives have everything in one folder, whose name has the version.
    ours = [*glob.glob(os.path.join(TOOLS, "*")), *glob.glob(os.path.join(TOOLS, "*", "*", ""))]
    os.environ["PATH"] = os.pathsep.join([*ours, os.environ["PATH"], *android])
    print(f"This computer has {os.cpu_count()} CPUs: {this_cpu()}", flush=True)
    failed = []
    # What takes longest goes first: the tests in Rust. Otherwise, one of them could be the last one, and the other CPUs would have
    # nothing to do meanwhile.
    order = sorted(wanted, key=lambda p: p.tests not in ("all", "cpu"))
    with concurrent.futures.ThreadPoolExecutor(os.cpu_count()) as pool:
        for f in concurrent.futures.as_completed([pool.submit(test, p) for p in order]):
            p = f.result()
            text = show(p)
            if p.error:
                failed.append((p, text))

    results = [dict(id=p.id, name=p.name, where=where(p), kind=kind(p), done=p.done, error=p.error, seconds=round(p.seconds),
                    output=p.output, memory=p.memory) for p in wanted]
    report(results)
    os.makedirs(TESTED, exist_ok=True)
    with open(os.path.join(TESTED, f"{args.job or 'emulators'}.results"), "w") as f:
        json.dump(results, f, indent=1)
    difference = different(results)
    for p, text in failed:
        print(f"\n{'=' * 20} {p.id} has failed:")
        print("".join(text.splitlines(True)[-40:]))
        print(p.error)
        same = [f"{v}={os.environ[v]}" for v in ("PART", "PARTS") if v in os.environ]
        print("Again:", *same, f"ci/emulators/run.py '^{re.escape(p.id)}$'")
    if difference:
        print("\n" + difference)
    print(f"\n{len(wanted) - len(failed)} of {len(wanted)} platforms are fine.")
    sys.exit(1 if failed or difference else 0)


if __name__ == "__main__":
    main()
