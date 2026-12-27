# Tests, packages and releases

Everything here runs on GitHub's machines, and most of it also on your own.

## Workflows

| | When | What |
|---|---|---|
| `test.yml` | every push to `main`, every pull request | seven jobs with the tests that take a few minutes: on Linux, macOS and Windows, for other CPUs, in Miri, of the scripts here |
| `performance.yml` | the same, in two jobs; nightly and for a release with more | whether this version is slower or larger, or needs more memory, than the one before |
| `commits.yml` | every push to `main`, every pull request | whether a commit names an AI agent as one of its authors, which this project doesn't accept |
| `packages.yml` | nightly, release | the C library for every platform that isn't Apple's or Windows |
| `bundles.yml` | nightly, release | the C library for Apple's platforms and Windows; an XCFramework, a package for Android, a WebAssembly module |
| `emulators.yml` | nightly, release | other CPUs, older x86 CPUs, WebAssembly, and systems without an operating system, on Linux |
| `systems.yml` | nightly, release | Windows, Apple's systems and simulators, BSDs and other systems in virtual machines |
| `exhaustive.yml` | nightly, release | tests with new random numbers and a lot more work, fuzzing, sanitizers, Miri, mistakes on purpose, real files |
| `fuzzing.yml` | all the time: each run starts the next one | the fuzzers, on two machines. The records are public, on [the branch `fuzzing`](https://github.com/ptweezy/zmash/tree/fuzzing), and `ci/fuzzing/relay.py` makes them |
| `everything.yml` | nightly, release | calls all of the above, and puts together the files and the text of a release |
| `nightly.yml` | every night in which something is new, and on Sundays | `everything.yml`, with more work |
| `release.yml` | a tag `v1.2.3`, or by hand as a rehearsal | `everything.yml`, then a draft of the release |
| `crate.yml` | a release that is published | uploads the crate to crates.io, if it is the same as the one in the release |
| `repeat.yml` | after a run that failed | starts jobs again that never got a machine, and no others |
| `benchmark.yml`, `run.yml` | by hand | the speed of two versions on several machines, or any command: see [bench/README.md](../bench/README.md) |

A push has to be answered quickly, so its ten jobs take about a quarter of an hour, and everything that takes longer waits for the
night or a release. The nights leave out what `nights.py` lists. All but `everything.yml` can be started by hand (`gh workflow run NAME.yml --ref BRANCH`), and most have the input `only`:
a regular expression that chooses some of the jobs or platforms. [How to make a release](../docs/releasing.md)

## Packages

`ci/targets.py` lists the platforms, `ci/package.sh TARGET` builds the package for one (with `REUSE=1` only if it is missing). It is called
`zmash-VERSION-TARGET.tar.gz`, or `.zip` for Windows, and has one folder with the same name:

| | |
|---|---|
| `include/zmash.h` | |
| `lib/libzmash.a` | the static library, `zmash.lib` for Windows with MSVC |
| `lib/libzmash.so` | the shared one (`.dylib`, `bin/zmash.dll`), where the platform has such a thing |
| `lib/pkgconfig/zmash.pc`, `lib/cmake/zmash/` | so that build systems find it, wherever the folder is |
| `README.md`, `LICENSE-MIT`, `LICENSE-APACHE` | |

Beside it, `zmash-VERSION-TARGET.json` says what is in it.

On most platforms, nothing can run the tests. So a warning of the compiler about our code counts as an error when GitHub builds the
packages: `CARGO_BUILD_WARNINGS=deny ci/package.sh TARGET` does the same.

## Bundles

These are for more than one platform, or for programs that aren't in C:

| | Made by | For |
|---|---|---|
| `zmash-VERSION-apple.xcframework.zip` | `ci/bundle-xcframework.py` | Swift and Xcode: the static library for all of Apple's systems, their simulators and Mac Catalyst |
| `zmash-VERSION-android.aar` | `ci/bundle-android.sh` | Android's Gradle, CMake and ndk-build: both libraries for all CPUs, as a Prefab package |
| `zmash-VERSION-js.tgz` | `ci/bundle-wasm.sh` | browsers, Node.js, Deno and Bun: `zmash.wasm`, and `zmash.js` with types. The source is in `wasm/` |

`ci/bundles/run.py --build` builds them, and all packages for Apple's systems and Windows, on Linux: none of this needs a Mac or a
computer with Windows. `ci/apple/test.sh`, `ci/windows/test.sh`, `ci/android/test.sh` and `wasm/test/test.sh` test them where they
belong. With names, such as `ci/apple/test.sh aarch64-apple-ios-sim xcframework`, they test only these.

## Tests

`ci/test-package.sh PACKAGE` tests a package with two programs in C: `tests/capi.c` has what the header promises, and
`tests/portable.c` makes random data and streams, and decodes them with a simple decoder of its own. The second one doesn't
even need an operating system. Where Rust's standard library exists, all tests in `tests/` run, too.

What passed gets written down with `ci/tested.sh`. The list of platforms in a release is made from these notes, so it says for
each platform whether it was tested on a real CPU, in an emulator, or only built. If a system isn't at hand, its static library
can still be tested in a program for another one. Then the place of the test starts with `in a program for`, and the list says
"only its code". What should have been tested but wasn't gets written down, too, and the notes of the release say so.

## Scripts for releases, and for all workflows

| | |
|---|---|
| `release/version.py` | the version: writes a new one everywhere, and checks that all places agree |
| `release/check.sh` | whether a commit can be released with a tag |
| `release/files.py` | collects all packages, looks into them, writes checksums, and notices when something changes afterward |
| `release/source.sh`, `release/crate.sh` | pack up the source, and the crate as crates.io would get it |
| `release/notes.py` | writes the text of a release and `PLATFORMS.md` |
| `release/publish.sh` | makes the draft |
| `release/upload.sh` | uploads the crate to crates.io, and makes sure that it is the one of the release |
| `release/night.py` | decides whether there is something to do in this night |
| `nights.py` | what the nights leave out for now, and why |
| `release/repeat.py` | says whether a run only failed because there was no machine for it |
| `release/test.py` | tests all of these with a made-up release and a made-up GitHub, on your own computer, in half a minute |
| `commits.py` | looks for commits that name an AI agent as one of their authors |
| `referee.py` | says on your own computer whether a change is a win, and writes the text for the pull request ([AGENTS.md](../AGENTS.md)) |
| `lint.sh` | looks for mistakes in all workflows and shell scripts |
| `apt.sh` | installs packages of Ubuntu on GitHub's machines, also when one of the servers is very slow |

## How the workflows fit together

`everything.yml` calls the others in this order: `packages` and `bundles`, then a job that writes down the checksums of all
files, then all tests, then a job that writes the notes. If something can't be built, it doesn't start the tests. In a night, it
still starts those that don't need the packages. The workflows that it calls keep to this:

- They have the triggers `workflow_dispatch` and `workflow_call`, with the same inputs, except for `rust`, which only the first has. `only` chooses jobs or platforms. If it
  chooses none, nothing runs, and that isn't an error. With `reuse`, the packages are artifacts of the same run.
- They get no more rights than `contents: read`, and no secrets. A workflow that asks for more can't be called.
- They have no `concurrency` that depends on `github.workflow`, because that is the name of the caller here. If the runs for a push
  should cancel each other, the group needs the event in its name, so that they don't cancel the ones of the night or a release.
- Before the checksums, nothing runs that comes from outside, except for the tools of the machine, of Rust and of Ubuntu.
  `packages` and `bundles` can't use a cache. Their tests need programs from elsewhere, so these two are called twice: first with
  `test: false`, and after the checksums with `reuse: true`.
- Artifacts have unique names that start with what is in them. They are uploaded with `overwrite: true`, because a job that is
  started again uploads them again:

| | |
|---|---|
| `packages-*`, `bundles-*` | archives, each with its `.json` file, and nothing else |
| `tested-*` | the files that `ci/tested.sh` writes, `*.jsonl`, and `*.output`, what the compressor made on each platform, which `exhaustive/same.py` compares. The same file name can be in several of them |
| `performance-*` | raw numbers, and tables in `*.md` files, which get into the notes of the release |

- A job that only sums up what others did is called "Summary" or "Table". If a job had no machine and one of these failed for
  that reason, `repeat.yml` still starts both again. After any other failure it starts nothing.
