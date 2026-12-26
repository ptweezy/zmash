# Results

How zmash does beside the fastest other libraries that compress and decompress DEFLATE, on every CPU at hand. [bench/cpus.py](bench/cpus.py) makes this page from the numbers in [bench/cpus](bench/cpus). [The design](docs/design.md) explains how the library works and [how the numbers are made](docs/design.md#how-the-numbers-are-made).

- [What to improve next](#what-to-improve-next)
- [All CPUs](#all-cpus)
- [Direct Comparisons at Every Level](#direct-comparisons-at-every-level)
- [Smallest output](#smallest-output)
- [Decompression](#decompression)
- [Memory](#memory)
- [How to renew this page](#how-to-renew-this-page)

## What to improve next

Everything that is below [its goal](docs/design.md#where-it-stands) on any CPU: losses first, and in each part, what is furthest from its goal. "Now" is how many times as fast zmash is as the best other library whose output is at least as small, or at most 0.1% larger. The rows "others are faster, with larger output" look from the other side: at a level of another library, and at the fastest level of zmash whose output is as small. Where only level 10 is that small, the number is tiny, because level 10 is made for size alone. A row goes away when its goal is reached on all CPUs.

<!-- cpus.py improve -->
### Losses: another library is faster

| | What | Where it is worst | Now | Goal | Best other library there | Below the goal on |
|---:|---|---|---:|---:|---|---|
| 1 | Compression, `xml` alone: others are faster, with larger output | Core i7-8700B | **0.054×** | a win | zlib-ng -9, ratio 27.80 | every CPU |
| 2 | Compression, 64 bytes: others are faster, with larger output | Cortex-A72 | **0.063×** | a win | libdeflate + PRs -1, ratio 1.18 | every CPU |
| 3 | Compression, `reymont` alone: others are faster, with larger output | EPYC 9V45 | **0.12×** | a win | libdeflate + PRs -11, ratio 3.94 | every CPU |
| 4 | Compression, `webster` alone: others are faster, with larger output | Core i7-8700B | **0.13×** | a win | libdeflate + PRs -12, ratio 3.51 | every CPU |
| 5 | Compression, `mozilla` alone: others are faster, with larger output | EPYC 9V45 | **0.15×** | a win | libdeflate + PRs -12, ratio 3.60 | every CPU |
| 6 | Compression, `nci` alone: others are faster, with larger output | EPYC 9V45 | **0.16×** | a win | libdeflate + PRs -11, ratio 11.63 | every CPU |
| 7 | Compression, `x-ray` alone: others are faster, with larger output | Cortex-A72 | **0.28×** | a win | libdeflate + PRs -10, ratio 1.41 | every CPU |
| 8 | Compression, `sao` alone: others are faster, with larger output | Cortex-A72 | **0.37×** | a win | libdeflate + PRs -10, ratio 1.37 | every CPU |
| 9 | Compression, `ooffice` alone: others are faster, with larger output | Cortex-A72 | **0.43×** | a win | libdeflate + PRs -10, ratio 1.95 | 12 of 14 CPUs |
| 10 | Compression, `osdb` alone: others are faster, with larger output | Cortex-A72 | **0.46×** | a win | libdeflate + PRs -10, ratio 2.77 | every CPU |
| 11 | Compression, `samba` alone: others are faster, with larger output | Cortex-A72 | **0.48×** | a win | libdeflate + PRs -10, ratio 8.31 | every CPU |
| 12 | Checksums, CRC-32, 1 to 64 bytes | Core i7-8700B | **0.94×** | 2× | libdeflate | 7 of 14 CPUs |
| 13 | Compression, `mr` alone: others are faster, with larger output | Cortex-A72 | **0.49×** | a win | libslz -1, ratio 1.33 | every CPU |
| 14 | Compression, 4 KB: others are faster, with larger output | Cortex-A72 | **0.52×** | a win | libdeflate + PRs -10, ratio 2.23 | every CPU |
| 15 | Compression, level 9, files of 1 MB | Cortex-A72 | **0.81×** | 1.5× | libdeflate + PRs -11 | 12 of 14 CPUs |
| 16 | Compression, 256 bytes: others are faster, with larger output | Neoverse V3 | **0.57×** | a win | ISA-L -0, ratio 1.04 | 12 of 14 CPUs |
| 17 | Compression, files of 1 MB: others are faster, with larger output | Cortex-A72 | **0.58×** | a win | libdeflate + PRs -10, ratio 2.93 | Cortex-A76, Neoverse N2, Neoverse V3 |
| 18 | Compression, `dickens` alone: others are faster, with larger output | Cortex-A72 | **0.61×** | a win | libdeflate + PRs -10, ratio 2.74 | Cortex-A76, Neoverse N2 |
| 19 | Decompression in pieces, Pieces of 1 KB | EPYC 7763 | **0.93×** | 1.5× | ISA-L | 9 of 14 CPUs |
| 20 | Checksums, CRC-32, 64 bytes | Core i7-8700B | **0.77×** | a win | libdeflate | only there |
| 21 | Checksums, CRC-32, 1 to 1024 bytes | Core i7-8700B | **0.95×** | 1.2× | ISA-L | Cortex-A72, Cortex-A76, Neoverse N2 |
| 22 | Checksums, CRC-32, 1 KB | Core i7-8700B | **0.84×** | a win | ISA-L | 6 of 14 CPUs |
| 23 | Checksums, Adler-32, 1 KB | Ryzen 7 9800X3D | **0.89×** | a win | zlib-ng | 5 of 14 CPUs |
| 24 | Checksums, Adler-32, 64 bytes | EPYC 9V45 | **0.90×** | a win | zlib-ng | Cortex-A76, Core i5-12400T |
| 25 | Checksums, CRC-32, 1 MB | Xeon 8573C | **0.96×** | a win | zlib-ng | 9 of 14 CPUs |
| 26 | Compression, 1 KB: others are faster, with larger output | Core i5-12400T | **0.97×** | a win | libdeflate + PRs -1, ratio 1.84 | only there |

### Ties: within 3% of the best other library

| | What | Where it is worst | Now | Goal | Best other library there | Below the goal on |
|---:|---|---|---:|---:|---|---|
| 27 | Decompression, 64 KB | Cortex-A72 | **1.00×** | 1.7× | libdeflate + PRs | 12 of 14 CPUs |
| 28 | Decompression, files of 1 MB | Cortex-A72 | **1.00×** | 1.7× | libdeflate + PRs | 13 of 14 CPUs |
| 29 | Decompression, 4 KB | Cortex-A72 | **0.99×** | 1.5× | libdeflate | every CPU |
| 30 | Checksums, Adler-32, 1 MB | EPYC 7763 | **1.00×** | a win | zlib-ng | Cortex-A72, Ryzen 7 9800X3D |

### Wins that are below the goal

<details><summary>9 of them</summary>

| | What | Where it is worst | Now | Goal | Best other library there | Below the goal on |
|---:|---|---|---:|---:|---|---|
| 31 | Compression, 64 bytes, level 1 | Ryzen 7 9800X3D | **2.10×** | 5× | libdeflate + PRs -1 | every CPU |
| 32 | Compression, 64 bytes, level 8 | EPYC 9V74 | **2.22×** | 5× | libdeflate + PRs -1 | every CPU |
| 33 | Checksums, Adler-32, 1 to 64 bytes | Ryzen 7 9800X3D | **1.19×** | 2× | libdeflate | Cortex-A72, Core i5-12400T, Neoverse N2 |
| 34 | Decompression in pieces, Pieces of 64 KB | Cortex-A72 | **1.04×** | 1.5× | dougallj's zlib | 6 of 14 CPUs |
| 35 | Decompression, 1 KB | Core i7-8700B | **1.15×** | 1.5× | libdeflate + PRs | every CPU |
| 36 | Decompression in pieces, Pieces of 4 KB | EPYC 7763 | **1.15×** | 1.5× | ISA-L | Cortex-A72, Core i7-8700B, EPYC 9V74 |
| 37 | Checksums, Adler-32, 1 to 1024 bytes | Core i5-12400T | **1.03×** | 1.2× | libdeflate | Cortex-A72 |
| 38 | Compression, 4 KB, level 1 | Cortex-A72 | **1.33×** | 1.5× | libdeflate + PRs -1 | only there |
| 39 | Decompression, 256 bytes | Core i7-8700B | **1.45×** | 1.5× | libdeflate + PRs | only there |

</details>
<!-- end -->

### Not in this test

- Files of very long matches: at level 1, other libraries can be faster (see [the design](docs/design.md#5-long-matches-one-finder-for-levels-1-to-8)). Levels 10 to 12 of libdeflate + PRs take a quarter to all of the time that level 9 needs.
- CPUs without AVX2 or NEON. On a Core i5-12400T with SSE2 alone, decompression has 95% of libdeflate's speed with 64 KB and more, and is faster from 4 KB down. Compression has a smaller lead there: with files of 1 MB, about 1.5× at levels 1 to 3, and 2× at levels 4 to 8. With 4 KB at level 1, libdeflate + PRs is 1.2 times as fast, with smaller output.

### Not about speed

| What | Now | Goal |
|---|---|---|
| Smallest output, files of 1 MB | in total, smaller than with any single setting of another library but ECT's slowest one, but not than the best of all their settings for [each file](#smallest-output) | smaller with every file |
| Memory in use | less than others with output of the same size at levels 4 to 8 in one go, more in most [other tests](#memory) | at most as much everywhere |
| Size of the library, x86-64 | 78 KB | not larger, with everything that is planned |
| Size of the library, macOS | 62 KB | less than libdeflate, which has 52 KB |

## All CPUs

<!-- cpus.py cpus -->
**x86-64**

<picture><source media="(prefers-color-scheme: dark)" srcset="docs/cpus-x86-dark.svg"><img alt="How many times as fast zmash is as the best other library, for each task and CPU, x86-64" src="docs/cpus-x86.svg"></picture>

**64-bit ARM**

<picture><source media="(prefers-color-scheme: dark)" srcset="docs/cpus-arm-dark.svg"><img alt="How many times as fast zmash is as the best other library, for each task and CPU, 64-bit ARM" src="docs/cpus-arm.svg"></picture>
<!-- end -->

<details><summary>The same as a table</summary>

<!-- cpus.py factors -->
| Times as fast as the best other library | Ryzen 7 9800X3D | EPYC 9V45 | EPYC 9V74 | EPYC 7763 | Core i5-12400T | Xeon 6975P-C | Xeon 8573C | Core i7-8700B |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| **Decompression** |  |  |  |  |  |  |  |  |
| Files of 1 MB | 1.62× | 1.66× | 1.41× | 1.21× | 1.74× | 1.61× | 1.61× | 1.40× |
| 64 KB | 1.72× | 1.75× | 1.41× | 1.15× | 1.65× | 1.67× | 1.67× | 1.33× |
| 4 KB | 1.29× | 1.30× | 1.09× | 1.00× | 1.20× | 1.25× | 1.25× | 1.01× |
| 1 KB | 1.28× | 1.27× | 1.22× | 1.24× | 1.22× | 1.32× | 1.29× | 1.15× |
| 256 bytes | 1.65× | 1.63× | 1.57× | 1.69× | 1.63× | 1.74× | 1.76× | 1.45× |
| 64 bytes | 1.82× | 1.87× | 1.88× | 2.05× | 1.97× | 1.91× | 1.93× | 1.53× |
| **Decompression in pieces** |  |  |  |  |  |  |  |  |
| Pieces of 64 KB | 1.86× | 1.93× | 1.48× | 1.29× | 1.81× | 1.84× | 1.83× | 1.43× |
| Pieces of 4 KB | 1.55× | 1.58× | 1.31× | 1.15× | 1.56× | 1.57× | 1.58× | 1.27× |
| Pieces of 1 KB | 1.10× | 1.11× | 0.99× | **0.93×** | 1.16× | 1.17× | 1.19× | 1.00× |
| **Compression, files of 1 MB** |  |  |  |  |  |  |  |  |
| Level 1 | 2.22× | 2.22× | 2.30× | 2.61× | 2.63× | 1.75× | 1.76× | 2.87× |
| Level 2 | 4.05× | 4.03× | 3.52× | 3.25× | 3.90× | 3.76× | 3.83× | 3.83× |
| Level 3 | 4.10× | 4.03× | 3.52× | 3.32× | 4.02× | 3.92× | 4.03× | 4.10× |
| Level 4 | 4.81× | 4.86× | 4.46× | 4.09× | 4.58× | 4.69× | 4.78× | 5.15× |
| Level 5 | 13.2× | 13.0× | 12.4× | 11.1× | 13.5× | 13.2× | 13.3× | 18.2× |
| Level 6 | 11.9× | 11.7× | 11.1× | 9.81× | 12.0× | 11.7× | 11.7× | 15.5× |
| Level 7 | 9.64× | 9.47× | 8.87× | 7.72× | 9.69× | 9.39× | 9.52× | 12.5× |
| Level 8 | 7.58× | 7.51× | 7.02× | 6.08× | 7.56× | 7.46× | 7.57× | 9.55× |
| Level 9 | 1.55× | 1.48× | 1.32× | 1.33× | 1.50× | 1.42× | 1.37× | 1.42× |
| Level 10 | smallest | smallest | smallest | smallest | smallest | smallest | smallest | smallest |
| **Compression, small inputs** |  |  |  |  |  |  |  |  |
| 4 KB, level 1 | 1.89× | 1.58× | 1.57× | 1.63× | 1.71× | 1.73× | 1.69× | 1.56× |
| 1 KB, level 1 | 2.72× | 2.68× | 2.60× | 2.59× | 2.66× | 2.65× | 2.73× | 2.66× |
| 256 bytes, level 1 | 2.81× | 2.79× | 2.78× | 2.66× | 2.77× | 2.70× | 2.76× | 2.74× |
| 64 bytes, level 1 | 2.10× | 2.14× | 2.21× | 2.31× | 2.42× | 2.22× | 2.35× | 2.33× |
| 4 KB, level 8 | 4.31× | 4.13× | 3.95× | 3.76× | 4.64× | 4.51× | 4.43× | 4.79× |
| 1 KB, level 8 | 902.4× | 861.7× | 809.0× | 912.1× | 921.8× | 934.0× | 959.5× | 905.1× |
| 256 bytes, level 8 | 975.3× | 966.3× | 896.6× | 1047.9× | 1006.1× | 996.0× | 1038.9× | 1150.7× |
| 64 bytes, level 8 | 2.24× | 2.27× | 2.22× | 2.31× | 2.51× | 2.25× | 2.39× | 2.28× |
| 4 KB, level 9 | 51.8× | 53.6× | 47.7× | 61.1× | 55.0× | 55.1× | 55.7× | 43.0× |
| 1 KB, level 9 | 92.6× | 95.4× | 88.0× | 98.8× | 93.3× | 92.7× | 95.0× | 83.2× |
| 256 bytes, level 9 | 112.5× | 111.0× | 108.2× | 121.5× | 112.3× | 108.6× | 112.1× | 116.5× |
| 64 bytes, level 9 | 287.9× | 254.1× | 236.6× | 280.9× | 346.5× | 313.9× | 322.8× | 309.8× |
| 4 KB, level 10 | 3.95× | 3.84× | 3.70× | 4.93× | 4.42× | 4.47× | 4.59× | 3.36× |
| 1 KB, level 10 | smallest | smallest | smallest | smallest | smallest | smallest | smallest | smallest |
| 256 bytes, level 10 | smallest | smallest | smallest | smallest | smallest | smallest | smallest | smallest |
| 64 bytes, level 10 | 14.9× | 13.8× | 12.1× | 14.4× | 19.3× | 18.0× | 18.1× | 16.8× |
| **Checksums** |  |  |  |  |  |  |  |  |
| CRC-32, 1 MB | 1.00× | 1.00× | 1.00× | 1.00× | 1.00× | 1.00× | **0.96×** | 1.00× |
| CRC-32, 1 KB | 1.03× | 1.01× | 1.05× | 0.99× | 1.02× | 1.04× | 1.05× | **0.84×** |
| CRC-32, 64 bytes | 1.21× | 1.24× | 1.19× | 1.05× | 1.11× | 1.41× | 1.35× | **0.77×** |
| CRC-32, 1 to 1024 bytes | 1.35× | 1.39× | 1.29× | 1.21× | 1.24× | 1.31× | 1.31× | **0.95×** |
| CRC-32, 1 to 64 bytes | 2.79× | 3.31× | 2.59× | 1.27× | 1.22× | 3.46× | 3.20× | **0.94×** |
| Adler-32, 1 MB | 1.02× | 1.18× | 1.17× | 1.00× | 1.22× | 1.29× | 1.34× | 1.13× |
| Adler-32, 1 KB | **0.89×** | 1.09× | 1.10× | 0.99× | 0.98× | 1.14× | 1.12× | 1.05× |
| Adler-32, 64 bytes | 1.05× | **0.90×** | 1.07× | 1.06× | 1.02× | 1.17× | 1.28× | 1.07× |
| Adler-32, 1 to 1024 bytes | 1.40× | 1.55× | 2.12× | 1.27× | 1.03× | 1.42× | 2.50× | 1.42× |
| Adler-32, 1 to 64 bytes | 1.19× | 3.10× | 3.84× | 2.16× | 1.88× | 2.82× | 3.71× | 2.18× |

| Times as fast as the best other library | Apple M4 | Apple M1 | Neoverse V3 | Neoverse N2 | Cortex-A76 | Cortex-A72 |
|---|---:|---:|---:|---:|---:|---:|
| **Decompression** |  |  |  |  |  |  |
| Files of 1 MB | 1.48× | 1.47× | 1.26× | 1.10× | 1.01× | 1.00× |
| 64 KB | 1.69× | 1.69× | 1.16× | 1.07× | 1.04× | 1.00× |
| 4 KB | 1.34× | 1.26× | 1.11× | 1.09× | 1.07× | 0.99× |
| 1 KB | 1.36× | 1.31× | 1.35× | 1.31× | 1.28× | 1.21× |
| 256 bytes | 1.95× | 1.79× | 1.75× | 1.69× | 1.70× | 1.59× |
| 64 bytes | 2.24× | 2.17× | 2.09× | 2.10× | 2.09× | 1.89× |
| **Decompression in pieces** |  |  |  |  |  |  |
| Pieces of 64 KB | 2.41× | 2.28× | 1.60× | 1.29× | 1.35× | 1.04× |
| Pieces of 4 KB | 2.45× | 2.28× | 1.60× | 1.52× | 1.61× | 1.20× |
| Pieces of 1 KB | 1.70× | 1.60× | 1.62× | 1.55× | 1.65× | 1.22× |
| **Compression, files of 1 MB** |  |  |  |  |  |  |
| Level 1 | 3.66× | 3.42× | 2.30× | 2.17× | 2.24× | 1.54× |
| Level 2 | 4.00× | 3.71× | 2.64× | 2.82× | 2.77× | 2.15× |
| Level 3 | 4.18× | 3.94× | 2.62× | 2.82× | 2.81× | 2.19× |
| Level 4 | 4.64× | 4.45× | 3.02× | 2.85× | 2.87× | 2.22× |
| Level 5 | 11.0× | 11.0× | 8.14× | 7.69× | 8.27× | 6.81× |
| Level 6 | 9.57× | 9.65× | 7.17× | 6.62× | 7.15× | 5.70× |
| Level 7 | 7.63× | 7.67× | 5.77× | 5.14× | 5.59× | 4.19× |
| Level 8 | 6.05× | 6.08× | 4.64× | 3.96× | 4.40× | 2.96× |
| Level 9 | 1.56× | 1.44× | 1.32× | 1.19× | 1.07× | **0.81×** |
| Level 10 | smallest | smallest | smallest | smallest | smallest | smallest |
| **Compression, small inputs** |  |  |  |  |  |  |
| 4 KB, level 1 | 2.27× | 2.17× | 1.56× | 1.56× | 1.57× | 1.33× |
| 1 KB, level 1 | 3.06× | 2.95× | 2.20× | 2.25× | 2.42× | 2.06× |
| 256 bytes, level 1 | 2.93× | 2.94× | 2.21× | 2.21× | 2.39× | 2.14× |
| 64 bytes, level 1 | 2.69× | 2.61× | 2.43× | 2.45× | 2.63× | 2.65× |
| 4 KB, level 8 | 3.92× | 4.19× | 3.03× | 3.04× | 3.44× | 2.71× |
| 1 KB, level 8 | 1115.3× | 887.4× | 900.3× | 764.4× | 795.6× | 764.4× |
| 256 bytes, level 8 | 1259.0× | 1043.0× | 1084.3× | 868.5× | 961.1× | 1018.2× |
| 64 bytes, level 8 | 2.73× | 2.62× | 2.57× | 2.47× | 2.63× | 2.65× |
| 4 KB, level 9 | 68.2× | 60.5× | 50.7× | 44.5× | 47.1× | 33.7× |
| 1 KB, level 9 | 111.8× | 97.8× | 88.7× | 75.7× | 80.9× | 66.2× |
| 256 bytes, level 9 | 137.5× | 120.4× | 111.5× | 91.3× | 99.5× | 90.8× |
| 64 bytes, level 9 | 343.8× | 310.3× | 235.8× | 225.9× | 293.2× | 340.5× |
| 4 KB, level 10 | 4.96× | 4.71× | 4.84× | 4.07× | 4.32× | 4.30× |
| 1 KB, level 10 | smallest | smallest | smallest | smallest | smallest | smallest |
| 256 bytes, level 10 | smallest | smallest | smallest | smallest | smallest | smallest |
| 64 bytes, level 10 | 19.5× | 18.8× | 17.6× | 16.3× | 20.0× | 29.2× |
| **Checksums** |  |  |  |  |  |  |
| CRC-32, 1 MB | 1.06× | 0.99× | 1.26× | 1.44× | 1.47× | 1.07× |
| CRC-32, 1 KB | 1.06× | **0.92×** | 1.30× | 1.21× | 1.06× | 1.15× |
| CRC-32, 64 bytes | 1.14× | 1.16× | 1.31× | 1.07× | 1.07× | 1.09× |
| CRC-32, 1 to 1024 bytes | 1.67× | 1.59× | 1.27× | 1.17× | 1.09× | 1.07× |
| CRC-32, 1 to 64 bytes | 2.66× | 2.50× | 1.62× | 1.59× | 1.39× | 1.23× |
| Adler-32, 1 MB | 1.38× | 1.39× | 1.35× | 1.26× | 1.27× | 1.00× |
| Adler-32, 1 KB | 1.13× | 1.03× | 1.24× | 1.03× | 0.98× | **0.96×** |
| Adler-32, 64 bytes | 1.40× | 1.40× | 1.23× | 1.08× | **0.92×** | 1.13× |
| Adler-32, 1 to 1024 bytes | 1.53× | 1.50× | 1.43× | 1.40× | 1.39× | 1.14× |
| Adler-32, 1 to 64 bytes | 2.42× | 2.39× | 2.18× | 1.90× | 2.02× | 1.48× |
<!-- end -->

</details>

**Bold** in the table is a loss. Less than 3% in either direction is a tie, because that much can come from where the code happens to lie in memory. "Smallest" means that no other library in this test makes output that is as small, so there is nothing to compare the speed with.

A win at a level doesn't mean that nothing is faster: with small inputs, and on some CPUs with files of 1 MB, some other libraries are faster with larger output. The first part of the list above has those cases, too.

## Direct Comparisons at Every Level

<!-- cpus.py average -->
The average of all 14 CPUs, in which each one counts the same (geometric mean):

<picture><source media="(prefers-color-scheme: dark)" srcset="docs/average-dark.svg"><img alt="Average of all CPUs: speed and ratio of every level, and speed of decompression for each size, of zmash and other libraries" src="docs/average.svg"></picture>
<!-- end -->

Compression on each of them:

<!-- cpus.py levels -->
<picture><source media="(prefers-color-scheme: dark)" srcset="docs/levels-dark.svg"><img alt="Speed and ratio of every level of zmash and other libraries, with a chart for each CPU" src="docs/levels.svg"></picture>

<picture><source media="(prefers-color-scheme: dark)" srcset="docs/levels-more-dark.svg"><img alt="Speed and ratio of every level of zmash and other libraries, with a chart for each CPU" src="docs/levels-more.svg"></picture>
<!-- end -->

Files of 1 MB, sorted by the size of the output:

<!-- cpus.py level table -->
| MB/s | Ratio | Ryzen 7 9800X3D | EPYC 9V45 | EPYC 9V74 | EPYC 7763 | Core i5-12400T | Xeon 6975P-C | Xeon 8573C | Core i7-8700B | Apple M4 | Apple M1 | Neoverse V3 | Neoverse N2 | Cortex-A76 | Cortex-A72 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| libslz, level 1 | 1.892 | 925 | 741 | 554 | 528 | 709 | 645 | 500 | 406 | 936 | 673 | 684 | 641 | 363 | 172 |
| ISA-L, level 0 | 2.153 | 891 | 727 | 526 | 466 | 643 | 602 | 472 | 402 | 542 | 381 | 453 | 418 | 230 | 108 |
| zlib-ng, level 1 | 2.429 | 403 | 323 | 252 | 240 | 290 | 271 | 210 | 179 | 401 | 299 | 326 | 292 | 174 | 84 |
| ISA-L, level 1 | 2.450 | 888 | 723 | 531 | 473 | 663 | 652 | 510 | 363 | 392 | 292 | 256 | 244 | 131 | 76 |
| libdeflate + PRs, level 1 | 2.490 | 914 | 747 | 542 | 502 | 689 | 647 | 490 | 394 | 855 | 620 | 619 | 550 | 295 | 124 |
| ISA-L, level 2 | 2.503 | 847 | 690 | 503 | 458 | 631 | 614 | 479 | 346 | 350 | 264 | 253 | 241 | 129 | 71 |
| **zmash, level 1** | 2.510 | **1,209** | **973** | **663** | **544** | **851** | **802** | **627** | **426** | **1,232** | **862** | **640** | **548** | **312** | **108** |
| ISA-L, level 3 | 2.537 | 544 | 439 | 288 | 208 | 324 | 459 | 357 | 128 | 242 | 170 | 173 | 146 | 79 | 38 |
| zlib-ng, level 2 | 2.583 | 256 | 210 | 152 | 143 | 195 | 181 | 140 | 110 | 273 | 193 | 209 | 188 | 111 | 51 |
| libdeflate, level 1 | 2.585 | 328 | 275 | 219 | 209 | 253 | 244 | 189 | 148 | 337 | 252 | 279 | 252 | 139 | 70 |
| **zmash, level 2** | 2.624 | **1,046** | **841** | **574** | **476** | **736** | **692** | **541** | **379** | **1,047** | **736** | **551** | **478** | **272** | **94** |
| zlib-ng, level 3 | 2.643 | 232 | 191 | 149 | 137 | 176 | 165 | 129 | 92 | 237 | 176 | 175 | 155 | 90 | 44 |
| libdeflate + PRs, level 2 | 2.677 | 259 | 209 | 163 | 147 | 189 | 184 | 141 | 99 | 262 | 199 | 209 | 170 | 98 | 42 |
| libdeflate + PRs, level 3 | 2.707 | 231 | 185 | 143 | 130 | 171 | 163 | 125 | 93 | 235 | 178 | 184 | 151 | 88 | 38 |
| libdeflate + PRs, level 4 | 2.728 | 215 | 171 | 129 | 118 | 160 | 153 | 118 | 83 | 223 | 166 | 169 | 140 | 83 | 36 |
| zlib-ng, level 6 | 2.734 | 132 | 109 | 81 | 78 | 100 | 93 | 73 | 57 | 162 | 118 | 109 | 102 | 61 | 26 |
| **zmash, level 3** | 2.743 | **801** | **650** | **431** | **363** | **557** | **525** | **412** | **286** | **819** | **573** | **411** | **357** | **203** | **71** |
| zlib, level 6 | 2.780 | 44 | 37 | 26 | 25 | 33 | 31 | 24 | 21 | 51 | 36 | 36 | 34 | 20 | 9.0 |
| libdeflate + PRs, level 5 | 2.782 | 195 | 161 | 123 | 109 | 139 | 134 | 102 | 70 | 196 | 145 | 157 | 126 | 72 | 32 |
| zlib, level 9 | 2.803 | 21 | 17 | 12 | 12 | 15 | 14 | 11 | 9.4 | 26 | 18 | 17 | 16 | 9.2 | 4.3 |
| zlib-ng, level 9 | 2.810 | 59 | 49 | 37 | 36 | 47 | 43 | 33 | 29 | 79 | 57 | 51 | 49 | 30 | 13 |
| libdeflate + PRs, level 6 | 2.813 | 172 | 141 | 108 | 97 | 121 | 116 | 89 | 62 | 171 | 128 | 136 | 111 | 63 | 29 |
| libdeflate + PRs, level 7 | 2.827 | 140 | 116 | 89 | 80 | 102 | 98 | 74 | 48 | 136 | 103 | 108 | 91 | 53 | 25 |
| libdeflate + PRs, level 8 | 2.843 | 100 | 80 | 60 | 54 | 70 | 66 | 50 | 32 | 92 | 68 | 72 | 64 | 36 | 18 |
| libdeflate + PRs, level 9 | 2.844 | 86 | 69 | 51 | 46 | 61 | 56 | 43 | 28 | 78 | 58 | 60 | 55 | 31 | 16 |
| **zmash, level 4** | 2.845 | **479** | **389** | **268** | **221** | **322** | **309** | **240** | **166** | **426** | **304** | **216** | **182** | **104** | **41** |
| **zmash, level 5** | 2.858 | **413** | **335** | **229** | **184** | **276** | **263** | **207** | **137** | **363** | **259** | **185** | **151** | **87** | **33** |
| **zmash, level 6** | 2.875 | **372** | **303** | **205** | **164** | **245** | **232** | **181** | **117** | **316** | **227** | **163** | **130** | **75** | **28** |
| **zmash, level 7** | 2.883 | **302** | **245** | **164** | **129** | **198** | **186** | **148** | **94** | **252** | **180** | **131** | **101** | **59** | **20** |
| **zmash, level 8** | 2.890 | **237** | **194** | **130** | **101** | **155** | **148** | **118** | **72** | **199** | **143** | **105** | **78** | **46** | **14** |
| libdeflate + PRs, level 10 | 2.928 | 31 | 26 | 19 | 17 | 20 | 20 | 16 | 7.5 | 33 | 24 | 23 | 20 | 10 | 4.9 |
| libdeflate + PRs, level 11 | 2.934 | 24 | 20 | 14 | 13 | 16 | 15 | 12 | 6.7 | 25 | 17 | 17 | 14 | 7.7 | 3.5 |
| libdeflate + PRs, level 12 | 2.934 | 19 | 16 | 11 | 10 | 13 | 12 | 9.5 | 4.9 | 20 | 14 | 13 | 11 | 6.0 | 2.8 |
| **zmash, level 9** | 2.936 | **37** | **29** | **18** | **17** | **23** | **21** | **16** | **9.4** | **39** | **25** | **22** | **17** | **8.3** | **2.8** |
| Zopfli, level 15 | 2.940 | 0.51 | 0.45 | 0.33 | 0.26 | 0.36 | 0.33 | 0.25 | 0.21 | 0.54 | 0.38 | 0.41 | 0.33 | 0.17 | 0.08 |
| ECT, level 9 | 2.943 | 0.92 | 0.78 | 0.62 | 0.33 | 0.61 | 0.58 | 0.44 | 0.41 | 0.77 | 0.55 | 0.76 | 0.60 | 0.28 | 0.15 |
| **zmash, level 10** | 2.947 | **3.0** | **2.3** | **1.8** | **1.6** | **2.1** | **2.0** | **1.5** | **0.92** | **3.4** | **2.4** | **2.3** | **1.8** | **1.0** | **0.47** |
<!-- end -->

### One file at a time

The numbers above add up the times of 12 files, so files that take long count most, and those are the ones that hardly get smaller. Here, each of the 12 files counts alone. The best settings of the other libraries are those that no other of their settings beats in both speed and size. Beside each of them stands the fastest level of zmash whose output is as small, or at most 0.1% larger. The first tables have the lowest number for each file, that is the setting where zmash looks worst. Where only level 10 is as small, it is tiny.

<!-- cpus.py files -->
| The worst case of each file | Ryzen 7 9800X3D | EPYC 9V45 | EPYC 9V74 | EPYC 7763 | Core i5-12400T | Xeon 6975P-C | Xeon 8573C | Core i7-8700B |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| `dickens` | 1.27× | 1.30× | 1.13× | 1.06× | 1.16× | 1.14× | 1.12× | 1.38× |
| `mozilla` | **0.16×** | **0.15×** | **0.16×** | **0.16×** | **0.18×** | **0.17×** | **0.16×** | **0.16×** |
| `mr` | **0.70×** | **0.67×** | **0.67×** | **0.66×** | **0.78×** | **0.76×** | **0.73×** | **0.68×** |
| `nci` | **0.17×** | **0.16×** | **0.19×** | **0.19×** | **0.20×** | **0.19×** | **0.18×** | **0.25×** |
| `ooffice` | 0.98× | **0.95×** | **0.85×** | **0.80×** | **0.92×** | **0.88×** | **0.86×** | **0.69×** |
| `osdb` | **0.95×** | **0.89×** | **0.82×** | **0.81×** | **0.92×** | **0.87×** | **0.83×** | **0.67×** |
| `reymont` | **0.13×** | **0.12×** | **0.13×** | **0.13×** | **0.14×** | **0.14×** | **0.14×** | **0.13×** |
| `samba` | **0.81×** | **0.78×** | **0.71×** | **0.75×** | **0.79×** | **0.76×** | **0.70×** | **0.75×** |
| `sao` | **0.86×** | **0.86×** | **0.72×** | **0.68×** | **0.80×** | **0.77×** | **0.77×** | **0.68×** |
| `webster` | **0.14×** | **0.13×** | **0.14×** | **0.14×** | **0.15×** | **0.15×** | **0.14×** | **0.13×** |
| `x-ray` | **0.65×** | **0.65×** | **0.55×** | **0.51×** | **0.58×** | **0.57×** | **0.56×** | **0.39×** |
| `xml` | **0.13×** | **0.13×** | **0.11×** | **0.12×** | **0.12×** | **0.11×** | **0.12×** | **0.054×** |

| The worst case of each file | Apple M4 | Apple M1 | Neoverse V3 | Neoverse N2 | Cortex-A76 | Cortex-A72 |
|---|---:|---:|---:|---:|---:|---:|
| `dickens` | 1.30× | 1.15× | 1.07× | **0.89×** | **0.74×** | **0.61×** |
| `mozilla` | **0.18×** | **0.18×** | **0.18×** | **0.17×** | **0.18×** | **0.18×** |
| `mr` | **0.63×** | **0.62×** | **0.63×** | **0.60×** | **0.62×** | **0.49×** |
| `nci` | **0.21×** | **0.21×** | **0.20×** | **0.19×** | **0.22×** | **0.19×** |
| `ooffice` | 0.97× | **0.86×** | **0.79×** | **0.69×** | **0.58×** | **0.43×** |
| `osdb` | **0.94×** | **0.86×** | **0.72×** | **0.68×** | **0.61×** | **0.46×** |
| `reymont` | **0.16×** | **0.15×** | **0.15×** | **0.13×** | **0.14×** | **0.16×** |
| `samba` | **0.89×** | **0.79×** | **0.65×** | **0.62×** | **0.61×** | **0.48×** |
| `sao` | **0.84×** | **0.75×** | **0.66×** | **0.59×** | **0.51×** | **0.37×** |
| `webster` | **0.17×** | **0.16×** | **0.16×** | **0.14×** | **0.15×** | **0.16×** |
| `x-ray` | **0.62×** | **0.58×** | **0.47×** | **0.42×** | **0.38×** | **0.28×** |
| `xml` | **0.16×** | **0.13×** | **0.12×** | **0.098×** | **0.089×** | **0.065×** |

<details><summary>All 81 settings that are faster somewhere, and zmash's level in brackets</summary>

| File | Faster setting | Ratio | Ryzen 7 9800X3D | EPYC 9V45 | EPYC 9V74 | EPYC 7763 | Core i5-12400T | Xeon 6975P-C | Xeon 8573C | Core i7-8700B | Apple M4 | Apple M1 | Neoverse V3 | Neoverse N2 | Cortex-A76 | Cortex-A72 |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `dickens` | libdeflate + PRs -11 | 2.75 |  |  |  |  |  |  |  |  |  |  |  |  | 0.90× (9) | 0.78× (9) |
| `dickens` | libdeflate + PRs -10 | 2.74 |  |  |  |  |  |  |  |  |  |  |  | 0.89× (9) | 0.74× (9) | 0.61× (9) |
| `dickens` | libdeflate + PRs -1 | 2.29 |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.93× (1) |
| `mozilla` | libdeflate + PRs -12 | 3.60 | 0.16× (10) | 0.15× (10) | 0.16× (10) | 0.16× (10) | 0.18× (10) | 0.17× (10) | 0.16× (10) | 0.16× (10) | 0.18× (10) | 0.18× (10) | 0.18× (10) | 0.17× (10) | 0.18× (10) | 0.18× (10) |
| `mozilla` | libdeflate + PRs -11 | 3.60 |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.91× (9) |
| `mozilla` | libdeflate + PRs -10 | 3.59 |  |  |  |  |  |  |  |  |  |  |  | 0.99× (9) | 0.88× (9) | 0.63× (9) |
| `mozilla` | libdeflate + PRs -6 | 3.46 |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.86× (6) |
| `mozilla` | libdeflate + PRs -4 | 3.38 |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.92× (4) |
| `mozilla` | libdeflate + PRs -1 | 3.04 |  |  |  | 0.93× (2) |  |  |  | 0.85× (2) |  |  | 0.84× (2) | 0.82× (2) | 0.86× (2) | 0.68× (2) |
| `mozilla` | ISA-L -0 | 2.64 |  |  |  |  |  |  |  | 0.94× (1) |  |  |  |  |  |  |
| `mozilla` | libslz -1 | 2.39 |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.66× (1) |
| `mr` | libdeflate + PRs -11 | 2.80 |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.97× (9) |
| `mr` | libdeflate + PRs -10 | 2.78 | 0.70× (9) | 0.67× (9) | 0.67× (9) | 0.72× (9) | 0.79× (9) | 0.76× (9) | 0.73× (9) |  | 0.63× (9) | 0.62× (9) | 0.63× (9) | 0.65× (9) | 0.63× (9) | 0.50× (9) |
| `mr` | zlib-ng -3 | 2.64 |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.87× (4) |
| `mr` | libdeflate + PRs -1 | 2.55 |  |  |  | 0.99× (2) |  |  |  | 0.95× (2) |  |  | 0.92× (2) | 0.88× (2) | 0.94× (2) | 0.81× (2) |
| `mr` | libslz -1 | 1.30 | 0.81× (1) | 0.84× (1) | 0.80× (1) | 0.66× (1) | 0.78× (1) | 0.84× (1) | 0.82× (1) | 0.68× (1) | 0.87× (1) | 0.88× (1) | 0.63× (1) | 0.60× (1) | 0.62× (1) | 0.49× (1) |
| `nci` | libdeflate + PRs -11 | 11.63 | 0.17× (10) | 0.16× (10) | 0.19× (10) | 0.19× (10) | 0.20× (10) | 0.19× (10) | 0.18× (10) | 0.25× (10) | 0.21× (10) | 0.21× (10) | 0.20× (10) | 0.19× (10) | 0.22× (10) | 0.19× (10) |
| `nci` | libdeflate + PRs -8 | 10.80 |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.97× (5) |
| `nci` | libdeflate + PRs -7 | 10.52 |  |  |  |  |  |  |  |  |  |  | 0.94× (4) | 0.96× (4) | 0.95× (4) | 0.87× (4) |
| `nci` | libdeflate + PRs -6 | 10.32 | 0.99× (4) | 0.99× (4) | 0.94× (4) | 0.92× (4) |  |  |  |  | 0.93× (4) | 0.91× (4) | 0.71× (4) | 0.77× (4) | 0.74× (4) | 0.71× (4) |
| `nci` | zlib-ng -6 | 10.12 |  |  |  |  |  |  |  |  |  | 0.91× (4) |  | 0.72× (4) | 0.72× (4) | 0.67× (4) |
| `nci` | libdeflate + PRs -5 | 9.82 | 0.81× (4) | 0.81× (4) | 0.78× (4) | 0.78× (4) | 0.84× (4) | 0.81× (4) | 0.82× (4) | 0.93× (4) | 0.79× (4) | 0.77× (4) | 0.59× (4) | 0.65× (4) | 0.64× (4) | 0.61× (4) |
| `nci` | libdeflate + PRs -4 | 9.31 | 0.70× (4) | 0.71× (4) | 0.71× (4) | 0.73× (4) | 0.69× (4) | 0.68× (4) | 0.69× (4) | 0.70× (4) | 0.66× (4) | 0.63× (4) | 0.53× (4) | 0.58× (4) | 0.54× (4) | 0.52× (4) |
| `nci` | libdeflate + PRs -3 | 8.95 | 0.64× (4) | 0.65× (4) | 0.64× (4) | 0.66× (4) | 0.63× (4) | 0.63× (4) | 0.63× (4) | 0.67× (4) |  |  |  |  |  |  |
| `nci` | libdeflate -1 | 8.35 |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.98× (1) |
| `nci` | zlib-ng -2 | 8.10 |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.90× (1) |
| `nci` | ISA-L -2 | 7.98 | 0.76× (1) | 0.76× (1) | 0.67× (1) | 0.63× (3) | 0.75× (3) | 0.73× (3) | 0.74× (1) | 0.61× (2) |  |  |  |  |  |  |
| `nci` | libdeflate + PRs -1 | 7.93 | 0.74× (1) | 0.74× (1) | 0.63× (1) | 0.59× (3) | 0.71× (3) | 0.71× (3) | 0.73× (1) | 0.60× (2) | 0.76× (1) | 0.73× (1) | 0.54× (1) | 0.50× (1) | 0.53× (1) | 0.43× (1) |
| `nci` | ISA-L -1 | 7.91 |  |  |  |  |  |  | 0.72× (1) |  |  |  |  |  |  |  |
| `ooffice` | libdeflate + PRs -12 | 1.95 |  |  |  | 0.96× (9) |  |  |  | 0.78× (9) |  |  | 0.94× (9) | 0.83× (9) | 0.69× (9) | 0.53× (9) |
| `ooffice` | libdeflate + PRs -11 | 1.95 |  |  |  | 0.95× (9) |  |  |  |  |  |  | 0.94× (9) | 0.83× (9) | 0.69× (9) | 0.53× (9) |
| `ooffice` | libdeflate + PRs -10 | 1.95 | 0.98× (9) | 0.95× (9) | 0.85× (9) | 0.80× (9) | 0.92× (9) | 0.88× (9) | 0.86× (9) | 0.69× (9) | 0.97× (9) | 0.86× (9) | 0.79× (9) | 0.69× (9) | 0.58× (9) | 0.43× (9) |
| `ooffice` | ISA-L -2 | 1.76 |  |  |  | 0.98× (3) |  |  |  |  |  |  |  |  |  |  |
| `ooffice` | libdeflate + PRs -1 | 1.74 |  |  | 1.00× (3) | 0.85× (3) | 0.98× (3) | 0.98× (3) |  | 0.84× (3) |  |  | 0.80× (3) | 0.80× (3) | 0.84× (3) | 0.66× (3) |
| `ooffice` | libslz -1 | 1.42 |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.89× (1) |
| `osdb` | libdeflate + PRs -11 | 2.77 |  |  |  |  |  |  |  | 0.95× (9) |  |  | 0.99× (9) | 0.91× (9) | 0.80× (9) | 0.64× (9) |
| `osdb` | libdeflate + PRs -10 | 2.77 | 0.95× (9) | 0.89× (9) | 0.82× (9) | 0.81× (9) | 0.92× (9) | 0.87× (9) | 0.83× (9) | 0.67× (9) | 0.94× (9) | 0.86× (9) | 0.77× (9) | 0.70× (9) | 0.61× (9) | 0.46× (9) |
| `osdb` | libdeflate + PRs -9 | 2.74 |  |  |  |  |  |  |  |  |  |  | 0.85× (7) |  |  | 0.63× (7) |
| `osdb` | libdeflate + PRs -8 | 2.74 |  |  |  |  |  |  |  |  |  |  |  | 0.77× (7) | 0.82× (7) |  |
| `osdb` | libdeflate + PRs -7 | 2.74 |  |  |  |  |  |  |  |  |  |  | 0.74× (7) | 0.70× (7) | 0.73× (7) | 0.58× (7) |
| `osdb` | libdeflate + PRs -6 | 2.73 |  |  |  |  |  |  |  |  |  |  | 0.72× (7) | 0.68× (7) |  | 0.58× (7) |
| `osdb` | libdeflate + PRs -5 | 2.73 |  |  |  |  |  |  |  |  |  |  | 0.87× (6) | 0.86× (6) | 0.90× (6) | 0.69× (6) |
| `osdb` | zlib-ng -6 | 2.72 |  |  |  |  |  |  |  |  |  |  |  | 0.85× (6) | 0.86× (6) | 0.62× (6) |
| `osdb` | ISA-L -2 | 2.54 |  |  |  | 0.96× (2) |  |  |  |  |  |  |  |  |  |  |
| `osdb` | libdeflate + PRs -1 | 2.49 |  |  |  |  |  |  |  |  |  |  |  | 0.99× (1) |  | 0.81× (1) |
| `osdb` | libslz -1 | 1.97 |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.79× (1) |
| `reymont` | libdeflate + PRs -12 | 3.94 | 0.13× (10) | 0.12× (10) | 0.13× (10) | 0.13× (10) | 0.14× (10) | 0.14× (10) | 0.14× (10) | 0.14× (10) | 0.16× (10) | 0.15× (10) | 0.15× (10) | 0.13× (10) | 0.14× (10) | 0.16× (10) |
| `reymont` | libdeflate + PRs -11 | 3.94 | 0.13× (10) | 0.12× (10) |  | 0.13× (10) |  | 0.14× (10) | 0.14× (10) | 0.13× (10) | 0.16× (10) | 0.15× (10) | 0.15× (10) | 0.13× (10) | 0.14× (10) |  |
| `reymont` | libdeflate + PRs -10 | 3.94 |  |  |  |  |  |  |  |  |  |  |  |  | 0.97× (9) | 0.78× (9) |
| `reymont` | libdeflate + PRs -1 | 2.83 |  |  |  |  |  |  |  |  |  |  |  | 1.00× (1) |  | 0.81× (1) |
| `reymont` | ISA-L -0 | 2.59 |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.79× (1) |
| `samba` | libdeflate + PRs -11 | 8.32 |  | 0.97× (9) | 0.88× (9) | 0.95× (9) | 0.98× (9) | 0.96× (9) | 0.88× (9) | 0.90× (9) |  | 1.00× (9) | 0.91× (9) | 0.84× (9) | 0.79× (9) | 0.63× (9) |
| `samba` | libdeflate + PRs -10 | 8.31 | 0.81× (9) | 0.78× (9) | 0.71× (9) | 0.75× (9) | 0.79× (9) | 0.76× (9) | 0.70× (9) | 0.77× (9) | 0.89× (9) | 0.79× (9) | 0.72× (9) | 0.66× (9) | 0.61× (9) | 0.48× (9) |
| `samba` | libdeflate + PRs -1 | 5.69 |  | 0.98× (1) | 0.87× (1) | 0.80× (1) | 0.98× (1) | 0.97× (1) |  | 0.79× (1) |  |  | 0.65× (1) | 0.62× (1) | 0.64× (1) | 0.54× (1) |
| `samba` | ISA-L -1 | 5.55 |  |  |  |  |  |  | 1.00× (1) |  |  |  |  |  |  |  |
| `samba` | ISA-L -0 | 4.50 |  |  |  |  |  |  |  | 0.75× (1) |  |  |  |  |  |  |
| `sao` | libdeflate + PRs -11 | 1.37 |  |  | 0.89× (9) | 0.83× (9) | 0.95× (9) | 0.93× (9) | 0.93× (9) | 0.94× (9) | 1.00× (9) | 0.90× (9) | 0.80× (9) | 0.73× (9) | 0.62× (9) | 0.48× (9) |
| `sao` | libdeflate + PRs -10 | 1.37 | 0.86× (9) | 0.86× (9) | 0.72× (9) | 0.68× (9) | 0.80× (9) | 0.77× (9) | 0.77× (9) | 0.68× (9) | 0.84× (9) | 0.75× (9) | 0.66× (9) | 0.59× (9) | 0.51× (9) | 0.37× (9) |
| `sao` | ISA-L -2 | 1.27 |  |  |  | 0.92× (3) | 0.99× (3) | 0.97× (3) | 0.97× (3) | 0.99× (3) |  |  |  |  |  |  |
| `sao` | libdeflate + PRs -1 | 1.27 | 0.99× (3) | 0.99× (3) | 0.93× (3) | 0.82× (3) | 0.88× (3) | 0.93× (3) | 0.95× (3) | 0.87× (3) |  |  | 0.83× (3) | 0.85× (3) | 0.93× (3) | 0.73× (3) |
| `webster` | libdeflate + PRs -11 | 3.51 | 0.14× (10) | 0.13× (10) | 0.14× (10) | 0.14× (10) | 0.15× (10) | 0.15× (10) | 0.14× (10) |  | 0.17× (10) | 0.16× (10) | 0.16× (10) | 0.14× (10) | 0.15× (10) | 0.16× (10) |
| `webster` | libdeflate + PRs -12 | 3.51 |  |  |  |  |  |  |  | 0.13× (10) |  |  |  |  |  |  |
| `webster` | libdeflate + PRs -10 | 3.50 |  |  |  |  |  |  |  |  |  |  |  |  | 0.87× (9) | 0.67× (9) |
| `webster` | libdeflate + PRs -1 | 2.80 |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.88× (1) |
| `x-ray` | libdeflate + PRs -11 | 1.41 | 0.87× (9) |  | 0.75× (9) |  |  | 0.76× (9) | 0.74× (9) |  | 0.82× (9) |  | 0.64× (9) | 0.56× (9) | 0.49× (9) |  |
| `x-ray` | libdeflate + PRs -12 | 1.41 |  | 0.86× (9) |  | 0.68× (9) | 0.76× (9) |  |  | 0.48× (9) |  | 0.78× (9) |  |  |  | 0.37× (9) |
| `x-ray` | libdeflate + PRs -10 | 1.41 | 0.65× (9) | 0.65× (9) | 0.55× (9) | 0.51× (9) | 0.58× (9) | 0.57× (9) | 0.56× (9) | 0.39× (9) | 0.62× (9) | 0.58× (9) | 0.47× (9) | 0.42× (9) | 0.38× (9) | 0.28× (9) |
| `x-ray` | ISA-L -2 | 1.27 | 0.92× (3) | 0.91× (3) | 0.87× (3) | 0.79× (3) | 0.79× (3) | 0.75× (3) | 0.73× (3) | 0.89× (3) |  |  |  |  |  |  |
| `x-ray` | libdeflate + PRs -1 | 1.26 |  |  |  | 0.97× (2) | 0.95× (2) | 0.96× (2) |  |  |  |  |  |  |  |  |
| `xml` | libdeflate + PRs -11 | 28.22 |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.97× (9) |
| `xml` | zlib -9 | 27.81 | 0.43× (9) | 0.43× (9) | 0.36× (9) | 0.36× (9) | 0.40× (9) | 0.40× (9) | 0.39× (9) | 0.15× (9) | 0.37× (9) | 0.32× (9) | 0.33× (9) | 0.26× (9) | 0.23× (9) | 0.19× (9) |
| `xml` | zlib-ng -9 | 27.80 | 0.16× (9) | 0.16× (9) | 0.13× (9) | 0.13× (9) | 0.13× (9) | 0.13× (9) | 0.13× (9) | 0.054× (9) | 0.16× (9) | 0.13× (9) | 0.12× (9) | 0.098× (9) | 0.089× (9) | 0.065× (9) |
| `xml` | libdeflate + PRs -9 | 27.76 | 0.16× (9) |  |  |  |  |  |  |  |  |  |  |  |  |  |
| `xml` | libdeflate + PRs -8 | 27.43 | 0.13× (9) | 0.13× (9) | 0.11× (9) | 0.12× (9) | 0.12× (9) | 0.11× (9) | 0.12× (9) |  |  |  | 0.12× (9) |  |  |  |
| `xml` | zlib-ng -3 | 16.32 | 0.69× (2) | 0.69× (2) | 0.68× (2) | 0.72× (2) | 0.66× (2) | 0.67× (2) | 0.67× (2) | 0.73× (2) | 0.69× (2) | 0.69× (2) | 0.70× (2) | 0.73× (2) | 0.72× (2) | 0.73× (2) |
| `xml` | zlib-ng -2 | 13.62 | 0.84× (1) | 0.81× (1) | 0.82× (1) | 0.77× (1) | 0.83× (1) | 0.82× (1) | 0.83× (1) | 0.79× (1) | 0.96× (1) | 0.92× (1) | 0.62× (1) | 0.66× (1) | 0.71× (1) | 0.60× (2) |
| `xml` | zlib-ng -1 | 11.55 | 0.69× (1) | 0.67× (1) | 0.62× (1) | 0.55× (1) | 0.63× (1) | 0.67× (1) | 0.67× (1) | 0.57× (1) | 0.78× (1) | 0.80× (1) | 0.49× (1) | 0.51× (1) | 0.52× (1) | 0.43× (2) |
| `xml` | ISA-L -2 | 11.04 | 0.53× (1) | 0.53× (1) | 0.46× (1) | 0.45× (1) | 0.50× (1) | 0.49× (1) | 0.50× (1) | 0.43× (1) |  |  |  |  |  |  |
| `xml` | ISA-L -1 | 10.93 |  | 0.53× (1) | 0.45× (1) |  | 0.50× (1) |  | 0.50× (1) | 0.42× (1) |  |  |  |  |  |  |
| `xml` | libdeflate + PRs -1 | 10.84 |  |  |  |  |  |  |  |  | 0.63× (1) | 0.61× (1) | 0.41× (1) | 0.39× (1) | 0.41× (1) | 0.35× (2) |
| `xml` | ISA-L -0 | 9.83 | 0.52× (1) | 0.52× (1) |  |  |  |  |  | 0.39× (1) |  |  |  |  |  |  |

</details>
<!-- end -->

## Smallest output

Level 10 beside the strongest settings of the others, for 1 MB of each file. The smallest other output is the best one of libdeflate + PRs -12, 7-Zip -10, Zultra, Zopfli -15 and ECT -9, -10060 and -30250. That last one takes about 100 times as long as level 10.

<!-- cpus.py smallest -->
With 7 of 30 files, no other library's output is smaller. On average, the output is 0.06% larger than the best of all others for each file, and at most 0.39% larger (table.xml). In total over all files, level 10's output is larger than that of ECT -30250 (by 0.02%), and smaller than that of all other settings, by 0.08% (ECT -10060) to 1.41% (Zultra -1).

| File | Ratio | zmash, level 10 | Smallest other output | Made by | Difference |
|---|---:|---:|---:|---:|---:|
| dickens | 2.752 | 381,029 | 380,643 | ECT -30250 | **+0.10%** |
| mozilla | 3.635 | 288,462 | 288,059 | ECT -30250 | **+0.14%** |
| mr | 2.814 | 372,664 | 371,816 | ECT -30250 | **+0.23%** |
| nci | 11.668 | 89,871 | 89,843 | ECT -30250 | **+0.03%** |
| ooffice | 1.952 | 537,188 | 536,631 | ECT -30250 | **+0.10%** |
| osdb | 2.775 | 377,858 | 377,694 | ECT -10060 | **+0.04%** |
| reymont | 3.943 | 265,962 | 265,663 | ECT -30250 | **+0.11%** |
| samba | 8.491 | 123,493 | 123,696 | ECT -10060 | -0.16% |
| sao | 1.375 | 762,343 | 761,724 | ECT -30250 | **+0.08%** |
| webster | 3.507 | 298,954 | 298,699 | ECT -9 | **+0.09%** |
| x-ray | 1.425 | 735,902 | 739,967 | ECT -10060 | -0.55% |
| xml | 29.030 | 36,120 | 36,062 | ECT -10060 | **+0.16%** |
| base64 | 1.324 | 791,806 | 791,719 | ECT -30250 | **+0.01%** |
| csv | 3.524 | 297,589 | 297,243 | ECT -30250 | **+0.12%** |
| dna | 3.608 | 290,604 | 291,703 | ECT -30250 | -0.38% |
| hex | 1.956 | 536,007 | 535,809 | libdeflate + PRs -12 | **+0.04%** |
| html | 11.604 | 90,367 | 90,348 | ECT -10060 | **+0.02%** |
| jsonrec | 8.216 | 127,619 | 127,395 | ECT -30250 | **+0.18%** |
| log | 5.081 | 206,374 | 206,057 | ECT -10060 | **+0.15%** |
| manual | 8.321 | 126,012 | 125,790 | ECT -30250 | **+0.18%** |
| period1000 | 171.954 | 6,098 | 6,118 | Zopfli -15 | -0.33% |
| period256 | 241.552 | 4,341 | 4,351 | ECT -10060 | -0.23% |
| period7 | 675.194 | 1,553 | 1,553 | ECT -10060 | +0.00% |
| program | 3.199 | 327,801 | 327,024 | ECT -30250 | **+0.24%** |
| python | 4.656 | 225,214 | 224,855 | ECT -30250 | **+0.16%** |
| table.csv | 7.953 | 131,846 | 131,360 | ECT -30250 | **+0.37%** |
| table.json | 15.805 | 66,343 | 66,183 | ECT -30250 | **+0.24%** |
| table.xml | 23.618 | 44,397 | 44,224 | ECT -30250 | **+0.39%** |
| words | 3.062 | 125,980 | 125,766 | ECT -30250 | **+0.17%** |
| zeros | 1015.078 | 1,033 | 1,033 | ECT -10060 | +0.00% |
<!-- end -->

The first 12 files are parts of the Silesia corpus. [bench/corpus.py](bench/corpus.py) generates the others.

## Decompression

Files of 1 MB, compressed by zlib -6:

<!-- cpus.py decoding table -->
| MB/s | Ryzen 7 9800X3D | EPYC 9V45 | EPYC 9V74 | EPYC 7763 | Core i5-12400T | Xeon 6975P-C | Xeon 8573C | Core i7-8700B | Apple M4 | Apple M1 | Neoverse V3 | Neoverse N2 | Cortex-A76 | Cortex-A72 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| **zmash** | **2,705** | **2,247** | **1,400** | **1,084** | **1,990** | **1,896** | **1,490** | **1,151** | **3,102** | **2,145** | **1,502** | **1,245** | **722** | **327** |
| libdeflate + PRs | 1,666 | 1,355 | 992 | 895 | 1,129 | 1,178 | 924 | 815 | 2,100 | 1,461 | 1,188 | 1,129 | 716 | 328 |
| libdeflate | 1,420 | 1,179 | 905 | 874 | 1,143 | 1,085 | 833 | 824 | 1,446 | 1,139 | 1,188 | 1,129 | 717 | 327 |
| zlib-ng | 1,230 | 1,006 | 805 | 760 | 951 | 890 | 702 | 707 | 1,272 | 964 | 1,013 | 962 | 562 | 311 |
| ISA-L | 1,326 | 1,076 | 853 | 808 | 982 | 920 | 724 | 720 | 417 | 320 | 488 | 462 | 276 | 136 |
| zlib | 596 | 481 | 390 | 375 | 446 | 418 | 328 | 345 | 562 | 432 | 488 | 469 | 282 | 159 |
<!-- end -->

<details><summary>Small inputs, compressed by zlib -6 and libdeflate -12</summary>

<!-- cpus.py small decoding table -->
64 bytes:

| MB/s | Ryzen 7 9800X3D | EPYC 9V45 | EPYC 9V74 | EPYC 7763 | Core i5-12400T | Xeon 6975P-C | Xeon 8573C | Core i7-8700B | Apple M4 | Apple M1 | Neoverse V3 | Neoverse N2 | Cortex-A76 | Cortex-A72 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| **zmash** | **640** | **528** | **408** | **357** | **478** | **454** | **359** | **244** | **741** | **491** | **544** | **464** | **270** | **142** |
| zlib-ng | 352 | 282 | 217 | 174 | 243 | 237 | 186 | 108 | 330 | 226 | 260 | 220 | 127 | 75 |
| libdeflate | 317 | 263 | 208 | 170 | 234 | 207 | 170 | 160 | 294 | 220 | 219 | 218 | 129 | 72 |
| libdeflate + PRs | 313 | 261 | 204 | 168 | 232 | 200 | 161 | 158 | 268 | 203 | 220 | 218 | 129 | 72 |
| zlib | 281 | 227 | 166 | 134 | 195 | 183 | 134 | 57 | 227 | 165 | 200 | 169 | 91 | 63 |
| ISA-L | 208 | 136 | 90 | 82 | 146 | 151 | 117 | 60 | 108 | 83 | 136 | 112 | 59 | 22 |

1 KB:

| MB/s | Ryzen 7 9800X3D | EPYC 9V45 | EPYC 9V74 | EPYC 7763 | Core i5-12400T | Xeon 6975P-C | Xeon 8573C | Core i7-8700B | Apple M4 | Apple M1 | Neoverse V3 | Neoverse N2 | Cortex-A76 | Cortex-A72 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| **zmash** | **572** | **462** | **365** | **320** | **421** | **400** | **311** | **282** | **619** | **436** | **458** | **421** | **257** | **141** |
| libdeflate | 439 | 360 | 299 | 256 | 342 | 298 | 237 | 239 | 448 | 332 | 338 | 321 | 200 | 115 |
| libdeflate + PRs | 437 | 361 | 297 | 254 | 338 | 288 | 224 | 244 | 437 | 324 | 339 | 320 | 200 | 114 |
| zlib-ng | 383 | 306 | 242 | 211 | 277 | 266 | 206 | 173 | 402 | 280 | 313 | 278 | 160 | 92 |
| ISA-L | 342 | 264 | 224 | 193 | 258 | 244 | 189 | 161 | 187 | 136 | 222 | 195 | 113 | 59 |
| zlib | 255 | 207 | 166 | 146 | 181 | 174 | 135 | 117 | 250 | 173 | 201 | 185 | 107 | 61 |

4 KB:

| MB/s | Ryzen 7 9800X3D | EPYC 9V45 | EPYC 9V74 | EPYC 7763 | Core i5-12400T | Xeon 6975P-C | Xeon 8573C | Core i7-8700B | Apple M4 | Apple M1 | Neoverse V3 | Neoverse N2 | Cortex-A76 | Cortex-A72 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| **zmash** | **947** | **778** | **557** | **455** | **675** | **654** | **510** | **416** | **1,085** | **714** | **658** | **608** | **373** | **205** |
| libdeflate | 735 | 597 | 502 | 453 | 560 | 521 | 408 | 408 | 808 | 566 | 592 | 557 | 348 | 206 |
| libdeflate + PRs | 730 | 595 | 509 | 452 | 562 | 516 | 398 | 412 | 805 | 558 | 594 | 557 | 348 | 206 |
| zlib-ng | 682 | 551 | 447 | 392 | 496 | 473 | 369 | 339 | 779 | 510 | 557 | 502 | 293 | 174 |
| ISA-L | 645 | 512 | 428 | 375 | 477 | 453 | 354 | 315 | 270 | 195 | 313 | 282 | 165 | 87 |
| zlib | 395 | 321 | 263 | 242 | 284 | 271 | 211 | 207 | 414 | 277 | 319 | 296 | 175 | 100 |
<!-- end -->

</details>

## Memory

How much memory a compressor or decompressor has in use while it works, beside the input and the room for the output. That is what it has written to, in whole pages of 4 KB, and the stack. Each number is the largest of the 12 files, or of so many bytes from the middle of each, on x86-64 with Linux. For zmash, the least that any setting of another library needs stands in brackets, of those whose output is as small, or at most 0.1% larger. **Bold** is where zmash needs more. libdeflate, ECT and Zopfli don't work in pieces.

<!-- cpus.py memory -->
| Compression, KB in use | 1 KB | 4 KB | 64 KB | 1 MB | 1 MB in pieces of 64 KB | 100 messages of 100 bytes |
|---|---:|---:|---:|---:|---:|---:|
| **zmash -0** | 7 (19) | 7 (27) | 7 (27) | 7 (27) | **239** (67) | **143** (7) |
| **zmash -1** | **207** (41) | **251** (53) | **523** (183) | **615** (271) | **719** (271) | **363** (119) |
| **zmash -2** | **207** (95) | **251** (115) | **523** (271) | **615** (271) | **707** (271) | **247** (119) |
| **zmash -3** | 191 (646) | **251** (115) | **535** (271) | **651** (271) | **727** (271) | **283** (119) |
| **zmash -4** | 191 (646) | 211 (251) | 663 (1,995) | 687 (855) | 871 (-) | **283** (119) |
| **zmash -5** | 191 (646) | 359 (575) | 791 (1,995) | 815 (7,443) | 999 (-) | **283** (119) |
| **zmash -6** | 191 (646) | 359 (575) | 791 (1,995) | 835 (7,443) | 1,003 (-) | **283** (119) |
| **zmash -7** | 191 (646) | 359 (575) | 903 (1,995) | 947 (7,443) | 1,115 (-) | **283** (119) |
| **zmash -8** | 191 (646) | 379 (575) | 967 (1,995) | 1,011 (7,443) | 1,179 (-) | **283** (119) |
| **zmash -9** | 375 (646) | **603** (575) | **3,875** (1,995) | 5,663 (7,467) | 5,799 (-) | **535** (119) |
| **zmash -10** | 639 (-) | 867 (1,294) | 6,767 (-) | 47,763 (-) | 10,495 (-) | 699 (-) |
| libslz -1 | 67 | 67 | 67 | 67 | 67 | 7 |
| ISA-L -0 | 19 | 27 | 27 | 27 | 87 | 39 |
| ISA-L -1 | 41 | 53 | 173 | 297 | 361 | 57 |
| ISA-L -2 | 41 | 57 | 217 | 345 | 409 | 105 |
| ISA-L -3 | 45 | 77 | 233 | 361 | 425 | 109 |
| libdeflate + PRs -1 | 67 | 67 | 183 | 183 | - | - |
| libdeflate + PRs -2 | 215 | 227 | 363 | 651 | - | - |
| libdeflate + PRs -3 | 215 | 227 | 363 | 619 | - | - |
| libdeflate + PRs -4 | 215 | 227 | 363 | 635 | - | - |
| libdeflate + PRs -5 to -9 | 223 | 251 | 551 | 855 | - | - |
| libdeflate + PRs -10 | 483 | 575 | 1,995 | 7,443 | - | - |
| libdeflate + PRs -11 | 483 | 575 | 2,091 | 8,227 | - | - |
| libdeflate + PRs -12 | 483 | 575 | 2,111 | 7,467 | - | - |
| zlib -1 to -9 | 95 | 115 | 271 | 271 | 271 | 119 |
| miniz_oxide -1 to -9 | 324 | 324 | 324 | 324 | 324 | 324 |
| zlib-ng -1 to -6 | 219 | 235 | 331 | 331 | 331 | 227 |
| zlib-ng -9 | 219 | 231 | 331 | 331 | 331 | 227 |
| zlib-rs -1 | 319 | 323 | 379 | 379 | 379 | 319 |
| zlib-rs -6 to -9 | 320 | 324 | 344 | 352 | 352 | 320 |
| ECT -9 | 646 | 1,294 | 2,497 | 26,453 | - | - |
| Zopfli -15 | 1,258 | 1,554 | 6,638 | 67,034 | - | - |

| Decompression, KB in use | 1 KB | 4 KB | 64 KB | 1 MB | 1 MB in pieces of 64 KB |
|---|---:|---:|---:|---:|---:|
| **zmash** | **27** (7) | **247** (7) | **343** (7) | **219** (7) | **411** (47) |
| libslz | 7 | 7 | 7 | 7 | - |
| libdeflate + PRs | 27 | 27 | 27 | 27 | - |
| zlib | 15 | 15 | 15 | 15 | 47 |
| zlib-ng | 19 | 23 | 23 | 23 | 51 |
| zlib-rs | 55 | 55 | 55 | 55 | 55 |
| ISA-L | 34 | 34 | 34 | 34 | 94 |
| miniz_oxide | 19 | 19 | 19 | 19 | 108 |
<!-- end -->

When a compressor or decompressor of zmash is gone, its memory waits for the next one, because many programs make a new one for every message (see [the design](docs/design.md#compression-in-pieces)). `free_unused_memory` gives it back to the system.

## The CPUs

<!-- cpus.py machines -->
| CPU | Design | Kind | SIMD |
|---|---|---|---|
| Ryzen 7 9800X3D | Zen 5 | desktop | AVX-512 |
| EPYC 9V45 | Zen 5 | server | AVX-512 |
| EPYC 9V74 | Zen 4 | server | AVX-512 |
| EPYC 7763 | Zen 3 | server | AVX2 |
| Core i5-12400T | Alder Lake | desktop | AVX2 |
| Xeon 6975P-C | Granite Rapids | server | AVX-512 |
| Xeon 8573C | Emerald Rapids | server | AVX-512 |
| Core i7-8700B | Coffee Lake | Mac mini | AVX2 |
| Apple M4 | M4 | Mac mini | NEON |
| Apple M1 | M1 | MacBook Air | NEON |
| Neoverse V3 | V3 | server | NEON |
| Neoverse N2 | N2 | server | NEON |
| Cortex-A76 | A76 | Raspberry Pi 5 | NEON |
| Cortex-A72 | A72 | Raspberry Pi 4 | NEON |
<!-- end -->

**Sizes at random.** If all messages have the same size, a CPU learns when each one ends, and never guesses wrong. That flatters every checksum. Real messages have different sizes, so there are also tests with 1 to 64 and 1 to 1024 bytes at random, in another order in each round.

Not measured here: CPUs without AVX2 or NEON, large files, other kinds of data, and libraries that are rarely the fastest, such as miniz_oxide and QPL, and zlib-rs except for decompression in pieces.

## How to renew this page

```sh
TAGS="gccn clangn" bench/setup.sh ~/bench-data all   # once for each machine: the other libraries, built for its CPU, and the test data
bench/cpus.sh >raw.tsv               # on each machine, about ten minutes
bench/cpus.py add zen5 raw.tsv       # its name, from the list in cpus.py
bench/cpus.sh files >files.tsv       # on any machine, about ten minutes: the smallest output of each file
bench/cpus.py add files files.tsv
bench/cpus.sh memory >memory.tsv      # with Linux on x86-64, about two minutes
bench/cpus.py add memory memory.tsv
bench/cpus.py                        # writes this page, the tables in docs/design.md and docs/targets.md, and the pictures
```
