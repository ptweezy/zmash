# Benchmark

`bench` times every library through the same small interface (`library.h`), in one process and in turns. Before timing starts, all output is checked, either by a small decoder of its own (`judge.h`) or by comparing it with the original. [RESULTS.md](../RESULTS.md) is generated from its numbers.

On a new machine:

```sh
bench/setup.sh ~/bench-data
cd ~/bench-data/libraries/out
./bench -m c -L libdeflate=1,6 -R gcc/libdeflate.so,gcc/isal.so -- ~/bench-data/corpus/s1/* >results.tsv
python3 PATH_TO_THIS_FOLDER/quick.py results.tsv
```

`setup.sh DIR [NAMES]` downloads the test data and the other libraries' sources, and builds them. Without names, it takes zlib, zlib-ng, ISA-L, libslz, and libdeflate in two versions: its newest source, and the same with all open pull requests that make it faster. `all` takes every library, and `NEWEST=1` in the environment selects the newest version of each. If something can't be downloaded or built, it says so at the end and fails. With `all`, only the test data has to be complete, because no machine can build every library. It needs Git, Python 3, CMake, Make, GCC and Clang, and on x86 also NASM. The other scripts look for all of this in `~/bench-data`, or in the folder that `BENCH_DATA` names.

If you share the machine with others, or want to run the tests on other machines, these variables tell the scripts how:

| Variable | Meaning |
|---|---|
| `BENCH_LOCK` | A command that waits until the machine is free, and then runs what comes behind it: `$BENCH_LOCK [-s] LABEL COMMAND...`. With `-s`, others with `-s` may run at the same time, such as builds. By default, nothing waits. `time.sh`, `run.py` and `run_baseline.sh` use it |
| `BENCH_JOB` | For `run.py MACHINE@HOST`, a program that runs commands on other machines: `start HOST [-s] [--copy DIR] LABEL -- SCRIPT` copies a folder there, starts the command in the copy and prints an id, `wait ID [-n LINES]` waits until it has ended and prints the end of its output, and `fetch ID FILE... --to DIR` gets files from there. Its own file in a copy is called `.bench-job` |
| `BENCH_JOB_DIR` | The folder on those machines where that program puts its copies, such as `~/jobs` |

| Script | What it does |
|---|---|
| `time.sh` | builds variants of this library and times them beside others |
| `compare.sh OLD [LEVELS]` | times this version beside an older one and a few other libraries, in the most important tests. At the end, it names the libraries that couldn't take part |
| `run_baseline.sh OUT CORPUS RESULTS [PARTS]` | runs the full set of tests for all other libraries, which takes hours |
| `run.py MACHINE [TESTS]` | times this library beside the best others of each test |
| `sizes.py SRC OUT [NAMES]` | measures what each library adds to a program in C or Rust |
| `size.sh` | fails if the C library has grown past its limit. The tests on GitHub run it |
| `symbols.py NEW.so [OLD.so]` | says where the bytes of this library are, and what has grown |
| `memory.c` | measures how much memory a library asks for, and how much of it is really in use |
| `unsafe.py FOLDER...` | counts the unsafe code of Rust crates |
| `results.py` | writes the page of the full benchmark, with pictures that `chart.py` draws |
| `cpus.sh` | times this library beside the fastest others in the tests that compare CPUs, in about ten minutes |
| `contribute.sh` | does a short version of `cpus.sh` on anybody's computer, shows how this library does there, and writes a file for an issue |
| `contribute.py` | does the sums for that. `contribute.py take NAME FILE` checks a file that somebody has sent, and adds it to the numbers of `cpus.py` |
| `cpus.py` | adds up those numbers, and makes `RESULTS.md`, the marked parts of `README.md`, `docs/design.md` and `docs/targets.md`, and their pictures |
| `quick.py`, `top.py`, `report.py` | print results as tables |
| `build_libraries.sh SRC OUT TAG [NAMES]` | builds the benchmark and the libraries, each as a shared object that only exports `library_get()` |
| `corpus.py DIR` | makes the test data |
| `dna.py DIR` | downloads 12 MB of sequencing data of two reference genomes, for `cpus.sh dna`: FASTQ from two kinds of sequencers, and BAM |
| `repeats.py DIR` | makes data that consists of long matches: runs, a bitmap, a disk image, a table in HTML and more |
| `streams.py` | makes compressed streams from files, with nothing but Python |
| `machine.sh` | says what CPU and compilers a machine has |
| `test.sh` | tests the benchmark itself: the judge (`judge.h`) that decides whether output is right, and all scripts together |

## Options of `bench`

The top of `bench.c` explains all of them. The most important ones:

| Option | Meaning |
|---|---|
| `-m` | `c` compress, `d` decompress, `cs` and `ds` the same in pieces, `k` checksums |
| `-f` | `raw`, `zlib` or `gzip` |
| `-R` | the libraries to time |
| `-L name=levels` | levels to run, by the library's own name (such as `isa-l`). Without it, all levels run |
| `-S lib.so:level` | who makes the streams for decompression |
| `-s` | piece sizes in bytes, 0 for the whole file. `-64` stands for pieces of 1 to 64 bytes, at random, so that nothing can get used to one size |
| `-k in,out` | for `cs` and `ds`: the sizes of the pieces that input and room for output come in. With 0 for the output, every piece of input is a message, with a flush behind it |
| `-r`, `-T`, `-B` | rounds, seconds and bytes per measurement |
| `-w DIR` | only writes the streams to files |
| `-a` | also prints the time of every round, so that two versions can be compared round by round |
| `-n` | times every piece as if it were the only one: with a new context, or without any if the library has a way to do that. Otherwise, one context does all pieces |
| `-x 1` | hides from the libraries what an x86 CPU can do beyond SSE2, so that they use their code for old CPUs |
| `-i` | only says what the libraries can do |

A row of the output can say `FAILED`, for example when QPL meets a match further back than its 4 KB window.

## The full benchmark

```sh
bench/setup.sh ~/bench-data                       # with the names of all libraries that should take part
bench/run_baseline.sh ~/bench-data/libraries/out ~/bench-data/corpus ~/bench-data/results/NAME
python3 bench/run.py NAME                         # NAME stands for this machine
python3 bench/results.py -o full.md
```

The baseline is needed only once for each machine. The results in this repository will be from `zen5`, `alderlake` and `m4`, which [docs/design.md](../docs/design.md) describes, and from `m1`, an Apple M1. `run.py` uses the baseline to pick the libraries that are worth beating in each test, and times this one beside them, with the same files and sizes. libdeflate, ISA-L and zlib always take part. All tests together take about an hour, in parts of about a minute, or a third of that with `-q`, which is enough for a first look. It skips parts that are already done, so it can be stopped and started again, and `-k` then keeps the last build. Where many others use the same machine, `-j 4` has four parts waiting for their turn instead of one. `run.py NAME 'd-*'` only runs the tests of decompression, and `run.py -l NAME` lists all tests and who takes part. After each part, it says how fast the others were compared with the baseline. If that is far from 1.00, something has disturbed the measurement, and `-f` repeats it. The tests that end with `plain` time the code for old x86 CPUs. They need the other libraries built for all CPUs, by `build_libraries.sh` with the tags `gcc` and `clang`, which is also what `setup.sh` does. Afterward, `results.py` puts the results of all machines onto one page.

Both scripts follow these rules: a comparison is always between libraries that ran in turns in the same process. The best time counts, because everything that disturbs a run makes it slower. Differences below 3% can come from where the linker happens to put the code, so they are ties. When zlib, libdeflate and ISA-L were timed beside copies of themselves, they stayed within that limit in 97% of 972 comparisons, on an Alder Lake, an M1 and an M4. The exception is level 0 with small pieces, where a call only takes a few nanoseconds: copies of the same library were up to a quarter apart there.

To add a library, write an adapter for it, with the functions that `library.h` lists, a function `b_NAME` in `build_libraries.sh`, and a line in `setup.sh`. The adapter should use the library as a good programmer would after reading its documentation: reuse a context where that is faster, use the function for a single call if there is one (`c_once` and `d_once`), and clear only what has to be cleared. The baseline then has to be measured again before `run.py` can pick it. When `library.h` or an adapter has changed, all libraries have to be built again.

## Streams for decoders

Compressed files come from many compressors, and each makes different kinds of blocks, which can make a decoder twice as fast or half as fast. So `run.py` also times streams from zlib, libdeflate, ISA-L, zlib-ng, libslz, 7-Zip and Zopfli at several levels, and some that are valid but unusual: a single block of many megabytes, tiny blocks, only literals, very long codes, and constant flushes. `adapters/ad_shapes.c` makes those (`setup.sh ~/bench-data shapes` builds it).

`bench` can also write such streams to files, for example to see where the decoder's time goes:

```sh
./bench -m d -w /tmp/streams -S gcc/zlib.so:6,gcc/shapes.so:2 -- ~/bench-data/corpus/s1/*
cargo run --release --features prof --example profile -- 20 /tmp/streams/shapes-2/*.raw
```

`-S` also accepts such a folder in place of a library.

## On GitHub's machines

- The workflow "Run a command" (`.github/workflows/run.yml`) runs any command on them, with a prepared benchmark if needed.
- "Performance" (`performance.yml`) compares every push with the version before. Before a release and, unless `ci/nights.py` leaves it out, every night, it also compares with the newest versions of other libraries. It reports how many bytes each part of the library has, and what has changed. [ci/performance](../ci/performance/README.md) has its scripts and says what they can see.
- "Benchmark" (`benchmark.yml`) runs `compare.sh` on several kinds of machines. Each job says which CPU it had.

Their speed varies from run to run, because other people's jobs run on the same computers, and the CPU can be a different one each time. So the only timings worth comparing are those taken in turns within one job. The results page uses these machines only for CPUs that aren't at hand otherwise, such as those of servers.
