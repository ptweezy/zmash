# Tests on other operating systems and with other compilers

The workflow `systems.yml` runs these, one job for each name in the list. `ci/systems/run.py --list` shows it.

| Jobs | What they do |
|---|---|
| `windows-*` | all tests in Rust, natively on x86-64 and ARM64, and as 32-bit, MinGW, Cygwin and ARM64EC programs; the header with Microsoft's compiler and with Clang |
| `mac-*` | all tests in Rust, on macOS and with Mac Catalyst, with Rosetta (also with AVX2), and in the simulators of iOS, tvOS, watchOS and visionOS |
| `vm-*` | the package and all tests in Rust on other systems, in virtual machines |
| `linux-*` | the package and all tests in Rust on Linux distributions, old and new, in containers with their own C library and compiler |
| `compilers-*` | the header and the static library with many versions of GCC and Clang, and with others, in all versions of C and C++ |

At the end of a run, there is a table that says for each platform what was tested, and on which system and CPU:

- **package**: the C library from the package, with two programs in C, pkg-config and CMake (`ci/test-package.sh`)
- **all tests**: those in `tests/`, in Rust. The unit tests in `src/` depend on the CPU, not on the system, so they only run in some places.
- **most tests**: without those with more than 4 GB, which take long on some systems, and don't work on Hurd and Cygwin
- **1/11 of the cases**: each of the tests has only done one of 11 cases, because the same code gets all of it in another place.
- **with the shared library**: what the tests in Rust test is `libzmash.so`, `libzmash.dylib` or `zmash.dll` from the package.

If an image or another system's own packages can't be downloaded, that isn't a mistake of the library. Then the script ends with
exit code 75, its job goes on with the rest and only warns, and the table says what wasn't tested.

## On your own computer

To repeat something, use the script that the job has called, for example `ci/systems/vm.py openbsd-8.0`. It builds what it needs.

| | |
|---|---|
| `vm.py NAME` | needs QEMU, `ssh`, `zstd`, and room for the images (`VM_IMAGES`). Use `vm.py --list` for the names, and `vm.py NAME 'COMMAND'` to have a look around. |
| `container.sh IMAGE`, `compilers.sh NAME` | need Docker |
| `windows.sh TARGET` | in Git's bash, with Rust, and with MSYS2 for zlib and for the targets that aren't Microsoft's |
| `msvc.sh x64` | in Git's bash, with Visual Studio |
| `apple.sh TARGET` | needs Rust and Xcode |

## How a test gets onto another system

Many of these systems have no Rust compiler. So `build-tests.sh` compiles the tests on Linux, but instead of linking them it
keeps all the pieces, and `inside.sh` links them on the other system, with that system's own C compiler and libraries. Rustup has
the standard library for some systems. For the others, it is built from its source.

## Images

`images.jsonl` lists the images of the virtual machines, each with its SHA-256. The project [AnyVM](https://github.com/anyvm-org) makes
them from the systems' own installers, and adds a key for SSH. `vm.py --update` looks for newer ones and prints new lines.
These images, and the containers of the Linux distributions, are software from many places. So the jobs that use them have no
rights and no secrets, and nothing that they make gets released.

## What is missing

- **Windows 7**: programs for it are tested, but on a new Windows.
- **Programs for Microsoft's store** (`*-uwp-*`): the tests aren't such programs, so they can't use its C library.
- **`i686-pc-windows-gnullvm`**: MSYS2 has no Clang with 32-bit libraries any more.
- **Solaris**: Oracle's license has to be accepted. illumos runs the package for Solaris, too.
- **Intel's compiler**, for the same reason
- **Minix, Plan 9, SerenityOS**: Rust can't build for them.
- **Redox**: its newest release can't run programs that are linked with its C library.
