# How packages are made

[ci/README.md](../README.md) says what is in a package. This is for people who change how they are made.

| | |
|---|---|
| `../targets.py` | which platforms there are, and what is special about them |
| `../package.sh` | builds one package |
| `rustc.sh` | makes sure that names of functions don't depend on the computer |
| `objects.py` | takes what the library needs out of the static library that Cargo makes |
| `pack.py` | adds the header, the licenses and the files for pkg-config and CMake, and makes the archive |
| `check.py` | looks for mistakes in packages that can't be tested here |
| `test_check.py` | damages a package in many ways, to see that `check.py` notices it |
| `run.py` | does all of this for many platforms, and builds some again to compare them |
| `test.sh` | tests the packages that a PC with Linux can run, also together with another library made with Rust |
| `load.c` | loads shared libraries for other systems, so that `../test-package.sh -f` can test them on Linux |

`packages.yml` runs these. All of them work on your own computer, too, if it has Linux.

## The libraries

- **In `libzmash.a`, only our own names can be seen from outside.** A library as Cargo makes it also has several hundred
  functions of the compiler, such as divisions for small CPUs, and another library made with Rust has them, too. Then the linker
  finds two of each, and complains or silently takes one of them for everybody. So `objects.py` leaves them away. Those that the
  library needs, because the CPU can't divide large numbers or has no floating point, get names with `_internal_` in them, and
  objects of their own.
- **From the program's C library it needs `malloc` or `calloc`, `free`, `abort` and `memcpy` with its relatives.** On ARM64 it
  also asks the system which features the CPU has. `check.py` knows what is allowed, and why.
- **`libzmash.so` is made from these objects, too**, with LLVM's linker, which comes with Rust. No C compiler and no system's
  files are needed for that: the library just says which functions it expects. It asks for no version of them, so it works with
  every glibc that has a CPU like that.
- For a few CPUs, LLVM's linker isn't good enough. There, GNU's linker does it (`targets.py --linkers`). Ubuntu only has all of
  those for PCs.
- UEFI and WebAssembly have other kinds of object files, and no shared libraries that could be used from everywhere.
- A package works on every CPU of its platform. The library finds out what the CPU can do when a program uses it.

## When there is a new version of Rust

1. Run the workflow with it: `gh workflow run packages.yml -f rust=1.101.0`. New platforms get built without any change. Those
   that fail are listed at the end, all others are there anyway.
2. If a platform fails for a good reason, it goes to the list `CANNOT` in `targets.py`, with the reason in a few words. The ones
   in this list are tried every time. The log shows the errors that they have now, and the end of it says so if one can be built.
   That doesn't mean yet that it works.
3. If a new platform's system has shared libraries, it needs a line in `C_LIBRARY`.
4. Change the version in `packages.yml` and `bundles.yml`.

## To build a package again

The same commit and compiler make the same archive, byte for byte, in every folder of every computer with Linux and GNU gzip. The
package's `README.md` names both. A release's archive of the source works as well as the commit. With rustup, this is it:

```sh
git checkout COMMIT
rustup default 1.100.1
rustup component add rust-src llvm-tools
ci/package.sh x86_64-unknown-linux-gnu
sha256sum target/packages/*.tar.gz
```

`packages.yml` does this for some platforms on a computer of another kind. Where GNU's linker has made the shared library, it has
to be the same version, too: the `.json` file says so.
