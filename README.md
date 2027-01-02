# Fuzzing zmash, without an end

The fuzzers make inputs that nobody would think of, and check after each one that zmash neither crashes nor gives a wrong result: every way through the code against each other, and against other libraries. A run takes about five hours on two machines, an x86-64 and an ARM one, and starts the next one at its end. This page and everything on this branch is written by [the workflow](https://github.com/ptweezy/zmash/actions/workflows/fuzzing.yml), and not by hand.

**This says how much was tested and what was found. It doesn't prove that there are no mistakes.**

| | |
|---|---|
| Inputs that failed | 6, of which 0 still fail |
| Inputs tested | 766.6 million |
| CPU time | 1,072 hours, with all cores counted |
| Runs | 26, since 2026-12-27 |
| Versions tested | 10, the newest is [6fd2db8e](https://github.com/ptweezy/zmash/commit/6fd2db8e6851b5a8c501b02d3b242f267f9e6960) |
| Last record | 2027-01-02 10:21:12 UTC |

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
| 2027-01-02 10:21 | [53252009441](https://github.com/ptweezy/zmash/actions/runs/53252009441/attempts/1) | [6fd2db8e](https://github.com/ptweezy/zmash/commit/6fd2db8e6851b5a8c501b02d3b242f267f9e6960) | Neoverse-N2 | checksum | 10 | 4.2 million | 1,022 | 65 | passed |
| 2027-01-02 10:18 | [53252009441](https://github.com/ptweezy/zmash/actions/runs/53252009441/attempts/1) | [6fd2db8e](https://github.com/ptweezy/zmash/commit/6fd2db8e6851b5a8c501b02d3b242f267f9e6960) | AMD EPYC 9V74 80-Core Processor | checksum | 10 | 4.9 million | 5,648 | 82 | passed |
| 2027-01-02 10:10 | [53252009441](https://github.com/ptweezy/zmash/actions/runs/53252009441/attempts/1) | [6fd2db8e](https://github.com/ptweezy/zmash/commit/6fd2db8e6851b5a8c501b02d3b242f267f9e6960) | Neoverse-N2 | flushes | 71 | 2.8 million | 20,865 | 1,406 | passed |
| 2027-01-02 10:07 | [53252009441](https://github.com/ptweezy/zmash/actions/runs/53252009441/attempts/1) | [6fd2db8e](https://github.com/ptweezy/zmash/commit/6fd2db8e6851b5a8c501b02d3b242f267f9e6960) | AMD EPYC 9V74 80-Core Processor | flushes | 71 | 1.7 million | 30,972 | 1,582 | passed |
| 2027-01-02 09:00 | [53252009441](https://github.com/ptweezy/zmash/actions/runs/53252009441/attempts/1) | [6fd2db8e](https://github.com/ptweezy/zmash/commit/6fd2db8e6851b5a8c501b02d3b242f267f9e6960) | Neoverse-N2 | compress | 79 | 353,192 | 20,674 | 1,215 | passed |
| 2027-01-02 08:56 | [53252009441](https://github.com/ptweezy/zmash/actions/runs/53252009441/attempts/1) | [6fd2db8e](https://github.com/ptweezy/zmash/commit/6fd2db8e6851b5a8c501b02d3b242f267f9e6960) | AMD EPYC 9V74 80-Core Processor | compress | 77 | 211,251 | 27,309 | 1,261 | passed |
| 2027-01-02 07:40 | [53252009441](https://github.com/ptweezy/zmash/actions/runs/53252009441/attempts/1) | [6fd2db8e](https://github.com/ptweezy/zmash/commit/6fd2db8e6851b5a8c501b02d3b242f267f9e6960) | Neoverse-N2 | pieces | 70 | 3.2 million | 7,645 | 592 | passed |
| 2027-01-02 07:40 | [53252009441](https://github.com/ptweezy/zmash/actions/runs/53252009441/attempts/1) | [6fd2db8e](https://github.com/ptweezy/zmash/commit/6fd2db8e6851b5a8c501b02d3b242f267f9e6960) | AMD EPYC 9V74 80-Core Processor | pieces | 70 | 2.1 million | 11,240 | 625 | passed |
| 2027-01-02 06:30 | [53252009441](https://github.com/ptweezy/zmash/actions/runs/53252009441/attempts/1) | [6fd2db8e](https://github.com/ptweezy/zmash/commit/6fd2db8e6851b5a8c501b02d3b242f267f9e6960) | Neoverse-N2 | decompress | 81 | 3.5 million | 7,979 | 635 | passed |
| 2027-01-02 06:29 | [53252009441](https://github.com/ptweezy/zmash/actions/runs/53252009441/attempts/1) | [6fd2db8e](https://github.com/ptweezy/zmash/commit/6fd2db8e6851b5a8c501b02d3b242f267f9e6960) | AMD EPYC 9V74 80-Core Processor | decompress | 81 | 2.8 million | 12,306 | 671 | passed |
| 2027-01-02 05:03 | [53215456826](https://github.com/ptweezy/zmash/actions/runs/53215456826/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | Neoverse-N2 | checksum | 10 | 5.2 million | 1,019 | 65 | passed |
| 2027-01-02 05:00 | [53215456826](https://github.com/ptweezy/zmash/actions/runs/53215456826/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | AMD EPYC 9V74 80-Core Processor | checksum | 10 | 7.9 million | 4,944 | 81 | passed |
| 2027-01-02 04:53 | [53215456826](https://github.com/ptweezy/zmash/actions/runs/53215456826/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | Neoverse-N2 | flushes | 71 | 2.8 million | 21,490 | 1,422 | passed |
| 2027-01-02 04:50 | [53215456826](https://github.com/ptweezy/zmash/actions/runs/53215456826/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | AMD EPYC 9V74 80-Core Processor | flushes | 71 | 1.9 million | 31,492 | 1,601 | passed |
| 2027-01-02 03:42 | [53215456826](https://github.com/ptweezy/zmash/actions/runs/53215456826/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | Neoverse-N2 | compress | 79 | 342,189 | 21,239 | 1,262 | passed |
| 2027-01-02 03:39 | [53215456826](https://github.com/ptweezy/zmash/actions/runs/53215456826/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | AMD EPYC 9V74 80-Core Processor | compress | 77 | 228,526 | 28,238 | 1,290 | passed |
| 2027-01-02 02:23 | [53215456826](https://github.com/ptweezy/zmash/actions/runs/53215456826/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | Neoverse-N2 | pieces | 70 | 3.5 million | 7,755 | 621 | passed |
| 2027-01-02 02:22 | [53215456826](https://github.com/ptweezy/zmash/actions/runs/53215456826/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | AMD EPYC 9V74 80-Core Processor | pieces | 70 | 2.0 million | 11,501 | 674 | passed |
| 2027-01-02 01:13 | [53215456826](https://github.com/ptweezy/zmash/actions/runs/53215456826/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | Neoverse-N2 | decompress | 81 | 4.7 million | 8,177 | 643 | passed |
| 2027-01-02 01:11 | [53215456826](https://github.com/ptweezy/zmash/actions/runs/53215456826/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | AMD EPYC 9V74 80-Core Processor | decompress | 81 | 3.0 million | 12,620 | 687 | passed |
| 2027-01-01 22:59 | [53175412784](https://github.com/ptweezy/zmash/actions/runs/53175412784/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | Neoverse-N2 | checksum | 10 | 5.6 million | 1,019 | 65 | passed |
| 2027-01-01 22:56 | [53175412784](https://github.com/ptweezy/zmash/actions/runs/53175412784/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | Intel(R) Xeon(R) 6975P-C | checksum | 10 | 8.7 million | 5,173 | 81 | passed |
| 2027-01-01 22:49 | [53175412784](https://github.com/ptweezy/zmash/actions/runs/53175412784/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | Neoverse-N2 | flushes | 71 | 2.2 million | 21,439 | 1,423 | passed |
| 2027-01-01 22:46 | [53175412784](https://github.com/ptweezy/zmash/actions/runs/53175412784/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | Intel(R) Xeon(R) 6975P-C | flushes | 71 | 1.8 million | 31,833 | 1,603 | passed |
| 2027-01-01 21:37 | [53175412784](https://github.com/ptweezy/zmash/actions/runs/53175412784/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | Neoverse-N2 | compress | 78 | 418,209 | 21,243 | 1,265 | passed |
| 2027-01-01 21:35 | [53175412784](https://github.com/ptweezy/zmash/actions/runs/53175412784/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | Intel(R) Xeon(R) 6975P-C | compress | 76 | 212,839 | 28,453 | 1,284 | passed |
| 2027-01-01 20:19 | [53175412784](https://github.com/ptweezy/zmash/actions/runs/53175412784/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | Intel(R) Xeon(R) 6975P-C | pieces | 70 | 2.0 million | 11,844 | 651 | passed |
| 2027-01-01 20:19 | [53175412784](https://github.com/ptweezy/zmash/actions/runs/53175412784/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | Neoverse-N2 | pieces | 70 | 3.1 million | 7,214 | 622 | passed |
| 2027-01-01 19:09 | [53175412784](https://github.com/ptweezy/zmash/actions/runs/53175412784/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | Neoverse-N2 | decompress | 81 | 4.2 million | 8,283 | 641 | passed |
| 2027-01-01 19:09 | [53175412784](https://github.com/ptweezy/zmash/actions/runs/53175412784/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | Intel(R) Xeon(R) 6975P-C | decompress | 81 | 2.2 million | 12,915 | 660 | passed |
| 2027-01-01 17:45 | [53138717109](https://github.com/ptweezy/zmash/actions/runs/53138717109/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | Neoverse-N2 | checksum | 10 | 4.3 million | 1,019 | 65 | passed |
| 2027-01-01 17:42 | [53138717109](https://github.com/ptweezy/zmash/actions/runs/53138717109/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | AMD EPYC 9V74 80-Core Processor | checksum | 10 | 4.0 million | 4,944 | 81 | passed |
| 2027-01-01 17:34 | [53138717109](https://github.com/ptweezy/zmash/actions/runs/53138717109/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | Neoverse-N2 | flushes | 71 | 2.4 million | 21,471 | 1,413 | passed |
| 2027-01-01 17:32 | [53138717109](https://github.com/ptweezy/zmash/actions/runs/53138717109/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | AMD EPYC 9V74 80-Core Processor | flushes | 71 | 1.9 million | 31,526 | 1,602 | passed |
| 2027-01-01 16:24 | [53138717109](https://github.com/ptweezy/zmash/actions/runs/53138717109/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | Neoverse-N2 | compress | 79 | 393,461 | 21,218 | 1,245 | passed |
| 2027-01-01 16:21 | [53138717109](https://github.com/ptweezy/zmash/actions/runs/53138717109/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | AMD EPYC 9V74 80-Core Processor | compress | 77 | 235,727 | 28,098 | 1,284 | passed |
| 2027-01-01 15:04 | [53138717109](https://github.com/ptweezy/zmash/actions/runs/53138717109/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | Neoverse-N2 | pieces | 70 | 3.3 million | 7,743 | 622 | passed |
| 2027-01-01 15:04 | [53138717109](https://github.com/ptweezy/zmash/actions/runs/53138717109/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | AMD EPYC 9V74 80-Core Processor | pieces | 70 | 2.0 million | 11,682 | 665 | passed |
| 2027-01-01 13:54 | [53138717109](https://github.com/ptweezy/zmash/actions/runs/53138717109/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | Neoverse-N2 | decompress | 81 | 3.7 million | 8,407 | 645 | passed |
| 2027-01-01 13:54 | [53138717109](https://github.com/ptweezy/zmash/actions/runs/53138717109/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | AMD EPYC 9V74 80-Core Processor | decompress | 81 | 2.8 million | 12,616 | 684 | passed |

## How to check this

- [`runs/`](runs) has a file for each run, with a line for each fuzzer: time, version, compiler, CPU, seed, inputs, and the checksums of the corpus at its start and end.
- The history of this branch shows every change, and each run has a public log. GitHub deletes the logs after a while, and the records stay.
- GitHub signs each file: `gh attestation verify runs/MONTH/FILE -R ptweezy/zmash` says which workflow and version it comes from.
- Each corpus is a file of its run for 90 days. `ci/fuzzing/relay.py digest FOLDER` has to give the checksum in the record, and `began` in one run is `corpus` in the one before, or `seeds`.
- A finding can be repeated exactly, but not a whole run: several processes exchange what they find, and their timing differs each time.
