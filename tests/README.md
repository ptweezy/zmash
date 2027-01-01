# Tests

`cargo test --release` takes less than a minute on a PC, and about five on a Raspberry Pi 4. `cargo test` takes a bit longer: it
also checks the debug assertions. If there is little memory, fewer tests run at the same time.

Every stream goes through all variants of the code, one after the other: with all features of the CPU, without the newest,
and so on. Input and output lie right in front of memory that can't be accessed, right behind such memory, or between bytes
that are checked afterward. The output is filled with wrong bytes first, so any byte that isn't written is noticed. zlib and
a simple decoder (`util/reference.rs`) say what has to come out, exactly how many bytes are read and written, and which error
it is. (If the output is too small, and the input is also wrong or too short after that point, either error is right.) Both
have to agree. zlib comes from the system, at run time: `libz.so.1` on Linux, and `/usr/lib/libz.1.dylib` on macOS. Windows has none, so
there `ZLIB` has to name one, such as MSYS2's `zlib1.dll`. Without it, the simple decoder is the only judge.

Every input that is compressed also goes through in random pieces, down to one byte and with empty ones, on both sides, with
random flushes between them (`util/flushes.rs`). At a flush, a decoder that has seen nothing more has to return everything so
far, and after a full flush, it has to be able to start there.
Every stream that is decompressed also goes through in random pieces, down to one byte and with empty ones, on both sides
(`util/pieces.rs`). The bytes, the error and the number of bytes read have to be the same as in one go, and everything that
the input allows has to come out right away.

Nothing may depend on what earlier inputs have left in memory. So the unit tests in `src` first fill all memory of a compressor
or a decompressor with other bytes, and then compare its output with that of a new one.

| Files | |
|---|---|
| `all/decompress.rs` | streams from zlib and random ones, whole, cut off, damaged, with too little room; one mistake at a time |
| `all/ends.rs` | the input or the room for the output ends next to what the decoder does in steps |
| `all/exhaustive.rs` | all copies, prefixes, sizes of the output, header counts, stored blocks, sets of CPU features |
| `all/pieces.rs` | decompression in pieces: small streams that are cut everywhere, large ones, preset dictionaries |
| `all/readers.rs` | the reader on top of that: gzip members, what is behind the end, files that have been cut off |
| `all/big.rs` | streams and data of more than 4 GB, in little memory; with 32 bits, more than 2^32 bits |
| `all/compress.rs` | all levels: sizes, buffers, the same result every time, decoded by everyone |
| `all/flushes.rs` | compression in pieces: small inputs that are cut everywhere, large ones, messages, preset dictionaries |
| `all/checksum.rs` | all lengths, alignments and starting values |
| `all/interface.rs` | what the documentation promises: no memory left, little stack, several threads, one object for many streams |
| `all/plain.rs` | a bit of everything for Miri |
| `all/itself.rs` | whether crashes, hangs and writes to the wrong places are noticed |
| `all/cpu.rs` | whether the library finds all features of the CPU |
| `all/limits.rs`, `all/disk.rs` | ignored: gigabytes in one piece, compared byte by byte; everything on a computer's disk |
| `all/seeds.rs` | ignored: writes the inputs that the fuzzers start with, for `fuzz/run.sh` |
| `all/files.rs`, `all/slow.rs` | ignored: real files, and a search for streams and data that take long, and for features of the CPU that gain nothing |
| `capi.c`, `capi.sh`, `capi.bat` (Windows) | the C interface, used from C |
| `header.c` | everything in the header, in C89 and C++98, for `ci/systems/compilers.sh` |
| `portable.c` | random data and streams with a simple decoder in C, for systems without Rust, or without an operating system |
| `big-endian.sh` | runs the tests as a program for a big-endian CPU with 32 bits, in an emulator |
| `util/stream.rs`, `util/random.rs` | write streams that no compressor would write |
| `util/harness.rs` | runs the cases in several processes |
| `../fuzz` | fuzzers with libFuzzer: `fuzz/run.sh decompress 600`. In `pieces`, the input also says where the stream is cut |

## Settings

Environment variables:

| | |
|---|---|
| `SEED=2` | other random numbers |
| `WORK=100` | 100 times as many random cases |
| `SHARE=3/11` | of each test only one of 11 cases, but at least one. With `0/11` to `10/11`, each case gets its turn. |
| `CASE=17` | only this case. A failure prints the command that repeats it, and leaves the stream in a file. |
| `JOBS=4` | so many processes at a time; `0`: everything in one process, for a debugger |
| `SMALL=1` | as little work as in Miri |
| `SEEDS=30` | so many random cases in the unit tests in `src/`. For `all/seeds.rs`, it is the folder for the inputs that it writes. |
| `CPU_FEATURES=0` | all tests, those in `src/`, too, as if the CPU had no other features than these. The numbers are in `src/cpu.rs`: 0 is the plain code, and on x86-64, 30 is AVX2 without AVX-512 and VNNI. What the compiler may use anyway stays, so this changes nothing on Apple's CPUs. |
| `ZLIB=/path/libz.so` | another zlib; `none`: the simple decoder is the only judge |
| `JUDGES="a.so b.so"` | more libraries that have to decode what the compressor makes, and whose streams are tried, too. They are built with `bench/library.h`. |
| `CORPUS="folder file"` | real files for the ignored test `files` |
| `LIBRARY=/path/libzmash.so` | tests a library with the C interface instead of the crate |
| `UPDATE=1` | `sizes_before` writes down how large each level's output is now, for large and for small inputs. It fails if that gets more than 0.5% worse, because a match finder with a mistake still makes valid streams. New levels and new kinds of data aren't checked until this has run. |
| `EXACT=1` | `sizes_before` fails if any size is another one than what `UPDATE=1` has written down, even if it is better. Run on several computers, that shows whether all of them make the same output. |

## Tests of the tests

`tests/coverage.py` lists the lines of the library, or parts of them, that no test reaches, and with `--conditions` also the
conditions that never changed. `not-reached.txt` says why some can't be reached, or only on other CPUs. If a function isn't
listed there, a test is missing.

`tests/mutants.py` puts one small mistake at a time into the library, such as `<` instead of `<=`, and shows those that no
test finds. Many of these make no difference: the code leaves a loop a bit earlier for one that does the same more slowly, or
makes a wrong guess that is noticed. The others are gaps in the tests.

## Every night and before a release

`ci/exhaustive/run.py` lists what runs then, for hours and on several machines: these tests with new random numbers, the
fuzzers, sanitizers, Miri, deliberate mistakes, real files, and sizes over 4 GB. It can also run each of these jobs on your own
computer. The nights leave out what `ci/nights.py` lists.

## All the time

`fuzzing.yml` runs the fuzzers continuously, and each run starts from the inputs that the one before has found. What was tested
and what was found is on [the branch `fuzzing`](https://github.com/ptweezy/zmash/tree/fuzzing). `ci/fuzzing/relay.py` explains
how that works.

## Other computers

`ci/systems/` runs all tests on other operating systems, and `ci/emulators/` for other CPUs.

On Apple's CPUs, the compiler may use everything that an M1 has, so there is only one variant of the code.
`cargo test --release --config "build.rustflags=['-Ctarget-cpu=generic']"` also tests those for other ARM CPUs. With
`RUSTFLAGS` instead, the compiler settings in `.cargo/config.toml` would be missing. In the same way,
`--config "build.rustflags=['--cfg=zmash_narrow']"` tests the code for 32-bit CPUs without SIMD, on any computer. For
compression, that also needs `CPU_FEATURES=0`. `--cfg=zmash_joint` and `CPU_FEATURES=0` test the decoder for WebAssembly and
64-bit ARM CPUs without lanes (`src/inflate/joint.rs`), on x86-64. These ARM CPUs use it in all tests, and all but one of its
unit tests run on all CPUs.

`cargo test --release fingerprints -- --nocapture` prints numbers that have to be the same on every computer with
the same kind of match finders: those for AVX2, for x86-64 without AVX2, for NEON, or for all other CPUs. The levels from 4 on make
the same output with AVX2 and NEON.

`tests/miri.sh` looks for undefined behavior, also on simulated big-endian and 32-bit computers. With 4 cores, it takes about
21 minutes for x86-64, where the code for each kind of CPU has a round of its own, and 12 for each of the others. Every match
finder has its turn there, but the best level only in tests of its own. `tests/i686.sh` runs all tests as a 32-bit program. Both
include the unit tests in `src/`.

Some unsafe code never runs in Miri: the loop that decodes in ten places at once (which is assembly), the code for 64-bit ARM,
the code that asks the CPU about its features, and the C interface. The other tests run all of that on real CPUs, with inputs
and outputs next to memory that can't be used (for the C interface, set `LIBRARY`). Valgrind finds decisions that depend on
uninitialized memory, even in assembly, but it doesn't know AVX-512:
`CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUNNER="valgrind -q --error-exitcode=9 --trace-children=yes" SMALL=1 JOBS=8 cargo test
--release --test all -- --skip small_stack --skip big::`
