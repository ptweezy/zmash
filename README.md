# Fuzzing zmash, without an end

The fuzzers make inputs that nobody would think of, and check after each one that zmash neither crashes nor gives a wrong result: every way through the code against each other, and against other libraries. A run takes about five hours on two machines, an x86-64 and an ARM one, and starts the next one at its end. This page and everything on this branch is written by [the workflow](https://github.com/ptweezy/zmash/actions/workflows/fuzzing.yml), and not by hand.

**This says how much was tested and what was found. It doesn't prove that there are no mistakes.**

| | |
|---|---|
| Inputs that failed | 6, of which 0 still fail |
| Inputs tested | 344.4 million |
| CPU time | 494 hours, with all cores counted |
| Runs | 12, since 2026-12-27 |
| Versions tested | 8, the newest is [45ed3202](https://github.com/ptweezy/zmash/commit/45ed32027ee4d960d264cafda024b32e816040d4) |
| Last record | 2026-12-30 07:20:12 UTC |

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
| 2026-12-30 07:20 | [52659891411](https://github.com/ptweezy/zmash/actions/runs/52659891411/attempts/1) | [45ed3202](https://github.com/ptweezy/zmash/commit/45ed32027ee4d960d264cafda024b32e816040d4) | AMD EPYC 7763 64-Core Processor | checksum | 10 | 5.4 million | 1,019 | 69 | passed |
| 2026-12-30 07:19 | [52659891411](https://github.com/ptweezy/zmash/actions/runs/52659891411/attempts/1) | [45ed3202](https://github.com/ptweezy/zmash/commit/45ed32027ee4d960d264cafda024b32e816040d4) | Neoverse-N2 | checksum | 10 | 5.5 million | 1,018 | 64 | passed |
| 2026-12-30 07:09 | [52659891411](https://github.com/ptweezy/zmash/actions/runs/52659891411/attempts/1) | [45ed3202](https://github.com/ptweezy/zmash/commit/45ed32027ee4d960d264cafda024b32e816040d4) | AMD EPYC 7763 64-Core Processor | flushes | 71 | 1.3 million | 24,003 | 1,494 | passed |
| 2026-12-30 07:09 | [52659891411](https://github.com/ptweezy/zmash/actions/runs/52659891411/attempts/1) | [45ed3202](https://github.com/ptweezy/zmash/commit/45ed32027ee4d960d264cafda024b32e816040d4) | Neoverse-N2 | flushes | 72 | 3.1 million | 21,463 | 1,377 | passed |
| 2026-12-30 05:58 | [52659891411](https://github.com/ptweezy/zmash/actions/runs/52659891411/attempts/1) | [45ed3202](https://github.com/ptweezy/zmash/commit/45ed32027ee4d960d264cafda024b32e816040d4) | AMD EPYC 7763 64-Core Processor | compress | 78 | 195,610 | 22,125 | 1,223 | passed |
| 2026-12-30 05:57 | [52659891411](https://github.com/ptweezy/zmash/actions/runs/52659891411/attempts/1) | [45ed3202](https://github.com/ptweezy/zmash/commit/45ed32027ee4d960d264cafda024b32e816040d4) | Neoverse-N2 | compress | 79 | 491,670 | 21,067 | 1,226 | passed |
| 2026-12-30 04:40 | [52659891411](https://github.com/ptweezy/zmash/actions/runs/52659891411/attempts/1) | [45ed3202](https://github.com/ptweezy/zmash/commit/45ed32027ee4d960d264cafda024b32e816040d4) | AMD EPYC 7763 64-Core Processor | pieces | 70 | 1.4 million | 8,772 | 625 | passed |
| 2026-12-30 04:39 | [52659891411](https://github.com/ptweezy/zmash/actions/runs/52659891411/attempts/1) | [45ed3202](https://github.com/ptweezy/zmash/commit/45ed32027ee4d960d264cafda024b32e816040d4) | Neoverse-N2 | pieces | 70 | 3.2 million | 7,541 | 615 | passed |
| 2026-12-30 03:30 | [52659891411](https://github.com/ptweezy/zmash/actions/runs/52659891411/attempts/1) | [45ed3202](https://github.com/ptweezy/zmash/commit/45ed32027ee4d960d264cafda024b32e816040d4) | AMD EPYC 7763 64-Core Processor | decompress | 81 | 2.2 million | 8,901 | 616 | passed |
| 2026-12-30 03:29 | [52659891411](https://github.com/ptweezy/zmash/actions/runs/52659891411/attempts/1) | [45ed3202](https://github.com/ptweezy/zmash/commit/45ed32027ee4d960d264cafda024b32e816040d4) | Neoverse-N2 | decompress | 81 | 3.9 million | 8,219 | 638 | passed |
| 2026-12-30 02:04 | [52611301017](https://github.com/ptweezy/zmash/actions/runs/52611301017/attempts/1) | [a564a7ab](https://github.com/ptweezy/zmash/commit/a564a7abdf006c3f8cafffcb773248f17bdd0a16) | Neoverse-N2 | checksum | 10 | 5.5 million | 1,018 | 64 | passed |
| 2026-12-30 02:02 | [52611301017](https://github.com/ptweezy/zmash/actions/runs/52611301017/attempts/1) | [a564a7ab](https://github.com/ptweezy/zmash/commit/a564a7abdf006c3f8cafffcb773248f17bdd0a16) | INTEL(R) XEON(R) PLATINUM 8573C | checksum | 10 | 7.0 million | 6,026 | 85 | passed |
| 2026-12-30 01:54 | [52611301017](https://github.com/ptweezy/zmash/actions/runs/52611301017/attempts/1) | [a564a7ab](https://github.com/ptweezy/zmash/commit/a564a7abdf006c3f8cafffcb773248f17bdd0a16) | Neoverse-N2 | flushes | 71 | 2.6 million | 21,414 | 1,365 | passed |
| 2026-12-30 01:51 | [52611301017](https://github.com/ptweezy/zmash/actions/runs/52611301017/attempts/1) | [a564a7ab](https://github.com/ptweezy/zmash/commit/a564a7abdf006c3f8cafffcb773248f17bdd0a16) | INTEL(R) XEON(R) PLATINUM 8573C | flushes | 71 | 1.6 million | 31,591 | 1,522 | passed |
| 2026-12-30 00:43 | [52611301017](https://github.com/ptweezy/zmash/actions/runs/52611301017/attempts/1) | [a564a7ab](https://github.com/ptweezy/zmash/commit/a564a7abdf006c3f8cafffcb773248f17bdd0a16) | Neoverse-N2 | compress | 78 | 507,131 | 20,945 | 1,214 | passed |
| 2026-12-30 00:41 | [52611301017](https://github.com/ptweezy/zmash/actions/runs/52611301017/attempts/1) | [a564a7ab](https://github.com/ptweezy/zmash/commit/a564a7abdf006c3f8cafffcb773248f17bdd0a16) | INTEL(R) XEON(R) PLATINUM 8573C | compress | 75 | 281,613 | 28,054 | 1,236 | passed |
| 2026-12-29 23:25 | [52611301017](https://github.com/ptweezy/zmash/actions/runs/52611301017/attempts/1) | [a564a7ab](https://github.com/ptweezy/zmash/commit/a564a7abdf006c3f8cafffcb773248f17bdd0a16) | INTEL(R) XEON(R) PLATINUM 8573C | pieces | 70 | 1.5 million | 11,735 | 644 | passed |
| 2026-12-29 23:25 | [52611301017](https://github.com/ptweezy/zmash/actions/runs/52611301017/attempts/1) | [a564a7ab](https://github.com/ptweezy/zmash/commit/a564a7abdf006c3f8cafffcb773248f17bdd0a16) | Neoverse-N2 | pieces | 70 | 3.2 million | 7,998 | 616 | passed |
| 2026-12-29 22:15 | [52611301017](https://github.com/ptweezy/zmash/actions/runs/52611301017/attempts/1) | [a564a7ab](https://github.com/ptweezy/zmash/commit/a564a7abdf006c3f8cafffcb773248f17bdd0a16) | INTEL(R) XEON(R) PLATINUM 8573C | decompress | 81 | 2.2 million | 12,661 | 651 | passed |
| 2026-12-29 22:15 | [52611301017](https://github.com/ptweezy/zmash/actions/runs/52611301017/attempts/1) | [a564a7ab](https://github.com/ptweezy/zmash/commit/a564a7abdf006c3f8cafffcb773248f17bdd0a16) | Neoverse-N2 | decompress | 81 | 3.7 million | 8,315 | 645 | passed |
| 2026-12-29 20:51 | [52554337288](https://github.com/ptweezy/zmash/actions/runs/52554337288/attempts/1) | [a19d67d6](https://github.com/ptweezy/zmash/commit/a19d67d6c46eb704e9df0577d06c8555aa87983b) | AMD EPYC 7763 64-Core Processor | checksum | 10 | 7.0 million | 1,019 | 68 | passed |
| 2026-12-29 20:50 | [52554337288](https://github.com/ptweezy/zmash/actions/runs/52554337288/attempts/1) | [a19d67d6](https://github.com/ptweezy/zmash/commit/a19d67d6c46eb704e9df0577d06c8555aa87983b) | Neoverse-N2 | checksum | 10 | 4.8 million | 1,018 | 64 | passed |
| 2026-12-29 20:40 | [52554337288](https://github.com/ptweezy/zmash/actions/runs/52554337288/attempts/1) | [a19d67d6](https://github.com/ptweezy/zmash/commit/a19d67d6c46eb704e9df0577d06c8555aa87983b) | AMD EPYC 7763 64-Core Processor | flushes | 71 | 1.3 million | 24,012 | 1,482 | passed |
| 2026-12-29 20:39 | [52554337288](https://github.com/ptweezy/zmash/actions/runs/52554337288/attempts/1) | [a19d67d6](https://github.com/ptweezy/zmash/commit/a19d67d6c46eb704e9df0577d06c8555aa87983b) | Neoverse-N2 | flushes | 71 | 2.9 million | 21,421 | 1,358 | passed |
| 2026-12-29 19:29 | [52554337288](https://github.com/ptweezy/zmash/actions/runs/52554337288/attempts/1) | [a19d67d6](https://github.com/ptweezy/zmash/commit/a19d67d6c46eb704e9df0577d06c8555aa87983b) | AMD EPYC 7763 64-Core Processor | compress | 77 | 200,243 | 22,147 | 1,206 | passed |
| 2026-12-29 19:28 | [52554337288](https://github.com/ptweezy/zmash/actions/runs/52554337288/attempts/1) | [a19d67d6](https://github.com/ptweezy/zmash/commit/a19d67d6c46eb704e9df0577d06c8555aa87983b) | Neoverse-N2 | compress | 77 | 665,853 | 20,881 | 1,187 | passed |
| 2026-12-29 18:12 | [52554337288](https://github.com/ptweezy/zmash/actions/runs/52554337288/attempts/1) | [a19d67d6](https://github.com/ptweezy/zmash/commit/a19d67d6c46eb704e9df0577d06c8555aa87983b) | AMD EPYC 7763 64-Core Processor | pieces | 71 | 1.3 million | 8,796 | 633 | passed |
| 2026-12-29 18:11 | [52554337288](https://github.com/ptweezy/zmash/actions/runs/52554337288/attempts/1) | [a19d67d6](https://github.com/ptweezy/zmash/commit/a19d67d6c46eb704e9df0577d06c8555aa87983b) | Neoverse-N2 | pieces | 70 | 3.2 million | 7,979 | 618 | passed |
| 2026-12-29 17:02 | [52554337288](https://github.com/ptweezy/zmash/actions/runs/52554337288/attempts/1) | [a19d67d6](https://github.com/ptweezy/zmash/commit/a19d67d6c46eb704e9df0577d06c8555aa87983b) | AMD EPYC 7763 64-Core Processor | decompress | 81 | 2.0 million | 8,846 | 615 | passed |
| 2026-12-29 17:01 | [52554337288](https://github.com/ptweezy/zmash/actions/runs/52554337288/attempts/1) | [a19d67d6](https://github.com/ptweezy/zmash/commit/a19d67d6c46eb704e9df0577d06c8555aa87983b) | Neoverse-N2 | decompress | 81 | 4.3 million | 8,256 | 648 | passed |
| 2026-12-29 15:37 | [52500438111](https://github.com/ptweezy/zmash/actions/runs/52500438111/attempts/1) | [a19d67d6](https://github.com/ptweezy/zmash/commit/a19d67d6c46eb704e9df0577d06c8555aa87983b) | Neoverse-N2 | checksum | 10 | 5.7 million | 1,018 | 64 | passed |
| 2026-12-29 15:35 | [52500438111](https://github.com/ptweezy/zmash/actions/runs/52500438111/attempts/1) | [a19d67d6](https://github.com/ptweezy/zmash/commit/a19d67d6c46eb704e9df0577d06c8555aa87983b) | INTEL(R) XEON(R) PLATINUM 8573C | checksum | 10 | 5.8 million | 5,861 | 82 | passed |
| 2026-12-29 15:26 | [52500438111](https://github.com/ptweezy/zmash/actions/runs/52500438111/attempts/1) | [a19d67d6](https://github.com/ptweezy/zmash/commit/a19d67d6c46eb704e9df0577d06c8555aa87983b) | Neoverse-N2 | flushes | 71 | 3.1 million | 21,388 | 1,372 | passed |
| 2026-12-29 15:25 | [52500438111](https://github.com/ptweezy/zmash/actions/runs/52500438111/attempts/1) | [a19d67d6](https://github.com/ptweezy/zmash/commit/a19d67d6c46eb704e9df0577d06c8555aa87983b) | INTEL(R) XEON(R) PLATINUM 8573C | flushes | 71 | 1.5 million | 31,236 | 1,515 | passed |
| 2026-12-29 14:15 | [52500438111](https://github.com/ptweezy/zmash/actions/runs/52500438111/attempts/1) | [a19d67d6](https://github.com/ptweezy/zmash/commit/a19d67d6c46eb704e9df0577d06c8555aa87983b) | Neoverse-N2 | compress | 78 | 600,216 | 20,921 | 1,194 | passed |
| 2026-12-29 14:14 | [52500438111](https://github.com/ptweezy/zmash/actions/runs/52500438111/attempts/1) | [a19d67d6](https://github.com/ptweezy/zmash/commit/a19d67d6c46eb704e9df0577d06c8555aa87983b) | INTEL(R) XEON(R) PLATINUM 8573C | compress | 76 | 244,352 | 27,742 | 1,216 | passed |
| 2026-12-29 12:58 | [52500438111](https://github.com/ptweezy/zmash/actions/runs/52500438111/attempts/1) | [a19d67d6](https://github.com/ptweezy/zmash/commit/a19d67d6c46eb704e9df0577d06c8555aa87983b) | INTEL(R) XEON(R) PLATINUM 8573C | pieces | 71 | 1.6 million | 11,478 | 653 | passed |
| 2026-12-29 12:58 | [52500438111](https://github.com/ptweezy/zmash/actions/runs/52500438111/attempts/1) | [a19d67d6](https://github.com/ptweezy/zmash/commit/a19d67d6c46eb704e9df0577d06c8555aa87983b) | Neoverse-N2 | pieces | 70 | 3.2 million | 7,827 | 616 | passed |
| 2026-12-29 11:48 | [52500438111](https://github.com/ptweezy/zmash/actions/runs/52500438111/attempts/1) | [a19d67d6](https://github.com/ptweezy/zmash/commit/a19d67d6c46eb704e9df0577d06c8555aa87983b) | INTEL(R) XEON(R) PLATINUM 8573C | decompress | 81 | 2.2 million | 12,466 | 679 | passed |
| 2026-12-29 11:48 | [52500438111](https://github.com/ptweezy/zmash/actions/runs/52500438111/attempts/1) | [a19d67d6](https://github.com/ptweezy/zmash/commit/a19d67d6c46eb704e9df0577d06c8555aa87983b) | Neoverse-N2 | decompress | 81 | 3.8 million | 8,242 | 645 | passed |

## How to check this

- [`runs/`](runs) has a file for each run, with a line for each fuzzer: time, version, compiler, CPU, seed, inputs, and the checksums of the corpus at its start and end.
- The history of this branch shows every change, and each run has a public log. GitHub deletes the logs after a while, and the records stay.
- GitHub signs each file: `gh attestation verify runs/MONTH/FILE -R ptweezy/zmash` says which workflow and version it comes from.
- Each corpus is a file of its run for 90 days. `ci/fuzzing/relay.py digest FOLDER` has to give the checksum in the record, and `began` in one run is `corpus` in the one before, or `seeds`.
- A finding can be repeated exactly, but not a whole run: several processes exchange what they find, and their timing differs each time.
