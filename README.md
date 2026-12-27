# Fuzzing zmash, without an end

The fuzzers make inputs that nobody would think of, and check after each one that zmash neither crashes nor gives a wrong result: every way through the code against each other, and against other libraries. A run takes about five hours on two machines, an x86-64 and an ARM one, and starts the next one at its end. This page and everything on this branch is written by [the workflow](https://github.com/ptweezy/zmash/actions/workflows/fuzzing.yml), and not by hand.

**This says how much was tested and what was found. It doesn't prove that there are no mistakes.**

| | |
|---|---|
| Inputs that failed | 1, of which 1 still fail |
| Inputs tested | 37.9 million |
| CPU time | 41 hours, with all cores counted |
| Runs | 1, since 2026-12-27 |
| Versions tested | 1, the newest is [75649dc4](https://github.com/ptweezy/zmash/commit/75649dc4f859bcc7d6c9f06bde9f7970bcd7e0d1) |
| Last record | 2026-12-27 21:30:47 UTC |

## Places in the code that they reach

Blue is x86-64, and orange is ARM. A line that stays level says that new inputs hardly get anywhere new. It can fall when the code changes.

<img src="places.svg" alt="Places in the code that each fuzzer reaches, over the hours that it has run">

## Findings

Several inputs can fail for the same reason. At most three are kept for each fuzzer and run, the smallest ones.

| Input | Found | In | On | Now |
|---|---|---|---|---|
| [compress-3b51518742a3dac1](findings/compress-3b51518742a3dac1) | 2026-12-27, run [52137083596](https://github.com/ptweezy/zmash/actions/runs/52137083596/attempts/1) | [75649dc4](https://github.com/ptweezy/zmash/commit/75649dc4f859bcc7d6c9f06bde9f7970bcd7e0d1) | Intel(R) Xeon(R) 6975P-C | **fails** |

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
| 2026-12-27 21:30 | [52137083596](https://github.com/ptweezy/zmash/actions/runs/52137083596/attempts/1) | [75649dc4](https://github.com/ptweezy/zmash/commit/75649dc4f859bcc7d6c9f06bde9f7970bcd7e0d1) | Neoverse-V3 | checksum | 10 | 6.4 million | 1,023 | 64 | passed |
| 2026-12-27 21:30 | [52137083596](https://github.com/ptweezy/zmash/actions/runs/52137083596/attempts/1) | [75649dc4](https://github.com/ptweezy/zmash/commit/75649dc4f859bcc7d6c9f06bde9f7970bcd7e0d1) | Intel(R) Xeon(R) 6975P-C | checksum | 10 | 8.3 million | 5,132 | 113 | passed |
| 2026-12-27 21:20 | [52137083596](https://github.com/ptweezy/zmash/actions/runs/52137083596/attempts/1) | [75649dc4](https://github.com/ptweezy/zmash/commit/75649dc4f859bcc7d6c9f06bde9f7970bcd7e0d1) | Neoverse-V3 | flushes | 71 | 5.2 million | 14,618 | 1,328 | passed |
| 2026-12-27 21:20 | [52137083596](https://github.com/ptweezy/zmash/actions/runs/52137083596/attempts/1) | [75649dc4](https://github.com/ptweezy/zmash/commit/75649dc4f859bcc7d6c9f06bde9f7970bcd7e0d1) | Intel(R) Xeon(R) 6975P-C | flushes | 71 | 2.5 million | 21,484 | 1,533 | passed |
| 2026-12-27 20:10 | [52137083596](https://github.com/ptweezy/zmash/actions/runs/52137083596/attempts/1) | [75649dc4](https://github.com/ptweezy/zmash/commit/75649dc4f859bcc7d6c9f06bde9f7970bcd7e0d1) | Neoverse-V3 | compress | 74 | 1.0 million | 14,052 | 1,161 | passed |
| 2026-12-27 20:09 | [52137083596](https://github.com/ptweezy/zmash/actions/runs/52137083596/attempts/1) | [75649dc4](https://github.com/ptweezy/zmash/commit/75649dc4f859bcc7d6c9f06bde9f7970bcd7e0d1) | Intel(R) Xeon(R) 6975P-C | compress | 73 | 537,310 | 18,118 | 1,213 | passed |
| 2026-12-27 18:56 | [52137083596](https://github.com/ptweezy/zmash/actions/runs/52137083596/attempts/1) | [75649dc4](https://github.com/ptweezy/zmash/commit/75649dc4f859bcc7d6c9f06bde9f7970bcd7e0d1) | Intel(R) Xeon(R) 6975P-C | pieces | 70 | 2.0 million | 8,086 | 694 | passed |
| 2026-12-27 18:56 | [52137083596](https://github.com/ptweezy/zmash/actions/runs/52137083596/attempts/1) | [75649dc4](https://github.com/ptweezy/zmash/commit/75649dc4f859bcc7d6c9f06bde9f7970bcd7e0d1) | Neoverse-V3 | pieces | 71 | 4.6 million | 4,363 | 642 | passed |
| 2026-12-27 17:45 | [52137083596](https://github.com/ptweezy/zmash/actions/runs/52137083596/attempts/1) | [75649dc4](https://github.com/ptweezy/zmash/commit/75649dc4f859bcc7d6c9f06bde9f7970bcd7e0d1) | Intel(R) Xeon(R) 6975P-C | decompress | 81 | 3.2 million | 8,412 | 719 | passed |
| 2026-12-27 17:45 | [52137083596](https://github.com/ptweezy/zmash/actions/runs/52137083596/attempts/1) | [75649dc4](https://github.com/ptweezy/zmash/commit/75649dc4f859bcc7d6c9f06bde9f7970bcd7e0d1) | Neoverse-V3 | decompress | 81 | 4.0 million | 4,952 | 681 | passed |

## How to check this

- [`runs/`](runs) has a file for each run, with a line for each fuzzer: time, version, compiler, CPU, seed, inputs, and the checksums of the corpus at its start and end.
- The history of this branch shows every change, and each run has a public log. GitHub deletes the logs after a while, and the records stay.
- GitHub signs each file: `gh attestation verify runs/MONTH/FILE -R ptweezy/zmash` says which workflow and version it comes from.
- Each corpus is a file of its run for 90 days. `ci/fuzzing/relay.py digest FOLDER` has to give the checksum in the record, and `began` in one run is `corpus` in the one before, or `seeds`.
- A finding can be repeated exactly, but not a whole run: several processes exchange what they find, and their timing differs each time.
