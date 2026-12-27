# Tests in emulators

`platforms.txt` lists the platforms, and `run.py` tests them. GitHub's machines do that before a release and, except for what
`ci/nights.py` leaves out, every night (`.github/workflows/emulators.yml`). On your own computer:

    ci/emulators/run.py --list                                 # all of them, with the compilers and emulators
    ci/emulators/run.py '^s390x-unknown-linux-gnu$'            # one platform, on all CPUs that the table has for it
    ci/emulators/run.py 'cortex-a53'                           # one CPU
    ci/emulators/run.py '^wasm$'                               # all of a job
    PARTS=1 ci/emulators/run.py '^s390x-unknown-linux-gnu$'    # with all of its tests, which takes an hour

The line of each job lists what it needs, as names of Ubuntu's packages. `run.py --install` installs that, but only on GitHub's
machines.

## What runs

- **The package**, as `ci/package.sh` builds it, with the C programs `tests/capi.c` and `tests/portable.c`.
- **All tests in Rust**, where Rust has a standard library for the platform, or can build one. They work without zlib here, so
  they compare the library only with their own simple decoder. Most tests have many cases, and in an emulator all of them would
  take an hour. So a platform runs one of 79 cases of each test, and at least one. `PARTS=79` says how many parts there are, and
  `PART` which of them the first platform gets. The next platform gets the next part, and the workflow begins with a different one
  in each run. If something fails, the log says how to repeat it. Where programs can load a shared library, the tests run a second
  time with the packed one. `all_tests()` in `run.py` names the tests that don't run here, such as those with more than 4 GB, and
  says why.
- **Which CPU the library sees**: it looks for special instructions when it starts. The test `cpu::features` compares what it
  finds with what Rust's standard library says, and `run.py` compares it with the column `features` of the table.
- **The same output**: `tests/portable.c` and the test `plain::fingerprints` print numbers for what the compressor makes. They
  have to be the same on all platforms with the same kind of CPU: x86-64 with AVX2, x86-64 without it, 64-bit ARM with NEON, or
  anything else. The last job of the workflow (`run.py --summary`) compares them.

### Systems that aren't at hand

Many systems, such as QNX or VxWorks, aren't at hand here, or have no version for this CPU that could be tested. But the library
in their packages needs nothing from a system except for a few functions that every C library has (`free()`, `memcpy()`...). So it
works in programs for Linux with the same CPU and the same way to call functions, and those are tested (`foreign`): with the
static library, and with the shared one, which `ci/packages/load.c` loads, because Linux refuses to. That says whether the code is
right. It doesn't say whether the system's own tools accept the package. For these systems, the lists of platforms say "in a
program for Linux".

### Without an operating system

`bare/` has what `tests/portable.c` needs then: a start, `calloc()`, `memcpy()` and the like, and a way to print something. The
package for the platform goes into a program that starts when the emulated computer does, or that UEFI starts from a disk. A few
of these CPUs have no computer in QEMU with enough memory for the test. Their programs run in QEMU's emulation of the CPU alone,
and ask nothing of Linux.

**64-bit ARM with 32-bit pointers**, as on Apple Watch, is tested this way, too. The instructions are the same as with 64-bit
pointers, but neither QEMU nor Linux loads such programs. So `bare/wide.py` puts them into files for 64-bit pointers, with all
addresses below 4 GB. The table has them a second time, with a library that stops when a number gets too large for its type or a
`debug_assert!()` fails.

These programs also say how much memory the library takes, for each level and to decompress, with a little data and with more than
two windows. The summary of a run has a table with that. The input and the output come on top of that, because the test keeps all
of both in memory. Programs that work in pieces don't need to.

### Other places

Some platforms run in several places, which the table names in front of the emulator:

- Containers with **old distributions** (`elsewhere.sh`): does the shared library load with their C library? (`ci/systems/` has many
  more, for x86-64 and 64-bit ARM.)
- **Alpine Linux's C library**, which is musl, for eight kinds of CPUs (`alpine.sh`). QEMU loads it instead of the computer's.
- **A Linux without `/lib` and `/usr`**, as in NixOS and Guix (`elsewhere.sh`)
- **gVisor** (`elsewhere.sh`), a sandbox that many clouds use. It has its own kernel, written in Go.
- **Android's C library and dynamic linker** on the machine's own kernel (`termux.sh`), and **a whole Android system** in Google's
  emulator (`android.sh`)
- **x32**: programs with 32-bit addresses in 64-bit mode (`x32.sh`). Nearly all kernels refuse them, but Debian's doesn't if it is
  told so.

### Other CPUs of the same kind

A line `cpu` runs the tests once more on another CPU. For x86-64 these go from the first ones in 2003 to today's, because the
library has code for several kinds of them: with only SSE2, with PCLMULQDQ, with BMI2, with AVX2. QEMU doesn't know AVX-512 and
VPCLMULQDQ. The exhaustive tests cover these, and so does any newer PC.

All ARM64 CPUs in QEMU have the extensions for CRC-32 and PMULL. For the few real ones that don't, `no_features.c` tells the
library that they are missing, and `run.py` looks at all instructions that QEMU has run: none may be from these extensions.

## What isn't tested here

- **No emulator** knows C-SKY or AIX.
- **No library** can be built for some platforms. `ci/targets.py --not` lists them, with the reasons.
- **Most packages for PCs with other systems**, and those for Clang's sanitizers: `ci/packages/test.sh` tests them.
- **Apple's systems and Windows, BSDs, Solaris and others in virtual machines**: that is what `ci/systems/` does.

## A new platform

Add a line to `platforms.txt`, in the job that has its compiler already, or that has time left. A platform should take one to
three minutes, and a job less than 20.
