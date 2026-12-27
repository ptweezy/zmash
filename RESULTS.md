# Results

This page compares zmash with the fastest other libraries that compress and decompress DEFLATE, on every CPU at hand. [bench/cpus.py](bench/cpus.py) makes it from the numbers in [bench/cpus](bench/cpus). [The design](docs/design.md) explains how the library works and [how the numbers are made](docs/design.md#how-the-numbers-are-made).

- [What to improve next](#what-to-improve-next)
- [All CPUs](#all-cpus)
- [Direct Comparisons at Every Level](#direct-comparisons-at-every-level)
- [Smallest output](#smallest-output)
- [Decompression](#decompression)
- [Sequencing data](#sequencing-data)
- [Memory](#memory)
- [How to renew this page](#how-to-renew-this-page)

## What to improve next

[The goals](README.md#goals) measure zmash against the best library there is, including zmash itself. This table shows how often the best one is zmash. A case is one level with one size, or one test with [sequencing data](#sequencing-data), on one CPU, and it includes all libraries whose output is as small. [Another table](#smallest-output) shows the files where another library's output is smaller.

<!-- cpus.py goals -->
| The library to beat | is zmash itself | is another one |
|---|---:|---:|
| Speed of compression | 705 of 705 cases | 0 |
| Speed of decompression | 77 of 90 cases | 13 |
| Speed of compression, sequencing data | 157 of 162 cases | 5 |
| Speed of decompression, sequencing data | 5 of 54 cases | 49 |
| Memory | 28 of 74 cases | 46 |
<!-- end -->

The tables below list all tests, the smallest lead first. "Now" is how many times as fast zmash is as the best other library whose output is at least as small, or at most 0.1% larger. The rows "others are faster, with larger output" make the opposite comparison: they start from a level of another library and take the fastest level of zmash whose output is as small. Where only level 10 is that small, the number is tiny, because level 10 is made for size alone. A row goes away when its goal is reached on all CPUs. The rows with BAM and FASTQ, which are [sequencing data](#sequencing-data), only cover some of the CPUs.

<!-- cpus.py improve -->
### Losses: another library is faster

| | What | Where it is worst | Now | Goal | Best other library there | Next weakest |
|---:|---|---|---:|---:|---|---|
| 1 | Compression, `samba` alone: others are faster, with larger output | EPYC 9V45 | **0.07×** | 2.00× | libdeflate + PRs -10, ratio 8.31 | Xeon 8370C 0.075×, Ryzen 7 9800X3D 0.075× |
| 2 | Compression, `osdb` alone: others are faster, with larger output | EPYC 9V45 | **0.08×** | 2.00× | libdeflate + PRs -10, ratio 2.77 | Core i7-8700B 0.081×, Neoverse N2 0.083× |
| 3 | Compression, `ooffice` alone: others are faster, with larger output | Core i7-8700B | **0.095×** | 2.00× | libdeflate + PRs -12, ratio 1.95 | Xeon 8370C 0.11×, Neoverse N2 0.11× |
| 4 | Compression, `xml` alone: others are faster, with larger output | Cortex-A72 | **0.10×** | 2.00× | zlib-ng -9, ratio 27.80 | Cortex-A76 0.13×, Core i7-8700B 0.16× |
| 5 | Compression, `dickens` alone: others are faster, with larger output | Neoverse N2 | **0.10×** | 2.00× | libdeflate + PRs -10, ratio 2.74 | EPYC 9V45 0.10×, EPYC 7763 0.11× |
| 6 | Compression, `webster` alone: others are faster, with larger output | EPYC 9V45 | **0.11×** | 2.00× | libdeflate + PRs -10, ratio 3.50 | EPYC 7763 0.11×, Xeon 8370C 0.11× |
| 7 | Compression, `reymont` alone: others are faster, with larger output | EPYC 9V45 | **0.11×** | 2.00× | libdeflate + PRs -10, ratio 3.94 | Neoverse N2 0.11×, EPYC 7763 0.11× |
| 8 | Compression, `mozilla` alone: others are faster, with larger output | EPYC 9V45 | **0.12×** | 2.00× | libdeflate + PRs -11, ratio 3.60 | Xeon 8370C 0.13×, EPYC 9V74 0.13× |
| 9 | Compression, `nci` alone: others are faster, with larger output | EPYC 9V45 | **0.17×** | 2.00× | libdeflate + PRs -11, ratio 11.63 | Ryzen 7 9800X3D 0.18×, Xeon 8370C 0.18× |
| 10 | Compression, HiSeq FASTQ, blocks of 64 KB: others are faster, with larger output | Ryzen 7 9800X3D | **0.20×** | 2.00× | libdeflate + PRs -11, ratio 5.21 | Cortex-A72 0.20×, Cortex-A76 0.21× |
| 11 | Compression, NovaSeq FASTQ, blocks of 64 KB: others are faster, with larger output | Ryzen 7 9800X3D | **0.23×** | 2.00× | libdeflate + PRs -11, ratio 5.52 | Cortex-A72 0.24×, Cortex-A76 0.26× |
| 12 | Compression, `x-ray` alone: others are faster, with larger output | Cortex-A72 | **0.42×** | 2.00× | libdeflate + PRs -10, ratio 1.41 | Cortex-A76 0.54×, Core i7-8700B 0.72× |
| 13 | Compression, NovaSeq FASTQ, blocks of 64 KB, level 2 | Cortex-A72 | **0.53×** | 2.00× | libdeflate + PRs -1 | Cortex-A76 0.65×, Apple M1 0.98× |
| 14 | Compression, `mr` alone: others are faster, with larger output | Cortex-A72 | **0.54×** | 2.00× | libslz -1, ratio 1.33 | Neoverse N2 0.65×, Neoverse V3 0.66× |
| 15 | Compression, 256 bytes: others are faster, with larger output | Xeon 8370C | **0.56×** | 2.00× | ISA-L -0, ratio 1.04 | EPYC 7763 0.57×, Cortex-A72 0.57× |
| 16 | Compression, `sao` alone: others are faster, with larger output | Cortex-A72 | **0.58×** | 2.00× | libdeflate + PRs -10, ratio 1.37 | Cortex-A76 0.75×, Neoverse V3 0.83× |
| 17 | Compression, NovaSeq FASTQ, blocks of 64 KB, level 1 | Cortex-A72 | **0.65×** | 2.00× | libdeflate + PRs -1 | Cortex-A76 0.81×, Core i5-12400T 1.01× |
| 18 | Checksums, CRC-32, 64 bytes | Core i7-8700B | **0.69×** | 2.00× | libdeflate + PRs | EPYC 7763 1.00×, Neoverse N2 1.04× |
| 19 | Compression, files of 1 MB: others are faster, with larger output | Cortex-A72 | **0.71×** | 2.00× | libslz -1, ratio 1.89 | Cortex-A76 0.90×, Neoverse N2 0.90× |
| 20 | Decompression, BAM, one piece from zlib -6 | Cortex-A76 | **0.75×** | 2.00× | libdeflate + PRs | Cortex-A72 0.87×, Ryzen 7 9800X3D 0.92× |
| 21 | Checksums, CRC-32, 1 KB | Core i7-8700B | **0.77×** | 2.00× | ISA-L | Apple M1 0.93×, EPYC 7763 1.01× |
| 22 | Checksums, CRC-32, 1 to 64 bytes | Core i7-8700B | **0.78×** | 2.00× | zlib | EPYC 7763 1.09×, Core i5-12400T 1.09× |
| 23 | Decompression, BAM, blocks of 64 KB from zlib -6 | Cortex-A76 | **0.79×** | 2.00× | libdeflate + PRs | Cortex-A72 0.86×, Ryzen 7 9800X3D 0.87× |
| 24 | Compression, 4 KB: others are faster, with larger output | Cortex-A72 | **0.81×** | 2.00× | libslz -1, ratio 1.52 | Neoverse N2 0.95×, Xeon 8370C 0.95× |
| 25 | Decompression, BAM, blocks of 64 KB from libdeflate -6 | Cortex-A76 | **0.82×** | 2.00× | libdeflate + PRs | Ryzen 7 9800X3D 0.86×, Cortex-A72 0.89× |
| 26 | Decompression, NovaSeq FASTQ, one piece from zlib -6 | Cortex-A76 | **0.82×** | 2.00× | libdeflate + PRs | Apple M4 0.88×, Apple M1 0.91× |
| 27 | Checksums, CRC-32, 1 to 1024 bytes | Core i7-8700B | **0.83×** | 2.00× | libdeflate + PRs | Cortex-A72 1.06×, Cortex-A76 1.09× |
| 28 | Decompression, HiSeq FASTQ, one piece from zlib -6 | Cortex-A76 | **0.84×** | 2.00× | libdeflate + PRs | Apple M4 0.86×, Apple M1 0.90× |
| 29 | Decompression, NovaSeq FASTQ, blocks of 64 KB from zlib -6 | Cortex-A76 | **0.85×** | 2.00× | libdeflate + PRs | Apple M1 0.86×, Ryzen 7 9800X3D 0.88× |
| 30 | Compression, BAM, blocks of 64 KB: others are faster, with larger output | Cortex-A72 | **0.86×** | 2.00× | libdeflate + PRs -1, ratio 3.53 | Cortex-A76 0.95× |
| 31 | Decompression, NovaSeq FASTQ, blocks of 64 KB from libdeflate -6 | Apple M1 | **0.86×** | 2.00× | libdeflate + PRs | Cortex-A76 0.86×, Ryzen 7 9800X3D 0.86× |
| 32 | Decompression, files of 1 MB | Cortex-A76 | **0.88×** | 2.00× | libdeflate + PRs | EPYC 7763 0.98×, Cortex-A72 0.99× |
| 33 | Decompression, HiSeq FASTQ, blocks of 64 KB from zlib -6 | Cortex-A76 | **0.89×** | 2.00× | libdeflate + PRs | Apple M1 0.93×, Cortex-A72 0.97× |
| 34 | Decompression, HiSeq FASTQ, blocks of 64 KB from libdeflate -6 | Apple M1 | **0.91×** | 2.00× | libdeflate + PRs | Ryzen 7 9800X3D 0.94×, Cortex-A76 0.94× |
| 35 | Checksums, Adler-32, 64 bytes | EPYC 9V45 | **0.91×** | 2.00× | zlib-ng | Cortex-A76 0.92×, Apple M4 1.00× |
| 36 | Checksums, Adler-32, 1 KB | Ryzen 7 9800X3D | **0.91×** | 2.00× | zlib-ng | Cortex-A72 0.96×, Cortex-A76 0.98× |
| 37 | Decompression, 64 KB | Cortex-A76 | **0.92×** | 2.00× | libdeflate + PRs | EPYC 7763 0.95×, Neoverse V3 0.97× |
| 38 | Checksums, CRC-32, 1 MB | Xeon 8573C | **0.94×** | 2.00× | zlib-ng | Xeon 8370C 0.96×, Xeon 6975P-C 0.99× |
| 39 | Decompression in pieces, Pieces of 1 KB | EPYC 9V45 | **0.95×** | 2.00× | zlib-ng | Ryzen 7 9800X3D 0.99×, EPYC 9V74 1.00× |
| 40 | Decompression in pieces, Pieces of 64 KB | Cortex-A76 | **0.95×** | 2.00× | zlib-ng | Neoverse N2 1.02×, Core i7-8700B 1.06× |
| 41 | Decompression, 4 KB | Core i7-8700B | **0.95×** | 2.00× | libdeflate + PRs | EPYC 9V74 1.00×, Xeon 8370C 1.00× |
| 42 | Compression, 1 KB: others are faster, with larger output | Xeon 8370C | **0.96×** | 2.00× | libdeflate + PRs -1, ratio 1.84 | Core i5-12400T 0.96×, Xeon 6975P-C 0.97× |

### Ties: within 3% of the best other library

| | What | Where it is worst | Now | Goal | Best other library there | Next weakest |
|---:|---|---|---:|---:|---|---|
| 43 | Checksums, Adler-32, 1 MB | Cortex-A72 | **1.00×** | 2.00× | zlib | EPYC 7763 1.01×, Ryzen 7 9800X3D 1.03× |
| 44 | Compression, BAM, blocks of 64 KB, level 1 | Core i5-12400T | **1.03×** | 2.05× | libdeflate + PRs -1 | Ryzen 7 9800X3D 1.08×, Cortex-A72 1.85× |

### Wins: zmash itself is the library to beat

<details><summary>53 of them</summary>

| | What | Where it is worst | Now | Goal | Best other library there | Next weakest |
|---:|---|---|---:|---:|---|---|
| 45 | Decompression in pieces, Pieces of 4 KB | Neoverse N2 | **1.04×** | 2.07× | zlib-ng | Neoverse V3 1.04×, EPYC 7763 1.05× |
| 46 | Checksums, Adler-32, 1 to 1024 bytes | Core i5-12400T | **1.04×** | 2.08× | libdeflate + PRs | Cortex-A72 1.10×, Ryzen 7 9800X3D 1.37× |
| 47 | Decompression, 1 KB | Core i7-8700B | **1.13×** | 2.27× | libdeflate + PRs | EPYC 9V74 1.15×, Ryzen 7 9800X3D 1.16× |
| 48 | Compression, NovaSeq FASTQ, blocks of 64 KB, level 3 | Cortex-A72 | **1.14×** | 2.28× | zlib-ng -3 | Cortex-A76 1.49×, Apple M4 1.92× |
| 49 | Checksums, Adler-32, 1 to 64 bytes | Ryzen 7 9800X3D | **1.16×** | 2.32× | libdeflate + PRs | Cortex-A72 1.43×, Cortex-A76 1.87× |
| 50 | Compression, level 9, files of 1 MB | Cortex-A72 | **1.27×** | 2.54× | libdeflate + PRs -11 | Cortex-A76 1.71×, Neoverse N2 2.14× |
| 51 | Compression, 4 KB, level 9 | Cortex-A72 | **1.27×** | 2.54× | libdeflate + PRs -11 | Neoverse V3 1.43×, Neoverse N2 1.55× |
| 52 | Decompression, 256 bytes | Core i7-8700B | **1.33×** | 2.66× | libdeflate + PRs | EPYC 9V74 1.40×, Xeon 8370C 1.40× |
| 53 | Compression, 4 KB, level 1 | Cortex-A72 | **1.37×** | 2.73× | libdeflate + PRs -1 | Core i7-8700B 1.58×, Xeon 8370C 1.62× |
| 54 | Compression, BAM, blocks of 64 KB, level 4 | Cortex-A72 | **1.39×** | 2.79× | libdeflate + PRs -8 | Cortex-A76 1.57×, Apple M1 2.32× |
| 55 | Compression, HiSeq FASTQ, blocks of 64 KB, level 1 | Cortex-A72 | **1.45×** | 2.90× | zlib-ng -2 | Cortex-A76 1.75×, Ryzen 7 9800X3D 2.28× |
| 56 | Compression, HiSeq FASTQ, blocks of 64 KB, level 2 | Cortex-A72 | **1.48×** | 2.96× | zlib-ng -3 | Cortex-A76 1.91×, Apple M1 2.38× |
| 57 | Decompression, 64 bytes | Core i7-8700B | **1.55×** | 3.11× | libdeflate + PRs | Xeon 8370C 1.73×, Ryzen 7 9800X3D 1.80× |
| 58 | Compression, BAM, blocks of 64 KB, level 2 | Cortex-A72 | **1.90×** | 3.81× | zlib-ng -3 | Core i5-12400T 2.36×, Cortex-A76 2.49× |
| 59 | Compression, level 1, files of 1 MB | Xeon 6975P-C | **1.91×** | 3.82× | ISA-L -3 | Xeon 8573C 1.92×, Ryzen 7 9800X3D 2.37× |
| 60 | Compression, HiSeq FASTQ, blocks of 64 KB, level 3 | Cortex-A72 | **1.91×** | 3.82× | libdeflate + PRs -5 | Cortex-A76 2.14×, Apple M1 2.99× |
| 61 | Compression, BAM, blocks of 64 KB, level 3 | Cortex-A72 | **2.05×** | 4.11× | libdeflate + PRs -5 | Cortex-A76 2.36×, Apple M1 3.07× |
| 62 | Compression, NovaSeq FASTQ, blocks of 64 KB, level 7 | Cortex-A72 | **2.05×** | 4.11× | libdeflate + PRs -8 | Cortex-A76 2.32×, Apple M1 4.24× |
| 63 | Compression, 1 KB, level 1 | Cortex-A72 | **2.06×** | 4.11× | libdeflate + PRs -1 | Neoverse V3 2.27×, Neoverse N2 2.32× |
| 64 | Compression, 64 bytes, level 1 | Ryzen 7 9800X3D | **2.12×** | 4.23× | libdeflate + PRs -1 | Xeon 8370C 2.15×, EPYC 9V74 2.17× |
| 65 | Compression, 256 bytes, level 1 | Cortex-A72 | **2.15×** | 4.29× | libdeflate + PRs -1 | Neoverse V3 2.27×, Neoverse N2 2.27× |
| 66 | Compression, level 4, files of 1 MB | Cortex-A72 | **2.23×** | 4.46× | libdeflate + PRs -8 | Cortex-A76 2.45×, Neoverse N2 2.59× |
| 67 | Compression, level 3, files of 1 MB | Cortex-A72 | **2.31×** | 4.62× | libdeflate + PRs -5 | Neoverse V3 2.48×, Neoverse N2 2.71× |
| 68 | Compression, HiSeq FASTQ, blocks of 64 KB, level 9 | Cortex-A72 | **2.38×** | 4.76× | libdeflate + PRs -11 | Cortex-A76 3.31×, Apple M4 3.55× |
| 69 | Compression, level 2, files of 1 MB | Cortex-A72 | **2.47×** | 4.94× | zlib-ng -3 | Neoverse V3 2.80×, Cortex-A76 2.95× |
| 70 | Compression, 4 KB, level 8 | Cortex-A72 | **2.54×** | 5.08× | libdeflate + PRs -10 | Neoverse V3 3.03×, Neoverse N2 3.10× |
| 71 | Compression, NovaSeq FASTQ, blocks of 64 KB, level 9 | Cortex-A72 | **2.94×** | 5.88× | libdeflate + PRs -11 | Cortex-A76 4.08×, Apple M4 4.14× |
| 72 | Compression, NovaSeq FASTQ, blocks of 64 KB, level 5 | Cortex-A72 | **3.07×** | 6.14× | libdeflate + PRs -9 | Cortex-A76 3.49×, Apple M1 6.16× |
| 73 | Compression, BAM, blocks of 64 KB, level 9 | Cortex-A72 | **3.07×** | 6.14× | libdeflate + PRs -12 | Apple M4 4.06×, Cortex-A76 4.33× |
| 74 | Compression, NovaSeq FASTQ, blocks of 64 KB, level 6 | Cortex-A72 | **3.08×** | 6.15× | libdeflate + PRs -9 | Cortex-A76 3.49×, Apple M1 6.17× |
| 75 | Compression, BAM, blocks of 64 KB, level 8 | Cortex-A72 | **3.16×** | 6.33× | libdeflate + PRs -10 | Cortex-A76 4.19×, Apple M4 4.95× |
| 76 | Compression, level 8, files of 1 MB | Cortex-A72 | **3.42×** | 6.84× | libdeflate + PRs -10 | Neoverse N2 4.09×, Cortex-A76 4.50× |
| 77 | Compression, NovaSeq FASTQ, blocks of 64 KB, level 4 | Cortex-A72 | **3.69×** | 7.38× | libdeflate + PRs -8 | Cortex-A76 4.04×, Apple M1 6.86× |
| 78 | Compression, BAM, blocks of 64 KB, level 7 | Cortex-A72 | **4.04×** | 8.08× | libdeflate + PRs -10 | Cortex-A76 5.26×, Apple M4 6.24× |
| 79 | Compression, 4 KB, level 10 | EPYC 9V45 | **4.06×** | 8.11× | ECT -9 | Ryzen 7 9800X3D 4.09×, Neoverse N2 4.12× |
| 80 | Compression, level 7, files of 1 MB | Cortex-A72 | **4.38×** | 8.75× | libdeflate + PRs -10 | Neoverse N2 5.16×, Cortex-A76 5.62× |
| 81 | Compression, HiSeq FASTQ, blocks of 64 KB, level 8 | Cortex-A72 | **4.82×** | 9.64× | libdeflate + PRs -10 | Cortex-A76 6.23×, Apple M4 7.67× |
| 82 | Compression, BAM, blocks of 64 KB, level 5 | Cortex-A72 | **5.27×** | 10.5× | libdeflate + PRs -10 | Cortex-A76 6.62×, Apple M4 7.74× |
| 83 | Compression, BAM, blocks of 64 KB, level 6 | Cortex-A72 | **5.28×** | 10.6× | libdeflate + PRs -10 | Cortex-A76 6.65×, Apple M4 7.75× |
| 84 | Compression, level 6, files of 1 MB | Cortex-A72 | **5.92×** | 11.8× | libdeflate + PRs -10 | Neoverse N2 6.67×, Neoverse V3 7.17× |
| 85 | Compression, HiSeq FASTQ, blocks of 64 KB, level 7 | Cortex-A72 | **6.25×** | 12.5× | libdeflate + PRs -10 | Cortex-A76 8.00×, Apple M4 10.0× |
| 86 | Compression, NovaSeq FASTQ, blocks of 64 KB, level 8 | Cortex-A72 | **6.79×** | 13.6× | libdeflate + PRs -10 | Cortex-A76 8.73×, Apple M4 10.5× |
| 87 | Compression, level 5, files of 1 MB | Cortex-A72 | **7.01×** | 14.0× | libdeflate + PRs -10 | Neoverse N2 7.73×, Neoverse V3 8.12× |
| 88 | Compression, HiSeq FASTQ, blocks of 64 KB, level 5 | Cortex-A72 | **8.07×** | 16.1× | libdeflate + PRs -10 | Cortex-A76 10.1×, Apple M4 12.4× |
| 89 | Compression, HiSeq FASTQ, blocks of 64 KB, level 6 | Cortex-A72 | **8.15×** | 16.3× | libdeflate + PRs -10 | Cortex-A76 10.1×, Apple M4 12.5× |
| 90 | Compression, HiSeq FASTQ, blocks of 64 KB, level 4 | Cortex-A72 | **11.1×** | 22.1× | libdeflate + PRs -10 | Cortex-A76 13.3×, Apple M4 15.5× |
| 91 | Compression, 64 bytes, level 10 | EPYC 9V74 | **14.6×** | 29.2× | Zopfli -15 | EPYC 7763 15.6×, EPYC 9V45 15.9× |
| 92 | Compression, 1 KB, level 9 | Cortex-A72 | **>100×** | >100× | ECT -9 | Neoverse N2 >100×, Cortex-A76 >100× |
| 93 | Compression, 256 bytes, level 9 | Cortex-A72 | **>100×** | >100× | ECT -9 | Neoverse N2 >100×, Cortex-A76 >100× |
| 94 | Compression, 64 bytes, level 9 | Neoverse V3 | **>100×** | >100× | Zopfli -15 | Neoverse N2 >100×, EPYC 9V45 >100× |
| 95 | Compression, 1 KB, level 8 | Neoverse N2 | **>100×** | >100× | ECT -9 | Cortex-A72 >100×, Cortex-A76 >100× |
| 96 | Compression, 256 bytes, level 8 | Neoverse N2 | **>100×** | >100× | ECT -9 | Cortex-A76 >100×, Xeon 8370C >100× |
| 97 | Compression, 64 bytes, level 8 | EPYC 9V74 | **>100×** | >100× | Zopfli -15 | Neoverse N2 >100×, EPYC 9V45 >100× |

</details>
<!-- end -->

### Not in this test

- Files of very long matches: at level 1 and from level 4 on, other libraries can be faster (see [the design](docs/design.md#5-long-matches-one-finder-for-levels-1-to-8)). Levels 10 to 12 of libdeflate + PRs take a third to two and a half times as long as level 9.
- CPUs without AVX2 or NEON. On a Core i5-12400T with SSE2 alone, decompression runs at 64% of the speed of libdeflate + PRs with files of 1 MB, 67% with 64 KB and 90% with 4 KB, and is faster from 1 KB down. Compression has a smaller lead there: with files of 1 MB, about 2× at level 1, 1.5× at levels 2 and 3, and 1.8× at levels 4 to 8. With 4 KB at level 1, libdeflate + PRs is 1.2 times as fast, with smaller output.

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
| Files of 1 MB | 1.16× | 1.16× | 1.06× | 0.98× | 1.25× | 1.28× | 1.26× | 1.11× | 0.99× |
| 64 KB | 1.03× | 1.05× | 0.99× | **0.95×** | 1.19× | 1.23× | 1.21× | 1.05× | 0.98× |
| 4 KB | 1.02× | 1.03× | 1.00× | 1.02× | 1.08× | 1.11× | 1.11× | 1.00× | **0.95×** |
| 1 KB | 1.16× | 1.17× | 1.15× | 1.22× | 1.21× | 1.22× | 1.21× | 1.18× | 1.13× |
| 256 bytes | 1.43× | 1.45× | 1.40× | 1.58× | 1.49× | 1.52× | 1.51× | 1.40× | 1.33× |
| 64 bytes | 1.80× | 1.81× | 1.83× | 1.93× | 1.92× | 1.84× | 1.84× | 1.73× | 1.55× |
| **Decompression in pieces** |  |  |  |  |  |  |  |  |  |
| Pieces of 64 KB | 1.21× | 1.21× | 1.11× | 1.06× | 1.19× | 1.20× | 1.20× | 1.07× | 1.06× |
| Pieces of 4 KB | 1.23× | 1.20× | 1.12× | 1.05× | 1.22× | 1.21× | 1.22× | 1.09× | 1.21× |
| Pieces of 1 KB | 0.99× | **0.95×** | 1.00× | 1.04× | 1.01× | 1.01× | 1.01× | 1.01× | 1.15× |
| **Compression, files of 1 MB** |  |  |  |  |  |  |  |  |  |
| Level 1 | 2.37× | 2.37× | 2.45× | 2.99× | 2.86× | 1.91× | 1.92× | 2.64× | 3.37× |
| Level 2 | 4.21× | 4.23× | 3.77× | 3.69× | 4.32× | 4.05× | 4.11× | 3.60× | 4.25× |
| Level 3 | 3.90× | 3.96× | 3.38× | 3.37× | 3.96× | 3.76× | 3.82× | 3.36× | 3.98× |
| Level 4 | 4.64× | 4.69× | 4.34× | 4.09× | 4.41× | 4.39× | 4.37× | 3.89× | 4.53× |
| Level 5 | 13.3× | 12.9× | 12.1× | 11.4× | 13.8× | 13.2× | 13.1× | 13.0× | 15.8× |
| Level 6 | 12.0× | 11.7× | 10.8× | 10.0× | 12.0× | 11.7× | 11.6× | 11.6× | 13.8× |
| Level 7 | 9.80× | 9.52× | 8.70× | 7.89× | 9.52× | 9.37× | 9.38× | 9.43× | 10.6× |
| Level 8 | 7.85× | 7.61× | 6.97× | 6.27× | 7.85× | 7.52× | 7.56× | 7.62× | 8.38× |
| Level 9 | 3.19× | 3.04× | 2.81× | 2.64× | 2.72× | 2.65× | 2.61× | 2.65× | 2.90× |
| Level 10 | smallest | smallest | smallest | smallest | smallest | smallest | smallest | smallest | smallest |
| **Compression, small inputs** |  |  |  |  |  |  |  |  |  |
| 4 KB, level 1 | 1.96× | 2.00× | 1.69× | 1.64× | 1.86× | 1.81× | 1.84× | 1.62× | 1.58× |
| 1 KB, level 1 | 2.74× | 2.79× | 2.62× | 2.62× | 2.75× | 2.64× | 2.74× | 2.55× | 2.67× |
| 256 bytes, level 1 | 2.70× | 2.81× | 2.62× | 2.58× | 2.67× | 2.62× | 2.70× | 2.55× | 2.66× |
| 64 bytes, level 1 | 2.12× | 2.24× | 2.17× | 2.30× | 2.42× | 2.20× | 2.30× | 2.15× | 2.35× |
| 4 KB, level 8 | 4.33× | 4.27× | 4.07× | 3.89× | 4.75× | 4.45× | 4.50× | 4.43× | 4.75× |
| 1 KB, level 8 | >100× | >100× | >100× | >100× | >100× | >100× | >100× | >100× | >100× |
| 256 bytes, level 8 | >100× | >100× | >100× | >100× | >100× | >100× | >100× | >100× | >100× |
| 64 bytes, level 8 | >100× | >100× | >100× | >100× | >100× | >100× | >100× | >100× | >100× |
| 4 KB, level 9 | 2.01× | 1.98× | 1.92× | 1.89× | 2.02× | 1.99× | 1.97× | 1.90× | 2.02× |
| 1 KB, level 9 | >100× | >100× | >100× | >100× | >100× | >100× | >100× | >100× | >100× |
| 256 bytes, level 9 | >100× | >100× | >100× | >100× | >100× | >100× | >100× | >100× | >100× |
| 64 bytes, level 9 | >100× | >100× | >100× | >100× | >100× | >100× | >100× | >100× | >100× |
| 4 KB, level 10 | 4.09× | 4.06× | 4.17× | 5.16× | 4.63× | 4.59× | 4.33× | 4.17× | 4.43× |
| 1 KB, level 10 | smallest | smallest | smallest | smallest | smallest | smallest | smallest | smallest | smallest |
| 256 bytes, level 10 | smallest | smallest | smallest | smallest | smallest | smallest | smallest | smallest | smallest |
| 64 bytes, level 10 | 16.3× | 15.9× | 14.6× | 15.6× | 21.7× | 19.8× | 18.9× | 17.9× | 17.5× |
| **Checksums** |  |  |  |  |  |  |  |  |  |
| CRC-32, 1 MB | 1.00× | 1.00× | 1.00× | 1.00× | 1.00× | 0.99× | **0.94×** | **0.96×** | 1.00× |
| CRC-32, 1 KB | 1.03× | 1.03× | 1.06× | 1.01× | 1.02× | 1.03× | 1.03× | 1.08× | **0.77×** |
| CRC-32, 64 bytes | 1.21× | 1.24× | 1.19× | 1.00× | 1.21× | 1.38× | 1.26× | 1.16× | **0.69×** |
| CRC-32, 1 to 1024 bytes | 1.37× | 1.39× | 1.31× | 1.22× | 1.26× | 1.35× | 1.38× | 1.28× | **0.83×** |
| CRC-32, 1 to 64 bytes | 2.74× | 3.03× | 2.42× | 1.09× | 1.09× | 2.86× | 2.82× | 2.03× | **0.78×** |
| Adler-32, 1 MB | 1.03× | 1.18× | 1.17× | 1.01× | 1.22× | 1.18× | 1.30× | 1.20× | 1.11× |
| Adler-32, 1 KB | **0.91×** | 1.07× | 1.11× | 0.98× | 1.00× | 1.06× | 1.13× | 1.08× | 1.05× |
| Adler-32, 64 bytes | 1.05× | **0.91×** | 1.27× | 1.12× | 1.02× | 1.15× | 1.28× | 1.33× | 1.07× |
| Adler-32, 1 to 1024 bytes | 1.37× | 1.63× | 2.12× | 1.40× | 1.04× | 1.38× | 2.55× | 2.30× | 1.45× |
| Adler-32, 1 to 64 bytes | 1.16× | 3.18× | 4.32× | 2.47× | 1.92× | 2.68× | 3.70× | 3.12× | 2.19× |

| Times as fast as the best other library | Apple M4 | Apple M1 | Neoverse V3 | Neoverse N2 | Cortex-A76 | Cortex-A72 |
|---|---:|---:|---:|---:|---:|---:|
| **Decompression** |  |  |  |  |  |  |
| Files of 1 MB | 1.35× | 1.35× | 1.01× | 1.01× | **0.88×** | 0.99× |
| 64 KB | 1.41× | 1.26× | **0.97×** | 0.98× | **0.92×** | 1.01× |
| 4 KB | 1.28× | 1.19× | 1.02× | 1.04× | 1.10× | 1.24× |
| 1 KB | 1.33× | 1.33× | 1.28× | 1.30× | 1.28× | 1.25× |
| 256 bytes | 1.68× | 1.66× | 1.60× | 1.60× | 1.56× | 1.50× |
| 64 bytes | 2.22× | 2.10× | 2.06× | 2.07× | 2.05× | 1.87× |
| **Decompression in pieces** |  |  |  |  |  |  |
| Pieces of 64 KB | 1.50× | 1.44× | 1.11× | 1.02× | **0.95×** | 1.06× |
| Pieces of 4 KB | 1.52× | 1.45× | 1.04× | 1.04× | 1.13× | 1.19× |
| Pieces of 1 KB | 1.21× | 1.13× | 1.16× | 1.14× | 1.25× | 1.23× |
| **Compression, files of 1 MB** |  |  |  |  |  |  |
| Level 1 | 4.75× | 4.52× | 3.21× | 3.07× | 2.96× | 2.40× |
| Level 2 | 4.22× | 3.91× | 2.80× | 3.02× | 2.95× | 2.47× |
| Level 3 | 3.94× | 3.69× | 2.48× | 2.71× | 2.71× | 2.31× |
| Level 4 | 4.20× | 4.01× | 2.61× | 2.59× | 2.45× | 2.23× |
| Level 5 | 10.8× | 10.9× | 8.12× | 7.73× | 8.34× | 7.01× |
| Level 6 | 9.46× | 9.53× | 7.17× | 6.67× | 7.23× | 5.92× |
| Level 7 | 7.54× | 7.58× | 5.76× | 5.16× | 5.62× | 4.38× |
| Level 8 | 6.07× | 6.12× | 4.67× | 4.09× | 4.50× | 3.42× |
| Level 9 | 2.82× | 2.84× | 2.17× | 2.14× | 1.71× | 1.27× |
| Level 10 | smallest | smallest | smallest | smallest | smallest | smallest |
| **Compression, small inputs** |  |  |  |  |  |  |
| 4 KB, level 1 | 2.38× | 2.27× | 1.65× | 1.65× | 1.65× | 1.37× |
| 1 KB, level 1 | 3.15× | 3.05× | 2.27× | 2.32× | 2.50× | 2.06× |
| 256 bytes, level 1 | 2.98× | 3.02× | 2.27× | 2.27× | 2.45× | 2.15× |
| 64 bytes, level 1 | 2.66× | 2.57× | 2.44× | 2.40× | 2.61× | 2.60× |
| 4 KB, level 8 | 3.87× | 4.20× | 3.03× | 3.10× | 3.14× | 2.54× |
| 1 KB, level 8 | >100× | >100× | >100× | >100× | >100× | >100× |
| 256 bytes, level 8 | >100× | >100× | >100× | >100× | >100× | >100× |
| 64 bytes, level 8 | >100× | >100× | >100× | >100× | >100× | >100× |
| 4 KB, level 9 | 1.73× | 1.85× | 1.43× | 1.55× | 1.58× | 1.27× |
| 1 KB, level 9 | >100× | >100× | >100× | >100× | >100× | >100× |
| 256 bytes, level 9 | >100× | >100× | >100× | >100× | >100× | >100× |
| 64 bytes, level 9 | >100× | >100× | >100× | >100× | >100× | >100× |
| 4 KB, level 10 | 5.06× | 4.78× | 4.91× | 4.12× | 4.35× | 4.26× |
| 1 KB, level 10 | smallest | smallest | smallest | smallest | smallest | smallest |
| 256 bytes, level 10 | smallest | smallest | smallest | smallest | smallest | smallest |
| 64 bytes, level 10 | 20.0× | 19.1× | 17.8× | 16.6× | 20.4× | 29.5× |
| **Checksums** |  |  |  |  |  |  |
| CRC-32, 1 MB | 1.06× | 0.99× | 1.26× | 1.50× | 1.47× | 1.08× |
| CRC-32, 1 KB | 1.02× | **0.93×** | 1.30× | 1.21× | 1.06× | 1.20× |
| CRC-32, 64 bytes | 1.14× | 1.16× | 1.35× | 1.04× | 1.07× | 1.15× |
| CRC-32, 1 to 1024 bytes | 1.68× | 1.60× | 1.21× | 1.18× | 1.09× | 1.06× |
| CRC-32, 1 to 64 bytes | 2.67× | 2.66× | 1.62× | 1.61× | 1.37× | 1.22× |
| Adler-32, 1 MB | 1.38× | 1.37× | 1.35× | 1.29× | 1.27× | 1.00× |
| Adler-32, 1 KB | 1.13× | 1.03× | 1.25× | 1.04× | 0.98× | **0.96×** |
| Adler-32, 64 bytes | 1.00× | 1.13× | 1.12× | 1.06× | **0.92×** | 1.12× |
| Adler-32, 1 to 1024 bytes | 1.45× | 1.50× | 1.44× | 1.39× | 1.39× | 1.10× |
| Adler-32, 1 to 64 bytes | 2.22× | 2.18× | 2.16× | 1.90× | 1.87× | 1.43× |
<!-- end -->

</details>

**Bold** in the table is a loss. Less than 3% in either direction is a tie, because where the code happens to lie in memory can make that much difference. "Smallest" means that no other library in this test makes output that is as small, so there is nothing to compare the speed with.

A win at a level doesn't mean that nothing is faster: with small inputs, and on some CPUs with files of 1 MB, some other libraries are faster with larger output. The first part of the list above includes those cases, too.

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
| libslz, level 1 | 1.892 | 924 | 780 | 593 | 529 | 704 | 638 | 488 | 533 | 431 | 950 | 673 | 686 | 640 | 364 | 171 |
| ISA-L, level 0 | 2.153 | 892 | 755 | 563 | 466 | 642 | 603 | 459 | 499 | 457 | 613 | 425 | 453 | 418 | 230 | 109 |
| zlib-ng, level 1 | 2.429 | 406 | 337 | 267 | 240 | 286 | 270 | 204 | 228 | 193 | 402 | 299 | 325 | 293 | 174 | 84 |
| ISA-L, level 1 | 2.450 | 890 | 754 | 569 | 473 | 662 | 650 | 495 | 487 | 420 | 385 | 272 | 256 | 244 | 131 | 77 |
| libdeflate + PRs, level 1 | 2.490 | 913 | 775 | 577 | 504 | 684 | 646 | 478 | 514 | 445 | 859 | 619 | 619 | 550 | 295 | 124 |
| ISA-L, level 2 | 2.503 | 847 | 718 | 540 | 459 | 632 | 612 | 464 | 465 | 409 | 348 | 250 | 254 | 241 | 129 | 71 |
| **zmash, level 1** | 2.509 | **1,285** | **1,084** | **751** | **622** | **923** | **852** | **647** | **614** | **479** | **1,309** | **899** | **669** | **578** | **327** | **121** |
| ISA-L, level 3 | 2.537 | 543 | 457 | 306 | 208 | 323 | 446 | 338 | 233 | 142 | 243 | 163 | 173 | 146 | 79 | 38 |
| zlib-ng, level 2 | 2.583 | 255 | 219 | 163 | 145 | 194 | 181 | 137 | 149 | 116 | 275 | 193 | 208 | 188 | 110 | 51 |
| **zmash, level 2** | 2.611 | **1,114** | **938** | **652** | **543** | **804** | **741** | **565** | **539** | **445** | **1,115** | **777** | **584** | **509** | **288** | **107** |
| zlib-ng, level 3 | 2.643 | 230 | 200 | 160 | 138 | 175 | 164 | 125 | 128 | 103 | 239 | 177 | 176 | 155 | 90 | 44 |
| libdeflate + PRs, level 2 | 2.677 | 265 | 222 | 173 | 147 | 186 | 183 | 137 | 150 | 105 | 264 | 199 | 208 | 169 | 97 | 42 |
| libdeflate + PRs, level 3 | 2.707 | 237 | 196 | 153 | 130 | 168 | 162 | 122 | 134 | 92 | 237 | 179 | 184 | 150 | 88 | 38 |
| libdeflate + PRs, level 4 | 2.728 | 219 | 181 | 139 | 119 | 158 | 153 | 115 | 126 | 89 | 224 | 166 | 169 | 140 | 83 | 36 |
| zlib-ng, level 6 | 2.734 | 131 | 113 | 87 | 78 | 99 | 93 | 71 | 81 | 60 | 164 | 119 | 109 | 102 | 61 | 25 |
| **zmash, level 3** | 2.743 | **801** | **683** | **459** | **381** | **571** | **526** | **399** | **382** | **302** | **806** | **565** | **413** | **358** | **204** | **78** |
| zlib, level 6 | 2.780 | 44 | 37 | 28 | 25 | 33 | 31 | 24 | 28 | 23 | 52 | 36 | 36 | 34 | 20 | 9.0 |
| libdeflate + PRs, level 5 | 2.782 | 206 | 173 | 136 | 113 | 144 | 140 | 104 | 114 | 76 | 204 | 153 | 166 | 132 | 75 | 34 |
| zlib, level 9 | 2.803 | 21 | 18 | 13 | 12 | 15 | 14 | 11 | 12 | 10 | 26 | 18 | 17 | 16 | 9.2 | 4.2 |
| zlib-ng, level 9 | 2.810 | 59 | 51 | 40 | 36 | 47 | 42 | 32 | 37 | 30 | 80 | 58 | 52 | 50 | 30 | 13 |
| libdeflate + PRs, level 6 | 2.813 | 182 | 153 | 120 | 100 | 128 | 124 | 93 | 102 | 68 | 181 | 134 | 147 | 118 | 68 | 30 |
| libdeflate + PRs, level 7 | 2.827 | 149 | 126 | 97 | 81 | 106 | 102 | 77 | 85 | 57 | 146 | 109 | 121 | 100 | 59 | 26 |
| libdeflate + PRs, level 8 | 2.843 | 103 | 87 | 67 | 56 | 74 | 70 | 54 | 60 | 38 | 101 | 76 | 83 | 71 | 43 | 19 |
| libdeflate + PRs, level 9 | 2.844 | 88 | 75 | 57 | 49 | 64 | 60 | 46 | 51 | 33 | 88 | 65 | 72 | 61 | 38 | 16 |
| **zmash, level 4** | 2.844 | **477** | **409** | **289** | **231** | **328** | **307** | **234** | **232** | **173** | **426** | **303** | **217** | **183** | **106** | **41** |
| **zmash, level 5** | 2.857 | **411** | **353** | **247** | **192** | **280** | **262** | **199** | **199** | **145** | **360** | **258** | **185** | **152** | **88** | **34** |
| **zmash, level 6** | 2.875 | **371** | **318** | **221** | **169** | **245** | **232** | **177** | **177** | **128** | **316** | **226** | **163** | **131** | **76** | **29** |
| **zmash, level 7** | 2.883 | **302** | **259** | **177** | **133** | **194** | **186** | **143** | **144** | **98** | **252** | **180** | **131** | **101** | **59** | **21** |
| **zmash, level 8** | 2.889 | **241** | **207** | **142** | **106** | **160** | **149** | **115** | **116** | **77** | **203** | **145** | **106** | **80** | **47** | **17** |
| libdeflate + PRs, level 10 | 2.928 | 31 | 27 | 20 | 17 | 20 | 20 | 15 | 15 | 9.2 | 33 | 24 | 23 | 20 | 11 | 4.9 |
| **zmash, level 9** | 2.931 | **75** | **63** | **43** | **34** | **42** | **40** | **30** | **31** | **19** | **71** | **50** | **37** | **31** | **13** | **4.4** |
| libdeflate + PRs, level 11 | 2.934 | 23 | 21 | 15 | 13 | 16 | 15 | 12 | 12 | 6.6 | 25 | 18 | 17 | 14 | 7.7 | 3.5 |
| libdeflate + PRs, level 12 | 2.934 | 19 | 17 | 12 | 10 | 12 | 12 | 9.3 | 9.3 | 5.0 | 20 | 14 | 13 | 11 | 6.0 | 2.8 |
| Zopfli, level 15 | 2.940 | 0.51 | 0.44 | 0.33 | 0.26 | 0.36 | 0.33 | 0.27 | 0.26 | 0.23 | 0.54 | 0.38 | 0.41 | 0.33 | 0.17 | 0.08 |
| ECT, level 9 | 2.943 | 0.92 | 0.77 | 0.62 | 0.33 | 0.61 | 0.58 | 0.48 | 0.48 | 0.47 | 0.77 | 0.55 | 0.75 | 0.59 | 0.28 | 0.15 |
| **zmash, level 10** | 2.947 | **3.0** | **2.5** | **2.0** | **1.6** | **2.2** | **2.0** | **1.5** | **1.4** | **1.0** | **3.5** | **2.4** | **2.3** | **1.8** | **1.0** | **0.45** |
<!-- end -->

### One file at a time

The numbers above add up the times of 12 files, so the files that take longest count most, and those are the ones that hardly get smaller. Here, each of the 12 files is compared separately. The best settings of the other libraries are those that no other of their settings beats in both speed and size. Each of them is compared with the fastest level of zmash whose output is as small, or at most 0.1% larger. The first tables show the lowest number for each file, which is from the setting where zmash looks worst. Where only level 10 is as small, that number is tiny.

<!-- cpus.py files -->
| The worst case of each file | Ryzen 7 9800X3D | EPYC 9V45 | EPYC 9V74 | EPYC 7763 | Core i5-12400T | Xeon 6975P-C | Xeon 8573C | Xeon 8370C | Core i7-8700B |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `dickens` | **0.11×** | **0.10×** | **0.11×** | **0.11×** | **0.12×** | **0.11×** | **0.11×** | **0.11×** | **0.12×** |
| `mozilla` | **0.13×** | **0.12×** | **0.13×** | **0.13×** | **0.15×** | **0.14×** | **0.13×** | **0.13×** | **0.22×** |
| `mr` | **0.88×** | **0.89×** | **0.84×** | **0.76×** | **0.86×** | **0.92×** | **0.87×** | **0.76×** | **0.69×** |
| `nci` | **0.18×** | **0.17×** | **0.19×** | **0.19×** | **0.21×** | **0.19×** | **0.18×** | **0.18×** | **0.25×** |
| `ooffice` | **0.12×** | **0.11×** | **0.11×** | **0.11×** | **0.12×** | **0.12×** | **0.12×** | **0.11×** | **0.095×** |
| `osdb` | **0.088×** | **0.08×** | **0.087×** | **0.087×** | **0.098×** | **0.091×** | **0.088×** | **0.084×** | **0.081×** |
| `reymont` | **0.12×** | **0.11×** | **0.12×** | **0.11×** | **0.13×** | **0.12×** | **0.12×** | **0.12×** | **0.12×** |
| `samba` | **0.075×** | **0.07×** | **0.081×** | **0.082×** | **0.086×** | **0.081×** | **0.076×** | **0.075×** | **0.083×** |
| `sao` | **0.97×** | 1.00× | **0.93×** | **0.87×** | **0.92×** | **0.90×** | **0.93×** | **0.86×** | 1.02× |
| `webster` | **0.12×** | **0.11×** | **0.11×** | **0.11×** | **0.13×** | **0.12×** | **0.12×** | **0.11×** | **0.14×** |
| `x-ray` | **0.91×** | **0.92×** | **0.86×** | **0.83×** | **0.79×** | **0.74×** | **0.73×** | **0.79×** | **0.72×** |
| `xml` | **0.18×** | **0.17×** | **0.18×** | **0.18×** | **0.20×** | **0.19×** | **0.19×** | **0.17×** | **0.16×** |

| The worst case of each file | Apple M4 | Apple M1 | Neoverse V3 | Neoverse N2 | Cortex-A76 | Cortex-A72 |
|---|---:|---:|---:|---:|---:|---:|
| `dickens` | **0.12×** | **0.12×** | **0.12×** | **0.10×** | **0.11×** | **0.12×** |
| `mozilla` | **0.14×** | **0.14×** | **0.14×** | **0.13×** | **0.14×** | **0.13×** |
| `mr` | **0.93×** | **0.93×** | **0.66×** | **0.65×** | **0.67×** | **0.54×** |
| `nci` | **0.21×** | **0.21×** | **0.20×** | **0.19×** | **0.22×** | **0.19×** |
| `ooffice` | **0.12×** | **0.11×** | **0.12×** | **0.11×** | **0.11×** | **0.11×** |
| `osdb` | **0.097×** | **0.091×** | **0.089×** | **0.083×** | **0.09×** | **0.089×** |
| `reymont` | **0.13×** | **0.13×** | **0.13×** | **0.11×** | **0.12×** | **0.13×** |
| `samba` | **0.086×** | **0.082×** | **0.081×** | **0.077×** | **0.081×** | **0.082×** |
| `sao` | 1.08× | 1.08× | **0.83×** | **0.86×** | **0.75×** | **0.58×** |
| `webster` | **0.13×** | **0.13×** | **0.13×** | **0.11×** | **0.12×** | **0.12×** |
| `x-ray` | 1.17× | 1.15× | **0.77×** | **0.76×** | **0.54×** | **0.42×** |
| `xml` | **0.23×** | **0.22×** | **0.16×** | **0.16×** | **0.13×** | **0.10×** |

<details><summary>All 77 settings that are faster somewhere, and zmash's level in brackets</summary>

| File | Faster setting | Ratio | Ryzen 7 9800X3D | EPYC 9V45 | EPYC 9V74 | EPYC 7763 | Core i5-12400T | Xeon 6975P-C | Xeon 8573C | Xeon 8370C | Core i7-8700B | Apple M4 | Apple M1 | Neoverse V3 | Neoverse N2 | Cortex-A76 | Cortex-A72 |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `dickens` | libdeflate + PRs -11 | 2.75 | 0.14× (10) | 0.13× (10) | 0.13× (10) | 0.13× (10) | 0.14× (10) | 0.14× (10) | 0.14× (10) | 0.13× (10) | 0.13× (10) | 0.15× (10) | 0.14× (10) | 0.15× (10) | 0.13× (10) | 0.13× (10) | 0.15× (10) |
| `dickens` | libdeflate + PRs -10 | 2.74 | 0.11× (10) | 0.10× (10) | 0.11× (10) | 0.11× (10) | 0.12× (10) | 0.11× (10) | 0.11× (10) | 0.11× (10) | 0.12× (10) | 0.12× (10) | 0.12× (10) | 0.12× (10) | 0.10× (10) | 0.11× (10) | 0.12× (10) |
| `mozilla` | libdeflate + PRs -12 | 3.60 | 0.16× (10) | 0.15× (10) | 0.16× (10) | 0.16× (10) | 0.18× (10) | 0.17× (10) | 0.16× (10) | 0.16× (10) | 0.28× (10) | 0.18× (10) | 0.18× (10) | 0.18× (10) | 0.17× (10) | 0.18× (10) | 0.18× (10) |
| `mozilla` | libdeflate + PRs -11 | 3.60 | 0.13× (10) | 0.12× (10) | 0.13× (10) | 0.13× (10) | 0.15× (10) | 0.14× (10) | 0.13× (10) | 0.13× (10) | 0.22× (10) | 0.14× (10) | 0.14× (10) | 0.14× (10) | 0.13× (10) | 0.14× (10) | 0.13× (10) |
| `mozilla` | libdeflate + PRs -6 | 3.46 |  |  |  |  |  |  |  |  |  |  |  | 0.97× (6) | 0.98× (6) | 0.98× (6) | 0.83× (6) |
| `mozilla` | libdeflate + PRs -4 | 3.38 |  |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.94× (5) |
| `mozilla` | libdeflate + PRs -1 | 3.04 |  |  |  |  |  |  |  | 0.99× (2) | 0.89× (2) |  |  | 0.83× (2) | 0.80× (2) | 0.84× (2) | 0.72× (2) |
| `mozilla` | ISA-L -0 | 2.64 |  |  |  |  |  |  |  |  | 0.96× (1) |  |  |  |  |  |  |
| `mozilla` | libslz -1 | 2.39 |  |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.69× (1) |
| `mr` | libdeflate + PRs -10 | 2.78 |  |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.81× (9) |
| `mr` | zlib-ng -3 | 2.64 |  |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.90× (4) |
| `mr` | libdeflate + PRs -1 | 2.55 |  |  |  |  |  |  |  |  | 1.00× (2) |  |  | 0.99× (2) | 0.96× (2) |  | 0.90× (2) |
| `mr` | ISA-L -0 | 2.18 |  |  |  |  |  |  |  |  | 0.96× (2) |  |  |  |  |  |  |
| `mr` | libslz -1 | 1.30 | 0.88× (1) | 0.89× (1) | 0.84× (1) | 0.76× (1) | 0.86× (1) | 0.92× (1) | 0.87× (1) | 0.76× (1) | 0.69× (2) | 0.93× (1) | 0.93× (1) | 0.66× (1) | 0.65× (1) | 0.67× (1) | 0.54× (1) |
| `nci` | libdeflate + PRs -11 | 11.63 | 0.18× (10) | 0.17× (10) | 0.19× (10) | 0.19× (10) | 0.21× (10) | 0.19× (10) | 0.18× (10) | 0.18× (10) | 0.25× (10) | 0.21× (10) | 0.21× (10) | 0.20× (10) | 0.19× (10) | 0.22× (10) | 0.19× (10) |
| `nci` | libdeflate + PRs -9 | 10.88 |  |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.97× (7) |
| `nci` | libdeflate + PRs -8 | 10.80 |  |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.96× (5) |
| `nci` | libdeflate + PRs -7 | 10.52 |  |  |  |  |  |  |  |  |  |  |  | 0.82× (4) | 0.87× (4) | 0.86× (4) | 0.81× (4) |
| `nci` | libdeflate + PRs -6 | 10.32 | 0.95× (4) | 0.96× (4) | 0.93× (4) | 0.91× (4) | 0.97× (4) | 0.92× (4) | 0.93× (4) | 0.90× (4) |  | 0.89× (4) | 0.86× (4) | 0.66× (4) | 0.72× (4) | 0.71× (4) | 0.67× (4) |
| `nci` | zlib-ng -6 | 10.12 |  |  |  |  |  |  |  |  |  |  |  |  | 0.71× (4) |  |  |
| `nci` | libdeflate + PRs -5 | 9.82 | 0.79× (4) | 0.80× (4) | 0.78× (4) | 0.78× (4) | 0.81× (4) | 0.78× (4) | 0.79× (4) | 0.77× (4) | 0.95× (4) | 0.74× (4) | 0.73× (4) | 0.56× (4) | 0.62× (4) | 0.63× (4) | 0.59× (4) |
| `nci` | libdeflate + PRs -4 | 9.31 | 0.70× (4) | 0.71× (4) | 0.72× (4) | 0.74× (4) | 0.71× (4) | 0.68× (4) | 0.68× (4) | 0.67× (4) | 0.84× (4) | 0.64× (4) | 0.62× (4) | 0.53× (4) | 0.58× (4) | 0.56× (4) | 0.52× (4) |
| `nci` | libdeflate + PRs -3 | 8.95 | 0.63× (4) | 0.65× (4) | 0.65× (4) | 0.68× (4) | 0.65× (4) | 0.63× (4) | 0.63× (4) | 0.62× (4) | 0.82× (4) |  |  |  |  |  |  |
| `nci` | zlib-ng -2 | 8.10 |  |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.93× (1) |
| `nci` | ISA-L -2 | 7.98 | 0.78× (1) | 0.77× (2) | 0.67× (1) | 0.65× (1) | 0.74× (2) | 0.74× (1) | 0.73× (2) | 0.68× (1) | 0.59× (2) |  |  |  |  |  |  |
| `nci` | libdeflate + PRs -1 | 7.93 | 0.74× (1) | 0.73× (2) | 0.63× (1) | 0.61× (1) | 0.71× (2) | 0.70× (1) | 0.71× (2) | 0.61× (1) | 0.55× (2) | 0.71× (1) | 0.69× (1) | 0.51× (1) | 0.48× (1) | 0.51× (1) | 0.45× (1) |
| `nci` | ISA-L -1 | 7.91 |  |  |  |  |  | 0.69× (1) | 0.68× (2) |  |  |  |  |  |  |  |  |
| `ooffice` | libdeflate + PRs -12 | 1.95 | 0.12× (10) | 0.11× (10) | 0.11× (10) | 0.11× (10) | 0.12× (10) | 0.12× (10) | 0.12× (10) | 0.11× (10) | 0.095× (10) | 0.12× (10) | 0.11× (10) | 0.12× (10) | 0.11× (10) | 0.11× (10) | 0.11× (10) |
| `ooffice` | libdeflate + PRs -11 | 1.95 |  |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.84× (9) |
| `ooffice` | libdeflate + PRs -10 | 1.95 |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.90× (9) | 0.68× (9) |
| `ooffice` | ISA-L -2 | 1.76 |  |  |  |  |  |  |  | 0.99× (3) | 0.77× (3) |  |  |  |  |  |  |
| `ooffice` | libdeflate + PRs -1 | 1.74 |  |  | 0.99× (3) | 0.91× (3) |  | 0.97× (3) |  | 0.90× (3) | 0.65× (3) |  |  | 0.80× (3) | 0.80× (3) | 0.83× (3) | 0.75× (3) |
| `ooffice` | ISA-L -1 | 1.73 |  |  | 0.97× (3) |  |  | 0.94× (3) | 0.95× (3) |  |  |  |  |  |  |  |  |
| `osdb` | libdeflate + PRs -11 | 2.77 | 0.11× (10) | 0.10× (10) | 0.11× (10) | 0.11× (10) | 0.12× (10) | 0.12× (10) | 0.11× (10) | 0.11× (10) | 0.10× (10) | 0.12× (10) | 0.12× (10) | 0.11× (10) | 0.11× (10) | 0.12× (10) | 0.12× (10) |
| `osdb` | libdeflate + PRs -10 | 2.77 | 0.088× (10) | 0.08× (10) | 0.087× (10) | 0.087× (10) | 0.098× (10) | 0.091× (10) | 0.088× (10) | 0.084× (10) | 0.081× (10) | 0.097× (10) | 0.091× (10) | 0.089× (10) | 0.083× (10) | 0.09× (10) | 0.089× (10) |
| `osdb` | libdeflate + PRs -9 | 2.74 |  |  |  |  |  |  |  |  |  |  |  | 0.80× (7) | 0.75× (7) | 0.77× (7) | 0.60× (7) |
| `osdb` | libdeflate + PRs -7 | 2.74 |  |  |  |  |  |  |  |  |  |  |  | 0.72× (7) | 0.68× (7) | 0.72× (7) | 0.56× (7) |
| `osdb` | libdeflate + PRs -6 | 2.73 |  |  |  |  |  |  |  |  |  |  |  | 0.70× (7) | 0.68× (7) | 0.70× (7) | 0.55× (7) |
| `osdb` | libdeflate + PRs -5 | 2.73 |  |  |  | 1.00× (7) |  |  |  |  |  | 1.00× (7) | 0.96× (7) | 0.66× (7) | 0.64× (7) | 0.68× (7) | 0.53× (7) |
| `osdb` | zlib-ng -6 | 2.72 |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.86× (6) | 0.68× (6) |
| `osdb` | ISA-L -2 | 2.54 |  |  |  |  |  |  |  |  | 0.82× (2) |  |  |  |  |  |  |
| `osdb` | libslz -1 | 1.97 |  |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.98× (1) |
| `reymont` | libdeflate + PRs -12 | 3.94 | 0.14× (10) | 0.12× (10) | 0.13× (10) | 0.13× (10) | 0.15× (10) | 0.14× (10) | 0.14× (10) | 0.14× (10) | 0.12× (10) | 0.16× (10) | 0.15× (10) | 0.15× (10) | 0.14× (10) | 0.14× (10) | 0.15× (10) |
| `reymont` | libdeflate + PRs -11 | 3.94 | 0.14× (10) |  | 0.13× (10) | 0.13× (10) | 0.15× (10) |  | 0.14× (10) | 0.13× (10) |  |  | 0.15× (10) | 0.15× (10) | 0.13× (10) | 0.14× (10) |  |
| `reymont` | libdeflate + PRs -10 | 3.94 | 0.12× (10) | 0.11× (10) | 0.12× (10) | 0.11× (10) | 0.13× (10) | 0.12× (10) | 0.12× (10) | 0.12× (10) |  | 0.13× (10) | 0.13× (10) | 0.13× (10) | 0.11× (10) | 0.12× (10) | 0.13× (10) |
| `reymont` | libdeflate + PRs -1 | 2.83 |  |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.88× (1) |
| `reymont` | ISA-L -0 | 2.59 |  |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.84× (1) |
| `samba` | libdeflate + PRs -11 | 8.32 | 0.095× (10) | 0.088× (10) | 0.10× (10) | 0.10× (10) | 0.11× (10) | 0.10× (10) | 0.095× (10) | 0.093× (10) | 0.12× (10) | 0.11× (10) | 0.10× (10) | 0.10× (10) | 0.098× (10) | 0.10× (10) | 0.11× (10) |
| `samba` | libdeflate + PRs -12 | 8.32 |  |  |  |  |  |  |  |  | 0.12× (10) |  |  |  |  |  |  |
| `samba` | libdeflate + PRs -10 | 8.31 | 0.075× (10) | 0.07× (10) | 0.081× (10) | 0.082× (10) | 0.086× (10) | 0.081× (10) | 0.076× (10) | 0.075× (10) | 0.083× (10) | 0.086× (10) | 0.082× (10) | 0.081× (10) | 0.077× (10) | 0.081× (10) | 0.082× (10) |
| `samba` | libdeflate + PRs -1 | 5.69 |  |  | 0.87× (1) | 0.84× (1) | 0.98× (1) | 0.95× (1) | 0.98× (1) | 0.84× (1) | 0.86× (1) |  | 1.00× (1) | 0.65× (1) | 0.63× (1) | 0.63× (1) | 0.57× (1) |
| `samba` | ISA-L -1 | 5.55 |  |  |  |  |  |  | 0.97× (1) |  |  |  |  |  |  |  |  |
| `samba` | ISA-L -2 | 5.55 |  |  |  |  |  |  |  |  | 0.85× (1) |  |  |  |  |  |  |
| `samba` | ISA-L -0 | 4.50 |  |  |  |  |  |  |  |  | 0.73× (1) |  |  |  |  |  |  |
| `sao` | libdeflate + PRs -11 | 1.37 |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.92× (9) | 0.75× (9) |
| `sao` | libdeflate + PRs -10 | 1.37 |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.75× (9) | 0.58× (9) |
| `sao` | ISA-L -2 | 1.27 |  |  |  | 0.98× (3) |  | 0.96× (3) | 0.95× (3) | 0.94× (3) |  |  |  |  |  |  |  |
| `sao` | libdeflate + PRs -1 | 1.27 | 0.97× (3) | 1.00× (3) | 0.93× (3) | 0.87× (3) | 0.92× (3) | 0.90× (3) | 0.93× (3) | 0.86× (3) |  |  |  | 0.83× (3) | 0.86× (3) | 0.93× (3) | 0.83× (3) |
| `webster` | libdeflate + PRs -11 | 3.51 | 0.15× (10) | 0.13× (10) | 0.14× (10) | 0.14× (10) | 0.16× (10) | 0.15× (10) | 0.14× (10) | 0.14× (10) | 0.17× (10) | 0.17× (10) | 0.16× (10) | 0.16× (10) | 0.14× (10) | 0.15× (10) | 0.15× (10) |
| `webster` | libdeflate + PRs -10 | 3.50 | 0.12× (10) | 0.11× (10) | 0.11× (10) | 0.11× (10) | 0.13× (10) | 0.12× (10) | 0.12× (10) | 0.11× (10) | 0.14× (10) | 0.13× (10) | 0.13× (10) | 0.13× (10) | 0.11× (10) | 0.12× (10) | 0.12× (10) |
| `webster` | libdeflate + PRs -1 | 2.80 |  |  |  |  |  |  |  |  |  |  |  |  |  |  | 1.00× (1) |
| `x-ray` | libdeflate + PRs -12 | 1.41 |  |  |  |  |  |  |  |  | 0.95× (9) |  |  |  |  | 0.71× (9) |  |
| `x-ray` | libdeflate + PRs -11 | 1.41 |  |  |  |  |  |  |  |  |  |  |  |  | 1.00× (9) |  | 0.57× (9) |
| `x-ray` | libdeflate + PRs -10 | 1.41 |  |  |  |  |  |  |  | 0.98× (9) | 0.80× (9) |  |  | 0.77× (9) | 0.76× (9) | 0.54× (9) | 0.42× (9) |
| `x-ray` | ISA-L -2 | 1.27 | 0.91× (3) | 0.92× (3) | 0.86× (3) | 0.83× (3) | 0.79× (3) | 0.74× (3) | 0.73× (3) | 0.79× (3) | 0.72× (3) |  |  |  |  |  |  |
| `xml` | libdeflate + PRs -12 | 28.74 | 0.18× (10) | 0.17× (10) | 0.18× (10) | 0.18× (10) | 0.21× (10) | 0.19× (10) | 0.19× (10) | 0.17× (10) | 0.21× (10) | 0.23× (10) | 0.22× (10) | 0.19× (10) | 0.19× (10) | 0.21× (10) | 0.16× (10) |
| `xml` | zlib -9 | 27.81 | 0.78× (9) | 0.78× (9) | 0.76× (9) | 0.68× (9) | 0.69× (9) | 0.70× (9) | 0.68× (9) | 0.55× (9) | 0.40× (9) | 0.59× (9) | 0.56× (9) | 0.52× (9) | 0.45× (9) | 0.38× (9) | 0.33× (9) |
| `xml` | zlib-ng -9 | 27.80 | 0.30× (9) | 0.29× (9) | 0.26× (9) | 0.24× (9) | 0.23× (9) | 0.23× (9) | 0.23× (9) | 0.20× (9) | 0.16× (9) | 0.25× (9) | 0.23× (9) | 0.19× (9) | 0.17× (9) | 0.14× (9) | 0.10× (9) |
| `xml` | libdeflate + PRs -9 | 27.76 | 0.29× (9) |  |  |  |  |  |  |  |  |  |  |  |  |  |  |
| `xml` | libdeflate + PRs -8 | 27.43 | 0.23× (9) | 0.23× (9) | 0.22× (9) | 0.21× (9) | 0.20× (9) | 0.19× (9) | 0.19× (9) | 0.17× (9) |  | 0.24× (9) | 0.22× (9) | 0.16× (9) | 0.16× (9) | 0.13× (9) |  |
| `xml` | zlib-ng -3 | 16.32 | 0.69× (2) | 0.68× (2) | 0.70× (2) | 0.72× (2) | 0.70× (2) | 0.68× (2) | 0.69× (2) | 0.74× (2) | 0.69× (2) | 0.68× (2) | 0.69× (2) | 0.69× (2) | 0.73× (2) | 0.74× (2) | 0.81× (2) |
| `xml` | zlib-ng -2 | 13.62 | 0.86× (1) | 0.82× (1) | 0.83× (1) | 0.77× (1) | 0.84× (1) | 0.83× (1) | 0.82× (1) | 0.80× (1) | 0.79× (1) | 0.92× (1) | 0.87× (1) | 0.59× (1) | 0.64× (1) | 0.68× (1) | 0.60× (2) |
| `xml` | zlib-ng -1 | 11.55 | 0.69× (1) | 0.67× (1) | 0.62× (1) | 0.56× (1) | 0.64× (1) | 0.67× (1) | 0.66× (1) | 0.64× (1) | 0.57× (1) | 0.75× (1) | 0.76× (1) | 0.47× (1) | 0.50× (1) | 0.49× (1) | 0.44× (2) |
| `xml` | ISA-L -2 | 11.04 | 0.54× (1) | 0.53× (1) | 0.46× (1) | 0.47× (1) | 0.50× (1) | 0.49× (1) | 0.49× (1) | 0.49× (1) | 0.41× (1) |  |  |  |  |  |  |
| `xml` | ISA-L -1 | 10.93 |  | 0.53× (1) | 0.45× (1) | 0.46× (1) |  | 0.48× (1) | 0.48× (1) |  |  |  |  |  |  |  |  |
| `xml` | libdeflate + PRs -1 | 10.84 |  |  |  |  |  |  |  | 0.49× (1) |  | 0.58× (1) | 0.58× (1) | 0.39× (1) | 0.38× (1) | 0.39× (1) | 0.34× (2) |
| `xml` | ISA-L -0 | 9.83 | 0.53× (1) | 0.53× (1) |  |  |  |  |  | 0.44× (1) | 0.39× (1) |  |  |  |  |  |  |

</details>
<!-- end -->

## Smallest output

This table compares level 10 with the strongest settings of the other libraries, for 1 MB of each file. The smallest other output is the best one from libdeflate + PRs -12, 7-Zip -10, Zultra, Zopfli -15 and ECT -9, -10060 and -30250. ECT -30250 takes about 100 times as long as level 10.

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
| **zmash** | **2,778** | **2,380** | **1,605** | **1,207** | **2,070** | **1,933** | **1,498** | **1,412** | **1,312** | **3,274** | **2,174** | **1,635** | **1,447** | **741** | **337** |
| libdeflate + PRs | 2,385 | 2,059 | 1,517 | 1,227 | 1,649 | 1,514 | 1,192 | 1,271 | 1,319 | 2,429 | 1,585 | 1,450 | 1,422 | 844 | 341 |
| zlib-ng | 2,159 | 1,899 | 1,350 | 1,030 | 1,654 | 1,510 | 1,178 | 1,264 | 1,256 | 2,138 | 1,616 | 1,616 | 1,434 | 842 | 299 |
| ISA-L | 1,329 | 1,129 | 946 | 810 | 984 | 922 | 714 | 781 | 802 | 1,338 | 951 | 1,057 | 1,011 | 599 | 276 |
| zlib | 1,015 | 869 | 725 | 621 | 725 | 691 | 533 | 641 | 654 | 912 | 636 | 748 | 767 | 482 | 261 |
<!-- end -->

<details><summary>Small inputs, compressed by zlib -6 and libdeflate -12</summary>

<!-- cpus.py small decoding table -->
64 bytes:

| MB/s | Ryzen 7 9800X3D | EPYC 9V45 | EPYC 9V74 | EPYC 7763 | Core i5-12400T | Xeon 6975P-C | Xeon 8573C | Xeon 8370C | Core i7-8700B | Apple M4 | Apple M1 | Neoverse V3 | Neoverse N2 | Cortex-A76 | Cortex-A72 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| **zmash** | **642** | **557** | **434** | **350** | **480** | **450** | **349** | **332** | **271** | **796** | **502** | **550** | **470** | **272** | **143** |
| zlib-ng | 356 | 307 | 237 | 181 | 250 | 245 | 190 | 193 | 119 | 358 | 239 | 267 | 227 | 133 | 76 |
| libdeflate + PRs | 334 | 282 | 225 | 163 | 226 | 206 | 165 | 181 | 175 | 265 | 193 | 215 | 209 | 126 | 71 |
| zlib | 271 | 233 | 151 | 125 | 181 | 182 | 131 | 142 | 68 | 239 | 170 | 200 | 170 | 91 | 63 |
| ISA-L | 213 | 142 | 96 | 83 | 144 | 151 | 115 | 126 | 64 | 154 | 109 | 136 | 115 | 60 | 21 |

1 KB:

| MB/s | Ryzen 7 9800X3D | EPYC 9V45 | EPYC 9V74 | EPYC 7763 | Core i5-12400T | Xeon 6975P-C | Xeon 8573C | Xeon 8370C | Core i7-8700B | Apple M4 | Apple M1 | Neoverse V3 | Neoverse N2 | Cortex-A76 | Cortex-A72 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| **zmash** | **569** | **483** | **396** | **324** | **423** | **399** | **307** | **326** | **311** | **676** | **444** | **460** | **424** | **261** | **145** |
| libdeflate + PRs | 485 | 409 | 343 | 264 | 349 | 324 | 253 | 276 | 274 | 474 | 326 | 337 | 321 | 203 | 115 |
| zlib-ng | 436 | 368 | 307 | 252 | 317 | 305 | 233 | 251 | 237 | 503 | 334 | 360 | 326 | 191 | 109 |
| ISA-L | 343 | 275 | 244 | 196 | 259 | 244 | 187 | 203 | 176 | 401 | 268 | 306 | 275 | 154 | 77 |
| zlib | 288 | 249 | 198 | 162 | 200 | 193 | 148 | 167 | 139 | 294 | 195 | 223 | 209 | 120 | 68 |

4 KB:

| MB/s | Ryzen 7 9800X3D | EPYC 9V45 | EPYC 9V74 | EPYC 7763 | Core i5-12400T | Xeon 6975P-C | Xeon 8573C | Xeon 8370C | Core i7-8700B | Apple M4 | Apple M1 | Neoverse V3 | Neoverse N2 | Cortex-A76 | Cortex-A72 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| **zmash** | **991** | **840** | **629** | **489** | **692** | **655** | **505** | **511** | **457** | **1,238** | **745** | **669** | **616** | **380** | **212** |
| libdeflate + PRs | 972 | 815 | 631 | 481 | 640 | 589 | 454 | 511 | 479 | 967 | 626 | 653 | 591 | 346 | 171 |
| zlib-ng | 802 | 680 | 536 | 428 | 572 | 537 | 414 | 452 | 415 | 946 | 600 | 634 | 555 | 316 | 157 |
| ISA-L | 654 | 536 | 466 | 380 | 479 | 452 | 350 | 379 | 345 | 755 | 482 | 546 | 494 | 282 | 142 |
| zlib | 542 | 466 | 385 | 317 | 369 | 353 | 272 | 323 | 290 | 569 | 352 | 406 | 390 | 233 | 130 |
<!-- end -->

</details>

## Sequencing data

Speeding up DNA research is why this library exists. These tests use 4 MiB of each of three kinds of data: aligned reads from a BAM file, and FASTQ files from two Illumina sequencers, a HiSeq with 38 different quality values and a newer NovaSeq with only four. The first two come from NA12878 of the 1000 Genomes Project, and the third from HG002 of Genome in a Bottle, published by Google. Both genomes are public reference samples. [bench/dna.py](bench/dna.py) downloads the data, and [the last section](#how-to-renew-this-page) shows how to repeat the tests, in about two minutes.

BAM files, and some FASTQ files, such as those from bgzip, consist of blocks with up to 64 KB of data, each compressed on its own. Here, each block holds 65,280 bytes, the most that samtools and bgzip put into one. Other FASTQ files are compressed in one piece. All of them also have checksums, which aren't part of these tests.

Each cell shows the speed of zmash on one core, in MB of uncompressed data per second. The number in brackets is how many times as fast that is as the fastest other library. The others are ISA-L, zlib-ng, zlib and "libdeflate + PRs", which is the newest source of libdeflate with [all open pull requests](docs/design.md#where-it-stands) that make it faster. For compression, a level of theirs only counts if its output is as small, or at most 0.1% larger. **Bold** is a loss of more than 3%.

Decompression of the output of zlib -6 and libdeflate -6, in blocks and in one piece:

<!-- cpus.py sequencing decoding table -->
| MB/s | Ryzen 7 9800X3D | Core i5-12400T | Apple M4 | Apple M1 | Cortex-A76 | Cortex-A72 |
|---|---:|---:|---:|---:|---:|---:|
| **BAM** |  |  |  |  |  |  |
| Blocks, zlib | 2,318&nbsp;(**0.87×**) | 1,709&nbsp;(**0.91×**) | 2,356&nbsp;(**0.95×**) | 1,605&nbsp;(**0.87×**) | 789&nbsp;(**0.79×**) | 376&nbsp;(**0.86×**) |
| Blocks, libdeflate | 2,185&nbsp;(**0.86×**) | 1,612&nbsp;(**0.91×**) | 2,240&nbsp;(**0.97×**) | 1,531&nbsp;(**0.89×**) | 774&nbsp;(**0.82×**) | 371&nbsp;(**0.89×**) |
| One piece, zlib | 2,635&nbsp;(**0.92×**) | 1,953&nbsp;(**0.95×**) | 2,748&nbsp;(0.97×) | 1,889&nbsp;(**0.95×**) | 802&nbsp;(**0.75×**) | 369&nbsp;(**0.87×**) |
| **HiSeq FASTQ** |  |  |  |  |  |  |
| Blocks, zlib | 2,987&nbsp;(0.98×) | 2,212&nbsp;(1.01×) | 2,913&nbsp;(1.02×) | 2,037&nbsp;(**0.93×**) | 1,080&nbsp;(**0.89×**) | 512&nbsp;(0.97×) |
| Blocks, libdeflate | 2,403&nbsp;(**0.94×**) | 1,759&nbsp;(**0.95×**) | 2,343&nbsp;(0.98×) | 1,665&nbsp;(**0.91×**) | 948&nbsp;(**0.94×**) | 465&nbsp;(0.99×) |
| One piece, zlib | 3,471&nbsp;(1.01×) | 2,622&nbsp;(1.04×) | 3,491&nbsp;(**0.86×**) | 2,429&nbsp;(**0.90×**) | 1,125&nbsp;(**0.84×**) | 482&nbsp;(**0.96×**) |
| **NovaSeq FASTQ** |  |  |  |  |  |  |
| Blocks, zlib | 2,993&nbsp;(**0.88×**) | 2,196&nbsp;(**0.89×**) | 3,077&nbsp;(**0.95×**) | 2,118&nbsp;(**0.86×**) | 1,134&nbsp;(**0.85×**) | 545&nbsp;(**0.93×**) |
| Blocks, libdeflate | 2,644&nbsp;(**0.86×**) | 1,921&nbsp;(**0.88×**) | 2,634&nbsp;(**0.93×**) | 1,849&nbsp;(**0.86×**) | 1,012&nbsp;(**0.86×**) | 490&nbsp;(**0.92×**) |
| One piece, zlib | 3,763&nbsp;(**0.96×**) | 2,841&nbsp;(1.01×) | 3,932&nbsp;(**0.88×**) | 2,734&nbsp;(**0.91×**) | 1,186&nbsp;(**0.82×**) | 514&nbsp;(**0.95×**) |
<!-- end -->

Compression of 32 such blocks from all over each file. The ratio is the size of the data divided by that of the output. Levels 1 to 3 use different code on ARM. Where that changes the ratio, the second number is for ARM:

<!-- cpus.py sequencing level table -->
| MB/s | Ratio | Ryzen 7 9800X3D | Core i5-12400T | Apple M4 | Apple M1 | Cortex-A76 | Cortex-A72 |
|---|---:|---:|---:|---:|---:|---:|---:|
| **BAM** |  |  |  |  |  |  |  |
| Level 1 | 3.54 | 1,237&nbsp;(1.08×) | 877&nbsp;(1.03×) | 1,227&nbsp;(2.99×) | 868&nbsp;(3.02×) | 355&nbsp;(2.25×) | 138&nbsp;(1.85×) |
| Level 2 | 3.61&nbsp;/&nbsp;3.62 | 1,135&nbsp;(3.24×) | 792&nbsp;(2.36×) | 1,137&nbsp;(3.03×) | 812&nbsp;(2.92×) | 325&nbsp;(2.49×) | 123&nbsp;(1.90×) |
| Level 3 | 3.73&nbsp;/&nbsp;3.72 | 808&nbsp;(3.39×) | 556&nbsp;(3.25×) | 819&nbsp;(3.08×) | 591&nbsp;(3.07×) | 229&nbsp;(2.36×) | 90&nbsp;(2.05×) |
| Level 4 | 3.84 | 412&nbsp;(2.74×) | 280&nbsp;(2.61×) | 370&nbsp;(2.46×) | 267&nbsp;(2.32×) | 100&nbsp;(1.57×) | 40&nbsp;(1.39×) |
| Level 6 | 3.87 | 332&nbsp;(9.60×) | 218&nbsp;(10.1×) | 286&nbsp;(7.75×) | 206&nbsp;(8.18×) | 74&nbsp;(6.65×) | 29&nbsp;(5.28×) |
| Level 8 | 3.90 | 222&nbsp;(6.43×) | 146&nbsp;(6.74×) | 183&nbsp;(4.95×) | 133&nbsp;(5.25×) | 47&nbsp;(4.19×) | 17&nbsp;(3.16×) |
| Level 9 | 3.96 | 56&nbsp;(5.07×) | 39&nbsp;(5.60×) | 47&nbsp;(4.06×) | 34&nbsp;(4.54×) | 14&nbsp;(4.33×) | 4.7&nbsp;(3.07×) |
| **HiSeq FASTQ** |  |  |  |  |  |  |  |
| Level 1 | 4.18&nbsp;/&nbsp;4.24 | 1,201&nbsp;(2.28×) | 834&nbsp;(2.36×) | 1,150&nbsp;(2.42×) | 815&nbsp;(2.32×) | 309&nbsp;(1.75×) | 121&nbsp;(1.45×) |
| Level 2 | 4.32&nbsp;/&nbsp;4.37 | 1,023&nbsp;(2.83×) | 714&nbsp;(2.56×) | 961&nbsp;(2.43×) | 687&nbsp;(2.38×) | 258&nbsp;(1.91×) | 101&nbsp;(1.48×) |
| Level 3 | 4.55&nbsp;/&nbsp;4.57 | 736&nbsp;(3.15×) | 494&nbsp;(3.04×) | 714&nbsp;(3.02×) | 523&nbsp;(2.99×) | 190&nbsp;(2.14×) | 76&nbsp;(1.91×) |
| Level 4 | 4.93 | 417&nbsp;(18.6×) | 288&nbsp;(20.3×) | 373&nbsp;(15.5×) | 268&nbsp;(16.0×) | 100&nbsp;(13.3×) | 40&nbsp;(11.1×) |
| Level 6 | 4.99 | 341&nbsp;(15.2×) | 230&nbsp;(16.2×) | 299&nbsp;(12.5×) | 214&nbsp;(12.8×) | 76&nbsp;(10.1×) | 29&nbsp;(8.15×) |
| Level 8 | 5.03 | 216&nbsp;(9.67×) | 147&nbsp;(10.3×) | 184&nbsp;(7.67×) | 134&nbsp;(8.03×) | 47&nbsp;(6.23×) | 17&nbsp;(4.82×) |
| Level 9 | 5.19 | 55&nbsp;(4.20×) | 37&nbsp;(4.50×) | 48&nbsp;(3.55×) | 35&nbsp;(3.81×) | 14&nbsp;(3.31×) | 4.6&nbsp;(2.38×) |
| **NovaSeq FASTQ** |  |  |  |  |  |  |  |
| Level 1 | 4.38&nbsp;/&nbsp;4.33 | 1,265&nbsp;(1.06×) | 878&nbsp;(1.01×) | 1,223&nbsp;(1.24×) | 875&nbsp;(1.20×) | 320&nbsp;(**0.81×**) | 124&nbsp;(**0.65×**) |
| Level 2 | 4.53&nbsp;/&nbsp;4.47 | 1,073&nbsp;(1.99×) | 745&nbsp;(1.83×) | 993&nbsp;(1.01×) | 714&nbsp;(0.98×) | 259&nbsp;(**0.65×**) | 101&nbsp;(**0.53×**) |
| Level 3 | 4.77&nbsp;/&nbsp;4.68 | 758&nbsp;(2.76×) | 512&nbsp;(2.59×) | 747&nbsp;(1.92×) | 544&nbsp;(1.94×) | 194&nbsp;(1.49×) | 78&nbsp;(1.14×) |
| Level 4 | 5.19 | 459&nbsp;(8.05×) | 317&nbsp;(7.62×) | 412&nbsp;(7.05×) | 294&nbsp;(6.86×) | 107&nbsp;(4.04×) | 42&nbsp;(3.69×) |
| Level 6 | 5.21 | 356&nbsp;(7.24×) | 240&nbsp;(6.66×) | 315&nbsp;(6.23×) | 226&nbsp;(6.17×) | 78&nbsp;(3.49×) | 30&nbsp;(3.08×) |
| Level 8 | 5.24 | 206&nbsp;(12.5×) | 141&nbsp;(13.5×) | 180&nbsp;(10.5×) | 131&nbsp;(11.0×) | 46&nbsp;(8.73×) | 17&nbsp;(6.79×) |
| Level 9 | 5.48 | 51&nbsp;(4.80×) | 36&nbsp;(5.27×) | 45&nbsp;(4.14×) | 32&nbsp;(4.45×) | 13&nbsp;(4.08×) | 4.5&nbsp;(2.94×) |
<!-- end -->

As with other data, a win at a level doesn't mean that nothing is faster. On the Cortex-A76 and A72, libdeflate + PRs -1 is faster than level 1 with all three kinds of data, but with BAM and HiSeq, its output is 0.3% and 2.4% larger, so it doesn't count. With BAM on x86-64, it's only 0.1% larger and does count, which is why level 1 has a much smaller lead there. [The list above](#what-to-improve-next) shows the worst such case for each kind of data.

That list also covers levels 5 and 7, which aren't in the table: level 5 makes the same output as level 6 here, and level 7's is about half a percent smaller or larger. Level 10 is missing because ECT, Zopfli and 7-Zip, the ones to compare it with, aren't in this test. The test includes only levels 1, 2, 3, 6 and 9 of zlib-ng, and 1, 6 and 9 of zlib.

## Memory

These tables show how much memory a compressor or decompressor has in use while it works, not counting the input and the room for the output. Memory in use is what it has written to, in whole pages of 4 KB, and the stack. Each number is the largest of the 12 files, or of so many bytes from the middle of each, on x86-64 with Linux. For zmash, the number in brackets is the least that any setting of another library needs, among those whose output is as small, or at most 0.1% larger. **Bold** means that zmash needs more. libdeflate, ECT and Zopfli don't work in pieces.

<!-- cpus.py memory -->
<picture><source media="(prefers-color-scheme: dark)" srcset="docs/memory-dark.svg"><img alt="Memory in use of every level and of decompression, for zmash and other libraries" src="docs/memory.svg"></picture>

| Compression, KB in use | 1 KB | 4 KB | 64 KB | 1 MB | 1 MB in pieces of 64 KB | 100 messages of 100 bytes |
|---|---:|---:|---:|---:|---:|---:|
| **zmash -0** | 7 (19) | 7 (27) | 7 (27) | 7 (27) | **239** (67) | **143** (7) |
| **zmash -1** | **207** (41) | **251** (53) | **523** (183) | **615** (275) | **719** (275) | **363** (123) |
| **zmash -2** | **207** (99) | **251** (115) | **523** (271) | **615** (275) | **707** (275) | **247** (123) |
| **zmash -3** | 191 (645) | **251** (115) | **535** (271) | **651** (275) | **727** (275) | **283** (123) |
| **zmash -4** | 191 (645) | 211 (251) | 663 (1,995) | 687 (855) | 871 (-) | **283** (123) |
| **zmash -5** | 191 (645) | 359 (575) | 791 (1,995) | 815 (7,443) | 999 (-) | **283** (123) |
| **zmash -6** | 191 (645) | 359 (575) | 791 (1,995) | 835 (7,443) | 1,003 (-) | **283** (123) |
| **zmash -7** | 191 (645) | 359 (575) | 903 (1,995) | 947 (7,443) | 1,115 (-) | **283** (123) |
| **zmash -8** | 191 (645) | 379 (575) | 967 (1,995) | 1,011 (7,443) | 1,179 (-) | **283** (123) |
| **zmash -9** | 375 (645) | 579 (575) | **3,599** (1,995) | 5,131 (7,467) | 5,267 (-) | **503** (123) |
| **zmash -10** | 639 (-) | 867 (1,293) | 6,767 (-) | 47,763 (-) | 10,495 (-) | 699 (-) |
| libslz -1 | 66 | 66 | 66 | 66 | 67 | 7 |
| ISA-L -0 | 19 | 27 | 27 | 27 | 87 | 39 |
| ISA-L -1 | 41 | 53 | 173 | 297 | 361 | 57 |
| ISA-L -2 | 41 | 57 | 217 | 345 | 409 | 105 |
| ISA-L -3 | 45 | 77 | 233 | 361 | 425 | 109 |
| libdeflate + PRs -1 | 67 | 67 | 183 | 183 | - | - |
| libdeflate + PRs -2 | 219 | 231 | 363 | 651 | - | - |
| libdeflate + PRs -3 | 219 | 231 | 363 | 619 | - | - |
| libdeflate + PRs -4 | 219 | 231 | 363 | 635 | - | - |
| libdeflate + PRs -5 | 227 | 255 | 551 | 855 | - | - |
| libdeflate + PRs -6 to -9 | 227 | 251 | 551 | 855 | - | - |
| libdeflate + PRs -10 | 483 | 575 | 1,995 | 7,443 | - | - |
| libdeflate + PRs -11 | 483 | 575 | 2,091 | 8,227 | - | - |
| libdeflate + PRs -12 | 483 | 575 | 2,111 | 7,467 | - | - |
| zlib -1 | 99 | 115 | 275 | 275 | 275 | 123 |
| zlib -6 to -9 | 99 | 115 | 271 | 275 | 275 | 123 |
| miniz_oxide -1 to -9 | 324 | 324 | 324 | 324 | 324 | 324 |
| zlib-ng -1 to -6 | 219 | 235 | 331 | 335 | 335 | 231 |
| zlib-ng -9 | 219 | 231 | 331 | 335 | 335 | 231 |
| zlib-rs -1 | 319 | 323 | 379 | 379 | 379 | 319 |
| zlib-rs -6 to -9 | 320 | 324 | 344 | 352 | 352 | 320 |
| ECT -9 | 645 | 1,293 | 2,497 | 26,453 | - | - |
| Zopfli -15 | 1,256 | 1,552 | 6,636 | 67,032 | - | - |

| Decompression, KB in use | 1 KB | 4 KB | 64 KB | 1 MB | 1 MB in pieces of 64 KB |
|---|---:|---:|---:|---:|---:|
| **zmash** | **27** (7) | **247** (7) | **343** (7) | **219** (7) | **411** (51) |
| libslz | 7 | 7 | 7 | 7 | - |
| libdeflate + PRs | 51 | 51 | 51 | 51 | - |
| zlib | 19 | 19 | 19 | 19 | 51 |
| zlib-rs | 55 | 55 | 55 | 55 | 55 |
| zlib-ng | 27 | 59 | 63 | 63 | 91 |
| ISA-L | 34 | 34 | 34 | 34 | 94 |
| miniz_oxide | 19 | 19 | 19 | 19 | 107 |
<!-- end -->

When a zmash compressor or decompressor is dropped, its memory is kept for the next one, because many programs make a new one for every message (see [the design](docs/design.md#compression-in-pieces)). `free_unused_memory` gives it back to the system.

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

**Sizes at random.** If all messages have the same size, a CPU learns when each one ends, and never guesses wrong. That flatters every checksum. Real messages have different sizes, so there are also tests with random sizes of 1 to 64 and 1 to 1024 bytes, in a different order in each round.

Not measured here: CPUs without AVX2 or NEON, large files, other kinds of data, and libraries that are rarely the fastest, such as miniz_oxide and QPL, and zlib-rs except for decompression in pieces.

## How to renew this page

```sh
TAGS="gccn clangn" bench/setup.sh ~/bench-data all   # once for each machine: the other libraries, built for its CPU, and the test data
bench/cpus.sh >raw.tsv               # on each machine, about ten minutes
bench/cpus.py add zen5 raw.tsv       # its name, from the list in cpus.py
bench/dna.py ~/bench-data            # once for each machine: the sequencing data, 12 MB
bench/cpus.sh dna >dna.tsv           # on each machine, about two minutes
bench/cpus.py add dna zen5 dna.tsv
bench/cpus.sh files >files.tsv       # on any machine, about ten minutes: the smallest output of each file
bench/cpus.py add files files.tsv
bench/cpus.sh memory >memory.tsv      # with Linux on x86-64, about two minutes
bench/cpus.py add memory memory.tsv
bench/sizes.py ~/bench-data/libraries/src out >sizes.tsv   # with Linux on x86-64 and on 64-bit ARM, about ten minutes
bench/cpus.py add sizes x86-64 sizes.tsv
bench/cpus.py                        # writes this page, the tables in docs/design.md and docs/targets.md, and the pictures
```
