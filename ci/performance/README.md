# Does a change make the library slower or larger?

`performance.yml` answers that after every push to `main` and for every pull request. Before a release and, unless `ci/nights.py`
leaves that out, every night, it also times other libraries. Each job shows its table on the page of the run, and keeps all numbers
in an artifact `performance-*`.

| Job | When | What | Fails if |
|---|---|---|---|
| `compare-x86_64`, `compare-aarch64` | always | speed and output size, beside another version | something takes 3% more time (6% for a single file), or its output is 0.1% larger |
| `compare-mac`, `compare-x86_64-2`, `-3` | nightly, release | the same. Each x86 machine can have another CPU | the same |
| `compare-x86_64` | always | also the size of the code on several platforms, memory, small programs, time to build, instructions | the code is larger than its limit, something asks for 5% (and 1 KB) more memory, or has 5% (and 16 KB) more in use |
| `others-*`, `Table` | nightly, release | the newest versions of other libraries, on all kinds of machines | an output of zmash is wrong, it crashes, or one of the three most similar libraries can't be built |

The other version is the one before the push, or the branch that a pull request goes to. Ten changes that each cost 1% are never
noticed one by one, so in the nightly run it is the last release, or the commit in the file `since` if that is newer. After a change
that makes something a lot faster, write that commit there. Otherwise, nobody notices if part of the gain is lost again.

    ci/performance/compare.py OLD        # on your own computer, after: bench/setup.sh ~/bench-data zlib
    ci/performance/compare.py -c '^d-' -t 60 OLD
    gh workflow run performance.yml --ref BRANCH -f only=compare -f old=main

[The referee](../referee.py) puts these together with the tests and rules, for [contributors](../../AGENTS.md), and ends with one
verdict. With it, `compare.py` also measures again what seems faster, because the best of many noisy cases always looks like a win,
and counts the average of all cases if there are at least 20. `-f` adds your own files. `size.py` also compares the output for 30
whole files at all levels.

`test.py` tests the scripts themselves, and `bench/setup.sh`, with made-up times, versions and libraries. `test.yml` runs it after
every push, and the job `Plan` here runs it before a release, every night, and when somebody starts this workflow by hand.

## If it fails

The end of the log says what got worse, and how to measure only that. If it is worth it, for example because a level compresses
better now, say in the commit what that gains, and write this commit into `since` with a second commit in the same push. Then the
tables are the same, but what is worse than before doesn't fail, and the nightly runs compare with the new version. Even then, a
limit for the size of the code has to be raised in `limits` (or in `bench/size.sh`, for the first two platforms).

## How the times are compared

`compare.py` builds both versions, and times them in the same processes, in turns, with the tool `bench`: decompression of 64 bytes
to 1 MB and of many kinds of data, both checksums, and every level that both versions know with 64 bytes, 1 KB and 256 KB. The
levels with the smallest output are compared with each other, even if their numbers differ. Making a new decompressor or compressor
for each KB is a case of its own. As soon as both versions can also work in pieces, that is timed, too. If the machine code hasn't
changed, it says so and is done.

- **Only neighbors are compared.** Each round has a turn for both versions, and what counts is the median of new / old over the
  rounds of a process. The machines are shared with others and change their speed all the time, but that mostly hits both.
  With the best time of each version instead, as in the other benchmarks here, the same code differs by up to 14%.
- **Eight processes**, not one. How fast code runs also depends on where a process gets its memory, so more rounds in the same
  process don't help. The result is the mean of the middle half of the processes. Slow levels get fewer of them, but
  at least four, so that nobody has to wait longer than ten minutes. They also get less data, so that each process can time every
  file at least three times.
- **The functions have a different random order in each process.** Where the linker puts them makes a case up to 4% faster or slower
  (in one of the other libraries: 23%), and almost every change moves some of them. If each version had only one order, up to 1 in 4
  harmless changes would look 2% slower somewhere. This way, both versions get the good and the bad places.
- **What seems slower is measured again**, with 12 new processes and orders: everything over 2%, and every file over 5%. The job
  only fails if the second look, taken alone, has more than 3% (6% for a file), and that is also more than three times its
  standard error.
- **One cycle doesn't count.** Level 0 takes about 15 cycles for 64 bytes, so a single one is already 7%. What is less than 0.4 ns
  for each message never fails.

## What it can see, and what it can't

Versions that are slower on purpose, and others with the same code in other places, on the machines where this runs. Each
comparison has 19 cases, and 11 of them are really slower by that much:

| | EPYC 7763 | Neoverse N2 | M1 |
|---|---:|---:|---:|
| the same code elsewhere: comparisons that failed | 0 of 26 | 0 of 30 | 0 of 26 |
| the same code elsewhere: largest difference | 1.8% | 0.7% | 2.6% |
| 2% slower: cases that it found | 0 of 55 | 2 of 77 | 0 of 66 |
| 5% slower | 55 of 55 | 77 of 77 | 66 of 66 |
| 10% slower | 55 of 55 | 77 of 77 | 66 of 66 |

- **A false alarm is rare**: 2 in 4000 comparisons that were put together from recorded times (four CPUs, 12 orders of the functions
  at 4 addresses each), and 5 in 3000 with libdeflate in place of our library. A push has two comparisons, so that is one in several
  hundred pushes. With 12 levels, those of libdeflate, 8 real comparisons had none.
- **5% is found, 2% isn't**, and between 3% and 4% it is up to chance. For a single file, it takes about 10%.
- Some code depends more on its place than ours does today. With a checksum of another library, which is up to 23% faster in one
  place than in another, only a quarter of the slowdowns by 5% were found on two of three CPUs.
- **Which code runs depends on the CPU.** GitHub hands out x86 machines by chance: about 7 of 10 have AVX-512 (Intel Xeon, AMD EPYC
  9xx4 and 9xx5), and the others don't (EPYC 7763). On those that have it, everything is timed twice, the second time with AVX-512
  turned off, so the code for AVX2 is timed after every push. After about 3 of 10 pushes, the code for AVX-512 isn't. The nightly
  run has three x86 machines.
- The plain code, for CPUs without any of this, is only timed as far as the others use it, too.
- A virtual machine isn't a computer on a desk. The clock is lower, and the caches are shared.
- `±` in the table is twice the standard error.

## Counting instead of timing

The number of instructions is the same every time, so `count.py` (with valgrind) shows changes of 0.2%, and it says in which
function they are. But it isn't the time, not even roughly. Some changes to the code, on an EPYC 9V74:

| | time | instructions |
|---|---:|---:|
| fill the hash table twice for each small input | +17.4% | +1.9% |
| copy matches in steps of 16 bytes instead of 32 | +5.4% | -1.2% |
| don't inline the function that copies matches | +0.7% | +4.2% |
| one check more for each symbol | +0.7% | +2.5% |
| compile with `opt-level = 2` | +6.1% | +12.0% |

A limit on instructions would have missed the first two, and complained about the next two. So the table is there to explain
what the times say, and never fails. Valgrind doesn't know AVX-512, so this is the code for AVX2.

The counters of the CPU itself (`perf stat`) work on some of the machines (Neoverse, Xeon 6975P-C) and not on others (the EPYCs,
Xeon 8573C, M1), so nothing here relies on them.

## Beside other libraries

`others.py` builds the newest version of every library that `bench/setup.sh` knows, or its usual version if that fails, and times it
with the tests of `bench/run.py`. Timing all their levels takes hours, so the file `others` says who takes part: everything that was
among the best in a test on one of our own machines. `others.py --choose` writes it from the results of `bench/run_baseline.sh`, for
when there is a new library. Not every library can be built everywhere: AOCL and QPL need Linux on x86, the one in Go needs Linux,
and Chromium's zlib is missing on Windows, where MinGW builds everything. The page says who took part, in which version. If another
library crashes, there is a warning on the page of the run that names what is missing because of that.

`bench/results.py` makes a page from the results, with pictures: `others.markdown` in the artifact `performance-table`. The summary
is `others.md`, which is also on the page of the run, and in the notes of a release. A level is compared with the fastest one of
another library whose output isn't larger, so being faster with larger output isn't a win. Every kind of CPU gets a column of its
own, with its name. Results from different CPUs are never mixed, and if two machines had the same one, only one of them counts. So
the columns differ from night to night.
