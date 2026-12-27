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

[The goals](README.md#goals) measure zmash against the best library there is, including zmash itself. This table shows how often that is zmash. A case is one level and size on one CPU, with all libraries whose output is as small. [Another table](#smallest-output) has the files where the output of another library is smaller.

<!-- cpus.py goals -->
| The library to beat | is zmash itself | is another one |
|---|---:|---:|
| Speed of compression | 705 of 705 cases | 0 |
| Speed of decompression | 88 of 90 cases | 2 |
| Memory | 28 of 74 cases | 46 |
<!-- end -->

All tests follow, the smallest lead first. "Now" is how many times as fast zmash is as the best other library whose output is at least as small, or at most 0.1% larger. The rows "others are faster, with larger output" look from the other side: at a level of another library, and at the fastest level of zmash whose output is as small. Where only level 10 is that small, the number is tiny, because level 10 is made for size alone. A row goes away when its goal is reached on all CPUs.

<!-- cpus.py improve -->
### Losses: another library is faster

| | What | Where it is worst | Now | Goal | Best other library there | Next weakest |
|---:|---|---|---:|---:|---|---|
| 1 | Compression, `samba` alone: others are faster, with larger output | EPYC 9V45 | **0.07×** | 2.00× | libdeflate + PRs -10, ratio 8.31 | Xeon 8370C 0.071×, Ryzen 7 9800X3D 0.075× |
| 2 | Compression, `osdb` alone: others are faster, with larger output | EPYC 9V45 | **0.08×** | 2.00× | libdeflate + PRs -10, ratio 2.77 | Xeon 8370C 0.082×, Neoverse N2 0.084× |
| 3 | Compression, `ooffice` alone: others are faster, with larger output | Core i7-8700B | **0.09×** | 2.00× | libdeflate + PRs -12, ratio 1.95 | Xeon 8370C 0.11×, Neoverse N2 0.11× |
| 4 | Compression, `xml` alone: others are faster, with larger output | Cortex-A72 | **0.10×** | 2.00× | zlib-ng -9, ratio 27.80 | Cortex-A76 0.15×, EPYC 9V45 0.17× |
| 5 | Compression, `dickens` alone: others are faster, with larger output | Xeon 8370C | **0.10×** | 2.00× | libdeflate + PRs -10, ratio 2.74 | Neoverse N2 0.10×, EPYC 9V45 0.11× |
| 6 | Compression, `webster` alone: others are faster, with larger output | Xeon 8370C | **0.11×** | 2.00× | libdeflate + PRs -10, ratio 3.50 | EPYC 9V45 0.11×, Core i7-8700B 0.11× |
| 7 | Compression, `reymont` alone: others are faster, with larger output | EPYC 9V45 | **0.11×** | 2.00× | libdeflate + PRs -10, ratio 3.94 | Xeon 8370C 0.11×, EPYC 7763 0.11× |
| 8 | Compression, `mozilla` alone: others are faster, with larger output | EPYC 9V45 | **0.12×** | 2.00× | libdeflate + PRs -11, ratio 3.60 | Xeon 8370C 0.12×, Neoverse N2 0.13× |
| 9 | Compression, `nci` alone: others are faster, with larger output | EPYC 9V45 | **0.16×** | 2.00× | libdeflate + PRs -11, ratio 11.63 | Xeon 8370C 0.18×, Ryzen 7 9800X3D 0.18× |
| 10 | Compression, `x-ray` alone: others are faster, with larger output | Cortex-A72 | **0.42×** | 2.00× | libdeflate + PRs -10, ratio 1.41 | Cortex-A76 0.55×, Xeon 8573C 0.74× |
| 11 | Compression, `mr` alone: others are faster, with larger output | Cortex-A72 | **0.54×** | 2.00× | libslz -1, ratio 1.33 | Neoverse N2 0.65×, Cortex-A76 0.66× |
| 12 | Compression, 256 bytes: others are faster, with larger output | Xeon 8370C | **0.55×** | 2.00× | ISA-L -0, ratio 1.04 | EPYC 9V45 0.55×, Cortex-A72 0.57× |
| 13 | Compression, `sao` alone: others are faster, with larger output | Cortex-A72 | **0.57×** | 2.00× | libdeflate + PRs -10, ratio 1.37 | Cortex-A76 0.77×, Neoverse V3 0.83× |
| 14 | Checksums, CRC-32, 64 bytes | Core i7-8700B | **0.70×** | 2.00× | libdeflate | Neoverse N2 1.03×, Cortex-A72 1.06× |
| 15 | Compression, files of 1 MB: others are faster, with larger output | Cortex-A72 | **0.71×** | 2.00× | libslz -1, ratio 1.89 | Cortex-A76 0.90×, Neoverse N2 0.90× |
| 16 | Checksums, CRC-32, 1 KB | Core i7-8700B | **0.78×** | 2.00× | ISA-L | Apple M1 0.92×, EPYC 7763 1.01× |
| 17 | Compression, 4 KB: others are faster, with larger output | Cortex-A72 | **0.80×** | 2.00× | libslz -1, ratio 1.52 | Neoverse N2 0.92×, Xeon 8370C 0.94× |
| 18 | Checksums, Adler-32, 64 bytes | EPYC 9V45 | **0.86×** | 2.00× | zlib-ng | Cortex-A76 0.95×, Core i5-12400T 1.03× |
| 19 | Checksums, CRC-32, 1 to 1024 bytes | Core i7-8700B | **0.86×** | 2.00× | ISA-L | Cortex-A72 1.05×, Cortex-A76 1.09× |
| 20 | Checksums, Adler-32, 1 KB | Ryzen 7 9800X3D | **0.89×** | 2.00× | zlib-ng | Cortex-A72 0.96×, EPYC 7763 0.98× |
| 21 | Checksums, CRC-32, 1 to 64 bytes | Core i7-8700B | **0.91×** | 2.00× | libdeflate | Cortex-A72 1.23×, Core i5-12400T 1.24× |
| 22 | Checksums, CRC-32, 1 MB | Xeon 8573C | **0.94×** | 2.00× | zlib-ng | Xeon 8370C 0.99×, Apple M1 0.99× |
| 23 | Compression, 1 KB: others are faster, with larger output | Xeon 8370C | **0.96×** | 2.00× | libdeflate + PRs -1, ratio 1.84 | Xeon 6975P-C 0.97× |
| 24 | Decompression, files of 1 MB | Cortex-A72 | **0.97×** | 2.00× | libdeflate | Cortex-A76 1.02×, Neoverse N2 1.27× |

### Ties: within 3% of the best other library

| | What | Where it is worst | Now | Goal | Best other library there | Next weakest |
|---:|---|---|---:|---:|---|---|
| 25 | Decompression, 4 KB | Core i7-8700B | **0.98×** | 2.00× | libdeflate + PRs | Cortex-A72 1.02×, EPYC 7763 1.06× |
| 26 | Checksums, Adler-32, 1 MB | Cortex-A72 | **1.00×** | 2.00× | libdeflate | EPYC 7763 1.01×, Ryzen 7 9800X3D 1.01× |

### Wins: zmash itself is the library to beat

<details><summary>32 of them</summary>

| | What | Where it is worst | Now | Goal | Best other library there | Next weakest |
|---:|---|---|---:|---:|---|---|
| 27 | Decompression, 64 KB | Cortex-A72 | **1.03×** | 2.07× | libdeflate + PRs | Cortex-A76 1.06×, Neoverse N2 1.23× |
| 28 | Checksums, Adler-32, 1 to 1024 bytes | Core i5-12400T | **1.03×** | 2.07× | libdeflate | Cortex-A72 1.14×, Neoverse N2 1.40× |
| 29 | Decompression in pieces, Pieces of 64 KB | Cortex-A72 | **1.09×** | 2.18× | dougallj's zlib | Cortex-A76 1.38×, EPYC 7763 1.39× |
| 30 | Decompression, 1 KB | Core i7-8700B | **1.13×** | 2.27× | libdeflate + PRs | Xeon 8370C 1.19×, Core i5-12400T 1.20× |
| 31 | Decompression in pieces, Pieces of 1 KB | EPYC 9V45 | **1.16×** | 2.32× | ISA-L | Ryzen 7 9800X3D 1.17×, EPYC 9V74 1.17× |
| 32 | Decompression in pieces, Pieces of 4 KB | Cortex-A72 | **1.19×** | 2.39× | dougallj's zlib | EPYC 7763 1.24×, Core i7-8700B 1.28× |
| 33 | Checksums, Adler-32, 1 to 64 bytes | Ryzen 7 9800X3D | **1.19×** | 2.39× | libdeflate | Cortex-A72 1.47×, Neoverse N2 1.89× |
| 34 | Compression, level 9, files of 1 MB | Cortex-A72 | **1.26×** | 2.53× | libdeflate + PRs -11 | Cortex-A76 1.72×, Neoverse N2 2.13× |
| 35 | Compression, 4 KB, level 1 | Cortex-A72 | **1.34×** | 2.69× | libdeflate + PRs -1 | Xeon 8370C 1.49×, Neoverse V3 1.60× |
| 36 | Compression, 4 KB, level 9 | Cortex-A72 | **1.35×** | 2.70× | libdeflate + PRs -11 | Neoverse V3 1.43×, Neoverse N2 1.54× |
| 37 | Decompression, 256 bytes | Core i7-8700B | **1.46×** | 2.92× | libdeflate + PRs | Xeon 8370C 1.53×, Core i5-12400T 1.56× |
| 38 | Decompression, 64 bytes | Core i7-8700B | **1.61×** | 3.21× | libdeflate | Xeon 8370C 1.70×, Ryzen 7 9800X3D 1.81× |
| 39 | Compression, level 1, files of 1 MB | Cortex-A72 | **1.73×** | 3.47× | libdeflate -1 | Xeon 6975P-C 1.89×, Xeon 8573C 1.92× |
| 40 | Compression, 1 KB, level 1 | Cortex-A72 | **2.06×** | 4.12× | libdeflate + PRs -1 | Neoverse V3 2.25×, Neoverse N2 2.34× |
| 41 | Compression, 64 bytes, level 1 | Ryzen 7 9800X3D | **2.14×** | 4.27× | libdeflate + PRs -1 | Xeon 8370C 2.14×, Xeon 6975P-C 2.22× |
| 42 | Compression, 256 bytes, level 1 | Cortex-A72 | **2.15×** | 4.31× | libdeflate + PRs -1 | Neoverse V3 2.28×, Neoverse N2 2.29× |
| 43 | Compression, level 4, files of 1 MB | Cortex-A72 | **2.27×** | 4.54× | libdeflate + PRs -8 | Neoverse N2 2.85×, Cortex-A76 2.93× |
| 44 | Compression, level 3, files of 1 MB | Cortex-A72 | **2.42×** | 4.83× | libdeflate + PRs -5 | Neoverse V3 2.62×, Cortex-A76 2.83× |
| 45 | Compression, level 2, files of 1 MB | Cortex-A72 | **2.45×** | 4.90× | zlib-ng -3 | Neoverse V3 2.79×, Cortex-A76 2.94× |
| 46 | Compression, 4 KB, level 8 | Cortex-A72 | **2.78×** | 5.56× | libdeflate + PRs -10 | Neoverse V3 3.04×, Neoverse N2 3.08× |
| 47 | Compression, level 8, files of 1 MB | Cortex-A72 | **3.17×** | 6.35× | libdeflate + PRs -10 | Neoverse N2 4.08×, Cortex-A76 4.53× |
| 48 | Compression, 4 KB, level 10 | EPYC 9V45 | **3.23×** | 6.46× | ECT -9 | EPYC 9V74 3.86×, Ryzen 7 9800X3D 4.10× |
| 49 | Compression, level 7, files of 1 MB | Cortex-A72 | **4.38×** | 8.77× | libdeflate + PRs -10 | Neoverse N2 5.16×, Cortex-A76 5.66× |
| 50 | Compression, level 6, files of 1 MB | Cortex-A72 | **5.94×** | 11.9× | libdeflate + PRs -10 | Neoverse N2 6.68×, Neoverse V3 7.17× |
| 51 | Compression, level 5, files of 1 MB | Cortex-A72 | **6.94×** | 13.9× | libdeflate + PRs -10 | Neoverse N2 7.74×, Neoverse V3 8.11× |
| 52 | Compression, 64 bytes, level 10 | EPYC 9V45 | **12.6×** | 25.2× | Zopfli -15 | EPYC 9V74 13.6×, EPYC 7763 15.6× |
| 53 | Compression, 1 KB, level 9 | Cortex-A72 | **>100×** | >100× | ECT -9 | Neoverse N2 >100×, EPYC 9V45 >100× |
| 54 | Compression, 256 bytes, level 9 | Cortex-A72 | **>100×** | >100× | ECT -9 | Neoverse N2 >100×, EPYC 9V45 >100× |
| 55 | Compression, 64 bytes, level 9 | EPYC 9V45 | **>100×** | >100× | Zopfli -15 | Neoverse V3 >100×, Neoverse N2 >100× |
| 56 | Compression, 1 KB, level 8 | EPYC 9V45 | **>100×** | >100× | ECT -9 | Neoverse N2 >100×, Cortex-A72 >100× |
| 57 | Compression, 256 bytes, level 8 | EPYC 9V45 | **>100×** | >100× | ECT -9 | Neoverse N2 >100×, EPYC 9V74 >100× |
| 58 | Compression, 64 bytes, level 8 | EPYC 9V45 | **>100×** | >100× | Zopfli -15 | EPYC 9V74 >100×, Neoverse N2 >100× |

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
| Times as fast as the best other library | Ryzen 7 9800X3D | EPYC 9V45 | EPYC 9V74 | EPYC 7763 | Core i5-12400T | Xeon 6975P-C | Xeon 8573C | Xeon 8370C | Core i7-8700B |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| **Decompression** |  |  |  |  |  |  |  |  |  |
| Files of 1 MB | 1.66× | 1.67× | 1.47× | 1.33× | 1.81× | 1.65× | 1.68× | 1.58× | 1.42× |
| 64 KB | 1.75× | 1.77× | 1.45× | 1.27× | 1.69× | 1.70× | 1.69× | 1.50× | 1.31× |
| 4 KB | 1.30× | 1.31× | 1.12× | 1.06× | 1.21× | 1.25× | 1.24× | 1.13× | 0.98× |
| 1 KB | 1.28× | 1.28× | 1.21× | 1.24× | 1.20× | 1.30× | 1.27× | 1.19× | 1.13× |
| 256 bytes | 1.65× | 1.64× | 1.58× | 1.68× | 1.56× | 1.69× | 1.71× | 1.53× | 1.46× |
| 64 bytes | 1.81× | 1.85× | 1.86× | 2.04× | 1.95× | 1.89× | 1.88× | 1.70× | 1.61× |
| **Decompression in pieces** |  |  |  |  |  |  |  |  |  |
| Pieces of 64 KB | 1.88× | 1.93× | 1.55× | 1.39× | 1.86× | 1.88× | 1.90× | 1.64× | 1.44× |
| Pieces of 4 KB | 1.57× | 1.59× | 1.35× | 1.24× | 1.60× | 1.61× | 1.62× | 1.45× | 1.28× |
| Pieces of 1 KB | 1.17× | 1.16× | 1.17× | 1.22× | 1.26× | 1.27× | 1.25× | 1.28× | 1.22× |
| **Compression, files of 1 MB** |  |  |  |  |  |  |  |  |  |
| Level 1 | 2.38× | 2.39× | 2.44× | 2.98× | 2.86× | 1.89× | 1.92× | 2.62× | 2.96× |
| Level 2 | 4.31× | 4.34× | 3.74× | 3.68× | 4.31× | 4.10× | 4.15× | 3.56× | 3.94× |
| Level 3 | 4.10× | 4.09× | 3.46× | 3.48× | 4.18× | 4.02× | 4.16× | 3.50× | 4.02× |
| Level 4 | 4.78× | 4.88× | 4.59× | 4.25× | 4.74× | 4.75× | 4.89× | 4.31× | 4.96× |
| Level 5 | 13.2× | 13.1× | 12.5× | 11.5× | 13.9× | 13.5× | 13.5× | 12.8× | 14.0× |
| Level 6 | 11.9× | 11.8× | 11.1× | 10.1× | 12.3× | 11.9× | 11.9× | 11.4× | 12.2× |
| Level 7 | 9.67× | 9.62× | 9.00× | 7.94× | 9.88× | 9.55× | 9.56× | 9.20× | 9.37× |
| Level 8 | 7.74× | 7.70× | 7.21× | 6.34× | 7.93× | 7.69× | 7.72× | 7.49× | 7.56× |
| Level 9 | 3.16× | 3.05× | 2.87× | 2.68× | 2.72× | 2.71× | 2.69× | 2.61× | 2.80× |
| Level 10 | smallest | smallest | smallest | smallest | smallest | smallest | smallest | smallest | smallest |
| **Compression, small inputs** |  |  |  |  |  |  |  |  |  |
| 4 KB, level 1 | 1.95× | 1.60× | 1.72× | 1.69× | 1.85× | 1.83× | 1.81× | 1.49× | 1.66× |
| 1 KB, level 1 | 2.75× | 2.63× | 2.66× | 2.65× | 2.72× | 2.71× | 2.60× | 2.51× | 2.64× |
| 256 bytes, level 1 | 2.74× | 2.65× | 2.67× | 2.63× | 2.65× | 2.62× | 2.55× | 2.48× | 2.67× |
| 64 bytes, level 1 | 2.14× | 2.24× | 2.22× | 2.33× | 2.42× | 2.22× | 2.27× | 2.14× | 2.27× |
| 4 KB, level 8 | 4.30× | 4.22× | 4.06× | 3.90× | 4.74× | 4.62× | 4.53× | 4.25× | 4.70× |
| 1 KB, level 8 | >100× | >100× | >100× | >100× | >100× | >100× | >100× | >100× | >100× |
| 256 bytes, level 8 | >100× | >100× | >100× | >100× | >100× | >100× | >100× | >100× | >100× |
| 64 bytes, level 8 | >100× | >100× | >100× | >100× | >100× | >100× | >100× | >100× | >100× |
| 4 KB, level 9 | 1.99× | 1.93× | 1.93× | 1.89× | 2.00× | 2.01× | 1.95× | 1.81× | 2.05× |
| 1 KB, level 9 | >100× | >100× | >100× | >100× | >100× | >100× | >100× | >100× | >100× |
| 256 bytes, level 9 | >100× | >100× | >100× | >100× | >100× | >100× | >100× | >100× | >100× |
| 64 bytes, level 9 | >100× | >100× | >100× | >100× | >100× | >100× | >100× | >100× | >100× |
| 4 KB, level 10 | 4.10× | 3.23× | 3.86× | 5.16× | 4.64× | 4.59× | 4.85× | 4.17× | 5.08× |
| 1 KB, level 10 | smallest | smallest | smallest | smallest | smallest | smallest | smallest | smallest | smallest |
| 256 bytes, level 10 | smallest | smallest | smallest | smallest | smallest | smallest | smallest | smallest | smallest |
| 64 bytes, level 10 | 16.3× | 12.6× | 13.6× | 15.6× | 21.7× | 19.7× | 21.0× | 17.9× | 22.3× |
| **Checksums** |  |  |  |  |  |  |  |  |  |
| CRC-32, 1 MB | 1.00× | 1.00× | 1.00× | 1.00× | 1.00× | 1.00× | **0.94×** | 0.99× | 1.00× |
| CRC-32, 1 KB | 1.03× | 1.03× | 1.05× | 1.01× | 1.02× | 1.02× | 1.03× | 1.07× | **0.78×** |
| CRC-32, 64 bytes | 1.21× | 1.20× | 1.18× | 1.09× | 1.15× | 1.40× | 1.28× | 1.16× | **0.70×** |
| CRC-32, 1 to 1024 bytes | 1.36× | 1.39× | 1.31× | 1.23× | 1.27× | 1.39× | 1.37× | 1.29× | **0.86×** |
| CRC-32, 1 to 64 bytes | 2.80× | 3.26× | 2.59× | 1.29× | 1.24× | 3.45× | 3.10× | 2.39× | **0.91×** |
| Adler-32, 1 MB | 1.01× | 1.16× | 1.16× | 1.01× | 1.24× | 1.29× | 1.31× | 1.22× | 1.12× |
| Adler-32, 1 KB | **0.89×** | 1.08× | 1.10× | 0.98× | 1.00× | 1.12× | 1.12× | 1.10× | 1.05× |
| Adler-32, 64 bytes | 1.10× | **0.86×** | 1.20× | 1.12× | 1.03× | 1.16× | 1.29× | 1.22× | 1.07× |
| Adler-32, 1 to 1024 bytes | 1.40× | 1.53× | 2.16× | 1.42× | 1.03× | 1.43× | 1.50× | 2.35× | 1.45× |
| Adler-32, 1 to 64 bytes | 1.19× | 3.07× | 4.31× | 2.45× | 1.90× | 2.80× | 2.83× | 3.14× | 2.23× |

| Times as fast as the best other library | Apple M4 | Apple M1 | Neoverse V3 | Neoverse N2 | Cortex-A76 | Cortex-A72 |
|---|---:|---:|---:|---:|---:|---:|
| **Decompression** |  |  |  |  |  |  |
| Files of 1 MB | 1.50× | 1.48× | 1.36× | 1.27× | 1.02× | **0.97×** |
| 64 KB | 1.70× | 1.70× | 1.24× | 1.23× | 1.06× | 1.03× |
| 4 KB | 1.41× | 1.28× | 1.11× | 1.10× | 1.09× | 1.02× |
| 1 KB | 1.37× | 1.31× | 1.35× | 1.32× | 1.29× | 1.23× |
| 256 bytes | 1.91× | 1.79× | 1.75× | 1.71× | 1.71× | 1.59× |
| 64 bytes | 2.24× | 2.18× | 2.09× | 2.12× | 2.09× | 1.83× |
| **Decompression in pieces** |  |  |  |  |  |  |
| Pieces of 64 KB | 2.50× | 2.29× | 1.72× | 1.48× | 1.38× | 1.09× |
| Pieces of 4 KB | 2.63× | 2.34× | 1.60× | 1.52× | 1.64× | 1.19× |
| Pieces of 1 KB | 1.88× | 1.66× | 1.64× | 1.55× | 1.68× | 1.20× |
| **Compression, files of 1 MB** |  |  |  |  |  |  |
| Level 1 | 3.84× | 3.57× | 2.40× | 2.29× | 2.35× | 1.73× |
| Level 2 | 4.22× | 3.91× | 2.79× | 3.00× | 2.94× | 2.45× |
| Level 3 | 4.06× | 3.89× | 2.62× | 2.84× | 2.83× | 2.42× |
| Level 4 | 4.63× | 4.44× | 3.02× | 2.85× | 2.93× | 2.27× |
| Level 5 | 11.0× | 11.0× | 8.11× | 7.74× | 8.37× | 6.94× |
| Level 6 | 9.55× | 9.62× | 7.17× | 6.68× | 7.29× | 5.94× |
| Level 7 | 7.60× | 7.67× | 5.77× | 5.16× | 5.66× | 4.38× |
| Level 8 | 6.13× | 6.19× | 4.67× | 4.08× | 4.53× | 3.17× |
| Level 9 | 2.85× | 2.87× | 2.18× | 2.13× | 1.72× | 1.26× |
| Level 10 | smallest | smallest | smallest | smallest | smallest | smallest |
| **Compression, small inputs** |  |  |  |  |  |  |
| 4 KB, level 1 | 2.38× | 2.27× | 1.60× | 1.61× | 1.61× | 1.34× |
| 1 KB, level 1 | 3.17× | 3.07× | 2.25× | 2.34× | 2.50× | 2.06× |
| 256 bytes, level 1 | 3.00× | 3.03× | 2.28× | 2.29× | 2.45× | 2.15× |
| 64 bytes, level 1 | 2.67× | 2.60× | 2.48× | 2.44× | 2.62× | 2.59× |
| 4 KB, level 8 | 4.00× | 4.30× | 3.04× | 3.08× | 3.52× | 2.78× |
| 1 KB, level 8 | >100× | >100× | >100× | >100× | >100× | >100× |
| 256 bytes, level 8 | >100× | >100× | >100× | >100× | >100× | >100× |
| 64 bytes, level 8 | >100× | >100× | >100× | >100× | >100× | >100× |
| 4 KB, level 9 | 1.75× | 1.89× | 1.43× | 1.54× | 1.69× | 1.35× |
| 1 KB, level 9 | >100× | >100× | >100× | >100× | >100× | >100× |
| 256 bytes, level 9 | >100× | >100× | >100× | >100× | >100× | >100× |
| 64 bytes, level 9 | >100× | >100× | >100× | >100× | >100× | >100× |
| 4 KB, level 10 | 5.07× | 4.87× | 4.90× | 4.12× | 4.36× | 4.26× |
| 1 KB, level 10 | smallest | smallest | smallest | smallest | smallest | smallest |
| 256 bytes, level 10 | smallest | smallest | smallest | smallest | smallest | smallest |
| 64 bytes, level 10 | 20.0× | 19.4× | 17.8× | 16.6× | 20.5× | 29.6× |
| **Checksums** |  |  |  |  |  |  |
| CRC-32, 1 MB | 1.06× | 0.99× | 1.26× | 1.45× | 1.47× | 1.10× |
| CRC-32, 1 KB | 1.03× | **0.92×** | 1.30× | 1.20× | 1.06× | 1.17× |
| CRC-32, 64 bytes | 1.14× | 1.16× | 1.36× | 1.03× | 1.07× | 1.06× |
| CRC-32, 1 to 1024 bytes | 1.67× | 1.59× | 1.28× | 1.17× | 1.09× | 1.05× |
| CRC-32, 1 to 64 bytes | 2.66× | 2.51× | 1.63× | 1.61× | 1.38× | 1.23× |
| Adler-32, 1 MB | 1.38× | 1.38× | 1.35× | 1.27× | 1.27× | 1.00× |
| Adler-32, 1 KB | 1.14× | 1.03× | 1.24× | 1.04× | 0.99× | **0.96×** |
| Adler-32, 64 bytes | 1.27× | 1.27× | 1.21× | 1.07× | **0.95×** | 1.03× |
| Adler-32, 1 to 1024 bytes | 1.54× | 1.50× | 1.43× | 1.40× | 1.40× | 1.14× |
| Adler-32, 1 to 64 bytes | 2.40× | 2.39× | 2.17× | 1.89× | 2.06× | 1.47× |
<!-- end -->

</details>

**Bold** in the table is a loss. Less than 3% in either direction is a tie, because that much can come from where the code happens to lie in memory. "Smallest" means that no other library in this test makes output that is as small, so there is nothing to compare the speed with.

A win at a level doesn't mean that nothing is faster: with small inputs, and on some CPUs with files of 1 MB, some other libraries are faster with larger output. The first part of the list above has those cases, too.

## Direct Comparisons at Every Level

<!-- cpus.py average -->
The average of all 15 CPUs, in which each one counts the same (geometric mean):

<picture><source media="(prefers-color-scheme: dark)" srcset="docs/average-dark.svg"><img alt="Average of all CPUs: speed and ratio of every level, and speed of decompression for each size, of zmash and other libraries" src="docs/average.svg"></picture>
<!-- end -->

Compression on each of them:

<!-- cpus.py levels -->
<picture><source media="(prefers-color-scheme: dark)" srcset="docs/levels-dark.svg"><img alt="Speed and ratio of every level of zmash and other libraries, with a chart for each CPU" src="docs/levels.svg"></picture>

<picture><source media="(prefers-color-scheme: dark)" srcset="docs/levels-more-dark.svg"><img alt="Speed and ratio of every level of zmash and other libraries, with a chart for each CPU" src="docs/levels-more.svg"></picture>
<!-- end -->

Files of 1 MB, sorted by the size of the output:

<!-- cpus.py level table -->
| MB/s | Ratio | Ryzen 7 9800X3D | EPYC 9V45 | EPYC 9V74 | EPYC 7763 | Core i5-12400T | Xeon 6975P-C | Xeon 8573C | Xeon 8370C | Core i7-8700B | Apple M4 | Apple M1 | Neoverse V3 | Neoverse N2 | Cortex-A76 | Cortex-A72 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| libslz, level 1 | 1.892 | 927 | 616 | 554 | 528 | 707 | 636 | 551 | 524 | 486 | 949 | 669 | 684 | 640 | 363 | 172 |
| ISA-L, level 0 | 2.153 | 892 | 602 | 524 | 466 | 641 | 601 | 514 | 499 | 486 | 548 | 382 | 453 | 418 | 230 | 108 |
| zlib-ng, level 1 | 2.429 | 404 | 268 | 249 | 240 | 289 | 270 | 229 | 228 | 216 | 404 | 299 | 326 | 292 | 174 | 84 |
| ISA-L, level 1 | 2.450 | 889 | 599 | 532 | 473 | 661 | 653 | 556 | 480 | 439 | 396 | 293 | 256 | 244 | 131 | 76 |
| libdeflate + PRs, level 1 | 2.490 | 913 | 621 | 539 | 503 | 687 | 646 | 546 | 503 | 472 | 863 | 620 | 619 | 550 | 296 | 124 |
| ISA-L, level 2 | 2.503 | 847 | 570 | 504 | 459 | 630 | 614 | 522 | 454 | 428 | 353 | 263 | 254 | 241 | 129 | 71 |
| **zmash, level 1** | 2.509 | **1,294** | **861** | **694** | **623** | **925** | **871** | **738** | **606** | **547** | **1,306** | **900** | **669** | **577** | **327** | **121** |
| ISA-L, level 3 | 2.537 | 544 | 361 | 285 | 207 | 323 | 461 | 385 | 232 | 154 | 245 | 170 | 173 | 146 | 79 | 38 |
| zlib-ng, level 2 | 2.583 | 256 | 174 | 151 | 144 | 195 | 181 | 153 | 147 | 134 | 276 | 193 | 209 | 188 | 111 | 51 |
| libdeflate, level 1 | 2.585 | 328 | 228 | 217 | 209 | 250 | 244 | 206 | 207 | 185 | 340 | 252 | 279 | 252 | 139 | 70 |
| **zmash, level 2** | 2.611 | **1,115** | **751** | **603** | **543** | **802** | **754** | **640** | **532** | **484** | **1,119** | **776** | **581** | **509** | **288** | **107** |
| zlib-ng, level 3 | 2.643 | 232 | 158 | 149 | 137 | 175 | 165 | 141 | 128 | 114 | 240 | 177 | 175 | 155 | 90 | 44 |
| libdeflate + PRs, level 2 | 2.677 | 258 | 173 | 161 | 147 | 186 | 184 | 154 | 149 | 123 | 265 | 198 | 209 | 169 | 98 | 42 |
| libdeflate + PRs, level 3 | 2.707 | 231 | 153 | 142 | 130 | 169 | 163 | 137 | 133 | 111 | 239 | 178 | 184 | 151 | 88 | 38 |
| libdeflate + PRs, level 4 | 2.728 | 215 | 142 | 129 | 118 | 158 | 153 | 129 | 126 | 103 | 225 | 166 | 168 | 140 | 82 | 36 |
| zlib-ng, level 6 | 2.734 | 132 | 90 | 81 | 78 | 100 | 93 | 80 | 81 | 71 | 163 | 118 | 109 | 102 | 61 | 26 |
| **zmash, level 3** | 2.743 | **802** | **544** | **425** | **382** | **572** | **538** | **454** | **378** | **348** | **804** | **564** | **412** | **358** | **204** | **78** |
| zlib, level 6 | 2.780 | 44 | 30 | 26 | 25 | 33 | 31 | 26 | 28 | 26 | 50 | 35 | 36 | 34 | 20 | 9.0 |
| libdeflate + PRs, level 5 | 2.782 | 195 | 133 | 123 | 110 | 137 | 134 | 109 | 108 | 87 | 198 | 145 | 157 | 126 | 72 | 32 |
| zlib, level 9 | 2.803 | 21 | 14 | 12 | 12 | 15 | 14 | 12 | 12 | 12 | 26 | 18 | 17 | 16 | 9.2 | 4.3 |
| zlib-ng, level 9 | 2.810 | 59 | 41 | 37 | 36 | 47 | 43 | 36 | 37 | 36 | 79 | 57 | 51 | 49 | 30 | 13 |
| libdeflate + PRs, level 6 | 2.813 | 172 | 117 | 107 | 97 | 120 | 115 | 95 | 95 | 75 | 173 | 128 | 136 | 111 | 63 | 29 |
| libdeflate + PRs, level 7 | 2.827 | 140 | 96 | 89 | 80 | 101 | 98 | 80 | 79 | 62 | 138 | 103 | 108 | 91 | 53 | 24 |
| libdeflate + PRs, level 8 | 2.843 | 100 | 67 | 59 | 54 | 69 | 66 | 54 | 54 | 41 | 93 | 68 | 72 | 64 | 36 | 18 |
| libdeflate + PRs, level 9 | 2.844 | 86 | 57 | 50 | 46 | 60 | 56 | 46 | 46 | 34 | 79 | 57 | 60 | 55 | 31 | 16 |
| **zmash, level 4** | 2.844 | **478** | **325** | **271** | **231** | **329** | **312** | **266** | **231** | **203** | **430** | **303** | **217** | **183** | **106** | **41** |
| **zmash, level 5** | 2.857 | **412** | **281** | **230** | **193** | **281** | **266** | **227** | **197** | **171** | **364** | **258** | **184** | **152** | **87** | **34** |
| **zmash, level 6** | 2.875 | **372** | **252** | **205** | **169** | **249** | **235** | **201** | **176** | **148** | **317** | **226** | **163** | **131** | **76** | **29** |
| **zmash, level 7** | 2.883 | **303** | **206** | **165** | **133** | **200** | **189** | **161** | **142** | **114** | **252** | **180** | **131** | **101** | **59** | **21** |
| **zmash, level 8** | 2.889 | **242** | **165** | **133** | **106** | **161** | **152** | **130** | **116** | **92** | **203** | **146** | **106** | **80** | **47** | **15** |
| libdeflate + PRs, level 10 | 2.928 | 31 | 21 | 18 | 17 | 20 | 20 | 17 | 15 | 12 | 33 | 24 | 23 | 20 | 10 | 4.9 |
| **zmash, level 9** | 2.931 | **75** | **50** | **40** | **34** | **42** | **41** | **34** | **31** | **25** | **71** | **50** | **37** | **31** | **13** | **4.4** |
| libdeflate + PRs, level 11 | 2.934 | 24 | 16 | 14 | 13 | 16 | 15 | 13 | 12 | 9.0 | 25 | 17 | 17 | 14 | 7.7 | 3.5 |
| libdeflate + PRs, level 12 | 2.934 | 19 | 13 | 11 | 10 | 12 | 12 | 10 | 9.3 | 6.5 | 20 | 14 | 13 | 11 | 6.0 | 2.8 |
| Zopfli, level 15 | 2.940 | 0.51 | 0.44 | 0.33 | 0.26 | 0.36 | 0.33 | 0.27 | 0.26 | 0.23 | 0.54 | 0.38 | 0.41 | 0.33 | 0.17 | 0.08 |
| ECT, level 9 | 2.943 | 0.92 | 0.77 | 0.62 | 0.33 | 0.61 | 0.58 | 0.48 | 0.48 | 0.47 | 0.77 | 0.55 | 0.75 | 0.59 | 0.28 | 0.15 |
| **zmash, level 10** | 2.947 | **3.0** | **2.0** | **1.8** | **1.6** | **2.2** | **2.0** | **1.7** | **1.4** | **1.2** | **3.5** | **2.4** | **2.3** | **1.8** | **1.0** | **0.45** |
<!-- end -->

### One file at a time

The numbers above add up the times of 12 files, so files that take long count most, and those are the ones that hardly get smaller. Here, each of the 12 files counts alone. The best settings of the other libraries are those that no other of their settings beats in both speed and size. Beside each of them stands the fastest level of zmash whose output is as small, or at most 0.1% larger. The first tables have the lowest number for each file, that is the setting where zmash looks worst. Where only level 10 is as small, it is tiny.

<!-- cpus.py files -->
| The worst case of each file | Ryzen 7 9800X3D | EPYC 9V45 | EPYC 9V74 | EPYC 7763 | Core i5-12400T | Xeon 6975P-C | Xeon 8573C | Xeon 8370C | Core i7-8700B |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `dickens` | **0.11×** | **0.11×** | **0.11×** | **0.11×** | **0.12×** | **0.11×** | **0.11×** | **0.10×** | **0.12×** |
| `mozilla` | **0.13×** | **0.12×** | **0.13×** | **0.13×** | **0.15×** | **0.14×** | **0.14×** | **0.12×** | **0.13×** |
| `mr` | **0.88×** | **0.91×** | **0.86×** | **0.76×** | **0.84×** | **0.92×** | **0.89×** | **0.79×** | **0.73×** |
| `nci` | **0.18×** | **0.16×** | **0.19×** | **0.19×** | **0.21×** | **0.19×** | **0.19×** | **0.18×** | **0.21×** |
| `ooffice` | **0.12×** | **0.11×** | **0.11×** | **0.11×** | **0.13×** | **0.12×** | **0.12×** | **0.11×** | **0.09×** |
| `osdb` | **0.087×** | **0.08×** | **0.088×** | **0.087×** | **0.1×** | **0.092×** | **0.091×** | **0.082×** | **0.093×** |
| `reymont` | **0.12×** | **0.11×** | **0.12×** | **0.11×** | **0.13×** | **0.12×** | **0.12×** | **0.11×** | **0.12×** |
| `samba` | **0.075×** | **0.07×** | **0.081×** | **0.081×** | **0.087×** | **0.082×** | **0.08×** | **0.071×** | **0.088×** |
| `sao` | 0.97× | 0.98× | **0.91×** | **0.87×** | **0.92×** | **0.93×** | **0.92×** | **0.87×** | **0.92×** |
| `webster` | **0.12×** | **0.11×** | **0.12×** | **0.11×** | **0.13×** | **0.12×** | **0.12×** | **0.11×** | **0.11×** |
| `x-ray` | **0.91×** | **0.94×** | **0.87×** | **0.83×** | **0.81×** | **0.74×** | **0.74×** | **0.80×** | **0.86×** |
| `xml` | **0.18×** | **0.17×** | **0.18×** | **0.18×** | **0.21×** | **0.19×** | **0.19×** | **0.17×** | **0.17×** |

| The worst case of each file | Apple M4 | Apple M1 | Neoverse V3 | Neoverse N2 | Cortex-A76 | Cortex-A72 |
|---|---:|---:|---:|---:|---:|---:|
| `dickens` | **0.12×** | **0.12×** | **0.12×** | **0.10×** | **0.11×** | **0.12×** |
| `mozilla` | **0.14×** | **0.14×** | **0.14×** | **0.13×** | **0.14×** | **0.13×** |
| `mr` | **0.93×** | **0.94×** | **0.67×** | **0.65×** | **0.66×** | **0.54×** |
| `nci` | **0.21×** | **0.21×** | **0.20×** | **0.19×** | **0.22×** | **0.19×** |
| `ooffice` | **0.12×** | **0.12×** | **0.12×** | **0.11×** | **0.11×** | **0.11×** |
| `osdb` | **0.098×** | **0.091×** | **0.089×** | **0.084×** | **0.092×** | **0.091×** |
| `reymont` | **0.14×** | **0.13×** | **0.13×** | **0.11×** | **0.12×** | **0.13×** |
| `samba` | **0.087×** | **0.082×** | **0.081×** | **0.077×** | **0.081×** | **0.081×** |
| `sao` | 1.09× | 1.07× | **0.83×** | **0.85×** | **0.77×** | **0.57×** |
| `webster` | **0.14×** | **0.13×** | **0.13×** | **0.11×** | **0.12×** | **0.12×** |
| `x-ray` | 1.19× | 1.16× | **0.77×** | **0.76×** | **0.55×** | **0.42×** |
| `xml` | **0.23×** | **0.22×** | **0.19×** | **0.17×** | **0.15×** | **0.10×** |

<details><summary>All 74 settings that are faster somewhere, and zmash's level in brackets</summary>

| File | Faster setting | Ratio | Ryzen 7 9800X3D | EPYC 9V45 | EPYC 9V74 | EPYC 7763 | Core i5-12400T | Xeon 6975P-C | Xeon 8573C | Xeon 8370C | Core i7-8700B | Apple M4 | Apple M1 | Neoverse V3 | Neoverse N2 | Cortex-A76 | Cortex-A72 |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `dickens` | libdeflate + PRs -11 | 2.75 | 0.14× (10) | 0.13× (10) | 0.13× (10) | 0.13× (10) | 0.14× (10) | 0.14× (10) | 0.14× (10) | 0.13× (10) | 0.14× (10) | 0.15× (10) | 0.14× (10) | 0.15× (10) | 0.13× (10) | 0.13× (10) | 0.15× (10) |
| `dickens` | libdeflate + PRs -10 | 2.74 | 0.11× (10) | 0.11× (10) | 0.11× (10) | 0.11× (10) | 0.12× (10) | 0.11× (10) | 0.11× (10) | 0.10× (10) | 0.12× (10) | 0.12× (10) | 0.12× (10) | 0.12× (10) | 0.10× (10) | 0.11× (10) | 0.12× (10) |
| `mozilla` | libdeflate + PRs -12 | 3.60 | 0.16× (10) | 0.15× (10) | 0.16× (10) | 0.16× (10) | 0.18× (10) | 0.17× (10) | 0.17× (10) | 0.16× (10) | 0.20× (10) | 0.18× (10) | 0.18× (10) | 0.18× (10) | 0.17× (10) | 0.18× (10) | 0.18× (10) |
| `mozilla` | libdeflate + PRs -11 | 3.60 | 0.13× (10) | 0.12× (10) | 0.13× (10) | 0.13× (10) | 0.15× (10) | 0.14× (10) | 0.14× (10) | 0.12× (10) | 0.13× (10) | 0.14× (10) | 0.14× (10) | 0.14× (10) | 0.13× (10) | 0.14× (10) | 0.13× (10) |
| `mozilla` | libdeflate + PRs -6 | 3.46 |  |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.87× (6) |
| `mozilla` | libdeflate + PRs -4 | 3.38 |  |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.93× (4) |
| `mozilla` | libdeflate + PRs -1 | 3.04 |  |  |  |  |  |  |  | 1.00× (2) | 0.94× (2) |  |  | 0.83× (2) | 0.80× (2) | 0.85× (2) | 0.73× (2) |
| `mozilla` | ISA-L -0 | 2.64 |  |  |  |  |  |  |  |  | 0.94× (1) |  |  |  |  |  |  |
| `mozilla` | libslz -1 | 2.39 |  |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.69× (1) |
| `mr` | libdeflate + PRs -10 | 2.78 |  |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.81× (9) |
| `mr` | zlib-ng -3 | 2.64 |  |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.90× (4) |
| `mr` | libdeflate + PRs -1 | 2.55 |  |  |  |  |  |  |  |  |  |  |  | 0.99× (2) | 0.96× (2) |  | 0.92× (2) |
| `mr` | libslz -1 | 1.30 | 0.88× (1) | 0.91× (1) | 0.86× (1) | 0.76× (1) | 0.84× (1) | 0.92× (1) | 0.89× (1) | 0.79× (1) | 0.73× (1) | 0.93× (1) | 0.94× (1) | 0.67× (1) | 0.65× (1) | 0.66× (1) | 0.54× (1) |
| `nci` | libdeflate + PRs -11 | 11.63 | 0.18× (10) | 0.16× (10) | 0.19× (10) | 0.19× (10) | 0.21× (10) | 0.19× (10) | 0.19× (10) | 0.18× (10) | 0.21× (10) | 0.21× (10) | 0.21× (10) | 0.20× (10) | 0.19× (10) | 0.22× (10) | 0.19× (10) |
| `nci` | libdeflate + PRs -8 | 10.80 |  |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.98× (5) |
| `nci` | libdeflate + PRs -7 | 10.52 |  |  |  |  |  |  |  |  |  |  |  | 0.94× (4) | 0.96× (4) | 0.96× (4) | 0.87× (4) |
| `nci` | libdeflate + PRs -6 | 10.32 | 0.99× (4) | 1.00× (4) | 0.96× (4) | 0.94× (4) |  |  |  | 0.97× (4) |  | 0.93× (4) | 0.91× (4) | 0.71× (4) | 0.76× (4) | 0.75× (4) | 0.71× (4) |
| `nci` | zlib-ng -6 | 10.12 |  |  |  |  |  |  |  | 0.94× (4) | 0.96× (4) |  |  |  | 0.71× (4) | 0.73× (4) | 0.68× (4) |
| `nci` | libdeflate + PRs -5 | 9.82 | 0.81× (4) | 0.82× (4) | 0.80× (4) | 0.80× (4) | 0.85× (4) | 0.83× (4) | 0.84× (4) | 0.80× (4) | 0.86× (4) | 0.77× (4) | 0.76× (4) | 0.59× (4) | 0.65× (4) | 0.65× (4) | 0.61× (4) |
| `nci` | libdeflate + PRs -4 | 9.31 | 0.71× (4) | 0.73× (4) | 0.72× (4) | 0.75× (4) | 0.71× (4) | 0.70× (4) | 0.69× (4) | 0.67× (4) | 0.67× (4) | 0.66× (4) | 0.62× (4) | 0.54× (4) | 0.58× (4) | 0.55× (4) | 0.53× (4) |
| `nci` | libdeflate + PRs -3 | 8.95 | 0.64× (4) | 0.66× (4) | 0.65× (4) | 0.69× (4) | 0.65× (4) | 0.64× (4) | 0.63× (4) | 0.63× (4) | 0.64× (4) |  |  |  |  |  |  |
| `nci` | zlib-ng -2 | 8.10 |  |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.93× (1) |
| `nci` | ISA-L -2 | 7.98 | 0.77× (1) | 0.77× (2) | 0.65× (1) | 0.65× (1) | 0.74× (1) | 0.72× (3) | 0.73× (3) | 0.67× (2) | 0.66× (2) |  |  |  |  |  |  |
| `nci` | libdeflate + PRs -1 | 7.93 | 0.74× (1) | 0.73× (2) | 0.61× (1) | 0.62× (1) | 0.70× (1) | 0.71× (3) |  | 0.61× (2) | 0.59× (2) | 0.72× (1) | 0.69× (1) | 0.51× (1) | 0.49× (1) | 0.51× (1) | 0.45× (1) |
| `nci` | ISA-L -1 | 7.91 |  |  |  |  |  |  | 0.72× (3) |  |  |  |  |  |  |  |  |
| `nci` | ISA-L -0 | 6.70 |  |  |  |  |  |  |  | 0.60× (2) | 0.58× (2) |  |  |  |  |  |  |
| `ooffice` | libdeflate + PRs -12 | 1.95 | 0.12× (10) | 0.11× (10) | 0.11× (10) | 0.11× (10) | 0.13× (10) | 0.12× (10) | 0.12× (10) | 0.11× (10) | 0.09× (10) | 0.12× (10) | 0.12× (10) | 0.12× (10) | 0.11× (10) | 0.11× (10) | 0.11× (10) |
| `ooffice` | libdeflate + PRs -11 | 1.95 |  |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.83× (9) |
| `ooffice` | libdeflate + PRs -10 | 1.95 |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.92× (9) | 0.67× (9) |
| `ooffice` | ISA-L -2 | 1.76 |  |  |  |  |  |  |  |  | 0.99× (3) |  |  |  |  |  |  |
| `ooffice` | libdeflate + PRs -1 | 1.74 |  |  | 0.99× (3) | 0.92× (3) |  |  |  | 0.91× (3) | 0.89× (3) |  |  | 0.80× (3) | 0.80× (3) | 0.84× (3) | 0.75× (3) |
| `ooffice` | ISA-L -1 | 1.73 |  |  | 0.95× (3) |  |  | 0.97× (3) | 0.95× (3) |  |  |  |  |  |  |  |  |
| `osdb` | libdeflate + PRs -11 | 2.77 | 0.11× (10) | 0.10× (10) | 0.11× (10) | 0.11× (10) | 0.12× (10) | 0.12× (10) | 0.12× (10) | 0.10× (10) | 0.12× (10) | 0.12× (10) | 0.12× (10) | 0.12× (10) | 0.11× (10) | 0.12× (10) | 0.12× (10) |
| `osdb` | libdeflate + PRs -10 | 2.77 | 0.087× (10) | 0.08× (10) | 0.088× (10) | 0.087× (10) | 0.1× (10) | 0.092× (10) | 0.091× (10) | 0.082× (10) | 0.093× (10) | 0.098× (10) | 0.091× (10) | 0.089× (10) | 0.084× (10) | 0.092× (10) | 0.091× (10) |
| `osdb` | libdeflate + PRs -9 | 2.74 |  |  |  |  |  |  |  |  |  |  |  | 0.84× (7) | 0.78× (7) |  |  |
| `osdb` | libdeflate + PRs -8 | 2.74 |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.81× (7) | 0.64× (7) |
| `osdb` | libdeflate + PRs -7 | 2.74 |  |  |  |  |  |  |  |  |  |  |  | 0.73× (7) | 0.71× (7) | 0.74× (7) | 0.60× (7) |
| `osdb` | libdeflate + PRs -6 | 2.73 |  |  |  |  |  |  |  |  |  |  |  | 0.71× (7) | 0.70× (7) |  | 0.60× (7) |
| `osdb` | libdeflate + PRs -5 | 2.73 |  |  |  |  |  |  |  |  |  |  | 0.99× (7) | 0.68× (7) | 0.66× (7) | 0.70× (7) | 0.57× (7) |
| `osdb` | zlib-ng -6 | 2.72 |  |  |  |  |  |  |  |  |  |  |  |  | 0.86× (6) | 0.86× (6) | 0.72× (6) |
| `osdb` | libslz -1 | 1.97 |  |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.96× (1) |
| `reymont` | libdeflate + PRs -12 | 3.94 | 0.13× (10) | 0.12× (10) | 0.14× (10) | 0.13× (10) | 0.15× (10) | 0.14× (10) | 0.14× (10) | 0.13× (10) | 0.13× (10) | 0.16× (10) | 0.15× (10) | 0.15× (10) | 0.14× (10) | 0.15× (10) | 0.15× (10) |
| `reymont` | libdeflate + PRs -11 | 3.94 | 0.13× (10) |  | 0.14× (10) | 0.13× (10) | 0.15× (10) | 0.14× (10) | 0.14× (10) | 0.13× (10) | 0.13× (10) | 0.16× (10) | 0.15× (10) | 0.15× (10) | 0.13× (10) | 0.15× (10) | 0.15× (10) |
| `reymont` | libdeflate + PRs -10 | 3.94 | 0.12× (10) | 0.11× (10) | 0.12× (10) | 0.11× (10) | 0.13× (10) | 0.12× (10) | 0.12× (10) | 0.11× (10) | 0.12× (10) | 0.14× (10) | 0.13× (10) | 0.13× (10) | 0.11× (10) | 0.12× (10) | 0.13× (10) |
| `reymont` | libdeflate + PRs -1 | 2.83 |  |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.88× (1) |
| `reymont` | ISA-L -0 | 2.59 |  |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.83× (1) |
| `samba` | libdeflate + PRs -11 | 8.32 | 0.095× (10) | 0.087× (10) | 0.10× (10) | 0.10× (10) | 0.11× (10) | 0.10× (10) | 0.099× (10) | 0.089× (10) | 0.10× (10) | 0.11× (10) | 0.10× (10) | 0.10× (10) | 0.098× (10) | 0.10× (10) | 0.11× (10) |
| `samba` | libdeflate + PRs -10 | 8.31 | 0.075× (10) | 0.07× (10) | 0.081× (10) | 0.081× (10) | 0.087× (10) | 0.082× (10) | 0.08× (10) | 0.071× (10) | 0.088× (10) | 0.087× (10) | 0.082× (10) | 0.081× (10) | 0.077× (10) | 0.081× (10) | 0.081× (10) |
| `samba` | libdeflate + PRs -1 | 5.69 |  | 0.97× (1) | 0.84× (1) | 0.84× (1) | 0.97× (1) | 0.98× (1) | 0.99× (1) | 0.84× (1) | 0.78× (1) |  | 1.00× (1) | 0.65× (1) | 0.62× (1) | 0.63× (1) | 0.57× (1) |
| `samba` | ISA-L -0 | 4.50 |  |  |  |  |  |  |  | 0.83× (1) | 0.76× (1) |  |  |  |  |  |  |
| `sao` | libdeflate + PRs -11 | 1.37 |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.95× (9) | 0.73× (9) |
| `sao` | libdeflate + PRs -10 | 1.37 |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.77× (9) | 0.57× (9) |
| `sao` | ISA-L -2 | 1.27 |  |  | 0.99× (3) | 0.98× (3) |  | 0.98× (3) | 0.97× (3) | 0.94× (3) |  |  |  |  |  |  |  |
| `sao` | libdeflate + PRs -1 | 1.27 | 0.97× (3) | 0.98× (3) | 0.91× (3) | 0.87× (3) | 0.92× (3) | 0.93× (3) | 0.92× (3) | 0.87× (3) | 0.92× (3) |  |  | 0.83× (3) | 0.85× (3) | 0.92× (3) | 0.82× (3) |
| `webster` | libdeflate + PRs -11 | 3.51 | 0.14× (10) | 0.13× (10) | 0.14× (10) | 0.14× (10) | 0.16× (10) | 0.15× (10) | 0.15× (10) | 0.13× (10) | 0.14× (10) | 0.17× (10) | 0.16× (10) | 0.16× (10) | 0.14× (10) | 0.15× (10) | 0.15× (10) |
| `webster` | libdeflate + PRs -10 | 3.50 | 0.12× (10) | 0.11× (10) | 0.12× (10) | 0.11× (10) | 0.13× (10) | 0.12× (10) | 0.12× (10) | 0.11× (10) | 0.11× (10) | 0.14× (10) | 0.13× (10) | 0.13× (10) | 0.11× (10) | 0.12× (10) | 0.12× (10) |
| `webster` | libdeflate + PRs -1 | 2.80 |  |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.98× (1) |
| `x-ray` | libdeflate + PRs -12 | 1.41 |  |  |  |  |  |  |  |  |  |  |  |  | 1.00× (9) | 0.73× (9) |  |
| `x-ray` | libdeflate + PRs -11 | 1.41 |  |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.57× (9) |
| `x-ray` | libdeflate + PRs -10 | 1.41 |  |  |  |  |  |  |  |  | 0.94× (9) |  |  | 0.77× (9) | 0.76× (9) | 0.55× (9) | 0.42× (9) |
| `x-ray` | ISA-L -2 | 1.27 | 0.91× (3) | 0.94× (3) | 0.87× (3) | 0.83× (3) | 0.81× (3) | 0.74× (3) | 0.74× (3) | 0.80× (3) | 0.86× (3) |  |  |  |  |  |  |
| `xml` | libdeflate + PRs -12 | 28.74 | 0.18× (10) | 0.17× (10) | 0.18× (10) | 0.18× (10) | 0.21× (10) | 0.19× (10) | 0.19× (10) | 0.17× (10) | 0.20× (10) | 0.23× (10) | 0.22× (10) | 0.19× (10) | 0.19× (10) | 0.21× (10) | 0.16× (10) |
| `xml` | zlib -9 | 27.81 | 0.78× (9) | 0.76× (9) | 0.75× (9) | 0.66× (9) | 0.69× (9) | 0.71× (9) | 0.70× (9) | 0.55× (9) | 0.44× (9) | 0.59× (9) | 0.56× (9) | 0.51× (9) | 0.44× (9) | 0.39× (9) | 0.30× (9) |
| `xml` | zlib-ng -9 | 27.80 | 0.30× (9) | 0.29× (9) | 0.26× (9) | 0.24× (9) | 0.23× (9) | 0.23× (9) | 0.23× (9) | 0.20× (9) | 0.17× (9) | 0.26× (9) | 0.23× (9) | 0.19× (9) | 0.17× (9) | 0.15× (9) | 0.10× (9) |
| `xml` | libdeflate + PRs -9 | 27.76 | 0.29× (9) |  |  |  |  |  |  |  |  |  |  |  |  |  |  |
| `xml` | libdeflate + PRs -8 | 27.43 | 0.24× (9) | 0.24× (9) | 0.22× (9) | 0.22× (9) | 0.21× (9) | 0.20× (9) | 0.21× (9) | 0.19× (9) |  |  |  | 0.19× (9) |  |  |  |
| `xml` | libdeflate + PRs -4 | 18.87 |  |  |  |  |  |  |  |  |  |  | 1.00× (2) |  |  |  |  |
| `xml` | zlib-ng -3 | 16.32 | 0.67× (2) | 0.67× (2) | 0.70× (2) | 0.72× (2) | 0.68× (2) | 0.68× (2) | 0.67× (2) | 0.73× (2) | 0.70× (2) | 0.68× (2) | 0.69× (2) | 0.70× (2) | 0.73× (2) | 0.71× (2) | 0.73× (2) |
| `xml` | zlib-ng -2 | 13.62 | 0.87× (1) | 0.83× (1) | 0.84× (1) | 0.78× (1) | 0.83× (1) | 0.84× (1) | 0.83× (1) | 0.80× (1) | 0.78× (1) | 0.92× (1) | 0.87× (1) | 0.59× (1) | 0.64× (1) | 0.68× (1) | 0.60× (2) |
| `xml` | zlib-ng -1 | 11.55 | 0.70× (1) | 0.69× (1) | 0.61× (1) | 0.56× (1) | 0.64× (1) | 0.68× (1) | 0.66× (1) | 0.63× (1) | 0.55× (1) | 0.76× (1) | 0.76× (1) | 0.47× (1) | 0.50× (1) | 0.50× (1) | 0.43× (2) |
| `xml` | ISA-L -2 | 11.04 | 0.54× (1) | 0.53× (1) | 0.45× (1) | 0.47× (1) | 0.50× (1) | 0.50× (1) | 0.49× (1) | 0.51× (1) | 0.41× (1) |  |  |  |  |  |  |
| `xml` | ISA-L -1 | 10.93 |  |  |  | 0.46× (1) | 0.50× (1) |  | 0.49× (1) | 0.48× (1) | 0.41× (1) |  |  |  |  |  |  |
| `xml` | libdeflate + PRs -1 | 10.84 |  |  |  |  |  |  |  |  |  | 0.61× (1) | 0.58× (1) | 0.39× (1) | 0.38× (1) | 0.40× (1) | 0.34× (2) |
| `xml` | ISA-L -0 | 9.83 | 0.53× (1) |  |  |  |  |  | 0.48× (1) | 0.44× (1) | 0.39× (1) |  |  |  |  |  |  |

</details>
<!-- end -->

## Smallest output

Level 10 beside the strongest settings of the others, for 1 MB of each file. The smallest other output is the best one of libdeflate + PRs -12, 7-Zip -10, Zultra, Zopfli -15 and ECT -9, -10060 and -30250. That last one takes about 100 times as long as level 10.

<!-- cpus.py smallest -->
With 8 of 30 files, no other library's output is smaller. On average, the output is 0.05% larger than the best of all others for each file, and at most 0.56% larger (table.csv). In total over all files, level 10's output is larger than that of ECT -30250 (by 0.02%), and smaller than that of all other settings, by 0.08% (ECT -10060) to 1.38% (Zultra -1).

| File | Ratio | zmash, level 10 | Smallest other output | Made by | Difference |
|---|---:|---:|---:|---:|---:|
| dickens | 2.752 | 381,029 | 380,643 | ECT -30250 | **+0.10%** |
| mozilla | 3.635 | 288,462 | 288,314 | ECT -30250 | **+0.05%** |
| mr | 2.814 | 372,664 | 371,816 | ECT -30250 | **+0.23%** |
| nci | 11.668 | 89,871 | 89,843 | ECT -30250 | **+0.03%** |
| ooffice | 1.952 | 537,188 | 536,678 | ECT -30250 | **+0.10%** |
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
| html | 12.036 | 87,120 | 87,196 | ECT -30250 | -0.09% |
| jsonrec | 8.216 | 127,619 | 127,395 | ECT -30250 | **+0.18%** |
| log | 5.081 | 206,374 | 206,057 | ECT -10060 | **+0.15%** |
| manual | 8.443 | 124,196 | 123,874 | ECT -30250 | **+0.26%** |
| period1000 | 171.954 | 6,098 | 6,118 | Zopfli -15 | -0.33% |
| period256 | 241.552 | 4,341 | 4,351 | ECT -10060 | -0.23% |
| period7 | 675.194 | 1,553 | 1,553 | ECT -10060 | +0.00% |
| program | 4.048 | 259,023 | 258,708 | ECT -30250 | **+0.12%** |
| python | 4.553 | 230,314 | 229,798 | ECT -30250 | **+0.22%** |
| table.csv | 7.943 | 132,019 | 131,282 | ECT -30250 | **+0.56%** |
| table.json | 15.807 | 66,336 | 66,228 | ECT -30250 | **+0.16%** |
| table.xml | 23.641 | 44,354 | 44,247 | ECT -30250 | **+0.24%** |
| words | 3.073 | 132,355 | 131,930 | ECT -30250 | **+0.32%** |
| zeros | 1015.078 | 1,033 | 1,033 | ECT -10060 | +0.00% |
<!-- end -->

The first 12 files are parts of the Silesia corpus. [bench/corpus.py](bench/corpus.py) generates the others.

## Decompression

Files of 1 MB, compressed by zlib -6:

<!-- cpus.py decoding table -->
| MB/s | Ryzen 7 9800X3D | EPYC 9V45 | EPYC 9V74 | EPYC 7763 | Core i5-12400T | Xeon 6975P-C | Xeon 8573C | Xeon 8370C | Core i7-8700B | Apple M4 | Apple M1 | Neoverse V3 | Neoverse N2 | Cortex-A76 | Cortex-A72 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| **zmash** | **2,773** | **2,333** | **1,614** | **1,191** | **2,069** | **1,948** | **1,711** | **1,439** | **1,367** | **3,320** | **2,205** | **1,622** | **1,436** | **734** | **324** |
| libdeflate + PRs | 1,667 | 1,393 | 1,100 | 895 | 1,129 | 1,178 | 1,016 | 912 | 960 | 2,217 | 1,489 | 1,188 | 1,127 | 716 | 326 |
| libdeflate | 1,420 | 1,213 | 1,004 | 874 | 1,142 | 1,086 | 922 | 910 | 966 | 1,561 | 1,161 | 1,188 | 1,129 | 716 | 334 |
| zlib-ng | 1,230 | 1,033 | 892 | 761 | 951 | 890 | 779 | 769 | 831 | 1,362 | 981 | 1,013 | 961 | 562 | 308 |
| ISA-L | 1,324 | 1,107 | 945 | 809 | 982 | 920 | 804 | 779 | 843 | 444 | 326 | 488 | 462 | 276 | 138 |
| zlib | 595 | 492 | 432 | 376 | 447 | 418 | 361 | 356 | 407 | 607 | 441 | 488 | 469 | 282 | 159 |
<!-- end -->

<details><summary>Small inputs, compressed by zlib -6 and libdeflate -12</summary>

<!-- cpus.py small decoding table -->
64 bytes:

| MB/s | Ryzen 7 9800X3D | EPYC 9V45 | EPYC 9V74 | EPYC 7763 | Core i5-12400T | Xeon 6975P-C | Xeon 8573C | Xeon 8370C | Core i7-8700B | Apple M4 | Apple M1 | Neoverse V3 | Neoverse N2 | Cortex-A76 | Cortex-A72 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| **zmash** | **639** | **531** | **442** | **357** | **471** | **447** | **381** | **324** | **292** | **786** | **503** | **543** | **468** | **271** | **137** |
| zlib-ng | 352 | 287 | 238 | 175 | 242 | 237 | 203 | 191 | 120 | 351 | 231 | 260 | 220 | 127 | 75 |
| libdeflate | 318 | 265 | 227 | 170 | 233 | 207 | 183 | 184 | 182 | 313 | 224 | 219 | 218 | 129 | 74 |
| libdeflate + PRs | 315 | 262 | 222 | 169 | 233 | 200 | 174 | 183 | 175 | 285 | 206 | 220 | 218 | 129 | 74 |
| zlib | 282 | 229 | 180 | 135 | 195 | 183 | 146 | 146 | 62 | 240 | 168 | 200 | 169 | 91 | 63 |
| ISA-L | 209 | 136 | 96 | 83 | 146 | 151 | 127 | 126 | 63 | 113 | 84 | 136 | 112 | 59 | 22 |

1 KB:

| MB/s | Ryzen 7 9800X3D | EPYC 9V45 | EPYC 9V74 | EPYC 7763 | Core i5-12400T | Xeon 6975P-C | Xeon 8573C | Xeon 8370C | Core i7-8700B | Apple M4 | Apple M1 | Neoverse V3 | Neoverse N2 | Cortex-A76 | Cortex-A72 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| **zmash** | **574** | **469** | **399** | **319** | **415** | **391** | **336** | **324** | **318** | **656** | **444** | **457** | **424** | **259** | **143** |
| libdeflate | 440 | 361 | 324 | 256 | 343 | 298 | 258 | 269 | 275 | 474 | 338 | 338 | 320 | 199 | 115 |
| libdeflate + PRs | 438 | 363 | 322 | 255 | 339 | 288 | 244 | 267 | 278 | 465 | 330 | 339 | 320 | 200 | 114 |
| zlib-ng | 383 | 308 | 267 | 213 | 277 | 265 | 225 | 218 | 197 | 427 | 285 | 313 | 278 | 160 | 92 |
| ISA-L | 343 | 267 | 244 | 195 | 258 | 244 | 209 | 203 | 180 | 197 | 139 | 222 | 195 | 113 | 59 |
| zlib | 255 | 208 | 181 | 148 | 181 | 174 | 147 | 146 | 129 | 263 | 176 | 200 | 185 | 107 | 61 |

4 KB:

| MB/s | Ryzen 7 9800X3D | EPYC 9V45 | EPYC 9V74 | EPYC 7763 | Core i5-12400T | Xeon 6975P-C | Xeon 8573C | Xeon 8370C | Core i7-8700B | Apple M4 | Apple M1 | Neoverse V3 | Neoverse N2 | Cortex-A76 | Cortex-A72 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| **zmash** | **956** | **790** | **616** | **483** | **681** | **650** | **549** | **515** | **463** | **1,199** | **736** | **656** | **611** | **378** | **211** |
| libdeflate | 737 | 600 | 545 | 452 | 561 | 519 | 443 | 454 | 469 | 849 | 575 | 592 | 556 | 348 | 205 |
| libdeflate + PRs | 733 | 599 | 552 | 454 | 562 | 516 | 431 | 451 | 471 | 842 | 567 | 594 | 557 | 348 | 206 |
| zlib-ng | 670 | 555 | 489 | 393 | 494 | 470 | 405 | 398 | 387 | 823 | 520 | 556 | 502 | 293 | 173 |
| ISA-L | 647 | 516 | 468 | 379 | 477 | 452 | 382 | 379 | 359 | 285 | 199 | 313 | 282 | 165 | 87 |
| zlib | 397 | 322 | 287 | 242 | 284 | 271 | 227 | 229 | 236 | 439 | 283 | 318 | 296 | 175 | 100 |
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
| **zmash -9** | 375 (646) | 579 (575) | **3,599** (1,995) | 5,131 (7,467) | 5,267 (-) | **503** (119) |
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
| Xeon 8370C | Ice Lake | server | AVX-512 |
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
