# Fuzzing zmash, without an end

The fuzzers make inputs that nobody would think of, and check after each one that zmash neither crashes nor gives a wrong result: every way through the code against each other, and against other libraries. A run takes about five hours on two machines, an x86-64 and an ARM one, and starts the next one at its end. This page and everything on this branch is written by [the workflow](https://github.com/ptweezy/zmash/actions/workflows/fuzzing.yml), and not by hand.

**This says how much was tested and what was found. It doesn't prove that there are no mistakes.**

| | |
|---|---|
| Inputs that failed | 6, of which 0 still fail |
| Inputs tested | 653.8 million |
| CPU time | 907 hours, with all cores counted |
| Runs | 22, since 2026-12-27 |
| Versions tested | 9, the newest is [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) |
| Last record | 2027-01-01 12:30:22 UTC |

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
| 2027-01-01 12:30 | [53104590233](https://github.com/ptweezy/zmash/actions/runs/53104590233/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | Neoverse-N2 | checksum | 10 | 4.0 million | 1,019 | 65 | passed |
| 2027-01-01 12:21 | [53104590233](https://github.com/ptweezy/zmash/actions/runs/53104590233/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | AMD EPYC 9V45 96-Core Processor | checksum | 10 | 13.1 million | 6,037 | 82 | passed |
| 2027-01-01 12:20 | [53104590233](https://github.com/ptweezy/zmash/actions/runs/53104590233/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | Neoverse-N2 | flushes | 71 | 2.8 million | 21,459 | 1,413 | passed |
| 2027-01-01 12:11 | [53104590233](https://github.com/ptweezy/zmash/actions/runs/53104590233/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | AMD EPYC 9V45 96-Core Processor | flushes | 71 | 2.1 million | 31,677 | 1,580 | passed |
| 2027-01-01 11:09 | [53104590233](https://github.com/ptweezy/zmash/actions/runs/53104590233/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | Neoverse-N2 | compress | 79 | 518,579 | 21,184 | 1,251 | passed |
| 2027-01-01 11:00 | [53104590233](https://github.com/ptweezy/zmash/actions/runs/53104590233/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | AMD EPYC 9V45 96-Core Processor | compress | 74 | 534,168 | 28,372 | 1,264 | passed |
| 2027-01-01 09:50 | [53104590233](https://github.com/ptweezy/zmash/actions/runs/53104590233/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | Neoverse-N2 | pieces | 70 | 3.3 million | 7,885 | 622 | passed |
| 2027-01-01 09:46 | [53104590233](https://github.com/ptweezy/zmash/actions/runs/53104590233/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | AMD EPYC 9V45 96-Core Processor | pieces | 70 | 2.6 million | 11,897 | 648 | passed |
| 2027-01-01 08:40 | [53104590233](https://github.com/ptweezy/zmash/actions/runs/53104590233/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | Neoverse-N2 | decompress | 81 | 3.9 million | 8,156 | 643 | passed |
| 2027-01-01 08:36 | [53104590233](https://github.com/ptweezy/zmash/actions/runs/53104590233/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | AMD EPYC 9V45 96-Core Processor | decompress | 81 | 4.9 million | 12,667 | 669 | passed |
| 2027-01-01 07:04 | [53071640698](https://github.com/ptweezy/zmash/actions/runs/53071640698/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | AMD EPYC 7763 64-Core Processor | checksum | 10 | 7.2 million | 1,019 | 69 | passed |
| 2027-01-01 07:03 | [53071640698](https://github.com/ptweezy/zmash/actions/runs/53071640698/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | Neoverse-N2 | checksum | 10 | 5.3 million | 1,019 | 65 | passed |
| 2027-01-01 06:54 | [53071640698](https://github.com/ptweezy/zmash/actions/runs/53071640698/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | AMD EPYC 7763 64-Core Processor | flushes | 71 | 1.3 million | 24,097 | 1,518 | passed |
| 2027-01-01 06:53 | [53071640698](https://github.com/ptweezy/zmash/actions/runs/53071640698/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | Neoverse-N2 | flushes | 71 | 2.7 million | 21,445 | 1,418 | passed |
| 2027-01-01 05:42 | [53071640698](https://github.com/ptweezy/zmash/actions/runs/53071640698/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | AMD EPYC 7763 64-Core Processor | compress | 78 | 143,904 | 22,354 | 1,241 | passed |
| 2027-01-01 05:42 | [53071640698](https://github.com/ptweezy/zmash/actions/runs/53071640698/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | Neoverse-N2 | compress | 79 | 448,567 | 21,154 | 1,254 | passed |
| 2027-01-01 04:24 | [53071640698](https://github.com/ptweezy/zmash/actions/runs/53071640698/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | AMD EPYC 7763 64-Core Processor | pieces | 70 | 1.4 million | 8,771 | 621 | passed |
| 2027-01-01 04:23 | [53071640698](https://github.com/ptweezy/zmash/actions/runs/53071640698/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | Neoverse-N2 | pieces | 70 | 3.2 million | 7,963 | 621 | passed |
| 2027-01-01 03:13 | [53071640698](https://github.com/ptweezy/zmash/actions/runs/53071640698/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | AMD EPYC 7763 64-Core Processor | decompress | 81 | 2.0 million | 8,794 | 641 | passed |
| 2027-01-01 03:13 | [53071640698](https://github.com/ptweezy/zmash/actions/runs/53071640698/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | Neoverse-N2 | decompress | 81 | 3.6 million | 8,231 | 638 | passed |
| 2027-01-01 01:49 | [53034636006](https://github.com/ptweezy/zmash/actions/runs/53034636006/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | Neoverse-V3 | checksum | 10 | 6.5 million | 1,019 | 65 | passed |
| 2027-01-01 01:47 | [53034636006](https://github.com/ptweezy/zmash/actions/runs/53034636006/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | Intel(R) Xeon(R) 6975P-C | checksum | 10 | 4.6 million | 5,172 | 80 | passed |
| 2027-01-01 01:38 | [53034636006](https://github.com/ptweezy/zmash/actions/runs/53034636006/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | Neoverse-V3 | flushes | 71 | 4.6 million | 21,372 | 1,402 | passed |
| 2027-01-01 01:37 | [53034636006](https://github.com/ptweezy/zmash/actions/runs/53034636006/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | Intel(R) Xeon(R) 6975P-C | flushes | 71 | 1.6 million | 31,857 | 1,597 | passed |
| 2027-01-01 00:27 | [53034636006](https://github.com/ptweezy/zmash/actions/runs/53034636006/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | Neoverse-V3 | compress | 77 | 638,754 | 21,196 | 1,247 | passed |
| 2027-01-01 00:26 | [53034636006](https://github.com/ptweezy/zmash/actions/runs/53034636006/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | Intel(R) Xeon(R) 6975P-C | compress | 76 | 326,363 | 28,550 | 1,286 | passed |
| 2026-12-31 23:11 | [53034636006](https://github.com/ptweezy/zmash/actions/runs/53034636006/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | Intel(R) Xeon(R) 6975P-C | pieces | 70 | 2.0 million | 11,782 | 645 | passed |
| 2026-12-31 23:11 | [53034636006](https://github.com/ptweezy/zmash/actions/runs/53034636006/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | Neoverse-V3 | pieces | 71 | 4.4 million | 7,832 | 620 | passed |
| 2026-12-31 22:00 | [53034636006](https://github.com/ptweezy/zmash/actions/runs/53034636006/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | Intel(R) Xeon(R) 6975P-C | decompress | 81 | 2.8 million | 12,151 | 648 | passed |
| 2026-12-31 22:00 | [53034636006](https://github.com/ptweezy/zmash/actions/runs/53034636006/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | Neoverse-V3 | decompress | 80 | 5.7 million | 8,216 | 638 | passed |
| 2026-12-31 20:37 | [52989999369](https://github.com/ptweezy/zmash/actions/runs/52989999369/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | Neoverse-N2 | checksum | 10 | 4.9 million | 1,019 | 65 | passed |
| 2026-12-31 20:34 | [52989999369](https://github.com/ptweezy/zmash/actions/runs/52989999369/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | INTEL(R) XEON(R) PLATINUM 8573C | checksum | 10 | 6.4 million | 5,172 | 80 | passed |
| 2026-12-31 20:26 | [52989999369](https://github.com/ptweezy/zmash/actions/runs/52989999369/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | Neoverse-N2 | flushes | 71 | 2.7 million | 21,454 | 1,397 | passed |
| 2026-12-31 20:24 | [52989999369](https://github.com/ptweezy/zmash/actions/runs/52989999369/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | INTEL(R) XEON(R) PLATINUM 8573C | flushes | 71 | 1.3 million | 31,752 | 1,590 | passed |
| 2026-12-31 19:16 | [52989999369](https://github.com/ptweezy/zmash/actions/runs/52989999369/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | Neoverse-N2 | compress | 79 | 456,341 | 21,120 | 1,240 | passed |
| 2026-12-31 19:13 | [52989999369](https://github.com/ptweezy/zmash/actions/runs/52989999369/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | INTEL(R) XEON(R) PLATINUM 8573C | compress | 76 | 222,603 | 28,402 | 1,275 | passed |
| 2026-12-31 17:57 | [52989999369](https://github.com/ptweezy/zmash/actions/runs/52989999369/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | Neoverse-N2 | pieces | 70 | 3.7 million | 7,773 | 621 | passed |
| 2026-12-31 17:57 | [52989999369](https://github.com/ptweezy/zmash/actions/runs/52989999369/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | INTEL(R) XEON(R) PLATINUM 8573C | pieces | 70 | 1.7 million | 11,217 | 643 | passed |
| 2026-12-31 16:47 | [52989999369](https://github.com/ptweezy/zmash/actions/runs/52989999369/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | Neoverse-N2 | decompress | 81 | 4.2 million | 8,162 | 639 | passed |
| 2026-12-31 16:46 | [52989999369](https://github.com/ptweezy/zmash/actions/runs/52989999369/attempts/1) | [d9d7f2db](https://github.com/ptweezy/zmash/commit/d9d7f2dbda0d36a934df67d9e6b144bd386f0d90) | INTEL(R) XEON(R) PLATINUM 8573C | decompress | 81 | 2.8 million | 12,483 | 638 | passed |

## How to check this

- [`runs/`](runs) has a file for each run, with a line for each fuzzer: time, version, compiler, CPU, seed, inputs, and the checksums of the corpus at its start and end.
- The history of this branch shows every change, and each run has a public log. GitHub deletes the logs after a while, and the records stay.
- GitHub signs each file: `gh attestation verify runs/MONTH/FILE -R ptweezy/zmash` says which workflow and version it comes from.
- Each corpus is a file of its run for 90 days. `ci/fuzzing/relay.py digest FOLDER` has to give the checksum in the record, and `began` in one run is `corpus` in the one before, or `seeds`.
- A finding can be repeated exactly, but not a whole run: several processes exchange what they find, and their timing differs each time.
