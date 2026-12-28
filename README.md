# Fuzzing zmash, without an end

The fuzzers make inputs that nobody would think of, and check after each one that zmash neither crashes nor gives a wrong result: every way through the code against each other, and against other libraries. A run takes about five hours on two machines, an x86-64 and an ARM one, and starts the next one at its end. This page and everything on this branch is written by [the workflow](https://github.com/ptweezy/zmash/actions/workflows/fuzzing.yml), and not by hand.

**This says how much was tested and what was found. It doesn't prove that there are no mistakes.**

| | |
|---|---|
| Inputs that failed | 6, of which 0 still fail |
| Inputs tested | 182.4 million |
| CPU time | 247 hours, with all cores counted |
| Runs | 6, since 2026-12-27 |
| Versions tested | 5, the newest is [a1ed9446](https://github.com/ptweezy/zmash/commit/a1ed944641943270f2bd1eea1c4c73be7e3511f9) |
| Last record | 2026-12-28 23:57:21 UTC |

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
| 2026-12-28 23:57 | [52359861154](https://github.com/ptweezy/zmash/actions/runs/52359861154/attempts/1) | [a1ed9446](https://github.com/ptweezy/zmash/commit/a1ed944641943270f2bd1eea1c4c73be7e3511f9) | AMD EPYC 7763 64-Core Processor | checksum | 10 | 7.3 million | 1,019 | 66 | passed |
| 2026-12-28 23:51 | [52359861154](https://github.com/ptweezy/zmash/actions/runs/52359861154/attempts/1) | [a1ed9446](https://github.com/ptweezy/zmash/commit/a1ed944641943270f2bd1eea1c4c73be7e3511f9) | Neoverse-V3 | checksum | 10 | 6.4 million | 1,018 | 64 | passed |
| 2026-12-28 23:47 | [52359861154](https://github.com/ptweezy/zmash/actions/runs/52359861154/attempts/1) | [a1ed9446](https://github.com/ptweezy/zmash/commit/a1ed944641943270f2bd1eea1c4c73be7e3511f9) | AMD EPYC 7763 64-Core Processor | flushes | 71 | 1.5 million | 23,957 | 1,444 | passed |
| 2026-12-28 23:41 | [52359861154](https://github.com/ptweezy/zmash/actions/runs/52359861154/attempts/1) | [a1ed9446](https://github.com/ptweezy/zmash/commit/a1ed944641943270f2bd1eea1c4c73be7e3511f9) | Neoverse-V3 | flushes | 71 | 4.1 million | 21,399 | 1,332 | passed |
| 2026-12-28 22:35 | [52359861154](https://github.com/ptweezy/zmash/actions/runs/52359861154/attempts/1) | [a1ed9446](https://github.com/ptweezy/zmash/commit/a1ed944641943270f2bd1eea1c4c73be7e3511f9) | AMD EPYC 7763 64-Core Processor | compress | 77 | 166,167 | 22,031 | 1,186 | passed |
| 2026-12-28 22:30 | [52359861154](https://github.com/ptweezy/zmash/actions/runs/52359861154/attempts/1) | [a1ed9446](https://github.com/ptweezy/zmash/commit/a1ed944641943270f2bd1eea1c4c73be7e3511f9) | Neoverse-V3 | compress | 75 | 864,817 | 20,703 | 1,193 | passed |
| 2026-12-28 21:18 | [52359861154](https://github.com/ptweezy/zmash/actions/runs/52359861154/attempts/1) | [a1ed9446](https://github.com/ptweezy/zmash/commit/a1ed944641943270f2bd1eea1c4c73be7e3511f9) | AMD EPYC 7763 64-Core Processor | pieces | 71 | 1.4 million | 8,764 | 623 | passed |
| 2026-12-28 21:14 | [52359861154](https://github.com/ptweezy/zmash/actions/runs/52359861154/attempts/1) | [a1ed9446](https://github.com/ptweezy/zmash/commit/a1ed944641943270f2bd1eea1c4c73be7e3511f9) | Neoverse-V3 | pieces | 71 | 4.6 million | 7,847 | 622 | passed |
| 2026-12-28 20:07 | [52359861154](https://github.com/ptweezy/zmash/actions/runs/52359861154/attempts/1) | [a1ed9446](https://github.com/ptweezy/zmash/commit/a1ed944641943270f2bd1eea1c4c73be7e3511f9) | AMD EPYC 7763 64-Core Processor | decompress | 81 | 2.0 million | 8,749 | 640 | passed |
| 2026-12-28 20:03 | [52359861154](https://github.com/ptweezy/zmash/actions/runs/52359861154/attempts/1) | [a1ed9446](https://github.com/ptweezy/zmash/commit/a1ed944641943270f2bd1eea1c4c73be7e3511f9) | Neoverse-V3 | decompress | 80 | 5.0 million | 8,238 | 653 | passed |
| 2026-12-28 18:28 | [52302938438](https://github.com/ptweezy/zmash/actions/runs/52302938438/attempts/1) | [a1ed9446](https://github.com/ptweezy/zmash/commit/a1ed944641943270f2bd1eea1c4c73be7e3511f9) | Neoverse-N2 | checksum | 10 | 4.7 million | 1,018 | 64 | passed |
| 2026-12-28 18:26 | [52302938438](https://github.com/ptweezy/zmash/actions/runs/52302938438/attempts/1) | [a1ed9446](https://github.com/ptweezy/zmash/commit/a1ed944641943270f2bd1eea1c4c73be7e3511f9) | AMD EPYC 9V74 80-Core Processor | checksum | 10 | 7.4 million | 5,630 | 85 | passed |
| 2026-12-28 18:18 | [52302938438](https://github.com/ptweezy/zmash/actions/runs/52302938438/attempts/1) | [a1ed9446](https://github.com/ptweezy/zmash/commit/a1ed944641943270f2bd1eea1c4c73be7e3511f9) | Neoverse-N2 | flushes | 71 | 2.9 million | 21,341 | 1,339 | passed |
| 2026-12-28 18:16 | [52302938438](https://github.com/ptweezy/zmash/actions/runs/52302938438/attempts/1) | [a1ed9446](https://github.com/ptweezy/zmash/commit/a1ed944641943270f2bd1eea1c4c73be7e3511f9) | AMD EPYC 9V74 80-Core Processor | flushes | 71 | 1.6 million | 31,300 | 1,523 | passed |
| 2026-12-28 17:07 | [52302938438](https://github.com/ptweezy/zmash/actions/runs/52302938438/attempts/1) | [a1ed9446](https://github.com/ptweezy/zmash/commit/a1ed944641943270f2bd1eea1c4c73be7e3511f9) | Neoverse-N2 | compress | 77 | 578,779 | 20,797 | 1,175 | passed |
| 2026-12-28 17:05 | [52302938438](https://github.com/ptweezy/zmash/actions/runs/52302938438/attempts/1) | [a1ed9446](https://github.com/ptweezy/zmash/commit/a1ed944641943270f2bd1eea1c4c73be7e3511f9) | AMD EPYC 9V74 80-Core Processor | compress | 75 | 310,092 | 27,644 | 1,232 | passed |
| 2026-12-28 15:50 | [52302938438](https://github.com/ptweezy/zmash/actions/runs/52302938438/attempts/1) | [a1ed9446](https://github.com/ptweezy/zmash/commit/a1ed944641943270f2bd1eea1c4c73be7e3511f9) | Neoverse-N2 | pieces | 70 | 3.3 million | 7,993 | 623 | passed |
| 2026-12-28 15:50 | [52302938438](https://github.com/ptweezy/zmash/actions/runs/52302938438/attempts/1) | [a1ed9446](https://github.com/ptweezy/zmash/commit/a1ed944641943270f2bd1eea1c4c73be7e3511f9) | AMD EPYC 9V74 80-Core Processor | pieces | 70 | 2.0 million | 11,574 | 663 | passed |
| 2026-12-28 14:40 | [52302938438](https://github.com/ptweezy/zmash/actions/runs/52302938438/attempts/1) | [a1ed9446](https://github.com/ptweezy/zmash/commit/a1ed944641943270f2bd1eea1c4c73be7e3511f9) | Neoverse-N2 | decompress | 81 | 3.8 million | 8,231 | 655 | passed |
| 2026-12-28 14:39 | [52302938438](https://github.com/ptweezy/zmash/actions/runs/52302938438/attempts/1) | [a1ed9446](https://github.com/ptweezy/zmash/commit/a1ed944641943270f2bd1eea1c4c73be7e3511f9) | AMD EPYC 9V74 80-Core Processor | decompress | 81 | 2.9 million | 12,557 | 688 | passed |
| 2026-12-28 13:16 | [52252947094](https://github.com/ptweezy/zmash/actions/runs/52252947094/attempts/1) | [195a1ce9](https://github.com/ptweezy/zmash/commit/195a1ce9cea96d6dae644988295bc7ec125c92e0) | Neoverse-N2 | checksum | 10 | 5.6 million | 1,018 | 64 | passed |
| 2026-12-28 13:13 | [52252947094](https://github.com/ptweezy/zmash/actions/runs/52252947094/attempts/1) | [195a1ce9](https://github.com/ptweezy/zmash/commit/195a1ce9cea96d6dae644988295bc7ec125c92e0) | AMD EPYC 9V74 80-Core Processor | checksum | 10 | 5.5 million | 5,665 | 84 | passed |
| 2026-12-28 13:05 | [52252947094](https://github.com/ptweezy/zmash/actions/runs/52252947094/attempts/1) | [195a1ce9](https://github.com/ptweezy/zmash/commit/195a1ce9cea96d6dae644988295bc7ec125c92e0) | Neoverse-N2 | flushes | 71 | 3.4 million | 21,321 | 1,325 | passed |
| 2026-12-28 13:03 | [52252947094](https://github.com/ptweezy/zmash/actions/runs/52252947094/attempts/1) | [195a1ce9](https://github.com/ptweezy/zmash/commit/195a1ce9cea96d6dae644988295bc7ec125c92e0) | AMD EPYC 9V74 80-Core Processor | flushes | 71 | 2.0 million | 31,212 | 1,492 | passed |
| 2026-12-28 11:54 | [52252947094](https://github.com/ptweezy/zmash/actions/runs/52252947094/attempts/1) | [195a1ce9](https://github.com/ptweezy/zmash/commit/195a1ce9cea96d6dae644988295bc7ec125c92e0) | Neoverse-N2 | compress | 78 | 640,270 | 20,653 | 1,176 | passed |
| 2026-12-28 11:51 | [52252947094](https://github.com/ptweezy/zmash/actions/runs/52252947094/attempts/1) | [195a1ce9](https://github.com/ptweezy/zmash/commit/195a1ce9cea96d6dae644988295bc7ec125c92e0) | AMD EPYC 9V74 80-Core Processor | compress | 75 | 427,641 | 27,347 | 1,226 | passed |
| 2026-12-28 10:36 | [52252947094](https://github.com/ptweezy/zmash/actions/runs/52252947094/attempts/1) | [195a1ce9](https://github.com/ptweezy/zmash/commit/195a1ce9cea96d6dae644988295bc7ec125c92e0) | AMD EPYC 9V74 80-Core Processor | pieces | 70 | 2.5 million | 11,427 | 664 | passed |
| 2026-12-28 10:36 | [52252947094](https://github.com/ptweezy/zmash/actions/runs/52252947094/attempts/1) | [195a1ce9](https://github.com/ptweezy/zmash/commit/195a1ce9cea96d6dae644988295bc7ec125c92e0) | Neoverse-N2 | pieces | 70 | 3.2 million | 7,863 | 620 | passed |
| 2026-12-28 09:26 | [52252947094](https://github.com/ptweezy/zmash/actions/runs/52252947094/attempts/1) | [195a1ce9](https://github.com/ptweezy/zmash/commit/195a1ce9cea96d6dae644988295bc7ec125c92e0) | Neoverse-N2 | decompress | 81 | 4.0 million | 8,220 | 660 | passed |
| 2026-12-28 09:26 | [52252947094](https://github.com/ptweezy/zmash/actions/runs/52252947094/attempts/1) | [195a1ce9](https://github.com/ptweezy/zmash/commit/195a1ce9cea96d6dae644988295bc7ec125c92e0) | AMD EPYC 9V74 80-Core Processor | decompress | 81 | 3.0 million | 12,216 | 692 | passed |
| 2026-12-28 08:02 | [52212424489](https://github.com/ptweezy/zmash/actions/runs/52212424489/attempts/1) | [091ab8d1](https://github.com/ptweezy/zmash/commit/091ab8d14ceb609b9dd039a4a3746c79cb2fa355) | Neoverse-N2 | checksum | 10 | 5.6 million | 1,231 | 64 | passed |
| 2026-12-28 08:01 | [52212424489](https://github.com/ptweezy/zmash/actions/runs/52212424489/attempts/1) | [091ab8d1](https://github.com/ptweezy/zmash/commit/091ab8d14ceb609b9dd039a4a3746c79cb2fa355) | INTEL(R) XEON(R) PLATINUM 8573C | checksum | 10 | 1.6 million | 5,941 | 85 | passed |
| 2026-12-28 07:51 | [52212424489](https://github.com/ptweezy/zmash/actions/runs/52212424489/attempts/1) | [091ab8d1](https://github.com/ptweezy/zmash/commit/091ab8d14ceb609b9dd039a4a3746c79cb2fa355) | Neoverse-N2 | flushes | 71 | 2.7 million | 21,356 | 1,326 | passed |
| 2026-12-28 07:50 | [52212424489](https://github.com/ptweezy/zmash/actions/runs/52212424489/attempts/1) | [091ab8d1](https://github.com/ptweezy/zmash/commit/091ab8d14ceb609b9dd039a4a3746c79cb2fa355) | INTEL(R) XEON(R) PLATINUM 8573C | flushes | 71 | 1.9 million | 31,132 | 1,468 | passed |
| 2026-12-28 06:40 | [52212424489](https://github.com/ptweezy/zmash/actions/runs/52212424489/attempts/1) | [091ab8d1](https://github.com/ptweezy/zmash/commit/091ab8d14ceb609b9dd039a4a3746c79cb2fa355) | Neoverse-N2 | compress | 76 | 553,623 | 20,661 | 1,174 | passed |
| 2026-12-28 06:39 | [52212424489](https://github.com/ptweezy/zmash/actions/runs/52212424489/attempts/1) | [091ab8d1](https://github.com/ptweezy/zmash/commit/091ab8d14ceb609b9dd039a4a3746c79cb2fa355) | INTEL(R) XEON(R) PLATINUM 8573C | compress | 75 | 336,597 | 27,374 | 1,195 | passed |
| 2026-12-28 05:24 | [52212424489](https://github.com/ptweezy/zmash/actions/runs/52212424489/attempts/1) | [091ab8d1](https://github.com/ptweezy/zmash/commit/091ab8d14ceb609b9dd039a4a3746c79cb2fa355) | INTEL(R) XEON(R) PLATINUM 8573C | pieces | 70 | 1.5 million | 11,757 | 640 | passed |
| 2026-12-28 05:24 | [52212424489](https://github.com/ptweezy/zmash/actions/runs/52212424489/attempts/1) | [091ab8d1](https://github.com/ptweezy/zmash/commit/091ab8d14ceb609b9dd039a4a3746c79cb2fa355) | Neoverse-N2 | pieces | 70 | 3.3 million | 7,811 | 625 | passed |
| 2026-12-28 04:14 | [52212424489](https://github.com/ptweezy/zmash/actions/runs/52212424489/attempts/1) | [091ab8d1](https://github.com/ptweezy/zmash/commit/091ab8d14ceb609b9dd039a4a3746c79cb2fa355) | INTEL(R) XEON(R) PLATINUM 8573C | decompress | 81 | 2.9 million | 12,547 | 691 | passed |
| 2026-12-28 04:13 | [52212424489](https://github.com/ptweezy/zmash/actions/runs/52212424489/attempts/1) | [091ab8d1](https://github.com/ptweezy/zmash/commit/091ab8d14ceb609b9dd039a4a3746c79cb2fa355) | Neoverse-N2 | decompress | 81 | 3.3 million | 8,335 | 665 | passed |

## How to check this

- [`runs/`](runs) has a file for each run, with a line for each fuzzer: time, version, compiler, CPU, seed, inputs, and the checksums of the corpus at its start and end.
- The history of this branch shows every change, and each run has a public log. GitHub deletes the logs after a while, and the records stay.
- GitHub signs each file: `gh attestation verify runs/MONTH/FILE -R ptweezy/zmash` says which workflow and version it comes from.
- Each corpus is a file of its run for 90 days. `ci/fuzzing/relay.py digest FOLDER` has to give the checksum in the record, and `began` in one run is `corpus` in the one before, or `seeds`.
- A finding can be repeated exactly, but not a whole run: several processes exchange what they find, and their timing differs each time.
