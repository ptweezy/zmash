# Results

How zmash does beside the fastest other libraries that compress and decompress DEFLATE, on every CPU at hand. [bench/cpus.py](bench/cpus.py) makes this page from the numbers in [bench/cpus](bench/cpus). [The design](docs/design.md) explains how the library works and [how the numbers are made](docs/design.md#how-the-numbers-are-made).

- [What to improve next](#what-to-improve-next)
- [All CPUs](#all-cpus)
- [Direct Comparisons at Every Level](#direct-comparisons-at-every-level)
- [Smallest output](#smallest-output)
- [Decompression](#decompression)
- [Sequencing data](#sequencing-data)
- [Memory](#memory)
- [How to renew this page](#how-to-renew-this-page)

## What to improve next

[The goals](README.md#goals) measure zmash against the best library there is, including zmash itself. This table shows how often that is zmash. A case is one level with one size, or one test with [sequencing data](#sequencing-data), on one CPU, with all libraries whose output is as small. [Another table](#smallest-output) has the files where the output of another library is smaller.

<!-- cpus.py goals -->
| The library to beat | is zmash itself | is another one |
|---|---:|---:|
| Speed of compression | 705 of 705 cases | 0 |
| Speed of decompression | 77 of 90 cases | 13 |
| Speed of compression, sequencing data | 155 of 162 cases | 7 |
| Speed of decompression, sequencing data | 5 of 54 cases | 49 |
| Memory | 28 of 74 cases | 46 |
<!-- end -->

All tests follow, the smallest lead first. "Now" is how many times as fast zmash is as the best other library whose output is at least as small, or at most 0.1% larger. The rows "others are faster, with larger output" look from the other side: at a level of another library, and at the fastest level of zmash whose output is as small. Where only level 10 is that small, the number is tiny, because level 10 is made for size alone. A row goes away when its goal is reached on all CPUs. The rows with BAM and FASTQ, which are [sequencing data](#sequencing-data), only cover some of the CPUs.

<!-- cpus.py improve -->
### Losses: another library is faster

| | What | Where it is worst | Now | Goal | Best other library there | Next weakest |
|---:|---|---|---:|---:|---|---|
| 1 | Compression, `samba` alone: others are faster, with larger output | EPYC 9V45 | **0.069×** | 2.00× | libdeflate + PRs -10, ratio 8.31 | Xeon 8370C 0.073×, Ryzen 7 9800X3D 0.075× |
| 2 | Compression, `osdb` alone: others are faster, with larger output | Core i7-8700B | **0.071×** | 2.00× | libdeflate + PRs -10, ratio 2.77 | EPYC 9V45 0.081×, Xeon 8370C 0.083× |
| 3 | Compression, `dickens` alone: others are faster, with larger output | Core i7-8700B | **0.074×** | 2.00× | libdeflate + PRs -10, ratio 2.74 | EPYC 9V45 0.10×, Xeon 8370C 0.10× |
| 4 | Compression, `xml` alone: others are faster, with larger output | Cortex-A72 | **0.10×** | 2.00× | zlib-ng -9, ratio 27.80 | Core i7-8700B 0.14×, Cortex-A76 0.14× |
| 5 | Compression, `ooffice` alone: others are faster, with larger output | Xeon 8370C | **0.11×** | 2.00× | libdeflate + PRs -12, ratio 1.95 | Neoverse N2 0.11×, Core i7-8700B 0.11× |
| 6 | Compression, `reymont` alone: others are faster, with larger output | EPYC 9V45 | **0.11×** | 2.00× | libdeflate + PRs -10, ratio 3.94 | Xeon 8370C 0.11×, EPYC 7763 0.11× |
| 7 | Compression, `webster` alone: others are faster, with larger output | EPYC 9V45 | **0.11×** | 2.00× | libdeflate + PRs -10, ratio 3.50 | Xeon 8370C 0.11×, EPYC 7763 0.11× |
| 8 | Compression, `mozilla` alone: others are faster, with larger output | EPYC 9V45 | **0.12×** | 2.00× | libdeflate + PRs -11, ratio 3.60 | Xeon 8370C 0.13×, Ryzen 7 9800X3D 0.13× |
| 9 | Compression, `nci` alone: others are faster, with larger output | EPYC 9V45 | **0.16×** | 2.00× | libdeflate + PRs -11, ratio 11.63 | Ryzen 7 9800X3D 0.18×, Core i7-8700B 0.18× |
| 10 | Compression, HiSeq FASTQ, blocks of 64 KB: others are faster, with larger output | Cortex-A72 | **0.18×** | 2.00× | libdeflate -11, ratio 5.21 | Ryzen 7 9800X3D 0.19×, Cortex-A76 0.20× |
| 11 | Compression, NovaSeq FASTQ, blocks of 64 KB: others are faster, with larger output | Cortex-A72 | **0.22×** | 2.00× | libdeflate -11, ratio 5.52 | Ryzen 7 9800X3D 0.23×, Cortex-A76 0.24× |
| 12 | Compression, `x-ray` alone: others are faster, with larger output | Cortex-A72 | **0.41×** | 2.00× | libdeflate + PRs -10, ratio 1.41 | Cortex-A76 0.55×, Xeon 8573C 0.74× |
| 13 | Compression, NovaSeq FASTQ, blocks of 64 KB, level 2 | Cortex-A72 | **0.53×** | 2.00× | libdeflate + PRs -1 | Cortex-A76 0.65×, Apple M1 0.98× |
| 14 | Compression, `mr` alone: others are faster, with larger output | Cortex-A72 | **0.55×** | 2.00× | libslz -1, ratio 1.33 | Neoverse N2 0.65×, Cortex-A76 0.67× |
| 15 | Compression, 256 bytes: others are faster, with larger output | Xeon 8370C | **0.55×** | 2.00× | ISA-L -0, ratio 1.04 | EPYC 9V45 0.55×, Cortex-A72 0.57× |
| 16 | Compression, `sao` alone: others are faster, with larger output | Cortex-A72 | **0.57×** | 2.00× | libdeflate + PRs -10, ratio 1.37 | Cortex-A76 0.77×, Neoverse V3 0.83× |
| 17 | Compression, NovaSeq FASTQ, blocks of 64 KB, level 1 | Cortex-A72 | **0.64×** | 2.00× | libdeflate + PRs -1 | Cortex-A76 0.81×, Core i5-12400T 1.02× |
| 18 | Checksums, CRC-32, 64 bytes | Core i7-8700B | **0.69×** | 2.00× | libdeflate | Neoverse N2 1.04×, Cortex-A76 1.07× |
| 19 | Compression, files of 1 MB: others are faster, with larger output | Cortex-A72 | **0.71×** | 2.00× | libslz -1, ratio 1.89 | Cortex-A76 0.90×, Neoverse N2 0.91× |
| 20 | Decompression, BAM, one piece from zlib -6 | Cortex-A76 | **0.75×** | 2.00× | libdeflate | Cortex-A72 0.85×, Ryzen 7 9800X3D 0.90× |
| 21 | Checksums, CRC-32, 1 KB | Core i7-8700B | **0.78×** | 2.00× | ISA-L | Apple M1 0.93×, EPYC 7763 0.99× |
| 22 | Compression, BAM, blocks of 64 KB: others are faster, with larger output | Cortex-A72 | **0.78×** | 2.00× | libdeflate -10, ratio 3.92 | Cortex-A76 0.95× |
| 23 | Checksums, CRC-32, 1 to 64 bytes | Core i7-8700B | **0.78×** | 2.00× | zlib | Core i5-12400T 1.09×, EPYC 7763 1.12× |
| 24 | Decompression, BAM, blocks of 64 KB from zlib -6 | Cortex-A76 | **0.79×** | 2.00× | libdeflate | Ryzen 7 9800X3D 0.87×, Apple M1 0.88× |
| 25 | Compression, NovaSeq FASTQ, blocks of 64 KB, level 3 | Cortex-A72 | **0.80×** | 2.00× | libdeflate -1 | Cortex-A76 0.92×, Apple M4 1.45× |
| 26 | Compression, 4 KB: others are faster, with larger output | Cortex-A72 | **0.80×** | 2.00× | libslz -1, ratio 1.52 | Neoverse N2 0.94×, Xeon 8370C 0.96× |
| 27 | Decompression, BAM, blocks of 64 KB from libdeflate -6 | Cortex-A76 | **0.82×** | 2.00× | libdeflate | Ryzen 7 9800X3D 0.86×, Apple M1 0.89× |
| 28 | Decompression, NovaSeq FASTQ, one piece from zlib -6 | Cortex-A76 | **0.82×** | 2.00× | libdeflate | Cortex-A72 0.86×, Apple M4 0.87× |
| 29 | Checksums, CRC-32, 1 to 1024 bytes | Core i7-8700B | **0.83×** | 2.00× | libdeflate | Cortex-A72 1.06×, Cortex-A76 1.09× |
| 30 | Decompression, NovaSeq FASTQ, blocks of 64 KB from zlib -6 | Cortex-A76 | **0.84×** | 2.00× | libdeflate | Ryzen 7 9800X3D 0.85×, Apple M1 0.87× |
| 31 | Decompression, HiSeq FASTQ, one piece from zlib -6 | Cortex-A76 | **0.85×** | 2.00× | libdeflate | Apple M1 0.90×, Apple M4 0.90× |
| 32 | Decompression, NovaSeq FASTQ, blocks of 64 KB from libdeflate -6 | Ryzen 7 9800X3D | **0.85×** | 2.00× | libdeflate | Cortex-A76 0.85×, Apple M1 0.85× |
| 33 | Checksums, Adler-32, 64 bytes | EPYC 9V45 | **0.87×** | 2.00× | zlib-ng | Cortex-A76 0.92×, Apple M4 1.00× |
| 34 | Decompression, files of 1 MB | Cortex-A76 | **0.88×** | 2.00× | libdeflate | Cortex-A72 0.96×, EPYC 7763 0.97× |
| 35 | Decompression, HiSeq FASTQ, blocks of 64 KB from zlib -6 | Cortex-A76 | **0.89×** | 2.00× | libdeflate | Apple M1 0.95×, Ryzen 7 9800X3D 0.97× |
| 36 | Decompression, HiSeq FASTQ, blocks of 64 KB from libdeflate -6 | Apple M1 | **0.92×** | 2.00× | libdeflate | Ryzen 7 9800X3D 0.93×, Cortex-A76 0.95× |
| 37 | Decompression, 64 KB | Cortex-A76 | **0.92×** | 2.00× | libdeflate | EPYC 7763 0.95×, Core i7-8700B 0.96× |
| 38 | Checksums, Adler-32, 1 KB | Ryzen 7 9800X3D | **0.92×** | 2.00× | zlib-ng | Cortex-A72 0.96×, EPYC 7763 0.96× |
| 39 | Checksums, CRC-32, 1 MB | Xeon 8573C | **0.94×** | 2.00× | zlib-ng | Xeon 8370C 0.98×, Apple M1 0.99× |
| 40 | Decompression in pieces, Pieces of 1 KB | EPYC 9V45 | **0.94×** | 2.00× | zlib-ng | Ryzen 7 9800X3D 0.99×, EPYC 9V74 1.00× |
| 41 | Decompression in pieces, Pieces of 64 KB | Cortex-A76 | **0.95×** | 2.00× | zlib-ng | Neoverse N2 1.02×, Core i7-8700B 1.04× |
| 42 | Decompression, 4 KB | Core i7-8700B | **0.96×** | 2.00× | libdeflate | Xeon 8370C 0.99×, EPYC 9V74 1.00× |
| 43 | Compression, 1 KB: others are faster, with larger output | Xeon 6975P-C | **0.96×** | 2.00× | libdeflate + PRs -1, ratio 1.84 | Xeon 8370C 0.97×, Core i5-12400T 0.97× |

### Ties: within 3% of the best other library

| | What | Where it is worst | Now | Goal | Best other library there | Next weakest |
|---:|---|---|---:|---:|---|---|
| 44 | Checksums, Adler-32, 1 MB | Cortex-A72 | **1.00×** | 2.00× | zlib | EPYC 7763 1.01×, Ryzen 7 9800X3D 1.03× |
| 45 | Compression, BAM, blocks of 64 KB, level 1 | Core i5-12400T | **1.03×** | 2.05× | libdeflate + PRs -1 | Ryzen 7 9800X3D 1.08×, Cortex-A72 1.54× |

### Wins: zmash itself is the library to beat

<details><summary>52 of them</summary>

| | What | Where it is worst | Now | Goal | Best other library there | Next weakest |
|---:|---|---|---:|---:|---|---|
| 46 | Checksums, Adler-32, 1 to 1024 bytes | Core i5-12400T | **1.04×** | 2.07× | libdeflate | Cortex-A72 1.10×, Cortex-A76 1.39× |
| 47 | Decompression in pieces, Pieces of 4 KB | Neoverse N2 | **1.04×** | 2.08× | zlib-ng | Neoverse V3 1.04×, EPYC 7763 1.05× |
| 48 | Decompression, 1 KB | Core i7-8700B | **1.13×** | 2.25× | libdeflate | EPYC 9V74 1.14×, Xeon 8370C 1.16× |
| 49 | Checksums, Adler-32, 1 to 64 bytes | Ryzen 7 9800X3D | **1.20×** | 2.41× | libdeflate | Cortex-A72 1.43×, Cortex-A76 1.87× |
| 50 | Compression, level 9, files of 1 MB | Cortex-A72 | **1.27×** | 2.53× | libdeflate + PRs -11 | Cortex-A76 1.71×, Neoverse N2 2.13× |
| 51 | Compression, HiSeq FASTQ, blocks of 64 KB, level 1 | Cortex-A72 | **1.27×** | 2.54× | libdeflate -1 | Cortex-A76 1.52×, Core i5-12400T 2.21× |
| 52 | Decompression, 256 bytes | Core i7-8700B | **1.33×** | 2.65× | libdeflate | EPYC 9V74 1.40×, Xeon 8370C 1.40× |
| 53 | Compression, 4 KB, level 1 | Cortex-A72 | **1.33×** | 2.66× | libdeflate + PRs -1 | Xeon 8370C 1.59×, EPYC 7763 1.61× |
| 54 | Compression, 4 KB, level 9 | Cortex-A72 | **1.35×** | 2.70× | libdeflate + PRs -11 | Neoverse V3 1.44×, Neoverse N2 1.55× |
| 55 | Compression, BAM, blocks of 64 KB, level 2 | Cortex-A72 | **1.38×** | 2.75× | libdeflate -1 | Cortex-A76 1.77×, Apple M1 2.33× |
| 56 | Compression, BAM, blocks of 64 KB, level 4 | Cortex-A72 | **1.40×** | 2.80× | libdeflate -8 | Cortex-A76 1.75×, Apple M1 2.49× |
| 57 | Compression, HiSeq FASTQ, blocks of 64 KB, level 2 | Cortex-A72 | **1.48×** | 2.95× | zlib-ng -3 | Cortex-A76 1.91×, Core i5-12400T 1.92× |
| 58 | Decompression, 64 bytes | Core i7-8700B | **1.56×** | 3.12× | libdeflate + PRs | Xeon 8370C 1.75×, Ryzen 7 9800X3D 1.80× |
| 59 | Compression, level 1, files of 1 MB | Cortex-A72 | **1.74×** | 3.47× | libdeflate -1 | Xeon 6975P-C 1.88×, Xeon 8573C 1.95× |
| 60 | Compression, 1 KB, level 1 | Cortex-A72 | **2.05×** | 4.10× | libdeflate + PRs -1 | Neoverse V3 2.26×, Neoverse N2 2.35× |
| 61 | Compression, HiSeq FASTQ, blocks of 64 KB, level 3 | Cortex-A72 | **2.05×** | 4.11× | libdeflate + PRs -5 | Cortex-A76 2.38×, Apple M4 3.25× |
| 62 | Compression, BAM, blocks of 64 KB, level 3 | Cortex-A72 | **2.06×** | 4.11× | zlib-ng -6 | Cortex-A76 2.36×, Apple M4 3.01× |
| 63 | Compression, NovaSeq FASTQ, blocks of 64 KB, level 7 | Cortex-A72 | **2.08×** | 4.16× | libdeflate -8 | Cortex-A76 3.00×, Apple M1 4.81× |
| 64 | Compression, 64 bytes, level 1 | Xeon 8370C | **2.13×** | 4.25× | libdeflate + PRs -1 | Ryzen 7 9800X3D 2.15×, EPYC 9V45 2.21× |
| 65 | Compression, 256 bytes, level 1 | Cortex-A72 | **2.15×** | 4.29× | libdeflate + PRs -1 | Neoverse V3 2.29×, Neoverse N2 2.30× |
| 66 | Compression, HiSeq FASTQ, blocks of 64 KB, level 9 | Cortex-A72 | **2.19×** | 4.37× | libdeflate -11 | Cortex-A76 3.17×, Apple M4 3.62× |
| 67 | Compression, level 4, files of 1 MB | Cortex-A72 | **2.27×** | 4.54× | libdeflate + PRs -8 | Neoverse N2 2.87×, Cortex-A76 2.92× |
| 68 | Compression, level 3, files of 1 MB | Cortex-A72 | **2.42×** | 4.84× | libdeflate + PRs -5 | Neoverse V3 2.62×, Cortex-A76 2.83× |
| 69 | Compression, level 2, files of 1 MB | Cortex-A72 | **2.45×** | 4.90× | zlib-ng -3 | Neoverse V3 2.80×, Cortex-A76 2.94× |
| 70 | Compression, BAM, blocks of 64 KB, level 9 | Cortex-A72 | **2.58×** | 5.17× | libdeflate -12 | Cortex-A76 3.65×, Apple M4 4.11× |
| 71 | Compression, NovaSeq FASTQ, blocks of 64 KB, level 9 | Cortex-A72 | **2.71×** | 5.42× | libdeflate -11 | Cortex-A76 3.82×, Apple M4 4.18× |
| 72 | Compression, 4 KB, level 8 | Cortex-A72 | **2.80×** | 5.59× | libdeflate + PRs -10 | Neoverse V3 3.05×, Neoverse N2 3.10× |
| 73 | Compression, BAM, blocks of 64 KB, level 8 | Cortex-A72 | **2.89×** | 5.78× | libdeflate -10 | Cortex-A76 3.92×, Apple M4 4.96× |
| 74 | Compression, level 8, files of 1 MB | Cortex-A72 | **3.05×** | 6.10× | libdeflate + PRs -10 | Neoverse N2 4.09×, Cortex-A76 4.50× |
| 75 | Compression, NovaSeq FASTQ, blocks of 64 KB, level 6 | Cortex-A72 | **3.14×** | 6.28× | libdeflate -9 | Cortex-A76 4.54×, Apple M4 7.21× |
| 76 | Compression, NovaSeq FASTQ, blocks of 64 KB, level 5 | Cortex-A72 | **3.14×** | 6.29× | libdeflate -9 | Cortex-A76 4.53×, Apple M1 7.22× |
| 77 | Compression, BAM, blocks of 64 KB, level 7 | Cortex-A72 | **3.63×** | 7.26× | libdeflate -10 | Cortex-A76 4.94×, Apple M4 6.26× |
| 78 | Compression, 4 KB, level 10 | EPYC 9V45 | **3.70×** | 7.41× | ECT -9 | Core i7-8700B 3.93×, Ryzen 7 9800X3D 4.09× |
| 79 | Compression, NovaSeq FASTQ, blocks of 64 KB, level 4 | Cortex-A72 | **3.74×** | 7.47× | libdeflate -8 | Cortex-A76 5.21×, Apple M1 7.79× |
| 80 | Compression, level 7, files of 1 MB | Cortex-A72 | **4.39×** | 8.79× | libdeflate + PRs -10 | Neoverse N2 5.19×, Cortex-A76 5.65× |
| 81 | Compression, HiSeq FASTQ, blocks of 64 KB, level 8 | Cortex-A72 | **4.58×** | 9.15× | libdeflate -10 | Cortex-A76 6.23×, Apple M4 7.63× |
| 82 | Compression, BAM, blocks of 64 KB, level 6 | Cortex-A72 | **4.77×** | 9.53× | libdeflate -10 | Cortex-A76 6.24×, Apple M4 7.70× |
| 83 | Compression, BAM, blocks of 64 KB, level 5 | Cortex-A72 | **4.77×** | 9.54× | libdeflate -10 | Cortex-A76 6.25×, Apple M4 7.79× |
| 84 | Compression, HiSeq FASTQ, blocks of 64 KB, level 7 | Cortex-A72 | **5.92×** | 11.8× | libdeflate -10 | Cortex-A76 8.03×, Apple M4 10.0× |
| 85 | Compression, level 6, files of 1 MB | Cortex-A72 | **5.97×** | 11.9× | libdeflate + PRs -10 | Neoverse N2 6.68×, Neoverse V3 7.17× |
| 86 | Compression, NovaSeq FASTQ, blocks of 64 KB, level 8 | Cortex-A72 | **6.41×** | 12.8× | libdeflate -10 | Cortex-A76 8.56×, Apple M4 10.6× |
| 87 | Compression, level 5, files of 1 MB | Cortex-A72 | **6.97×** | 13.9× | libdeflate + PRs -10 | Neoverse N2 7.76×, Neoverse V3 8.12× |
| 88 | Compression, HiSeq FASTQ, blocks of 64 KB, level 5 | Cortex-A72 | **7.64×** | 15.3× | libdeflate -10 | Cortex-A76 10.1×, Apple M4 12.4× |
| 89 | Compression, HiSeq FASTQ, blocks of 64 KB, level 6 | Cortex-A72 | **7.74×** | 15.5× | libdeflate -10 | Cortex-A76 10.1×, Apple M4 12.4× |
| 90 | Compression, HiSeq FASTQ, blocks of 64 KB, level 4 | Cortex-A72 | **10.5×** | 21.0× | libdeflate -10 | Cortex-A76 13.3×, Apple M4 15.6× |
| 91 | Compression, 64 bytes, level 10 | EPYC 9V45 | **14.4×** | 28.9× | Zopfli -15 | EPYC 9V74 14.6×, EPYC 7763 15.5× |
| 92 | Compression, 1 KB, level 9 | Cortex-A72 | **>100×** | >100× | ECT -9 | Neoverse N2 >100×, Cortex-A76 >100× |
| 93 | Compression, 256 bytes, level 9 | Cortex-A72 | **>100×** | >100× | ECT -9 | Neoverse N2 >100×, Cortex-A76 >100× |
| 94 | Compression, 64 bytes, level 9 | Neoverse V3 | **>100×** | >100× | Zopfli -15 | Neoverse N2 >100×, EPYC 9V45 >100× |
| 95 | Compression, 1 KB, level 8 | Neoverse N2 | **>100×** | >100× | ECT -9 | EPYC 9V45 >100×, Cortex-A72 >100× |
| 96 | Compression, 256 bytes, level 8 | EPYC 9V45 | **>100×** | >100× | ECT -9 | Neoverse N2 >100×, Cortex-A76 >100× |
| 97 | Compression, 64 bytes, level 8 | EPYC 9V45 | **>100×** | >100× | Zopfli -15 | Neoverse N2 >100×, EPYC 9V74 >100× |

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
| Files of 1 MB | 1.15× | 1.16× | 1.05× | 0.97× | 1.24× | 1.29× | 1.25× | 1.11× | 0.98× |
| 64 KB | 1.05× | 1.07× | 0.99× | **0.95×** | 1.20× | 1.24× | 1.20× | 1.06× | **0.96×** |
| 4 KB | 1.01× | 1.03× | 1.00× | 1.01× | 1.07× | 1.11× | 1.11× | 0.99× | **0.96×** |
| 1 KB | 1.17× | 1.17× | 1.14× | 1.22× | 1.18× | 1.21× | 1.26× | 1.16× | 1.13× |
| 256 bytes | 1.42× | 1.45× | 1.40× | 1.57× | 1.45× | 1.51× | 1.51× | 1.40× | 1.33× |
| 64 bytes | 1.80× | 1.81× | 1.84× | 1.93× | 1.91× | 1.84× | 1.85× | 1.75× | 1.56× |
| **Decompression in pieces** |  |  |  |  |  |  |  |  |  |
| Pieces of 64 KB | 1.21× | 1.21× | 1.11× | 1.06× | 1.19× | 1.22× | 1.20× | 1.08× | 1.04× |
| Pieces of 4 KB | 1.23× | 1.21× | 1.11× | 1.05× | 1.22× | 1.22× | 1.23× | 1.09× | 1.13× |
| Pieces of 1 KB | 0.99× | **0.94×** | 1.00× | 1.04× | 1.01× | 1.01× | 1.00× | 1.01× | 1.10× |
| **Compression, files of 1 MB** |  |  |  |  |  |  |  |  |  |
| Level 1 | 2.37× | 2.37× | 2.46× | 2.98× | 2.87× | 1.88× | 1.95× | 2.65× | 2.88× |
| Level 2 | 4.30× | 4.30× | 3.76× | 3.70× | 4.32× | 4.09× | 4.12× | 3.62× | 3.86× |
| Level 3 | 4.09× | 4.07× | 3.50× | 3.48× | 4.21× | 4.00× | 4.13× | 3.54× | 4.11× |
| Level 4 | 4.79× | 4.89× | 4.53× | 4.25× | 4.73× | 4.74× | 4.85× | 4.33× | 5.18× |
| Level 5 | 13.1× | 13.1× | 12.5× | 11.5× | 13.9× | 13.5× | 13.2× | 12.7× | 14.7× |
| Level 6 | 11.9× | 11.8× | 11.1× | 10.1× | 12.3× | 11.9× | 11.8× | 11.4× | 13.1× |
| Level 7 | 9.68× | 9.63× | 8.93× | 7.89× | 9.85× | 9.59× | 9.41× | 9.21× | 9.92× |
| Level 8 | 7.74× | 7.73× | 7.17× | 6.26× | 7.92× | 7.72× | 7.66× | 7.47× | 7.73× |
| Level 9 | 3.14× | 3.02× | 2.87× | 2.65× | 2.72× | 2.69× | 2.63× | 2.67× | 2.78× |
| Level 10 | smallest | smallest | smallest | smallest | smallest | smallest | smallest | smallest | smallest |
| **Compression, small inputs** |  |  |  |  |  |  |  |  |  |
| 4 KB, level 1 | 1.94× | 1.81× | 1.69× | 1.61× | 1.84× | 1.74× | 1.80× | 1.59× | 1.72× |
| 1 KB, level 1 | 2.75× | 2.70× | 2.67× | 2.61× | 2.71× | 2.65× | 2.66× | 2.55× | 2.78× |
| 256 bytes, level 1 | 2.72× | 2.62× | 2.68× | 2.59× | 2.61× | 2.57× | 2.63× | 2.51× | 2.74× |
| 64 bytes, level 1 | 2.15× | 2.21× | 2.25× | 2.33× | 2.44× | 2.21× | 2.33× | 2.13× | 2.31× |
| 4 KB, level 8 | 4.29× | 4.24× | 4.04× | 3.93× | 4.73× | 4.57× | 4.43× | 4.36× | 4.81× |
| 1 KB, level 8 | >100× | >100× | >100× | >100× | >100× | >100× | >100× | >100× | >100× |
| 256 bytes, level 8 | >100× | >100× | >100× | >100× | >100× | >100× | >100× | >100× | >100× |
| 64 bytes, level 8 | >100× | >100× | >100× | >100× | >100× | >100× | >100× | >100× | >100× |
| 4 KB, level 9 | 1.99× | 1.94× | 1.92× | 1.89× | 2.01× | 2.00× | 1.96× | 1.84× | 2.01× |
| 1 KB, level 9 | >100× | >100× | >100× | >100× | >100× | >100× | >100× | >100× | >100× |
| 256 bytes, level 9 | >100× | >100× | >100× | >100× | >100× | >100× | >100× | >100× | >100× |
| 64 bytes, level 9 | >100× | >100× | >100× | >100× | >100× | >100× | >100× | >100× | >100× |
| 4 KB, level 10 | 4.09× | 3.70× | 4.18× | 5.16× | 4.63× | 4.58× | 4.53× | 4.17× | 3.93× |
| 1 KB, level 10 | smallest | smallest | smallest | smallest | smallest | smallest | smallest | smallest | smallest |
| 256 bytes, level 10 | smallest | smallest | smallest | smallest | smallest | smallest | smallest | smallest | smallest |
| 64 bytes, level 10 | 16.3× | 14.4× | 14.6× | 15.5× | 21.7× | 19.7× | 19.6× | 18.0× | 15.8× |
| **Checksums** |  |  |  |  |  |  |  |  |  |
| CRC-32, 1 MB | 1.00× | 1.00× | 1.00× | 1.00× | 1.00× | 1.00× | **0.94×** | 0.98× | 1.00× |
| CRC-32, 1 KB | 1.03× | 1.03× | 1.06× | 0.99× | 1.02× | 1.03× | 1.03× | 1.07× | **0.78×** |
| CRC-32, 64 bytes | 1.21× | 1.20× | 1.19× | 1.14× | 1.21× | 1.40× | 1.36× | 1.15× | **0.69×** |
| CRC-32, 1 to 1024 bytes | 1.38× | 1.39× | 1.31× | 1.24× | 1.26× | 1.36× | 1.35× | 1.29× | **0.83×** |
| CRC-32, 1 to 64 bytes | 2.82× | 2.99× | 2.43× | 1.12× | 1.09× | 3.06× | 2.80× | 2.08× | **0.78×** |
| Adler-32, 1 MB | 1.03× | 1.19× | 1.16× | 1.01× | 1.23× | 1.29× | 1.32× | 1.19× | 1.11× |
| Adler-32, 1 KB | **0.92×** | 1.05× | 1.10× | **0.96×** | 1.00× | 1.13× | 1.12× | 1.08× | 1.04× |
| Adler-32, 64 bytes | 1.06× | **0.87×** | 1.27× | 1.12× | 1.02× | 1.17× | 1.28× | 1.30× | 1.08× |
| Adler-32, 1 to 1024 bytes | 1.40× | 1.59× | 2.15× | 1.42× | 1.04× | 1.45× | 2.29× | 2.25× | 1.46× |
| Adler-32, 1 to 64 bytes | 1.20× | 3.08× | 4.32× | 2.44× | 1.91× | 2.81× | 3.67× | 3.14× | 2.25× |

| Times as fast as the best other library | Apple M4 | Apple M1 | Neoverse V3 | Neoverse N2 | Cortex-A76 | Cortex-A72 |
|---|---:|---:|---:|---:|---:|---:|
| **Decompression** |  |  |  |  |  |  |
| Files of 1 MB | 1.48× | 1.34× | 1.01× | 1.01× | **0.88×** | **0.96×** |
| 64 KB | 1.41× | 1.26× | **0.96×** | 0.98× | **0.92×** | 1.01× |
| 4 KB | 1.26× | 1.17× | 1.03× | 1.04× | 1.09× | 1.00× |
| 1 KB | 1.32× | 1.33× | 1.29× | 1.30× | 1.28× | 1.24× |
| 256 bytes | 1.69× | 1.67× | 1.60× | 1.61× | 1.56× | 1.49× |
| 64 bytes | 2.19× | 2.12× | 2.05× | 2.07× | 2.06× | 1.86× |
| **Decompression in pieces** |  |  |  |  |  |  |
| Pieces of 64 KB | 1.50× | 1.44× | 1.11× | 1.02× | **0.95×** | 1.06× |
| Pieces of 4 KB | 1.52× | 1.45× | 1.04× | 1.04× | 1.13× | 1.19× |
| Pieces of 1 KB | 1.21× | 1.13× | 1.16× | 1.14× | 1.25× | 1.23× |
| **Compression, files of 1 MB** |  |  |  |  |  |  |
| Level 1 | 3.85× | 3.56× | 2.41× | 2.31× | 2.34× | 1.74× |
| Level 2 | 4.26× | 3.91× | 2.80× | 3.01× | 2.94× | 2.45× |
| Level 3 | 4.11× | 3.89× | 2.62× | 2.86× | 2.83× | 2.42× |
| Level 4 | 4.62× | 4.43× | 3.03× | 2.87× | 2.92× | 2.27× |
| Level 5 | 10.9× | 11.0× | 8.12× | 7.76× | 8.38× | 6.97× |
| Level 6 | 9.52× | 9.61× | 7.17× | 6.68× | 7.26× | 5.97× |
| Level 7 | 7.58× | 7.64× | 5.77× | 5.19× | 5.65× | 4.39× |
| Level 8 | 6.10× | 6.15× | 4.67× | 4.09× | 4.50× | 3.05× |
| Level 9 | 2.85× | 2.87× | 2.19× | 2.13× | 1.71× | 1.27× |
| Level 10 | smallest | smallest | smallest | smallest | smallest | smallest |
| **Compression, small inputs** |  |  |  |  |  |  |
| 4 KB, level 1 | 2.39× | 2.27× | 1.65× | 1.67× | 1.62× | 1.33× |
| 1 KB, level 1 | 3.12× | 3.06× | 2.26× | 2.35× | 2.49× | 2.05× |
| 256 bytes, level 1 | 2.99× | 3.03× | 2.29× | 2.30× | 2.45× | 2.15× |
| 64 bytes, level 1 | 2.69× | 2.60× | 2.48× | 2.43× | 2.61× | 2.60× |
| 4 KB, level 8 | 3.97× | 4.30× | 3.05× | 3.10× | 3.50× | 2.80× |
| 1 KB, level 8 | >100× | >100× | >100× | >100× | >100× | >100× |
| 256 bytes, level 8 | >100× | >100× | >100× | >100× | >100× | >100× |
| 64 bytes, level 8 | >100× | >100× | >100× | >100× | >100× | >100× |
| 4 KB, level 9 | 1.75× | 1.88× | 1.44× | 1.55× | 1.69× | 1.35× |
| 1 KB, level 9 | >100× | >100× | >100× | >100× | >100× | >100× |
| 256 bytes, level 9 | >100× | >100× | >100× | >100× | >100× | >100× |
| 64 bytes, level 9 | >100× | >100× | >100× | >100× | >100× | >100× |
| 4 KB, level 10 | 5.05× | 4.78× | 4.91× | 4.12× | 4.35× | 4.26× |
| 1 KB, level 10 | smallest | smallest | smallest | smallest | smallest | smallest |
| 256 bytes, level 10 | smallest | smallest | smallest | smallest | smallest | smallest |
| 64 bytes, level 10 | 19.8× | 19.1× | 17.8× | 16.5× | 20.5× | 29.6× |
| **Checksums** |  |  |  |  |  |  |
| CRC-32, 1 MB | 1.05× | 0.99× | 1.26× | 1.38× | 1.47× | 1.10× |
| CRC-32, 1 KB | 1.04× | **0.93×** | 1.30× | 1.20× | 1.07× | 1.20× |
| CRC-32, 64 bytes | 1.14× | 1.16× | 1.35× | 1.04× | 1.07× | 1.17× |
| CRC-32, 1 to 1024 bytes | 1.68× | 1.59× | 1.28× | 1.18× | 1.09× | 1.06× |
| CRC-32, 1 to 64 bytes | 2.66× | 2.67× | 1.62× | 1.61× | 1.37× | 1.21× |
| Adler-32, 1 MB | 1.37× | 1.38× | 1.35× | 1.23× | 1.26× | 1.00× |
| Adler-32, 1 KB | 1.12× | 1.03× | 1.24× | 1.03× | 0.98× | **0.96×** |
| Adler-32, 64 bytes | 1.00× | 1.12× | 1.14× | 1.06× | **0.92×** | 1.14× |
| Adler-32, 1 to 1024 bytes | 1.45× | 1.50× | 1.44× | 1.39× | 1.39× | 1.10× |
| Adler-32, 1 to 64 bytes | 2.21× | 2.18× | 2.16× | 1.90× | 1.87× | 1.43× |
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
| libslz, level 1 | 1.892 | 921 | 694 | 597 | 528 | 707 | 636 | 513 | 541 | 409 | 930 | 668 | 686 | 643 | 362 | 172 |
| ISA-L, level 0 | 2.153 | 891 | 679 | 564 | 466 | 639 | 601 | 489 | 502 | 435 | 603 | 421 | 453 | 419 | 230 | 110 |
| zlib-ng, level 1 | 2.429 | 406 | 304 | 268 | 240 | 286 | 270 | 215 | 228 | 191 | 398 | 297 | 326 | 295 | 174 | 84 |
| ISA-L, level 1 | 2.450 | 888 | 679 | 570 | 472 | 662 | 652 | 526 | 486 | 379 | 379 | 269 | 256 | 244 | 131 | 77 |
| libdeflate + PRs, level 1 | 2.490 | 911 | 698 | 578 | 500 | 687 | 647 | 515 | 508 | 407 | 846 | 615 | 620 | 551 | 296 | 124 |
| ISA-L, level 2 | 2.503 | 846 | 644 | 541 | 458 | 630 | 613 | 489 | 459 | 388 | 344 | 248 | 254 | 241 | 129 | 71 |
| **zmash, level 1** | 2.509 | **1,288** | **971** | **754** | **622** | **927** | **864** | **693** | **618** | **460** | **1,290** | **894** | **672** | **582** | **327** | **121** |
| ISA-L, level 3 | 2.537 | 542 | 410 | 306 | 207 | 323 | 459 | 356 | 233 | 136 | 240 | 162 | 173 | 146 | 79 | 38 |
| zlib-ng, level 2 | 2.583 | 255 | 196 | 163 | 144 | 195 | 181 | 142 | 148 | 117 | 272 | 192 | 208 | 189 | 111 | 51 |
| libdeflate, level 1 | 2.585 | 333 | 258 | 233 | 209 | 250 | 244 | 194 | 207 | 160 | 335 | 251 | 279 | 253 | 139 | 70 |
| **zmash, level 2** | 2.611 | **1,110** | **844** | **653** | **542** | **805** | **753** | **595** | **542** | **412** | **1,101** | **770** | **584** | **511** | **287** | **108** |
| zlib-ng, level 3 | 2.643 | 230 | 180 | 160 | 137 | 175 | 164 | 131 | 128 | 98 | 235 | 176 | 176 | 155 | 90 | 44 |
| libdeflate + PRs, level 2 | 2.677 | 258 | 196 | 174 | 147 | 186 | 184 | 145 | 150 | 107 | 258 | 197 | 209 | 170 | 98 | 42 |
| libdeflate + PRs, level 3 | 2.707 | 231 | 173 | 153 | 130 | 168 | 163 | 128 | 134 | 99 | 234 | 177 | 184 | 151 | 88 | 38 |
| libdeflate + PRs, level 4 | 2.728 | 214 | 160 | 138 | 118 | 158 | 153 | 121 | 126 | 90 | 220 | 165 | 169 | 141 | 82 | 36 |
| zlib-ng, level 6 | 2.734 | 131 | 102 | 87 | 78 | 99 | 93 | 74 | 81 | 61 | 162 | 117 | 109 | 102 | 61 | 26 |
| **zmash, level 3** | 2.743 | **798** | **612** | **461** | **381** | **575** | **536** | **428** | **384** | **295** | **796** | **560** | **413** | **359** | **204** | **78** |
| zlib, level 6 | 2.780 | 44 | 34 | 28 | 25 | 33 | 31 | 25 | 28 | 22 | 50 | 35 | 36 | 34 | 20 | 8.9 |
| libdeflate + PRs, level 5 | 2.782 | 195 | 150 | 132 | 110 | 137 | 134 | 104 | 108 | 72 | 194 | 144 | 157 | 126 | 72 | 32 |
| zlib, level 9 | 2.803 | 21 | 16 | 13 | 12 | 15 | 14 | 11 | 12 | 10 | 26 | 18 | 17 | 16 | 9.2 | 4.3 |
| zlib-ng, level 9 | 2.810 | 59 | 46 | 40 | 36 | 47 | 42 | 34 | 37 | 30 | 79 | 57 | 52 | 50 | 30 | 13 |
| libdeflate + PRs, level 6 | 2.813 | 172 | 133 | 116 | 97 | 120 | 115 | 91 | 95 | 66 | 169 | 127 | 136 | 111 | 63 | 29 |
| libdeflate + PRs, level 7 | 2.827 | 140 | 109 | 96 | 79 | 101 | 98 | 76 | 80 | 53 | 136 | 102 | 108 | 91 | 53 | 24 |
| libdeflate + PRs, level 8 | 2.843 | 100 | 75 | 64 | 54 | 70 | 66 | 51 | 54 | 35 | 91 | 68 | 72 | 64 | 36 | 18 |
| libdeflate + PRs, level 9 | 2.844 | 86 | 65 | 54 | 46 | 60 | 56 | 44 | 46 | 28 | 78 | 57 | 60 | 55 | 31 | 16 |
| **zmash, level 4** | 2.844 | **478** | **368** | **290** | **230** | **329** | **312** | **249** | **233** | **181** | **421** | **301** | **217** | **183** | **106** | **41** |
| **zmash, level 5** | 2.857 | **412** | **317** | **248** | **192** | **281** | **266** | **210** | **199** | **143** | **357** | **256** | **185** | **152** | **88** | **34** |
| **zmash, level 6** | 2.875 | **371** | **285** | **221** | **168** | **248** | **235** | **188** | **178** | **128** | **312** | **224** | **163** | **131** | **76** | **29** |
| **zmash, level 7** | 2.883 | **303** | **232** | **178** | **132** | **199** | **189** | **150** | **144** | **96** | **248** | **178** | **131** | **102** | **59** | **21** |
| **zmash, level 8** | 2.889 | **243** | **186** | **143** | **104** | **160** | **152** | **122** | **117** | **75** | **200** | **143** | **106** | **80** | **47** | **15** |
| libdeflate + PRs, level 10 | 2.928 | 31 | 24 | 20 | 17 | 20 | 20 | 16 | 16 | 9.7 | 33 | 23 | 23 | 20 | 10 | 4.9 |
| **zmash, level 9** | 2.931 | **74** | **55** | **43** | **33** | **42** | **40** | **32** | **32** | **20** | **70** | **49** | **37** | **31** | **13** | **4.4** |
| libdeflate + PRs, level 11 | 2.934 | 24 | 18 | 15 | 13 | 16 | 15 | 12 | 12 | 7.3 | 25 | 17 | 17 | 14 | 7.7 | 3.5 |
| libdeflate + PRs, level 12 | 2.934 | 19 | 15 | 12 | 10 | 12 | 12 | 9.7 | 9.4 | 5.7 | 20 | 13 | 13 | 11 | 6.0 | 2.8 |
| Zopfli, level 15 | 2.940 | 0.51 | 0.44 | 0.33 | 0.26 | 0.36 | 0.33 | 0.27 | 0.26 | 0.23 | 0.54 | 0.38 | 0.41 | 0.33 | 0.17 | 0.08 |
| ECT, level 9 | 2.943 | 0.92 | 0.77 | 0.62 | 0.33 | 0.61 | 0.58 | 0.48 | 0.48 | 0.47 | 0.77 | 0.55 | 0.75 | 0.59 | 0.28 | 0.15 |
| **zmash, level 10** | 2.947 | **3.0** | **2.2** | **2.0** | **1.6** | **2.2** | **2.0** | **1.6** | **1.5** | **1.0** | **3.5** | **2.4** | **2.3** | **1.8** | **1.0** | **0.45** |
<!-- end -->

### One file at a time

The numbers above add up the times of 12 files, so files that take long count most, and those are the ones that hardly get smaller. Here, each of the 12 files counts alone. The best settings of the other libraries are those that no other of their settings beats in both speed and size. Beside each of them stands the fastest level of zmash whose output is as small, or at most 0.1% larger. The first tables have the lowest number for each file, that is the setting where zmash looks worst. Where only level 10 is as small, it is tiny.

<!-- cpus.py files -->
| The worst case of each file | Ryzen 7 9800X3D | EPYC 9V45 | EPYC 9V74 | EPYC 7763 | Core i5-12400T | Xeon 6975P-C | Xeon 8573C | Xeon 8370C | Core i7-8700B |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `dickens` | **0.11×** | **0.10×** | **0.11×** | **0.11×** | **0.12×** | **0.11×** | **0.11×** | **0.10×** | **0.074×** |
| `mozilla` | **0.13×** | **0.12×** | **0.13×** | **0.13×** | **0.15×** | **0.14×** | **0.13×** | **0.13×** | **0.17×** |
| `mr` | **0.89×** | **0.90×** | **0.84×** | **0.77×** | **0.85×** | **0.93×** | **0.88×** | **0.75×** | **0.75×** |
| `nci` | **0.18×** | **0.16×** | **0.19×** | **0.19×** | **0.21×** | **0.19×** | **0.18×** | **0.18×** | **0.18×** |
| `ooffice` | **0.12×** | **0.11×** | **0.11×** | **0.11×** | **0.12×** | **0.12×** | **0.12×** | **0.11×** | **0.11×** |
| `osdb` | **0.087×** | **0.081×** | **0.088×** | **0.087×** | **0.1×** | **0.092×** | **0.088×** | **0.083×** | **0.071×** |
| `reymont` | **0.12×** | **0.11×** | **0.12×** | **0.11×** | **0.13×** | **0.12×** | **0.12×** | **0.11×** | **0.13×** |
| `samba` | **0.075×** | **0.069×** | **0.082×** | **0.081×** | **0.087×** | **0.081×** | **0.076×** | **0.073×** | **0.077×** |
| `sao` | 0.97× | 0.99× | **0.91×** | **0.89×** | **0.93×** | **0.91×** | **0.88×** | **0.86×** | **0.97×** |
| `webster` | **0.12×** | **0.11×** | **0.12×** | **0.11×** | **0.13×** | **0.12×** | **0.12×** | **0.11×** | **0.12×** |
| `x-ray` | **0.91×** | **0.92×** | **0.87×** | **0.83×** | **0.82×** | **0.74×** | **0.74×** | **0.80×** | **0.79×** |
| `xml` | **0.18×** | **0.17×** | **0.18×** | **0.18×** | **0.21×** | **0.19×** | **0.19×** | **0.18×** | **0.14×** |

| The worst case of each file | Apple M4 | Apple M1 | Neoverse V3 | Neoverse N2 | Cortex-A76 | Cortex-A72 |
|---|---:|---:|---:|---:|---:|---:|
| `dickens` | **0.13×** | **0.12×** | **0.12×** | **0.11×** | **0.11×** | **0.12×** |
| `mozilla` | **0.14×** | **0.14×** | **0.14×** | **0.13×** | **0.14×** | **0.13×** |
| `mr` | **0.94×** | **0.94×** | **0.67×** | **0.65×** | **0.67×** | **0.55×** |
| `nci` | **0.21×** | **0.21×** | **0.20×** | **0.19×** | **0.22×** | **0.19×** |
| `ooffice` | **0.12×** | **0.12×** | **0.12×** | **0.11×** | **0.11×** | **0.11×** |
| `osdb` | **0.097×** | **0.092×** | **0.09×** | **0.084×** | **0.092×** | **0.089×** |
| `reymont` | **0.14×** | **0.13×** | **0.13×** | **0.12×** | **0.12×** | **0.13×** |
| `samba` | **0.087×** | **0.083×** | **0.081×** | **0.078×** | **0.081×** | **0.08×** |
| `sao` | 1.10× | 1.09× | **0.83×** | **0.86×** | **0.77×** | **0.57×** |
| `webster` | **0.14×** | **0.13×** | **0.13×** | **0.11×** | **0.12×** | **0.12×** |
| `x-ray` | 1.19× | 1.17× | **0.78×** | **0.76×** | **0.55×** | **0.41×** |
| `xml` | **0.23×** | **0.22×** | **0.19×** | **0.17×** | **0.14×** | **0.10×** |

<details><summary>All 77 settings that are faster somewhere, and zmash's level in brackets</summary>

| File | Faster setting | Ratio | Ryzen 7 9800X3D | EPYC 9V45 | EPYC 9V74 | EPYC 7763 | Core i5-12400T | Xeon 6975P-C | Xeon 8573C | Xeon 8370C | Core i7-8700B | Apple M4 | Apple M1 | Neoverse V3 | Neoverse N2 | Cortex-A76 | Cortex-A72 |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `dickens` | libdeflate + PRs -11 | 2.75 | 0.14× (10) | 0.13× (10) | 0.14× (10) | 0.13× (10) | 0.14× (10) | 0.14× (10) | 0.14× (10) | 0.13× (10) | 0.086× (10) | 0.15× (10) | 0.14× (10) | 0.15× (10) | 0.13× (10) | 0.13× (10) | 0.15× (10) |
| `dickens` | libdeflate + PRs -10 | 2.74 | 0.11× (10) | 0.10× (10) | 0.11× (10) | 0.11× (10) | 0.12× (10) | 0.11× (10) | 0.11× (10) | 0.10× (10) | 0.074× (10) | 0.13× (10) | 0.12× (10) | 0.12× (10) | 0.11× (10) | 0.11× (10) | 0.12× (10) |
| `mozilla` | libdeflate + PRs -12 | 3.60 | 0.16× (10) | 0.15× (10) | 0.16× (10) | 0.16× (10) | 0.18× (10) | 0.17× (10) | 0.16× (10) | 0.16× (10) | 0.21× (10) | 0.18× (10) | 0.18× (10) | 0.18× (10) | 0.17× (10) | 0.18× (10) | 0.18× (10) |
| `mozilla` | libdeflate + PRs -11 | 3.60 | 0.13× (10) | 0.12× (10) | 0.13× (10) | 0.13× (10) | 0.15× (10) | 0.14× (10) | 0.13× (10) | 0.13× (10) | 0.17× (10) | 0.14× (10) | 0.14× (10) | 0.14× (10) | 0.13× (10) | 0.14× (10) | 0.13× (10) |
| `mozilla` | libdeflate + PRs -6 | 3.46 |  |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.88× (6) |
| `mozilla` | libdeflate + PRs -4 | 3.38 |  |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.94× (4) |
| `mozilla` | libdeflate + PRs -1 | 3.04 |  |  |  |  |  |  |  |  | 0.95× (2) |  |  | 0.83× (2) | 0.80× (2) | 0.84× (2) | 0.72× (2) |
| `mozilla` | ISA-L -0 | 2.64 |  |  |  |  |  |  |  |  | 0.92× (1) |  |  |  |  |  |  |
| `mozilla` | libslz -1 | 2.39 |  |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.69× (1) |
| `mr` | libdeflate + PRs -10 | 2.78 |  |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.82× (9) |
| `mr` | zlib-ng -3 | 2.64 |  |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.90× (4) |
| `mr` | libdeflate + PRs -1 | 2.55 |  |  |  |  |  |  |  |  |  |  |  | 0.99× (2) | 0.96× (2) |  | 0.91× (2) |
| `mr` | libslz -1 | 1.30 | 0.89× (1) | 0.90× (1) | 0.84× (1) | 0.77× (1) | 0.85× (1) | 0.93× (1) | 0.88× (1) | 0.75× (1) | 0.75× (1) | 0.94× (1) | 0.94× (1) | 0.67× (1) | 0.65× (1) | 0.67× (1) | 0.55× (1) |
| `nci` | libdeflate + PRs -11 | 11.63 | 0.18× (10) | 0.16× (10) | 0.19× (10) | 0.19× (10) | 0.21× (10) | 0.19× (10) | 0.18× (10) | 0.18× (10) | 0.20× (10) | 0.21× (10) | 0.21× (10) | 0.20× (10) | 0.19× (10) | 0.22× (10) | 0.19× (10) |
| `nci` | libdeflate + PRs -12 | 11.62 |  |  |  |  |  |  |  |  | 0.18× (10) |  |  |  |  |  |  |
| `nci` | libdeflate + PRs -8 | 10.80 |  |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.98× (6) |
| `nci` | libdeflate + PRs -7 | 10.52 |  |  |  |  |  |  |  |  |  |  |  | 0.94× (4) | 0.97× (4) | 0.97× (4) | 0.87× (4) |
| `nci` | libdeflate + PRs -6 | 10.32 |  | 0.99× (4) | 0.96× (4) | 0.95× (4) |  |  |  | 0.96× (4) |  | 0.94× (4) | 0.92× (4) | 0.71× (4) | 0.76× (4) | 0.76× (4) | 0.71× (4) |
| `nci` | zlib-ng -6 | 10.12 |  |  |  |  |  |  |  | 0.95× (4) | 1.00× (4) | 0.93× (4) |  |  | 0.71× (4) | 0.73× (4) | 0.70× (4) |
| `nci` | libdeflate + PRs -5 | 9.82 | 0.82× (4) | 0.82× (4) | 0.80× (4) | 0.81× (4) | 0.85× (4) | 0.83× (4) | 0.82× (4) | 0.79× (4) | 0.87× (4) | 0.79× (4) | 0.76× (4) | 0.59× (4) | 0.65× (4) | 0.65× (4) | 0.62× (4) |
| `nci` | libdeflate + PRs -4 | 9.31 | 0.71× (4) | 0.72× (4) | 0.72× (4) | 0.75× (4) | 0.70× (4) | 0.70× (4) | 0.69× (4) | 0.67× (4) | 0.70× (4) | 0.66× (4) | 0.62× (4) | 0.54× (4) | 0.58× (4) | 0.55× (4) | 0.53× (4) |
| `nci` | libdeflate + PRs -3 | 8.95 | 0.65× (4) | 0.65× (4) | 0.65× (4) | 0.68× (4) | 0.64× (4) | 0.65× (4) | 0.63× (4) | 0.62× (4) | 0.64× (4) |  |  |  |  |  |  |
| `nci` | zlib-ng -2 | 8.10 |  |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.93× (1) |
| `nci` | ISA-L -2 | 7.98 | 0.77× (1) | 0.76× (1) | 0.67× (1) | 0.65× (3) | 0.74× (1) | 0.72× (3) | 0.73× (1) | 0.68× (3) | 0.64× (2) |  |  |  |  |  |  |
| `nci` | libdeflate + PRs -1 | 7.93 | 0.74× (1) | 0.73× (1) | 0.63× (1) | 0.61× (3) | 0.70× (1) | 0.70× (3) | 0.71× (1) | 0.61× (3) | 0.60× (2) | 0.74× (1) | 0.69× (1) | 0.51× (1) | 0.48× (1) | 0.51× (1) | 0.45× (1) |
| `nci` | ISA-L -1 | 7.91 |  |  |  |  |  |  | 0.69× (1) |  |  |  |  |  |  |  |  |
| `nci` | ISA-L -0 | 6.70 |  |  |  |  |  |  |  |  | 0.58× (2) |  |  |  |  |  |  |
| `ooffice` | libdeflate + PRs -12 | 1.95 | 0.12× (10) | 0.11× (10) | 0.11× (10) | 0.11× (10) | 0.12× (10) | 0.12× (10) | 0.12× (10) | 0.11× (10) | 0.11× (10) | 0.12× (10) | 0.12× (10) | 0.12× (10) | 0.11× (10) | 0.11× (10) | 0.11× (10) |
| `ooffice` | libdeflate + PRs -11 | 1.95 |  |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.83× (9) |
| `ooffice` | libdeflate + PRs -10 | 1.95 |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.91× (9) | 0.68× (9) |
| `ooffice` | ISA-L -2 | 1.76 |  |  |  |  |  |  |  | 1.00× (3) | 0.83× (3) |  |  |  |  |  |  |
| `ooffice` | libdeflate + PRs -1 | 1.74 |  |  | 0.99× (3) | 0.92× (3) |  |  |  | 0.91× (3) | 0.78× (3) |  |  | 0.80× (3) | 0.80× (3) | 0.84× (3) | 0.75× (3) |
| `ooffice` | ISA-L -1 | 1.73 |  |  | 0.98× (3) |  |  | 0.96× (3) | 0.98× (3) |  |  |  |  |  |  |  |  |
| `osdb` | libdeflate + PRs -11 | 2.77 | 0.11× (10) | 0.10× (10) | 0.11× (10) | 0.11× (10) | 0.12× (10) | 0.12× (10) | 0.11× (10) | 0.10× (10) | 0.089× (10) | 0.12× (10) | 0.12× (10) | 0.12× (10) | 0.11× (10) | 0.12× (10) | 0.12× (10) |
| `osdb` | libdeflate + PRs -10 | 2.77 | 0.087× (10) | 0.081× (10) | 0.088× (10) | 0.087× (10) | 0.1× (10) | 0.092× (10) | 0.088× (10) | 0.083× (10) | 0.071× (10) | 0.097× (10) | 0.092× (10) | 0.09× (10) | 0.084× (10) | 0.092× (10) | 0.089× (10) |
| `osdb` | libdeflate + PRs -9 | 2.74 |  |  |  |  |  |  |  |  |  |  |  | 0.84× (7) | 0.79× (7) | 0.83× (7) |  |
| `osdb` | libdeflate + PRs -8 | 2.74 |  |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.65× (7) |
| `osdb` | libdeflate + PRs -7 | 2.74 |  |  |  |  |  |  |  |  |  |  |  | 0.73× (7) | 0.72× (7) | 0.73× (7) | 0.61× (7) |
| `osdb` | libdeflate + PRs -6 | 2.73 |  |  |  |  |  |  |  |  |  |  |  | 0.71× (7) | 0.70× (7) |  | 0.60× (7) |
| `osdb` | libdeflate + PRs -5 | 2.73 |  |  |  |  |  |  |  |  |  |  | 0.98× (7) | 0.68× (7) | 0.67× (7) | 0.70× (7) | 0.59× (7) |
| `osdb` | zlib-ng -6 | 2.72 |  |  |  |  |  |  |  |  |  |  |  |  | 0.86× (6) | 0.86× (6) | 0.71× (6) |
| `osdb` | libdeflate + PRs -1 | 2.49 |  |  |  |  |  |  |  |  |  |  |  |  |  |  | 1.00× (1) |
| `osdb` | libslz -1 | 1.97 |  |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.97× (1) |
| `reymont` | libdeflate + PRs -12 | 3.94 | 0.13× (10) | 0.12× (10) | 0.14× (10) | 0.13× (10) | 0.15× (10) | 0.14× (10) | 0.14× (10) | 0.13× (10) | 0.13× (10) | 0.16× (10) | 0.15× (10) | 0.15× (10) | 0.14× (10) | 0.14× (10) | 0.15× (10) |
| `reymont` | libdeflate + PRs -11 | 3.94 | 0.13× (10) | 0.12× (10) | 0.14× (10) | 0.13× (10) | 0.15× (10) | 0.14× (10) | 0.14× (10) | 0.13× (10) |  | 0.16× (10) |  | 0.15× (10) | 0.14× (10) | 0.14× (10) | 0.15× (10) |
| `reymont` | libdeflate + PRs -10 | 3.94 | 0.12× (10) | 0.11× (10) | 0.12× (10) | 0.11× (10) | 0.13× (10) | 0.12× (10) | 0.12× (10) | 0.11× (10) |  | 0.14× (10) | 0.13× (10) | 0.13× (10) | 0.12× (10) | 0.12× (10) | 0.13× (10) |
| `reymont` | libdeflate + PRs -1 | 2.83 |  |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.87× (1) |
| `reymont` | ISA-L -0 | 2.59 |  |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.83× (1) |
| `samba` | libdeflate + PRs -11 | 8.32 | 0.095× (10) | 0.086× (10) | 0.10× (10) | 0.10× (10) | 0.11× (10) | 0.10× (10) | 0.095× (10) | 0.092× (10) | 0.11× (10) | 0.11× (10) | 0.10× (10) | 0.10× (10) | 0.099× (10) | 0.10× (10) | 0.11× (10) |
| `samba` | libdeflate + PRs -10 | 8.31 | 0.075× (10) | 0.069× (10) | 0.082× (10) | 0.081× (10) | 0.087× (10) | 0.081× (10) | 0.076× (10) | 0.073× (10) | 0.077× (10) | 0.087× (10) | 0.083× (10) | 0.081× (10) | 0.078× (10) | 0.081× (10) | 0.08× (10) |
| `samba` | libdeflate + PRs -1 | 5.69 |  | 1.00× (1) | 0.87× (1) | 0.84× (1) | 0.99× (1) | 0.97× (1) | 0.93× (1) | 0.89× (1) | 0.83× (2) |  | 0.98× (1) | 0.65× (1) | 0.63× (1) | 0.63× (1) | 0.56× (1) |
| `samba` | ISA-L -0 | 4.50 |  |  |  |  |  |  |  | 0.84× (1) |  |  |  |  |  |  |  |
| `sao` | libdeflate + PRs -11 | 1.37 |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.94× (9) | 0.75× (9) |
| `sao` | libdeflate + PRs -10 | 1.37 |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.77× (9) | 0.57× (9) |
| `sao` | ISA-L -2 | 1.27 |  |  | 0.99× (3) | 0.98× (3) |  | 0.96× (3) | 0.94× (3) | 0.95× (3) | 0.97× (3) |  |  |  |  |  |  |
| `sao` | libdeflate + PRs -1 | 1.27 | 0.97× (3) | 0.99× (3) | 0.91× (3) | 0.89× (3) | 0.93× (3) | 0.91× (3) | 0.88× (3) | 0.86× (3) |  |  |  | 0.83× (3) | 0.86× (3) | 0.92× (3) | 0.82× (3) |
| `webster` | libdeflate + PRs -11 | 3.51 | 0.14× (10) | 0.13× (10) | 0.14× (10) | 0.14× (10) | 0.16× (10) | 0.15× (10) | 0.14× (10) | 0.13× (10) | 0.15× (10) | 0.17× (10) | 0.16× (10) | 0.16× (10) | 0.14× (10) | 0.15× (10) | 0.15× (10) |
| `webster` | libdeflate + PRs -10 | 3.50 | 0.12× (10) | 0.11× (10) | 0.12× (10) | 0.11× (10) | 0.13× (10) | 0.12× (10) | 0.12× (10) | 0.11× (10) | 0.12× (10) | 0.14× (10) | 0.13× (10) | 0.13× (10) | 0.11× (10) | 0.12× (10) | 0.12× (10) |
| `webster` | libdeflate + PRs -1 | 2.80 |  |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.99× (1) |
| `x-ray` | ECT -9 | 1.42 |  |  |  |  |  |  |  |  | 0.92× (10) |  |  |  |  |  |  |
| `x-ray` | libdeflate + PRs -11 | 1.41 |  |  |  |  |  |  |  |  |  |  |  |  | 1.00× (9) | 0.72× (9) |  |
| `x-ray` | libdeflate + PRs -12 | 1.41 |  |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.57× (9) |
| `x-ray` | libdeflate + PRs -10 | 1.41 |  |  |  |  |  |  |  |  | 0.85× (9) |  |  | 0.78× (9) | 0.76× (9) | 0.55× (9) | 0.41× (9) |
| `x-ray` | ISA-L -2 | 1.27 | 0.91× (3) | 0.92× (3) | 0.87× (3) | 0.83× (3) | 0.82× (3) | 0.74× (3) | 0.74× (3) | 0.80× (3) | 0.79× (3) |  |  |  |  |  |  |
| `xml` | libdeflate + PRs -12 | 28.74 | 0.18× (10) | 0.17× (10) | 0.18× (10) | 0.18× (10) | 0.21× (10) | 0.19× (10) | 0.19× (10) | 0.18× (10) | 0.18× (10) | 0.23× (10) | 0.22× (10) | 0.19× (10) | 0.19× (10) | 0.21× (10) | 0.16× (10) |
| `xml` | zlib -9 | 27.81 | 0.78× (9) | 0.76× (9) | 0.75× (9) | 0.67× (9) | 0.69× (9) | 0.70× (9) | 0.69× (9) | 0.56× (9) | 0.36× (9) | 0.59× (9) | 0.56× (9) | 0.51× (9) | 0.44× (9) | 0.38× (9) | 0.30× (9) |
| `xml` | zlib-ng -9 | 27.80 | 0.30× (9) | 0.29× (9) | 0.26× (9) | 0.24× (9) | 0.23× (9) | 0.23× (9) | 0.23× (9) | 0.20× (9) | 0.14× (9) | 0.26× (9) | 0.23× (9) | 0.19× (9) | 0.17× (9) | 0.14× (9) | 0.10× (9) |
| `xml` | libdeflate + PRs -9 | 27.76 | 0.29× (9) |  |  |  |  |  |  |  |  |  |  |  |  |  |  |
| `xml` | libdeflate + PRs -8 | 27.43 | 0.24× (9) | 0.24× (9) | 0.22× (9) | 0.21× (9) | 0.21× (9) | 0.20× (9) | 0.21× (9) | 0.19× (9) |  |  |  | 0.19× (9) |  |  |  |
| `xml` | libdeflate + PRs -4 | 18.87 |  |  |  |  |  |  |  |  |  |  | 0.98× (2) |  |  |  |  |
| `xml` | zlib-ng -3 | 16.32 | 0.67× (2) | 0.68× (2) | 0.70× (2) | 0.72× (2) | 0.68× (2) | 0.68× (2) | 0.68× (2) | 0.73× (2) | 0.65× (3) | 0.68× (2) | 0.69× (2) | 0.69× (2) | 0.73× (2) | 0.72× (2) | 0.73× (2) |
| `xml` | zlib-ng -2 | 13.62 | 0.86× (1) | 0.81× (1) | 0.84× (1) | 0.78× (1) | 0.85× (1) | 0.83× (1) | 0.84× (1) | 0.81× (1) | 0.79× (1) | 0.93× (1) | 0.88× (1) | 0.59× (1) | 0.64× (1) | 0.68× (1) | 0.60× (2) |
| `xml` | zlib-ng -1 | 11.55 | 0.69× (1) | 0.67× (1) | 0.63× (1) | 0.56× (1) | 0.64× (1) | 0.68× (1) | 0.67× (1) | 0.64× (1) | 0.61× (1) | 0.78× (1) | 0.76× (1) | 0.47× (1) | 0.49× (1) | 0.50× (1) | 0.43× (2) |
| `xml` | ISA-L -2 | 11.04 | 0.54× (1) | 0.54× (1) | 0.47× (1) | 0.47× (1) | 0.51× (1) | 0.50× (1) | 0.50× (1) | 0.50× (1) | 0.45× (1) |  |  |  |  |  |  |
| `xml` | ISA-L -1 | 10.93 |  | 0.53× (1) | 0.46× (1) | 0.47× (1) | 0.50× (1) | 0.50× (1) | 0.49× (1) | 0.47× (1) | 0.39× (1) |  |  |  |  |  |  |
| `xml` | libdeflate + PRs -1 | 10.84 |  |  |  |  |  |  |  |  |  | 0.61× (1) | 0.58× (1) | 0.39× (1) | 0.38× (1) | 0.40× (1) | 0.34× (2) |
| `xml` | ISA-L -0 | 9.83 | 0.53× (1) | 0.53× (1) |  |  |  |  |  | 0.44× (1) |  |  |  |  |  |  |  |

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
| **zmash** | **2,760** | **2,088** | **1,606** | **1,197** | **2,055** | **1,948** | **1,575** | **1,412** | **1,162** | **3,386** | **2,208** | **1,631** | **1,440** | **739** | **332** |
| libdeflate | 2,390 | 1,802 | 1,526 | 1,227 | 1,648 | 1,509 | 1,256 | 1,273 | 1,187 | 2,145 | 1,521 | 1,449 | 1,422 | 844 | 345 |
| zlib-ng | 2,147 | 1,667 | 1,347 | 1,026 | 1,651 | 1,502 | 1,242 | 1,259 | 1,121 | 2,214 | 1,642 | 1,611 | 1,431 | 841 | 303 |
| libdeflate + PRs | 1,659 | 1,252 | 1,104 | 895 | 1,129 | 1,179 | 962 | 911 | 819 | 2,294 | 1,493 | 1,193 | 1,129 | 716 | 322 |
| ISA-L | 1,324 | 993 | 946 | 809 | 983 | 919 | 749 | 781 | 722 | 1,377 | 968 | 1,055 | 1,009 | 598 | 287 |
| zlib | 1,010 | 765 | 724 | 619 | 724 | 688 | 560 | 638 | 587 | 932 | 647 | 746 | 765 | 482 | 261 |
<!-- end -->

<details><summary>Small inputs, compressed by zlib -6 and libdeflate -12</summary>

<!-- cpus.py small decoding table -->
64 bytes:

| MB/s | Ryzen 7 9800X3D | EPYC 9V45 | EPYC 9V74 | EPYC 7763 | Core i5-12400T | Xeon 6975P-C | Xeon 8573C | Xeon 8370C | Core i7-8700B | Apple M4 | Apple M1 | Neoverse V3 | Neoverse N2 | Cortex-A76 | Cortex-A72 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| **zmash** | **637** | **491** | **437** | **349** | **476** | **449** | **366** | **333** | **248** | **798** | **503** | **546** | **470** | **272** | **142** |
| zlib-ng | 354 | 271 | 237 | 180 | 249 | 244 | 198 | 191 | 102 | 364 | 238 | 266 | 227 | 132 | 76 |
| libdeflate + PRs | 315 | 244 | 222 | 169 | 233 | 199 | 165 | 182 | 159 | 288 | 206 | 220 | 218 | 129 | 73 |
| libdeflate | 331 | 253 | 226 | 160 | 226 | 211 | 171 | 180 | 153 | 292 | 207 | 217 | 208 | 125 | 71 |
| zlib | 270 | 209 | 151 | 125 | 181 | 181 | 129 | 141 | 60 | 245 | 169 | 199 | 169 | 91 | 63 |
| ISA-L | 189 | 127 | 96 | 83 | 144 | 151 | 120 | 126 | 57 | 159 | 109 | 135 | 114 | 60 | 20 |

1 KB:

| MB/s | Ryzen 7 9800X3D | EPYC 9V45 | EPYC 9V74 | EPYC 7763 | Core i5-12400T | Xeon 6975P-C | Xeon 8573C | Xeon 8370C | Core i7-8700B | Apple M4 | Apple M1 | Neoverse V3 | Neoverse N2 | Cortex-A76 | Cortex-A72 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| **zmash** | **570** | **435** | **397** | **324** | **419** | **399** | **322** | **326** | **281** | **666** | **442** | **459** | **423** | **261** | **144** |
| libdeflate | 483 | 366 | 344 | 263 | 352 | 326 | 254 | 279 | 245 | 470 | 329 | 336 | 320 | 203 | 116 |
| libdeflate + PRs | 439 | 339 | 323 | 256 | 338 | 288 | 233 | 266 | 240 | 470 | 329 | 340 | 320 | 200 | 115 |
| zlib-ng | 436 | 329 | 307 | 252 | 317 | 304 | 245 | 250 | 208 | 505 | 333 | 357 | 325 | 190 | 109 |
| ISA-L | 343 | 247 | 245 | 196 | 259 | 245 | 195 | 202 | 151 | 399 | 267 | 305 | 274 | 153 | 77 |
| zlib | 287 | 223 | 200 | 161 | 201 | 192 | 155 | 166 | 121 | 294 | 194 | 222 | 208 | 119 | 68 |

4 KB:

| MB/s | Ryzen 7 9800X3D | EPYC 9V45 | EPYC 9V74 | EPYC 7763 | Core i5-12400T | Xeon 6975P-C | Xeon 8573C | Xeon 8370C | Core i7-8700B | Apple M4 | Apple M1 | Neoverse V3 | Neoverse N2 | Cortex-A76 | Cortex-A72 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| **zmash** | **957** | **729** | **616** | **484** | **681** | **651** | **524** | **508** | **416** | **1,236** | **739** | **661** | **612** | **380** | **208** |
| libdeflate | 951 | 709 | 615 | 479 | 634 | 587 | 470 | 511 | 434 | 982 | 631 | 640 | 591 | 346 | 169 |
| libdeflate + PRs | 733 | 559 | 553 | 454 | 565 | 518 | 414 | 448 | 414 | 885 | 571 | 600 | 557 | 348 | 207 |
| zlib-ng | 799 | 603 | 540 | 425 | 567 | 530 | 431 | 450 | 377 | 923 | 597 | 628 | 552 | 315 | 156 |
| ISA-L | 649 | 480 | 470 | 380 | 476 | 450 | 365 | 378 | 314 | 759 | 482 | 542 | 494 | 282 | 143 |
| zlib | 532 | 413 | 384 | 315 | 366 | 350 | 283 | 322 | 256 | 562 | 350 | 403 | 388 | 231 | 130 |
<!-- end -->

</details>

## Sequencing data

Speeding up DNA research is why this library exists. These tests have 4 MiB of each of three kinds of data: aligned reads from a BAM file, and FASTQ files from two Illumina sequencers, a HiSeq with 38 different quality values and a newer NovaSeq with only four. The first two come from NA12878 of the 1000 Genomes Project, and the third one from HG002 of Genome in a Bottle, published by Google. Both genomes are public reference samples. [bench/dna.py](bench/dna.py) downloads the data, and [the last section](#how-to-renew-this-page) shows how to repeat the tests, in about two minutes.

BAM files, and some FASTQ files, such as those from bgzip, consist of blocks with up to 64 KB of data, each compressed on its own. Here, each block has 65,280 bytes, the most that samtools and bgzip put into one. Other FASTQ files are compressed in one piece. All of them also have checksums, which aren't part of these tests.

Each cell has the speed of zmash on one core, in MB of uncompressed data per second, and in brackets how many times as fast that is as the fastest other library. The others are ISA-L, zlib-ng, zlib and "libdeflate + PRs", which is the newest source of libdeflate with [all open pull requests](docs/design.md#where-it-stands) that make it faster. For compression, a level of theirs only counts if its output is as small, or at most 0.1% larger. **Bold** is a loss of more than 3%.

Decompression, in blocks and in one piece, of what zlib -6 and libdeflate -6 have made:

<!-- cpus.py sequencing decoding table -->
| MB/s | Ryzen 7 9800X3D | Core i5-12400T | Apple M4 | Apple M1 | Cortex-A76 | Cortex-A72 |
|---|---:|---:|---:|---:|---:|---:|
| **BAM** |  |  |  |  |  |  |
| Blocks, zlib | 2,318&nbsp;(**0.87×**) | 1,715&nbsp;(**0.92×**) | 2,382&nbsp;(**0.97×**) | 1,644&nbsp;(**0.88×**) | 789&nbsp;(**0.79×**) | 382&nbsp;(**0.88×**) |
| Blocks, libdeflate | 2,183&nbsp;(**0.86×**) | 1,624&nbsp;(**0.91×**) | 2,252&nbsp;(0.98×) | 1,563&nbsp;(**0.89×**) | 775&nbsp;(**0.82×**) | 376&nbsp;(**0.91×**) |
| One piece, zlib | 2,626&nbsp;(**0.90×**) | 1,957&nbsp;(**0.94×**) | 2,763&nbsp;(**0.97×**) | 1,922&nbsp;(**0.95×**) | 804&nbsp;(**0.75×**) | 370&nbsp;(**0.85×**) |
| **HiSeq FASTQ** |  |  |  |  |  |  |
| Blocks, zlib | 3,020&nbsp;(0.97×) | 2,244&nbsp;(1.01×) | 2,999&nbsp;(1.03×) | 2,100&nbsp;(**0.95×**) | 1,078&nbsp;(**0.89×**) | 518&nbsp;(0.99×) |
| Blocks, libdeflate | 2,401&nbsp;(**0.93×**) | 1,770&nbsp;(**0.96×**) | 2,473&nbsp;(1.03×) | 1,700&nbsp;(**0.92×**) | 949&nbsp;(**0.95×**) | 470&nbsp;(0.98×) |
| One piece, zlib | 3,496&nbsp;(1.01×) | 2,645&nbsp;(1.06×) | 3,615&nbsp;(**0.90×**) | 2,475&nbsp;(**0.90×**) | 1,124&nbsp;(**0.85×**) | 484&nbsp;(**0.91×**) |
| **NovaSeq FASTQ** |  |  |  |  |  |  |
| Blocks, zlib | 2,958&nbsp;(**0.85×**) | 2,188&nbsp;(**0.89×**) | 3,110&nbsp;(**0.97×**) | 2,132&nbsp;(**0.87×**) | 1,130&nbsp;(**0.84×**) | 549&nbsp;(**0.93×**) |
| Blocks, libdeflate | 2,606&nbsp;(**0.85×**) | 1,916&nbsp;(**0.88×**) | 2,660&nbsp;(**0.93×**) | 1,868&nbsp;(**0.85×**) | 1,005&nbsp;(**0.85×**) | 495&nbsp;(**0.92×**) |
| One piece, zlib | 3,714&nbsp;(**0.96×**) | 2,780&nbsp;(0.99×) | 3,957&nbsp;(**0.87×**) | 2,741&nbsp;(**0.90×**) | 1,185&nbsp;(**0.82×**) | 514&nbsp;(**0.86×**) |
<!-- end -->

Compression of 32 such blocks from all over each file. The ratio is the size of the data divided by that of the output. Levels 1 to 3 have other code on ARM. If that changes the ratio, the second one is for ARM:

<!-- cpus.py sequencing level table -->
| MB/s | Ratio | Ryzen 7 9800X3D | Core i5-12400T | Apple M4 | Apple M1 | Cortex-A76 | Cortex-A72 |
|---|---:|---:|---:|---:|---:|---:|---:|
| **BAM** |  |  |  |  |  |  |  |
| Level 1 | 3.54 | 1,233&nbsp;(1.08×) | 878&nbsp;(1.03×) | 1,247&nbsp;(2.61×) | 885&nbsp;(2.53×) | 355&nbsp;(1.94×) | 138&nbsp;(1.54×) |
| Level 2 | 3.61&nbsp;/&nbsp;3.62 | 1,131&nbsp;(2.46×) | 798&nbsp;(2.38×) | 1,156&nbsp;(2.41×) | 815&nbsp;(2.33×) | 324&nbsp;(1.77×) | 123&nbsp;(1.38×) |
| Level 3 | 3.73&nbsp;/&nbsp;3.72 | 813&nbsp;(3.50×) | 549&nbsp;(3.21×) | 826&nbsp;(3.01×) | 598&nbsp;(3.09×) | 229&nbsp;(2.36×) | 90&nbsp;(2.06×) |
| Level 4 | 3.84 | 412&nbsp;(2.82×) | 280&nbsp;(2.75×) | 378&nbsp;(2.65×) | 267&nbsp;(2.49×) | 100&nbsp;(1.75×) | 40&nbsp;(1.40×) |
| Level 6 | 3.87 | 332&nbsp;(9.60×) | 219&nbsp;(10.0×) | 287&nbsp;(7.70×) | 209&nbsp;(8.32×) | 74&nbsp;(6.24×) | 29&nbsp;(4.77×) |
| Level 8 | 3.90 | 220&nbsp;(6.36×) | 146&nbsp;(6.69×) | 185&nbsp;(4.96×) | 133&nbsp;(5.31×) | 46&nbsp;(3.92×) | 17&nbsp;(2.89×) |
| Level 9 | 3.96 | 56&nbsp;(4.80×) | 39&nbsp;(5.29×) | 48&nbsp;(4.11×) | 34&nbsp;(4.57×) | 14&nbsp;(3.65×) | 4.7&nbsp;(2.58×) |
| **HiSeq FASTQ** |  |  |  |  |  |  |  |
| Level 1 | 4.18&nbsp;/&nbsp;4.24 | 1,207&nbsp;(2.29×) | 824&nbsp;(2.21×) | 1,162&nbsp;(2.29×) | 819&nbsp;(2.24×) | 309&nbsp;(1.52×) | 121&nbsp;(1.27×) |
| Level 2 | 4.32&nbsp;/&nbsp;4.37 | 1,028&nbsp;(1.97×) | 713&nbsp;(1.92×) | 973&nbsp;(2.43×) | 692&nbsp;(2.38×) | 257&nbsp;(1.91×) | 101&nbsp;(1.48×) |
| Level 3 | 4.55&nbsp;/&nbsp;4.57 | 736&nbsp;(3.37×) | 505&nbsp;(3.51×) | 723&nbsp;(3.25×) | 524&nbsp;(3.31×) | 191&nbsp;(2.38×) | 76&nbsp;(2.05×) |
| Level 4 | 4.93 | 417&nbsp;(18.4×) | 288&nbsp;(20.2×) | 378&nbsp;(15.6×) | 269&nbsp;(16.2×) | 100&nbsp;(13.3×) | 40&nbsp;(10.5×) |
| Level 6 | 4.99 | 341&nbsp;(15.1×) | 231&nbsp;(16.1×) | 301&nbsp;(12.4×) | 217&nbsp;(13.0×) | 76&nbsp;(10.1×) | 30&nbsp;(7.74×) |
| Level 8 | 5.03 | 216&nbsp;(9.58×) | 147&nbsp;(10.3×) | 185&nbsp;(7.63×) | 135&nbsp;(8.10×) | 47&nbsp;(6.23×) | 17&nbsp;(4.58×) |
| Level 9 | 5.19 | 55&nbsp;(4.15×) | 37&nbsp;(4.43×) | 49&nbsp;(3.62×) | 35&nbsp;(3.82×) | 14&nbsp;(3.17×) | 4.6&nbsp;(2.19×) |
| **NovaSeq FASTQ** |  |  |  |  |  |  |  |
| Level 1 | 4.38&nbsp;/&nbsp;4.33 | 1,263&nbsp;(1.07×) | 890&nbsp;(1.02×) | 1,228&nbsp;(1.23×) | 878&nbsp;(1.20×) | 321&nbsp;(**0.81×**) | 123&nbsp;(**0.64×**) |
| Level 2 | 4.53&nbsp;/&nbsp;4.47 | 1,083&nbsp;(1.94×) | 751&nbsp;(1.86×) | 1,013&nbsp;(1.02×) | 719&nbsp;(0.98×) | 258&nbsp;(**0.65×**) | 101&nbsp;(**0.53×**) |
| Level 3 | 4.77&nbsp;/&nbsp;4.68 | 758&nbsp;(2.76×) | 519&nbsp;(2.61×) | 746&nbsp;(1.45×) | 548&nbsp;(1.48×) | 194&nbsp;(**0.92×**) | 78&nbsp;(**0.80×**) |
| Level 4 | 5.19 | 459&nbsp;(8.35×) | 318&nbsp;(8.59×) | 415&nbsp;(8.04×) | 296&nbsp;(7.79×) | 107&nbsp;(5.21×) | 42&nbsp;(3.74×) |
| Level 6 | 5.21 | 354&nbsp;(7.50×) | 240&nbsp;(7.63×) | 316&nbsp;(7.21×) | 230&nbsp;(7.25×) | 78&nbsp;(4.54×) | 30&nbsp;(3.14×) |
| Level 8 | 5.24 | 207&nbsp;(12.4×) | 141&nbsp;(13.4×) | 182&nbsp;(10.6×) | 133&nbsp;(11.2×) | 45&nbsp;(8.56×) | 18&nbsp;(6.41×) |
| Level 9 | 5.48 | 51&nbsp;(4.75×) | 36&nbsp;(5.19×) | 45&nbsp;(4.18×) | 33&nbsp;(4.47×) | 13&nbsp;(3.82×) | 4.5&nbsp;(2.71×) |
<!-- end -->

As with other data, a win at a level doesn't mean that nothing is faster. On the Cortex-A76 and A72, libdeflate + PRs -1 is faster than level 1 with all three kinds of data, but with BAM and HiSeq, its output is 0.3% and 2.4% larger, so it doesn't count. With BAM on x86-64, it's only 0.1% larger and does count, which is why level 1 has a much smaller lead there. [The list above](#what-to-improve-next) has the worst such case for each kind.

That list also has levels 5 and 7, which aren't in the table: level 5 makes the same output as level 6 here, and level 7's is about half a percent smaller or larger. Level 10 is missing because ECT, Zopfli and 7-Zip, the ones to compare it with, aren't in this test. Of zlib-ng, only levels 1, 2, 3, 6 and 9 are in it, and of zlib, 1, 6 and 9.

## Memory

How much memory a compressor or decompressor has in use while it works, beside the input and the room for the output. That is what it has written to, in whole pages of 4 KB, and the stack. Each number is the largest of the 12 files, or of so many bytes from the middle of each, on x86-64 with Linux. For zmash, the least that any setting of another library needs stands in brackets, of those whose output is as small, or at most 0.1% larger. **Bold** is where zmash needs more. libdeflate, ECT and Zopfli don't work in pieces.

<!-- cpus.py memory -->
| Compression, KB in use | 1 KB | 4 KB | 64 KB | 1 MB | 1 MB in pieces of 64 KB | 100 messages of 100 bytes |
|---|---:|---:|---:|---:|---:|---:|
| **zmash -0** | 7 (23) | 7 (31) | 7 (31) | 7 (31) | **239** (71) | **143** (11) |
| **zmash -1** | **207** (41) | **251** (53) | **523** (183) | **615** (271) | **719** (271) | **363** (119) |
| **zmash -2** | **207** (95) | **251** (115) | **523** (271) | **615** (271) | **707** (271) | **247** (119) |
| **zmash -3** | 191 (645) | **251** (115) | **535** (271) | **651** (271) | **727** (271) | **283** (119) |
| **zmash -4** | 191 (645) | 211 (255) | 663 (1,995) | 687 (855) | 871 (-) | **283** (119) |
| **zmash -5** | 191 (645) | 359 (575) | 791 (1,995) | 815 (7,443) | 999 (-) | **283** (119) |
| **zmash -6** | 191 (645) | 359 (575) | 791 (1,995) | 835 (7,443) | 1,003 (-) | **283** (119) |
| **zmash -7** | 191 (645) | 359 (575) | 903 (1,995) | 947 (7,443) | 1,115 (-) | **283** (119) |
| **zmash -8** | 191 (645) | 379 (575) | 967 (1,995) | 1,011 (7,443) | 1,179 (-) | **283** (119) |
| **zmash -9** | 375 (645) | 579 (575) | **3,599** (1,995) | 5,131 (7,467) | 5,267 (-) | **503** (119) |
| **zmash -10** | 639 (-) | 867 (1,293) | 6,767 (-) | 47,763 (-) | 10,495 (-) | 699 (-) |
| libslz -1 | 70 | 70 | 70 | 70 | 71 | 11 |
| ISA-L -0 | 23 | 31 | 31 | 31 | 91 | 43 |
| ISA-L -1 | 41 | 53 | 173 | 301 | 365 | 61 |
| ISA-L -2 | 41 | 57 | 217 | 349 | 413 | 109 |
| ISA-L -3 | 49 | 77 | 233 | 365 | 429 | 113 |
| libdeflate + PRs -1 | 67 | 67 | 183 | 183 | - | - |
| libdeflate + PRs -2 | 219 | 231 | 363 | 651 | - | - |
| libdeflate + PRs -3 | 219 | 231 | 363 | 619 | - | - |
| libdeflate + PRs -4 | 219 | 231 | 363 | 635 | - | - |
| libdeflate + PRs -5 to -9 | 227 | 255 | 551 | 855 | - | - |
| libdeflate + PRs -10 | 483 | 575 | 1,995 | 7,443 | - | - |
| libdeflate + PRs -11 | 483 | 575 | 2,091 | 8,227 | - | - |
| libdeflate + PRs -12 | 483 | 575 | 2,111 | 7,467 | - | - |
| zlib -1 to -9 | 95 | 115 | 271 | 271 | 271 | 119 |
| miniz_oxide -1 to -9 | 324 | 324 | 324 | 324 | 324 | 324 |
| zlib-ng -1 to -6 | 219 | 235 | 331 | 331 | 331 | 227 |
| zlib-ng -9 | 219 | 231 | 331 | 331 | 331 | 227 |
| zlib-rs -1 | 319 | 323 | 379 | 379 | 379 | 319 |
| zlib-rs -6 to -9 | 320 | 324 | 344 | 352 | 352 | 320 |
| ECT -9 | 645 | 1,293 | 2,497 | 26,453 | - | - |
| Zopfli -15 | 1,256 | 1,552 | 6,636 | 67,032 | - | - |

| Decompression, KB in use | 1 KB | 4 KB | 64 KB | 1 MB | 1 MB in pieces of 64 KB |
|---|---:|---:|---:|---:|---:|
| **zmash** | **27** (11) | **247** (11) | **343** (11) | **219** (11) | **411** (47) |
| libslz | 11 | 11 | 11 | 11 | - |
| libdeflate + PRs | 31 | 31 | 31 | 31 | - |
| zlib | 15 | 15 | 15 | 15 | 47 |
| zlib-rs | 55 | 55 | 55 | 55 | 55 |
| zlib-ng | 27 | 59 | 59 | 59 | 87 |
| ISA-L | 38 | 38 | 38 | 38 | 98 |
| miniz_oxide | 19 | 19 | 19 | 19 | 107 |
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
bench/dna.py ~/bench-data            # once for each machine: the sequencing data, 12 MB
bench/cpus.sh dna >dna.tsv           # on each machine, about two minutes
bench/cpus.py add dna zen5 dna.tsv
bench/cpus.sh files >files.tsv       # on any machine, about ten minutes: the smallest output of each file
bench/cpus.py add files files.tsv
bench/cpus.sh memory >memory.tsv      # with Linux on x86-64, about two minutes
bench/cpus.py add memory memory.tsv
bench/cpus.py                        # writes this page, the tables in docs/design.md and docs/targets.md, and the pictures
```
