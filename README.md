# Fuzzing zmash, without an end

The fuzzers make inputs that nobody would think of, and check after each one that zmash neither crashes nor gives a wrong result: every way through the code against each other, and against other libraries. A run takes about five hours on two machines, an x86-64 and an ARM one, and starts the next one at its end. This page and everything on this branch is written by [the workflow](https://github.com/ptweezy/zmash/actions/workflows/fuzzing.yml), and not by hand.

**This says how much was tested and what was found. It doesn't prove that there are no mistakes.**

| | |
|---|---|
| Inputs that failed | 6, of which 0 still fail |
| Inputs tested | 493.4 million |
| CPU time | 701 hours, with all cores counted |
| Runs | 17, since 2026-12-27 |
| Versions tested | 9, the newest is [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) |
| Last record | 2026-12-31 10:11:47 UTC |

## Places in the code that they reach

Blue is x86-64, and orange is ARM. A line that stays level says that new inputs hardly get anywhere new. It can fall when the code changes.

<img src="places.svg" alt="Places in the code that each fuzzer reaches, over the hours that it has run">

## Findings

Several inputs can fail for the same reason. At most three are kept for each fuzzer and run, the smallest ones.

| Input | Found | In | On | Now |
|---|---|---|---|---|
| [compress-9a5423a45f01d961](findings/compress-9a5423a45f01d961) | 2026-12-28, run [52175155435](https://github.com/ptweezy/zmash/actions/runs/52175155435/attempts/1) | [e3a0c76e](https://github.com/ptweezy/zmash/commit/e3a0c76ec842a1d8bbdf7bfceba04fa20f835e21) | AMD EPYC 7763 64-Core Processor | passes since [091ab8d1](https://github.com/ptweezy/zmash/commit/091ab8d14ceb609b9dd039a4a3746c79cb2fa355) |
| [compress-de4924c924c720c4](findings/compress-de4924c924c720c4) | 2026-12-28, run [52175155435](https://github.com/ptweezy/zmash/actions/runs/52175155435/attempts/1) | [e3a0c76e](https://github.com/ptweezy/zmash/commit/e3a0c76ec842a1d8bbdf7bfceba04fa20f835e21) | AMD EPYC 7763 64-Core Processor | passes since [091ab8d1](https://github.com/ptweezy/zmash/commit/091ab8d14ceb609b9dd039a4a3746c79cb2fa355) |
| [compress-f92c4f780958c6b9](findings/compress-f92c4f780958c6b9) | 2026-12-28, run [52175155435](https://github.com/ptweezy/zmash/actions/runs/52175155435/attempts/1) | [e3a0c76e](https://github.com/ptweezy/zmash/commit/e3a0c76ec842a1d8bbdf7bfceba04fa20f835e21) | AMD EPYC 7763 64-Core Processor | passes since [091ab8d1](https://github.com/ptweezy/zmash/commit/091ab8d14ceb609b9dd039a4a3746c79cb2fa355) |
| [compress-4999aaa87ff1b916](findings/compress-4999aaa87ff1b916) | 2026-12-28, run [52175155435](https://github.com/ptweezy/zmash/actions/runs/52175155435/attempts/1) | [e3a0c76e](https://github.com/ptweezy/zmash/commit/e3a0c76ec842a1d8bbdf7bfceba04fa20f835e21) | Neoverse-N2 | passes since [091ab8d1](https://github.com/ptweezy/zmash/commit/091ab8d14ceb609b9dd039a4a3746c79cb2fa355) |
| [compress-1bb712a6ee8b7192](findings/compress-1bb712a6ee8b7192) | 2026-12-28, run [52175155435](https://github.com/ptweezy/zmash/actions/runs/52175155435/attempts/1) | [e3a0c76e](https://github.com/ptweezy/zmash/commit/e3a0c76ec842a1d8bbdf7bfceba04fa20f835e21) | Neoverse-N2 | passes since [091ab8d1](https://github.com/ptweezy/zmash/commit/091ab8d14ceb609b9dd039a4a3746c79cb2fa355) |
| [compress-3b51518742a3dac1](findings/compress-3b51518742a3dac1) | 2026-12-27, run [52137083596](https://github.com/ptweezy/zmash/actions/runs/52137083596/attempts/1) | [75649dc4](https://github.com/ptweezy/zmash/commit/75649dc4f859bcc7d6c9f06bde9f7970bcd7e0d1) | Intel(R) Xeon(R) 6975P-C | passes since [e3a0c76e](https://github.com/ptweezy/zmash/commit/e3a0c76ec842a1d8bbdf7bfceba04fa20f835e21) |

Every run repeats all of them first. To repeat one, in a checkout of zmash:

```sh
git fetch origin fuzzing
git show FETCH_HEAD:findings/NAME >input
fuzz/run.sh TARGET 0 0   # builds it. The target is the first word of the name
fuzz/build/TARGET/fuzz input
```

## The last 40 records

| Time (UTC) | Run | Version | CPU | Fuzzer | Minutes | Inputs | Places | Corpus | Result |
|---|---|---|---|---|---:|---:|---:|---:|---|
| 2026-12-31 10:11 | [52904041694](https://github.com/ptweezy/zmash/actions/runs/52904041694/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | Neoverse-N2 | checksum | 10 | 5.5 million | 1,018 | 64 | passed |
| 2026-12-31 10:04 | [52904041694](https://github.com/ptweezy/zmash/actions/runs/52904041694/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | INTEL(R) XEON(R) PLATINUM 8573C | checksum | 10 | 6.1 million | 4,943 | 80 | passed |
| 2026-12-31 10:01 | [52904041694](https://github.com/ptweezy/zmash/actions/runs/52904041694/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | Neoverse-N2 | flushes | 71 | 2.4 million | 21,431 | 1,400 | passed |
| 2026-12-31 09:54 | [52904041694](https://github.com/ptweezy/zmash/actions/runs/52904041694/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | INTEL(R) XEON(R) PLATINUM 8573C | flushes | 71 | 1.3 million | 31,556 | 1,567 | passed |
| 2026-12-31 08:50 | [52904041694](https://github.com/ptweezy/zmash/actions/runs/52904041694/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | Neoverse-N2 | compress | 80 | 410,230 | 20,959 | 1,229 | passed |
| 2026-12-31 08:42 | [52904041694](https://github.com/ptweezy/zmash/actions/runs/52904041694/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | INTEL(R) XEON(R) PLATINUM 8573C | compress | 78 | 161,387 | 28,133 | 1,287 | passed |
| 2026-12-31 07:31 | [52904041694](https://github.com/ptweezy/zmash/actions/runs/52904041694/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | Neoverse-N2 | pieces | 70 | 3.1 million | 7,846 | 621 | passed |
| 2026-12-31 07:24 | [52904041694](https://github.com/ptweezy/zmash/actions/runs/52904041694/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | INTEL(R) XEON(R) PLATINUM 8573C | pieces | 70 | 1.5 million | 11,542 | 669 | passed |
| 2026-12-31 06:20 | [52904041694](https://github.com/ptweezy/zmash/actions/runs/52904041694/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | Neoverse-N2 | decompress | 81 | 4.3 million | 8,272 | 646 | passed |
| 2026-12-31 06:14 | [52904041694](https://github.com/ptweezy/zmash/actions/runs/52904041694/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | INTEL(R) XEON(R) PLATINUM 8573C | decompress | 81 | 2.7 million | 12,517 | 680 | passed |
| 2026-12-31 04:22 | [52859120301](https://github.com/ptweezy/zmash/actions/runs/52859120301/attempts/1) | [45ed3202](https://github.com/ptweezy/zmash/commit/45ed32027ee4d960d264cafda024b32e816040d4) | Neoverse-N2 | checksum | 10 | 5.0 million | 1,018 | 64 | passed |
| 2026-12-31 04:16 | [52859120301](https://github.com/ptweezy/zmash/actions/runs/52859120301/attempts/1) | [45ed3202](https://github.com/ptweezy/zmash/commit/45ed32027ee4d960d264cafda024b32e816040d4) | AMD EPYC 9V45 96-Core Processor | checksum | 10 | 5.8 million | 5,172 | 80 | passed |
| 2026-12-31 04:12 | [52859120301](https://github.com/ptweezy/zmash/actions/runs/52859120301/attempts/1) | [45ed3202](https://github.com/ptweezy/zmash/commit/45ed32027ee4d960d264cafda024b32e816040d4) | Neoverse-N2 | flushes | 71 | 2.5 million | 21,485 | 1,387 | passed |
| 2026-12-31 04:06 | [52859120301](https://github.com/ptweezy/zmash/actions/runs/52859120301/attempts/1) | [45ed3202](https://github.com/ptweezy/zmash/commit/45ed32027ee4d960d264cafda024b32e816040d4) | AMD EPYC 9V45 96-Core Processor | flushes | 71 | 2.1 million | 31,704 | 1,562 | passed |
| 2026-12-31 03:01 | [52859120301](https://github.com/ptweezy/zmash/actions/runs/52859120301/attempts/1) | [45ed3202](https://github.com/ptweezy/zmash/commit/45ed32027ee4d960d264cafda024b32e816040d4) | Neoverse-N2 | compress | 79 | 512,753 | 21,056 | 1,232 | passed |
| 2026-12-31 02:55 | [52859120301](https://github.com/ptweezy/zmash/actions/runs/52859120301/attempts/1) | [45ed3202](https://github.com/ptweezy/zmash/commit/45ed32027ee4d960d264cafda024b32e816040d4) | AMD EPYC 9V45 96-Core Processor | compress | 75 | 554,392 | 28,330 | 1,283 | passed |
| 2026-12-31 01:42 | [52859120301](https://github.com/ptweezy/zmash/actions/runs/52859120301/attempts/1) | [45ed3202](https://github.com/ptweezy/zmash/commit/45ed32027ee4d960d264cafda024b32e816040d4) | Neoverse-N2 | pieces | 70 | 3.1 million | 7,755 | 622 | passed |
| 2026-12-31 01:40 | [52859120301](https://github.com/ptweezy/zmash/actions/runs/52859120301/attempts/1) | [45ed3202](https://github.com/ptweezy/zmash/commit/45ed32027ee4d960d264cafda024b32e816040d4) | AMD EPYC 9V45 96-Core Processor | pieces | 70 | 2.5 million | 11,618 | 649 | passed |
| 2026-12-31 00:31 | [52859120301](https://github.com/ptweezy/zmash/actions/runs/52859120301/attempts/1) | [45ed3202](https://github.com/ptweezy/zmash/commit/45ed32027ee4d960d264cafda024b32e816040d4) | Neoverse-N2 | decompress | 81 | 3.9 million | 8,291 | 640 | passed |
| 2026-12-31 00:30 | [52859120301](https://github.com/ptweezy/zmash/actions/runs/52859120301/attempts/1) | [45ed3202](https://github.com/ptweezy/zmash/commit/45ed32027ee4d960d264cafda024b32e816040d4) | AMD EPYC 9V45 96-Core Processor | decompress | 81 | 3.9 million | 12,736 | 658 | passed |
| 2026-12-30 23:07 | [52806758416](https://github.com/ptweezy/zmash/actions/runs/52806758416/attempts/1) | [45ed3202](https://github.com/ptweezy/zmash/commit/45ed32027ee4d960d264cafda024b32e816040d4) | Neoverse-N2 | checksum | 10 | 4.4 million | 1,018 | 64 | passed |
| 2026-12-30 23:01 | [52806758416](https://github.com/ptweezy/zmash/actions/runs/52806758416/attempts/1) | [45ed3202](https://github.com/ptweezy/zmash/commit/45ed32027ee4d960d264cafda024b32e816040d4) | AMD EPYC 9V45 96-Core Processor | checksum | 10 | 11.2 million | 5,172 | 80 | passed |
| 2026-12-30 22:57 | [52806758416](https://github.com/ptweezy/zmash/actions/runs/52806758416/attempts/1) | [45ed3202](https://github.com/ptweezy/zmash/commit/45ed32027ee4d960d264cafda024b32e816040d4) | Neoverse-N2 | flushes | 72 | 3.3 million | 21,483 | 1,379 | passed |
| 2026-12-30 22:51 | [52806758416](https://github.com/ptweezy/zmash/actions/runs/52806758416/attempts/1) | [45ed3202](https://github.com/ptweezy/zmash/commit/45ed32027ee4d960d264cafda024b32e816040d4) | AMD EPYC 9V45 96-Core Processor | flushes | 71 | 2.4 million | 31,694 | 1,540 | passed |
| 2026-12-30 21:45 | [52806758416](https://github.com/ptweezy/zmash/actions/runs/52806758416/attempts/1) | [45ed3202](https://github.com/ptweezy/zmash/commit/45ed32027ee4d960d264cafda024b32e816040d4) | Neoverse-N2 | compress | 79 | 417,546 | 21,000 | 1,224 | passed |
| 2026-12-30 21:40 | [52806758416](https://github.com/ptweezy/zmash/actions/runs/52806758416/attempts/1) | [45ed3202](https://github.com/ptweezy/zmash/commit/45ed32027ee4d960d264cafda024b32e816040d4) | AMD EPYC 9V45 96-Core Processor | compress | 75 | 506,044 | 28,315 | 1,264 | passed |
| 2026-12-30 20:26 | [52806758416](https://github.com/ptweezy/zmash/actions/runs/52806758416/attempts/1) | [45ed3202](https://github.com/ptweezy/zmash/commit/45ed32027ee4d960d264cafda024b32e816040d4) | Neoverse-N2 | pieces | 70 | 3.1 million | 7,844 | 622 | passed |
| 2026-12-30 20:25 | [52806758416](https://github.com/ptweezy/zmash/actions/runs/52806758416/attempts/1) | [45ed3202](https://github.com/ptweezy/zmash/commit/45ed32027ee4d960d264cafda024b32e816040d4) | AMD EPYC 9V45 96-Core Processor | pieces | 70 | 2.4 million | 11,933 | 651 | passed |
| 2026-12-30 19:16 | [52806758416](https://github.com/ptweezy/zmash/actions/runs/52806758416/attempts/1) | [45ed3202](https://github.com/ptweezy/zmash/commit/45ed32027ee4d960d264cafda024b32e816040d4) | Neoverse-N2 | decompress | 81 | 3.4 million | 8,159 | 642 | passed |
| 2026-12-30 19:15 | [52806758416](https://github.com/ptweezy/zmash/actions/runs/52806758416/attempts/1) | [45ed3202](https://github.com/ptweezy/zmash/commit/45ed32027ee4d960d264cafda024b32e816040d4) | AMD EPYC 9V45 96-Core Processor | decompress | 81 | 3.6 million | 12,715 | 662 | passed |
| 2026-12-30 17:48 | [52750999798](https://github.com/ptweezy/zmash/actions/runs/52750999798/attempts/1) | [45ed3202](https://github.com/ptweezy/zmash/commit/45ed32027ee4d960d264cafda024b32e816040d4) | Neoverse-N2 | checksum | 10 | 5.6 million | 1,018 | 64 | passed |
| 2026-12-30 17:44 | [52750999798](https://github.com/ptweezy/zmash/actions/runs/52750999798/attempts/1) | [45ed3202](https://github.com/ptweezy/zmash/commit/45ed32027ee4d960d264cafda024b32e816040d4) | AMD EPYC 9V74 80-Core Processor | checksum | 10 | 5.6 million | 5,659 | 80 | passed |
| 2026-12-30 17:38 | [52750999798](https://github.com/ptweezy/zmash/actions/runs/52750999798/attempts/1) | [45ed3202](https://github.com/ptweezy/zmash/commit/45ed32027ee4d960d264cafda024b32e816040d4) | Neoverse-N2 | flushes | 71 | 2.9 million | 21,455 | 1,381 | passed |
| 2026-12-30 17:34 | [52750999798](https://github.com/ptweezy/zmash/actions/runs/52750999798/attempts/1) | [45ed3202](https://github.com/ptweezy/zmash/commit/45ed32027ee4d960d264cafda024b32e816040d4) | AMD EPYC 9V74 80-Core Processor | flushes | 71 | 1.4 million | 31,564 | 1,529 | passed |
| 2026-12-30 16:27 | [52750999798](https://github.com/ptweezy/zmash/actions/runs/52750999798/attempts/1) | [45ed3202](https://github.com/ptweezy/zmash/commit/45ed32027ee4d960d264cafda024b32e816040d4) | Neoverse-N2 | compress | 79 | 460,168 | 21,116 | 1,219 | passed |
| 2026-12-30 16:23 | [52750999798](https://github.com/ptweezy/zmash/actions/runs/52750999798/attempts/1) | [45ed3202](https://github.com/ptweezy/zmash/commit/45ed32027ee4d960d264cafda024b32e816040d4) | AMD EPYC 9V74 80-Core Processor | compress | 75 | 293,485 | 28,128 | 1,242 | passed |
| 2026-12-30 15:08 | [52750999798](https://github.com/ptweezy/zmash/actions/runs/52750999798/attempts/1) | [45ed3202](https://github.com/ptweezy/zmash/commit/45ed32027ee4d960d264cafda024b32e816040d4) | Neoverse-N2 | pieces | 70 | 3.2 million | 7,886 | 620 | passed |
| 2026-12-30 15:08 | [52750999798](https://github.com/ptweezy/zmash/actions/runs/52750999798/attempts/1) | [45ed3202](https://github.com/ptweezy/zmash/commit/45ed32027ee4d960d264cafda024b32e816040d4) | AMD EPYC 9V74 80-Core Processor | pieces | 70 | 1.8 million | 11,573 | 672 | passed |
| 2026-12-30 13:58 | [52750999798](https://github.com/ptweezy/zmash/actions/runs/52750999798/attempts/1) | [45ed3202](https://github.com/ptweezy/zmash/commit/45ed32027ee4d960d264cafda024b32e816040d4) | Neoverse-N2 | decompress | 81 | 3.5 million | 8,277 | 644 | passed |
| 2026-12-30 13:57 | [52750999798](https://github.com/ptweezy/zmash/actions/runs/52750999798/attempts/1) | [45ed3202](https://github.com/ptweezy/zmash/commit/45ed32027ee4d960d264cafda024b32e816040d4) | AMD EPYC 9V74 80-Core Processor | decompress | 81 | 3.3 million | 12,614 | 674 | passed |

## How to check this

- [`runs/`](runs) has a file for each run, with a line for each fuzzer: time, version, compiler, CPU, seed, inputs, and the checksums of the corpus at its start and end.
- The history of this branch shows every change, and each run has a public log. GitHub deletes the logs after a while, and the records stay.
- GitHub signs each file: `gh attestation verify runs/MONTH/FILE -R ptweezy/zmash` says which workflow and version it comes from.
- Each corpus is a file of its run for 90 days. `ci/fuzzing/relay.py digest FOLDER` has to give the checksum in the record, and `began` in one run is `corpus` in the one before, or `seeds`.
- A finding can be repeated exactly, but not a whole run: several processes exchange what they find, and their timing differs each time.
