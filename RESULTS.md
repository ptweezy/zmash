# Results

This page compares zmash 0.0.4 with the fastest other libraries that compress and decompress DEFLATE, on every CPU at hand. [bench/setup.sh](bench/setup.sh) lists the version of each. [bench/cpus.py](bench/cpus.py) makes it from the numbers in [bench/cpus](bench/cpus). [The design](docs/design.md) explains how the library works and [how the numbers are made](docs/design.md#how-the-numbers-are-made).

- [What to improve next](#what-to-improve-next)
- [All CPUs](#all-cpus)
- [Direct Comparisons at Every Level](#direct-comparisons-at-every-level)
- [Smallest output](#smallest-output)
- [Decompression](#decompression)
- [Sequencing data](#sequencing-data)
- [Memory](#memory)
- [How to renew this page](#how-to-renew-this-page)

## What to improve next

[The goals](README.md#goals) measure zmash against the best library there is, including zmash itself. This table shows how often the best one is zmash, and which of the others come next. A case is one level with one size, or one test with [sequencing data](#sequencing-data), on one CPU, and it includes all libraries whose output is as small. [Another table](#smallest-output) shows the files where another library's output is smaller.

<!-- cpus.py goals -->
| The library to beat | is zmash itself | is another one | The best of the others, most often |
|---|---:|---:|---:|
| Speed of compression | 607 of 611 cases | 4 | ferroflate 38%, lastpng-deflate 28%, libdeflate + PRs 25% |
| Speed of decompression | 68 of 78 cases | 10 | sirocco 79%, libdeflate + PRs 10%, ferroflate 4% |
| Speed of compression, sequencing data | 145 of 162 cases | 17 | ferroflate 71%, libdeflate + PRs 19%, lastpng-deflate 7% |
| Speed of decompression, sequencing data | 3 of 54 cases | 51 | libdeflate + PRs 50%, sirocco 46%, zlib-ng 4% |
| Memory | 57 of 100 cases | 43 | ferroflate 25%, zlib-turbo 22%, lastpng-deflate 15% |
<!-- end -->

The tables below list all tests, the smallest lead first. "Now" is how many times as fast zmash is as the best other library whose output is at least as small, or at most 0.1% larger. The rows "others are faster, with larger output" make the opposite comparison: they start from a level of another library and take the fastest level of zmash whose output is as small. Where only level 10 is that small, the number is tiny, because level 10 is made for size alone. A row goes away when its goal is reached on all CPUs. The rows with BAM and FASTQ, which are [sequencing data](#sequencing-data), only cover some of the CPUs.

<!-- cpus.py improve -->
### Losses: another library is faster

| | What | Where it is worst | Now | Goal | Best other library there | Next weakest |
|---:|---|---|---:|---:|---|---|
| 1 | Compression, `samba` alone: others are faster, with larger output | EPYC 9V45 | **0.071×** | 2.00× | libdeflate + PRs -10, ratio 8.31 | Ryzen 7 9800X3D 0.076×, Xeon 8573C 0.076× |
| 2 | Compression, `osdb` alone: others are faster, with larger output | EPYC 9V45 | **0.08×** | 2.00× | libdeflate + PRs -10, ratio 2.77 | Core i7-8700B 0.081×, Neoverse N2 0.083× |
| 3 | Compression, `ooffice` alone: others are faster, with larger output | Core i7-8700B | **0.095×** | 2.00× | libdeflate + PRs -12, ratio 1.95 | Neoverse N2 0.11×, Xeon 8370C 0.11× |
| 4 | Compression, `dickens` alone: others are faster, with larger output | Neoverse N2 | **0.10×** | 2.00× | libdeflate + PRs -10, ratio 2.74 | EPYC 9V45 0.10×, EPYC 7763 0.11× |
| 5 | Compression, `webster` alone: others are faster, with larger output | EPYC 9V45 | **0.11×** | 2.00× | libdeflate + PRs -10, ratio 3.50 | EPYC 7763 0.11×, EPYC 9V74 0.11× |
| 6 | Compression, `reymont` alone: others are faster, with larger output | EPYC 9V45 | **0.11×** | 2.00× | libdeflate + PRs -10, ratio 3.94 | Neoverse N2 0.11×, EPYC 7763 0.11× |
| 7 | Compression, `xml` alone: others are faster, with larger output | Cortex-A72 | **0.11×** | 2.00× | zlib-ng -9, ratio 27.80 | Cortex-A76 0.14×, Xeon 8370C 0.16× |
| 8 | Compression, `mozilla` alone: others are faster, with larger output | EPYC 9V45 | **0.12×** | 2.00× | libdeflate + PRs -11, ratio 3.60 | EPYC 9V74 0.13×, Neoverse N2 0.13× |
| 9 | Compression, `nci` alone: others are faster, with larger output | Cortex-A72 | **0.13×** | 2.00× | ferroflate -8, ratio 11.08 | Cortex-A76 0.16×, Xeon 6975P-C 0.16× |
| 10 | Compression, `mr` alone: others are faster, with larger output | Neoverse N2 | **0.13×** | 2.00× | zlib-turbo -10, ratio 2.81 | Cortex-A76 0.14×, Cortex-A72 0.14× |
| 11 | Compression, files of 1 MB: others are faster, with larger output | Cortex-A72 | **0.15×** | 2.00× | zenflate -26, ratio 2.93 | Neoverse N2 0.16×, Xeon 8370C 0.17× |
| 12 | Compression, `x-ray` alone: others are faster, with larger output | Neoverse N2 | **0.17×** | 2.00× | zenflate -30, ratio 1.42 | Xeon 8370C 0.17×, EPYC 9V74 0.17× |
| 13 | Compression, HiSeq FASTQ, blocks of 64 KB: others are faster, with larger output | Ryzen 7 9800X3D | **0.20×** | 2.00× | libdeflate + PRs -11, ratio 5.21 | Cortex-A72 0.20×, Cortex-A76 0.21× |
| 14 | Compression, `sao` alone: others are faster, with larger output | Apple M1 | **0.22×** | 2.00× | zlib-turbo -10, ratio 1.38 | Apple M4 0.23×, Cortex-A72 0.23× |
| 15 | Compression, NovaSeq FASTQ, blocks of 64 KB: others are faster, with larger output | Ryzen 7 9800X3D | **0.23×** | 2.00× | libdeflate + PRs -11, ratio 5.52 | Cortex-A72 0.24×, Core i5-12400T 0.26× |
| 16 | Compression, BAM, blocks of 64 KB: others are faster, with larger output | Cortex-A72 | **0.27×** | 2.00× | ferroflate -10, ratio 3.91 | Apple M4 0.28×, Apple M1 0.30× |
| 17 | Compression, 4 KB: others are faster, with larger output | Xeon 8370C | **0.29×** | 2.00× | zenflate -26, ratio 2.25 | Ryzen 7 9800X3D 0.30×, EPYC 9V74 0.30× |
| 18 | Compression, 1 KB: others are faster, with larger output | EPYC 9V74 | **0.40×** | 2.00× | zenflate -26, ratio 1.95 | Ryzen 7 9800X3D 0.40×, Xeon 8370C 0.41× |
| 19 | Compression, 256 bytes: others are faster, with larger output | EPYC 9V45 | **0.53×** | 2.00× | ISA-L -0, ratio 1.04 | EPYC 9V74 0.53×, Cortex-A72 0.57× |
| 20 | Compression, NovaSeq FASTQ, blocks of 64 KB, level 2 | Cortex-A72 | **0.55×** | 2.00× | libdeflate + PRs -1 | Cortex-A76 0.67×, Apple M1 1.01× |
| 21 | Compression, NovaSeq FASTQ, blocks of 64 KB, level 3 | Cortex-A72 | **0.55×** | 2.00× | ferroflate -1 | Cortex-A76 0.66×, Apple M1 1.00× |
| 22 | Decompression in pieces, Pieces of 1 KB | Ryzen 7 9800X3D | **0.63×** | 2.00× | sirocco | EPYC 9V45 0.64×, Core i5-12400T 0.68× |
| 23 | Compression, NovaSeq FASTQ, blocks of 64 KB, level 1 | Cortex-A72 | **0.66×** | 2.00× | libdeflate + PRs -1 | Cortex-A76 0.82×, Core i5-12400T 1.03× |
| 24 | Checksums, CRC-32, 64 bytes | Core i7-8700B | **0.69×** | 2.00× | libdeflate + PRs | Neoverse N2 1.06×, Cortex-A72 1.08× |
| 25 | Decompression in pieces, Pieces of 4 KB | Neoverse V3 | **0.72×** | 2.00× | sirocco | EPYC 7763 0.81×, EPYC 9V74 0.83× |
| 26 | Decompression, BAM, one piece from zlib -6 | Cortex-A76 | **0.77×** | 2.00× | libdeflate + PRs | Cortex-A72 0.84×, Ryzen 7 9800X3D 0.96× |
| 27 | Checksums, CRC-32, 1 KB | Core i7-8700B | **0.77×** | 2.00× | ISA-L | Xeon 6975P-C 0.91×, Apple M1 0.93× |
| 28 | Checksums, CRC-32, 1 to 64 bytes | Core i7-8700B | **0.78×** | 2.00× | zlib | Core i5-12400T 1.14×, EPYC 7763 1.17× |
| 29 | Decompression, BAM, blocks of 64 KB from zlib -6 | Cortex-A76 | **0.80×** | 2.00× | libdeflate + PRs | Cortex-A72 0.87×, Core i5-12400T 0.90× |
| 30 | Compression, NovaSeq FASTQ, blocks of 64 KB, level 7 | Cortex-A72 | **0.82×** | 2.00× | ferroflate -8 | Cortex-A76 0.96×, Apple M4 1.22× |
| 31 | Decompression, NovaSeq FASTQ, one piece from zlib -6 | Cortex-A76 | **0.82×** | 2.00× | libdeflate + PRs | Apple M4 0.90×, Apple M1 0.91× |
| 32 | Checksums, CRC-32, 1 to 1024 bytes | Core i7-8700B | **0.83×** | 2.00× | libdeflate + PRs | Cortex-A72 1.06×, Cortex-A76 1.10× |
| 33 | Decompression, BAM, blocks of 64 KB from libdeflate -6 | Cortex-A76 | **0.83×** | 2.00× | libdeflate + PRs | Cortex-A72 0.90×, Ryzen 7 9800X3D 0.90× |
| 34 | Decompression, HiSeq FASTQ, one piece from zlib -6 | Cortex-A76 | **0.84×** | 2.00× | libdeflate + PRs | Apple M4 0.90×, Apple M1 0.91× |
| 35 | Decompression, NovaSeq FASTQ, blocks of 64 KB from libdeflate -6 | Apple M1 | **0.85×** | 2.00× | sirocco | Core i5-12400T 0.85×, Cortex-A76 0.87× |
| 36 | Decompression, NovaSeq FASTQ, blocks of 64 KB from zlib -6 | Cortex-A76 | **0.86×** | 2.00× | libdeflate + PRs | Core i5-12400T 0.86×, Apple M1 0.88× |
| 37 | Decompression, HiSeq FASTQ, blocks of 64 KB from libdeflate -6 | Apple M1 | **0.87×** | 2.00× | sirocco | Core i5-12400T 0.88×, Ryzen 7 9800X3D 0.90× |
| 38 | Decompression, files of 1 MB | Cortex-A76 | **0.87×** | 2.00× | libdeflate + PRs | Neoverse V3 0.93×, EPYC 7763 0.94× |
| 39 | Checksums, Adler-32, 64 bytes | EPYC 9V45 | **0.87×** | 2.00× | libdeflate + PRs | Apple M4 1.00×, Cortex-A76 1.03× |
| 40 | Compression, HiSeq FASTQ, blocks of 64 KB, level 1 | Cortex-A72 | **0.88×** | 2.00× | ferroflate -1 | Cortex-A76 1.05×, Core i5-12400T 1.35× |
| 41 | Compression, BAM, blocks of 64 KB, level 5 | Cortex-A72 | **0.88×** | 2.00× | ferroflate -8 | Cortex-A76 0.98×, Apple M4 1.11× |
| 42 | Decompression, 64 KB | Neoverse V3 | **0.88×** | 2.00× | sirocco | Cortex-A76 0.92×, EPYC 7763 0.93× |
| 43 | Compression, BAM, blocks of 64 KB, level 6 | Cortex-A72 | **0.88×** | 2.00× | ferroflate -8 | Cortex-A76 0.97×, Apple M4 1.11× |
| 44 | Decompression, HiSeq FASTQ, blocks of 64 KB from zlib -6 | Cortex-A76 | **0.90×** | 2.00× | libdeflate + PRs | Apple M1 0.91×, Core i5-12400T 0.92× |
| 45 | Checksums, Adler-32, 1 KB | Ryzen 7 9800X3D | **0.91×** | 2.00× | zlib-ng | Cortex-A72 0.96×, EPYC 7763 0.96× |
| 46 | Compression, level 8, files of 1 MB | Cortex-A72 | **0.91×** | 2.00× | ferroflate -9 | Neoverse N2 0.91×, Neoverse V3 0.95× |
| 47 | Compression, HiSeq FASTQ, blocks of 64 KB, level 2 | Cortex-A72 | **0.92×** | 2.00× | lastpng-deflate -2 | Cortex-A76 1.20×, Apple M1 1.55× |
| 48 | Decompression in pieces, Pieces of 64 KB | EPYC 7763 | **0.92×** | 2.00× | sirocco | Neoverse V3 0.92×, Cortex-A76 0.96× |
| 49 | Checksums, CRC-32, 1 MB | Xeon 8573C | **0.94×** | 2.00× | zlib-ng | Xeon 8370C 0.97×, Apple M1 0.99× |
| 50 | Compression, BAM, blocks of 64 KB, level 8 | Cortex-A72 | **0.95×** | 2.00× | ferroflate -10 | Cortex-A76 1.00×, Apple M4 1.10× |
| 51 | Decompression, 4 KB | Core i7-8700B | **0.95×** | 2.00× | libdeflate + PRs | Neoverse V3 0.99×, EPYC 9V74 1.02× |

### Ties: within 3% of the best other library

| | What | Where it is worst | Now | Goal | Best other library there | Next weakest |
|---:|---|---|---:|---:|---|---|
| 52 | Compression, BAM, blocks of 64 KB, level 1 | Cortex-A72 | **0.98×** | 2.00× | ferroflate -2 | Core i5-12400T 1.04×, Ryzen 7 9800X3D 1.09× |
| 53 | Checksums, Adler-32, 1 MB | Cortex-A72 | **0.99×** | 2.00× | zflate | EPYC 9V45 1.01×, EPYC 7763 1.01× |

### Wins: zmash itself is the library to beat

<details><summary>44 of them</summary>

| | What | Where it is worst | Now | Goal | Best other library there | Next weakest |
|---:|---|---|---:|---:|---|---|
| 54 | Checksums, Adler-32, 1 to 1024 bytes | Core i5-12400T | **1.04×** | 2.08× | libdeflate + PRs | Cortex-A72 1.11×, EPYC 9V74 1.29× |
| 55 | Compression, NovaSeq FASTQ, blocks of 64 KB, level 5 | Cortex-A72 | **1.05×** | 2.10× | ferroflate -8 | Cortex-A76 1.22×, Apple M4 1.53× |
| 56 | Compression, NovaSeq FASTQ, blocks of 64 KB, level 6 | Cortex-A72 | **1.05×** | 2.10× | ferroflate -8 | Cortex-A76 1.22×, Apple M4 1.52× |
| 57 | Decompression, 1 KB | Ryzen 7 9800X3D | **1.07×** | 2.13× | sirocco | EPYC 9V45 1.08×, Neoverse V3 1.10× |
| 58 | Compression, BAM, blocks of 64 KB, level 2 | Cortex-A72 | **1.08×** | 2.17× | lastpng-deflate -2 | Cortex-A76 1.35×, Apple M1 1.50× |
| 59 | Compression, BAM, blocks of 64 KB, level 4 | Cortex-A72 | **1.11×** | 2.21× | ferroflate -7 | Cortex-A76 1.19×, Core i5-12400T 1.29× |
| 60 | Compression, level 7, files of 1 MB | Neoverse N2 | **1.15×** | 2.31× | ferroflate -9 | Neoverse V3 1.17×, Cortex-A72 1.19× |
| 61 | Decompression, 256 bytes | Ryzen 7 9800X3D | **1.15×** | 2.31× | sirocco | EPYC 9V45 1.16×, Xeon 8370C 1.19× |
| 62 | Checksums, Adler-32, 1 to 64 bytes | Ryzen 7 9800X3D | **1.17×** | 2.35× | libdeflate + PRs | Cortex-A72 1.45×, EPYC 9V45 1.47× |
| 63 | Compression, level 5, files of 1 MB | Cortex-A72 | **1.20×** | 2.40× | ferroflate -8 | Neoverse V3 1.24×, Neoverse N2 1.24× |
| 64 | Compression, BAM, blocks of 64 KB, level 7 | Cortex-A72 | **1.21×** | 2.42× | ferroflate -10 | Cortex-A76 1.26×, Apple M4 1.40× |
| 65 | Compression, HiSeq FASTQ, blocks of 64 KB, level 8 | Cortex-A72 | **1.24×** | 2.49× | ferroflate -10 | Cortex-A76 1.40×, Apple M4 1.74× |
| 66 | Compression, level 2, files of 1 MB | Cortex-A72 | **1.29×** | 2.58× | ferroflate -2 | Neoverse V3 1.37×, Neoverse N2 1.45× |
| 67 | Compression, level 4, files of 1 MB | Cortex-A72 | **1.32×** | 2.64× | ferroflate -7 | Neoverse V3 1.32×, Neoverse N2 1.34× |
| 68 | Compression, level 9, files of 1 MB | Cortex-A72 | **1.34×** | 2.69× | zenflate -23 | Cortex-A76 1.92×, Neoverse N2 2.23× |
| 69 | Compression, 4 KB, level 1 | Cortex-A72 | **1.37×** | 2.74× | libdeflate + PRs -1 | EPYC 9V45 1.51×, Core i7-8700B 1.58× |
| 70 | Decompression, 64 bytes | Ryzen 7 9800X3D | **1.37×** | 2.75× | sirocco | EPYC 9V45 1.39×, EPYC 7763 1.40× |
| 71 | Compression, HiSeq FASTQ, blocks of 64 KB, level 3 | Cortex-A72 | **1.37×** | 2.75× | zflate -3 | Cortex-A76 1.48×, Apple M4 1.84× |
| 72 | Compression, 4 KB, level 9 | Cortex-A72 | **1.44×** | 2.87× | zflate -10 | Neoverse V3 1.59×, Neoverse N2 1.75× |
| 73 | Compression, NovaSeq FASTQ, blocks of 64 KB, level 4 | Cortex-A72 | **1.45×** | 2.90× | ferroflate -8 | Cortex-A76 1.67×, Apple M4 2.00× |
| 74 | Compression, level 1, files of 1 MB | Cortex-A72 | **1.45×** | 2.91× | ferroflate -2 | Neoverse V3 1.57×, EPYC 7763 1.63× |
| 75 | Compression, level 6, files of 1 MB | Neoverse V3 | **1.46×** | 2.92× | ferroflate -9 | Neoverse N2 1.49×, Cortex-A76 1.53× |
| 76 | Compression, BAM, blocks of 64 KB, level 3 | Cortex-A72 | **1.47×** | 2.93× | zflate -3 | Cortex-A76 1.71×, Ryzen 7 9800X3D 2.11× |
| 77 | Compression, NovaSeq FASTQ, blocks of 64 KB, level 8 | Cortex-A72 | **1.57×** | 3.13× | ferroflate -10 | Cortex-A76 1.78×, Apple M4 2.36× |
| 78 | Compression, HiSeq FASTQ, blocks of 64 KB, level 7 | Cortex-A72 | **1.62×** | 3.25× | ferroflate -10 | Cortex-A76 1.81×, Apple M4 2.27× |
| 79 | Compression, level 3, files of 1 MB | Neoverse V3 | **1.77×** | 3.55× | ferroflate -4 | Cortex-A72 1.78×, Cortex-A76 1.83× |
| 80 | Compression, HiSeq FASTQ, blocks of 64 KB, level 6 | Cortex-A72 | **2.08×** | 4.16× | ferroflate -10 | Cortex-A76 2.28×, Apple M4 2.82× |
| 81 | Compression, 64 bytes, level 1 | Xeon 6975P-C | **2.08×** | 4.16× | libdeflate + PRs -1 | Xeon 8370C 2.10×, Ryzen 7 9800X3D 2.14× |
| 82 | Compression, 1 KB, level 1 | Cortex-A72 | **2.09×** | 4.19× | libdeflate + PRs -1 | Neoverse V3 2.28×, Neoverse N2 2.36× |
| 83 | Compression, HiSeq FASTQ, blocks of 64 KB, level 5 | Cortex-A72 | **2.09×** | 4.19× | ferroflate -10 | Cortex-A76 2.26×, Apple M4 2.81× |
| 84 | Compression, 256 bytes, level 1 | Cortex-A72 | **2.15×** | 4.30× | libdeflate + PRs -1 | Neoverse V3 2.32×, Neoverse N2 2.34× |
| 85 | Compression, HiSeq FASTQ, blocks of 64 KB, level 9 | Cortex-A72 | **2.64×** | 5.28× | libdeflate + PRs -11 | Cortex-A76 3.63×, Apple M4 3.65× |
| 86 | Compression, 4 KB, level 8 | Cortex-A72 | **2.71×** | 5.43× | libdeflate + PRs -10 | Neoverse V3 3.18×, Neoverse N2 3.21× |
| 87 | Compression, HiSeq FASTQ, blocks of 64 KB, level 4 | Cortex-A72 | **2.82×** | 5.64× | ferroflate -10 | Cortex-A76 3.00×, Apple M4 3.58× |
| 88 | Compression, NovaSeq FASTQ, blocks of 64 KB, level 9 | Cortex-A72 | **3.27×** | 6.53× | libdeflate + PRs -11 | Apple M4 4.19×, Cortex-A76 4.43× |
| 89 | Compression, BAM, blocks of 64 KB, level 9 | Cortex-A72 | **3.40×** | 6.79× | libdeflate + PRs -12 | Apple M4 4.12×, Apple M1 4.73× |
| 90 | Compression, 64 bytes, level 8 | Neoverse N2 | **3.59×** | 7.19× | ferroflate -1 | Cortex-A72 3.72×, Core i5-12400T 3.80× |
| 91 | Compression, 4 KB, level 10 | Ryzen 7 9800X3D | **4.10×** | 8.19× | ECT -9 | Neoverse N2 4.12×, EPYC 9V45 4.19× |
| 92 | Compression, 1 KB, level 9 | Neoverse V3 | **12.4×** | 24.9× | zenflate -26 | Cortex-A72 12.6×, Neoverse N2 14.2× |
| 93 | Compression, 64 bytes, level 10 | EPYC 9V74 | **14.6×** | 29.2× | Zopfli -15 | Ryzen 7 9800X3D 16.4×, Neoverse N2 16.4× |
| 94 | Compression, 256 bytes, level 9 | Neoverse V3 | **26.8×** | 53.7× | lastpng-deflate -6 | Ryzen 7 9800X3D 28.6×, Neoverse N2 29.3× |
| 95 | Compression, 1 KB, level 8 | Neoverse V3 | **33.3×** | 66.6× | lastpng-deflate -5 | EPYC 9V74 34.3×, EPYC 7763 34.4× |
| 96 | Compression, 256 bytes, level 8 | EPYC 9V74 | **>100×** | >100× | lastpng-deflate -6 | EPYC 7763 >100×, Neoverse N2 >100× |
| 97 | Compression, 64 bytes, level 9 | Neoverse V3 | **>100×** | >100× | Zopfli -15 | Xeon 8573C >100×, Neoverse N2 >100× |

</details>
<!-- end -->

### Not in this test

- Files of very long matches: other libraries can be faster at every level (see [the design](docs/design.md#5-long-matches-one-finder-for-levels-1-to-8)). With a disk image of 1 MB on an Apple M4, ferroflate -4 is 1.1 to 2.6 times as fast as levels 1 to 8, with output as small. There, level 10 of libdeflate + PRs is 2.9 times as fast as level 9, with 5% larger output.
- CPUs without AVX2 or NEON. On a Core i5-12400T with SSE2 alone and files of 1 MB, other libraries are faster at levels 1 to 9, with output as small: ferroflate is 1.1 times as fast at levels 1 to 3 and 1.3 times at levels 4 to 8, and libdeflate + PRs 2.9 times at level 9. With 4 KB, libdeflate + PRs is 1.2 times as fast at level 1, with smaller output, and zmash is the fastest at levels 2 to 8. Decompression runs at 65% of the speed of ferroflate with files of 1 MB, 69% with 64 KB and 98% with 4 KB, and is faster from 1 KB down.

### Not about speed

| What | Now | Goal |
|---|---|---|
| Smallest output, files of 1 MB | in total, smaller than with any single setting of another library but ECT's slowest one, but not than the best of all their settings for [each file](#smallest-output) | smaller with every file |
| Memory in use | less than others with output of the same size at levels 4 to 8, except for many small messages, and more in most [other tests](#memory) | at most as much everywhere |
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
| Files of 1 MB | 1.08× | 1.07× | 0.99× | **0.94×** | 1.09× | 1.09× | 1.26× | 1.02× | 0.99× |
| 64 KB | 1.08× | 1.06× | 1.02× | **0.93×** | 1.08× | 1.09× | 1.21× | 1.10× | 0.98× |
| 4 KB | 1.05× | 1.07× | 1.02× | 1.05× | 1.09× | 1.10× | 1.11× | 1.03× | **0.95×** |
| 1 KB | 1.07× | 1.08× | 1.15× | 1.19× | 1.11× | 1.11× | 1.21× | 1.13× | 1.13× |
| 256 bytes | 1.15× | 1.16× | 1.24× | 1.27× | 1.22× | 1.19× | 1.51× | 1.19× | 1.33× |
| 64 bytes | 1.37× | 1.39× | 1.47× | 1.40× | 1.48× | 1.46× | 1.84× | 1.46× | 1.55× |
| **Decompression in pieces** |  |  |  |  |  |  |  |  |  |
| Pieces of 64 KB | 1.04× | 1.04× | **0.96×** | **0.92×** | 1.05× | 1.05× | 1.20× | **0.97×** | 1.06× |
| Pieces of 4 KB | **0.89×** | **0.89×** | **0.83×** | **0.81×** | **0.89×** | **0.91×** | 1.22× | **0.85×** | 1.21× |
| Pieces of 1 KB | **0.63×** | **0.64×** | **0.68×** | **0.72×** | **0.68×** | **0.69×** | 1.01× | **0.71×** | 1.15× |
| **Compression, files of 1 MB** |  |  |  |  |  |  |  |  |  |
| Level 1 | 1.84× | 1.80× | 1.72× | 1.63× | 1.88× | 1.85× | 1.92× | 1.67× | 3.37× |
| Level 2 | 2.36× | 2.35× | 2.31× | 2.24× | 2.35× | 2.30× | 4.11× | 2.19× | 4.25× |
| Level 3 | 2.19× | 2.19× | 2.05× | 2.36× | 2.49× | 2.42× | 3.82× | 2.22× | 3.98× |
| Level 4 | 1.68× | 1.67× | 1.71× | 1.78× | 1.62× | 1.58× | 4.37× | 1.61× | 4.53× |
| Level 5 | 1.63× | 1.64× | 1.64× | 1.66× | 1.54× | 1.51× | 13.1× | 1.55× | 15.8× |
| Level 6 | 1.80× | 1.80× | 1.89× | 1.89× | 1.74× | 1.65× | 11.6× | 1.74× | 13.8× |
| Level 7 | 1.46× | 1.46× | 1.52× | 1.48× | 1.39× | 1.33× | 9.38× | 1.41× | 10.6× |
| Level 8 | 1.17× | 1.18× | 1.22× | 1.18× | 1.12× | 1.07× | 7.56× | 1.15× | 8.38× |
| Level 9 | 3.29× | 3.04× | 2.91× | 2.75× | 2.91× | 2.89× | 2.61× | 2.87× | 2.90× |
| Level 10 | smallest | smallest | smallest | smallest | smallest | smallest | smallest | smallest | smallest |
| **Compression, small inputs** |  |  |  |  |  |  |  |  |  |
| 4 KB, level 1 | 1.96× | 1.51× | 1.67× | 1.74× | 1.90× | 1.75× | 1.84× | 1.80× | 1.58× |
| 1 KB, level 1 | 2.78× | 2.53× | 2.64× | 2.65× | 2.83× | 2.67× | 2.74× | 2.71× | 2.67× |
| 256 bytes, level 1 | 2.73× | 2.51× | 2.61× | 2.66× | 2.80× | 2.68× | 2.70× | 2.66× | 2.66× |
| 64 bytes, level 1 | 2.14× | 2.20× | 2.23× | 2.30× | 2.23× | 2.08× | 2.30× | 2.10× | 2.35× |
| 4 KB, level 8 | 4.53× | 4.44× | 4.37× | 4.13× | 5.04× | 4.69× | 4.50× | 4.67× | 4.75× |
| 1 KB, level 8 | 35.3× | 37.4× | 34.3× | 34.4× | 45.6× | 42.0× | >100× | 39.8× | >100× |
| 256 bytes, level 8 | >100× | >100× | >100× | >100× | >100× | >100× | >100× | >100× | >100× |
| 64 bytes, level 8 | 3.86× | 3.89× | 3.80× | 3.81× | 3.80× | 3.99× | >100× | 3.81× | >100× |
| 4 KB, level 9 | 2.22× | 2.22× | 2.22× | 2.19× | 2.33× | 2.29× | 1.97× | 2.20× | 2.02× |
| 1 KB, level 9 | 15.5× | 16.3× | 16.4× | 16.5× | 16.1× | 16.2× | >100× | 15.1× | >100× |
| 256 bytes, level 9 | 28.6× | 30.5× | 29.6× | 29.7× | 33.4× | 34.3× | >100× | 31.4× | >100× |
| 64 bytes, level 9 | >100× | >100× | >100× | >100× | >100× | >100× | >100× | >100× | >100× |
| 4 KB, level 10 | 4.10× | 4.19× | 4.20× | 5.24× | 4.67× | 4.58× | 4.33× | 4.20× | 4.43× |
| 1 KB, level 10 | smallest | smallest | smallest | smallest | smallest | smallest | smallest | smallest | smallest |
| 256 bytes, level 10 | smallest | smallest | smallest | smallest | smallest | smallest | smallest | smallest | smallest |
| 64 bytes, level 10 | 16.4× | 16.7× | 14.6× | 16.5× | 21.1× | 19.3× | 18.9× | 17.6× | 17.5× |
| **Checksums** |  |  |  |  |  |  |  |  |  |
| CRC-32, 1 MB | 1.00× | 1.00× | 1.00× | 1.00× | 1.00× | 1.00× | **0.94×** | **0.97×** | 1.00× |
| CRC-32, 1 KB | 1.03× | 1.03× | 1.05× | 0.99× | 1.01× | **0.91×** | 1.03× | 1.08× | **0.77×** |
| CRC-32, 64 bytes | 1.21× | 1.22× | 1.18× | 1.10× | 1.23× | 1.37× | 1.26× | 1.15× | **0.69×** |
| CRC-32, 1 to 1024 bytes | 1.40× | 1.39× | 1.32× | 1.21× | 1.26× | 1.36× | 1.38× | 1.27× | **0.83×** |
| CRC-32, 1 to 64 bytes | 2.75× | 2.82× | 2.38× | 1.17× | 1.14× | 2.93× | 2.82× | 2.08× | **0.78×** |
| Adler-32, 1 MB | 1.01× | 1.01× | 1.04× | 1.01× | 1.24× | 1.05× | 1.30× | 1.08× | 1.11× |
| Adler-32, 1 KB | **0.91×** | 1.04× | 1.04× | **0.96×** | 1.01× | 1.00× | 1.13× | 1.09× | 1.05× |
| Adler-32, 64 bytes | 1.06× | **0.87×** | 1.19× | 1.14× | 1.04× | 1.15× | 1.28× | 1.28× | 1.07× |
| Adler-32, 1 to 1024 bytes | 1.36× | 1.54× | 1.29× | 1.38× | 1.04× | 1.38× | 2.55× | 1.59× | 1.45× |
| Adler-32, 1 to 64 bytes | 1.17× | 1.47× | 1.52× | 2.49× | 1.91× | 1.48× | 3.70× | 1.77× | 2.19× |

| Times as fast as the best other library | Apple M4 | Apple M1 | Neoverse V3 | Neoverse N2 | Cortex-A76 | Cortex-A72 |
|---|---:|---:|---:|---:|---:|---:|
| **Decompression** |  |  |  |  |  |  |
| Files of 1 MB | 1.42× | 1.38× | **0.93×** | 1.02× | **0.87×** | 0.98× |
| 64 KB | 1.35× | 1.29× | **0.88×** | 0.98× | **0.92×** | 1.02× |
| 4 KB | 1.28× | 1.22× | 0.99× | 1.04× | 1.07× | 1.09× |
| 1 KB | 1.19× | 1.15× | 1.10× | 1.11× | 1.14× | 1.13× |
| 256 bytes | 1.32× | 1.29× | 1.23× | 1.22× | 1.23× | 1.21× |
| 64 bytes | 1.53× | 1.49× | 1.56× | 1.51× | 1.45× | 1.41× |
| **Decompression in pieces** |  |  |  |  |  |  |
| Pieces of 64 KB | 1.28× | 1.27× | **0.92×** | 1.00× | **0.96×** | 1.07× |
| Pieces of 4 KB | 1.16× | 1.13× | **0.72×** | **0.84×** | **0.96×** | 1.12× |
| Pieces of 1 KB | **0.84×** | **0.83×** | **0.76×** | **0.88×** | 0.99× | 1.16× |
| **Compression, files of 1 MB** |  |  |  |  |  |  |
| Level 1 | 2.42× | 2.38× | 1.57× | 1.64× | 1.69× | 1.45× |
| Level 2 | 2.07× | 2.05× | 1.37× | 1.45× | 1.49× | 1.29× |
| Level 3 | 2.21× | 2.23× | 1.77× | 1.90× | 1.83× | 1.78× |
| Level 4 | 1.57× | 1.64× | 1.32× | 1.34× | 1.45× | 1.32× |
| Level 5 | 1.54× | 1.61× | 1.24× | 1.24× | 1.32× | 1.20× |
| Level 6 | 1.62× | 1.69× | 1.46× | 1.49× | 1.53× | 1.59× |
| Level 7 | 1.29× | 1.34× | 1.17× | 1.15× | 1.19× | 1.19× |
| Level 8 | 1.03× | 1.08× | **0.95×** | **0.91×** | **0.95×** | **0.91×** |
| Level 9 | 2.94× | 2.99× | 2.27× | 2.23× | 1.92× | 1.34× |
| Level 10 | smallest | smallest | smallest | smallest | smallest | smallest |
| **Compression, small inputs** |  |  |  |  |  |  |
| 4 KB, level 1 | 2.47× | 2.29× | 1.60× | 1.66× | 1.66× | 1.37× |
| 1 KB, level 1 | 3.19× | 3.11× | 2.28× | 2.36× | 2.54× | 2.09× |
| 256 bytes, level 1 | 3.10× | 3.05× | 2.32× | 2.34× | 2.51× | 2.15× |
| 64 bytes, level 1 | 2.69× | 2.59× | 2.49× | 2.44× | 2.66× | 2.63× |
| 4 KB, level 8 | 4.13× | 4.39× | 3.18× | 3.21× | 3.30× | 2.71× |
| 1 KB, level 8 | 43.1× | 37.0× | 33.3× | 34.9× | 38.6× | 43.2× |
| 256 bytes, level 8 | >100× | >100× | >100× | >100× | >100× | >100× |
| 64 bytes, level 8 | 4.28× | 4.45× | 3.97× | 3.59× | 3.80× | 3.72× |
| 4 KB, level 9 | 2.02× | 2.09× | 1.59× | 1.75× | 1.79× | 1.44× |
| 1 KB, level 9 | 16.1× | 16.2× | 12.4× | 14.2× | 14.8× | 12.6× |
| 256 bytes, level 9 | 39.0× | 36.0× | 26.8× | 29.3× | 32.0× | 30.9× |
| 64 bytes, level 9 | >100× | >100× | >100× | >100× | >100× | >100× |
| 4 KB, level 10 | 5.03× | 4.81× | 4.91× | 4.12× | 4.41× | 4.27× |
| 1 KB, level 10 | smallest | smallest | smallest | smallest | smallest | smallest |
| 256 bytes, level 10 | smallest | smallest | smallest | smallest | smallest | smallest |
| 64 bytes, level 10 | 19.9× | 19.4× | 17.9× | 16.4× | 19.7× | 29.8× |
| **Checksums** |  |  |  |  |  |  |
| CRC-32, 1 MB | 1.03× | 0.99× | 1.26× | 1.41× | 1.47× | 1.07× |
| CRC-32, 1 KB | 1.00× | **0.93×** | 1.31× | 1.21× | 1.07× | 1.20× |
| CRC-32, 64 bytes | 1.15× | 1.16× | 1.31× | 1.06× | 1.14× | 1.08× |
| CRC-32, 1 to 1024 bytes | 1.55× | 1.51× | 1.22× | 1.19× | 1.10× | 1.06× |
| CRC-32, 1 to 64 bytes | 2.49× | 2.55× | 1.62× | 1.62× | 1.42× | 1.23× |
| Adler-32, 1 MB | 1.38× | 1.37× | 1.35× | 1.24× | 1.26× | 0.99× |
| Adler-32, 1 KB | 1.12× | 1.03× | 1.24× | 1.04× | 0.99× | **0.96×** |
| Adler-32, 64 bytes | 1.00× | 1.12× | 1.19× | 1.10× | 1.03× | 1.24× |
| Adler-32, 1 to 1024 bytes | 1.44× | 1.50× | 1.43× | 1.41× | 1.41× | 1.11× |
| Adler-32, 1 to 64 bytes | 2.23× | 2.19× | 2.17× | 1.90× | 1.92× | 1.45× |
<!-- end -->

</details>

**Bold** in the table is a loss. Less than 3% in either direction is a tie, because where the code happens to lie in memory can make that much difference. "Smallest" means that no other library in this test makes output that is as small, so there is nothing to compare the speed with.

A win at a level doesn't mean that nothing is faster: with small inputs, and on some CPUs with files of 1 MB, some other libraries are faster with larger output. The first part of the list above includes those cases, too.

## Direct Comparisons at Every Level

<!-- cpus.py average -->
The average of the 13 CPUs on which all of these libraries were timed, in which each one counts the same (geometric mean):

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
| lastpng-deflate, level 1 | 1.481 | 2,282 | 1,790 | 1,246 | 1,118 | 1,624 | 1,531 | - | 1,043 | - | 2,950 | 1,801 | 1,737 | 1,262 | 660 | 296 |
| libslz, level 1 | 1.892 | 921 | 732 | 593 | 531 | 707 | 636 | 488 | 543 | 431 | 908 | 657 | 684 | 642 | 363 | 172 |
| ISA-L, level 0 | 2.153 | 890 | 722 | 564 | 466 | 644 | 600 | 459 | 500 | 457 | 590 | 417 | 452 | 418 | 230 | 109 |
| zlib-ng, level 1 | 2.429 | 405 | 321 | 267 | 241 | 286 | 269 | 204 | 230 | 193 | 387 | 293 | 325 | 294 | 174 | 84 |
| ISA-L, level 1 | 2.450 | 887 | 717 | 570 | 473 | 662 | 651 | 495 | 499 | 420 | 372 | 267 | 255 | 244 | 131 | 77 |
| sirocco, level 1 | 2.478 | 441 | 357 | 289 | 247 | 308 | 296 | - | 228 | - | 463 | 334 | 350 | 293 | 161 | 77 |
| zenflate, level 1 | 2.487 | 374 | 301 | 240 | 210 | 257 | 249 | - | 206 | - | 399 | 295 | 309 | 276 | 143 | 69 |
| libdeflate + PRs, level 1 | 2.490 | 909 | 740 | 577 | 503 | 686 | 645 | 478 | 514 | 445 | 828 | 608 | 618 | 550 | 296 | 124 |
| ISA-L, level 2 | 2.503 | 845 | 685 | 540 | 459 | 626 | 611 | 464 | 474 | 409 | 335 | 246 | 253 | 241 | 129 | 71 |
| **zmash, level 1** | 2.509 | **1,272** | **1,015** | **751** | **622** | **929** | **850** | **647** | **629** | **479** | **1,280** | **892** | **663** | **579** | **327** | **121** |
| lastpng-deflate, level 2 | 2.511 | 531 | 422 | 336 | 294 | 380 | 350 | - | 281 | - | 597 | 437 | 433 | 351 | 186 | 82 |
| ferroflate, level 1 | 2.514 | 692 | 563 | 437 | 381 | 495 | 458 | - | 377 | - | 659 | 498 | 523 | 454 | 247 | 110 |
| zlib-turbo, level 1 | 2.515 | 231 | 186 | 154 | 136 | 175 | 161 | - | 137 | - | 249 | 184 | 191 | 173 | 98 | 46 |
| ISA-L, level 3 | 2.537 | 541 | 434 | 306 | 207 | 323 | 461 | 338 | 234 | 142 | 234 | 160 | 173 | 146 | 79 | 38 |
| sirocco, level 2 | 2.544 | 357 | 288 | 238 | 208 | 252 | 244 | - | 194 | - | 391 | 281 | 295 | 241 | 135 | 66 |
| zenflate, level 9 | 2.551 | 309 | 249 | 205 | 182 | 218 | 209 | - | 168 | - | 347 | 252 | 267 | 232 | 129 | 62 |
| zlib-ng, level 2 | 2.583 | 254 | 208 | 163 | 145 | 193 | 180 | 137 | 150 | 116 | 265 | 189 | 207 | 189 | 111 | 51 |
| zflate, level 1 | 2.585 | 293 | 235 | 210 | 182 | 215 | 210 | - | 165 | - | 316 | 235 | 265 | 228 | 122 | 62 |
| ferroflate, level 2 | 2.607 | 588 | 472 | 358 | 310 | 422 | 386 | - | 308 | - | 530 | 374 | 424 | 353 | 193 | 83 |
| sirocco, level 3 | 2.609 | 290 | 234 | 192 | 168 | 203 | 197 | - | 151 | - | 309 | 225 | 239 | 200 | 111 | 54 |
| **zmash, level 2** | 2.611 | **1,108** | **887** | **653** | **541** | **806** | **743** | **565** | **554** | **445** | **1,098** | **768** | **579** | **511** | **288** | **107** |
| zlib-ng, level 3 | 2.643 | 230 | 190 | 160 | 138 | 175 | 164 | 125 | 129 | 103 | 232 | 174 | 175 | 155 | 90 | 44 |
| sirocco, level 4 | 2.653 | 228 | 185 | 152 | 129 | 167 | 161 | - | 131 | - | 266 | 193 | 205 | 165 | 92 | 43 |
| ferroflate, level 3 | 2.665 | 469 | 378 | 283 | 241 | 343 | 322 | - | 253 | - | 429 | 303 | 346 | 285 | 146 | 62 |
| libdeflate + PRs, level 2 | 2.677 | 264 | 212 | 173 | 148 | 186 | 182 | 137 | 150 | 105 | 253 | 196 | 208 | 169 | 97 | 42 |
| zlib-turbo, level 4 | 2.684 | 129 | 107 | 84 | 74 | 100 | 94 | - | 79 | - | 146 | 109 | 112 | 96 | 54 | 26 |
| zflate, level 3 | 2.688 | 239 | 198 | 165 | 136 | 171 | 163 | - | 130 | - | 247 | 182 | 203 | 171 | 97 | 47 |
| lastpng-deflate, level 3 | 2.695 | 136 | 108 | 87 | 61 | 96 | 92 | - | 71 | - | 150 | 112 | 119 | 91 | 52 | 23 |
| libdeflate + PRs, level 3 | 2.707 | 237 | 187 | 153 | 130 | 168 | 161 | 122 | 134 | 92 | 229 | 175 | 184 | 150 | 87 | 38 |
| sirocco, level 5 | 2.712 | 195 | 159 | 133 | 112 | 144 | 138 | - | 106 | - | 229 | 167 | 174 | 142 | 79 | 37 |
| libdeflate + PRs, level 4 | 2.728 | 219 | 172 | 140 | 119 | 158 | 152 | 115 | 126 | 89 | 214 | 164 | 168 | 140 | 82 | 36 |
| zlib-ng, level 6 | 2.734 | 131 | 107 | 87 | 78 | 99 | 93 | 71 | 82 | 60 | 157 | 116 | 109 | 102 | 61 | 26 |
| **zmash, level 3** | 2.743 | **799** | **641** | **461** | **381** | **572** | **527** | **399** | **389** | **302** | **791** | **560** | **411** | **361** | **204** | **77** |
| sirocco, level 6 | 2.745 | 162 | 132 | 111 | 94 | 123 | 116 | - | 92 | - | 190 | 139 | 142 | 119 | 66 | 31 |
| ferroflate, level 4 | 2.755 | 364 | 292 | 224 | 162 | 230 | 218 | - | 175 | - | 359 | 251 | 232 | 189 | 112 | 44 |
| sirocco, level 7 | 2.755 | 147 | 119 | 100 | 86 | 111 | 104 | - | 85 | - | 170 | 126 | 126 | 108 | 61 | 28 |
| sirocco, level 8 | 2.764 | 132 | 108 | 89 | 77 | 100 | 94 | - | 78 | - | 155 | 111 | 111 | 98 | 56 | 26 |
| ferroflate, level 5 | 2.765 | 351 | 281 | 216 | 156 | 222 | 211 | - | 169 | - | 343 | 242 | 221 | 180 | 107 | 42 |
| sirocco, level 9 | 2.770 | 119 | 97 | 80 | 70 | 90 | 84 | - | 71 | - | 140 | 101 | 100 | 89 | 51 | 24 |
| ferroflate, level 6 | 2.770 | 342 | 274 | 211 | 153 | 217 | 206 | - | 165 | - | 334 | 236 | 216 | 177 | 105 | 41 |
| zlib, level 6 | 2.780 | 44 | 36 | 28 | 25 | 33 | 31 | 24 | 28 | 23 | 50 | 36 | 36 | 34 | 20 | 9.0 |
| zlib-turbo, level 6 | 2.780 | 53 | 43 | 32 | 29 | 42 | 38 | - | 33 | - | 67 | 48 | 46 | 41 | 24 | 11 |
| libdeflate + PRs, level 5 | 2.782 | 206 | 165 | 136 | 114 | 144 | 139 | 104 | 114 | 76 | 197 | 150 | 166 | 133 | 75 | 34 |
| zlib, level 9 | 2.803 | 21 | 17 | 13 | 12 | 15 | 14 | 11 | 12 | 10 | 25 | 17 | 17 | 16 | 9.2 | 4.3 |
| zlib-turbo, level 9 | 2.803 | 24 | 20 | 14 | 13 | 18 | 16 | - | 14 | - | 31 | 22 | 20 | 18 | 11 | 5.1 |
| zlib-ng, level 9 | 2.810 | 59 | 49 | 40 | 36 | 47 | 42 | 32 | 37 | 30 | 76 | 57 | 52 | 50 | 30 | 13 |
| libdeflate + PRs, level 6 | 2.813 | 182 | 146 | 120 | 100 | 128 | 124 | 93 | 102 | 68 | 174 | 132 | 147 | 118 | 69 | 30 |
| zflate, level 6 | 2.813 | 136 | 110 | 87 | 76 | 104 | 96 | - | 79 | - | 152 | 109 | 117 | 99 | 57 | 26 |
| zenflate, level 15 | 2.821 | 143 | 115 | 91 | 76 | 99 | 94 | - | 74 | - | 134 | 101 | 105 | 82 | 45 | 20 |
| libdeflate + PRs, level 7 | 2.827 | 149 | 120 | 97 | 82 | 106 | 101 | 77 | 86 | 57 | 141 | 106 | 121 | 100 | 59 | 25 |
| libdeflate + PRs, level 8 | 2.843 | 103 | 83 | 67 | 56 | 74 | 70 | 54 | 60 | 38 | 97 | 74 | 83 | 71 | 43 | 18 |
| libdeflate + PRs, level 9 | 2.844 | 88 | 72 | 57 | 49 | 65 | 60 | 46 | 52 | 33 | 85 | 64 | 72 | 61 | 38 | 16 |
| zenflate, level 22 | 2.844 | 81 | 65 | 52 | 44 | 58 | 54 | - | 41 | - | 74 | 56 | 58 | 45 | 23 | 11 |
| zflate, level 9 | 2.844 | 52 | 42 | 32 | 29 | 38 | 34 | - | 30 | - | 63 | 41 | 43 | 39 | 24 | 10 |
| **zmash, level 4** | 2.844 | **482** | **388** | **297** | **235** | **335** | **313** | **234** | **237** | **173** | **419** | **301** | **219** | **185** | **107** | **42** |
| ferroflate, level 7 | 2.853 | 287 | 232 | 174 | 132 | 207 | 198 | - | 147 | - | 267 | 183 | 166 | 138 | 74 | 32 |
| **zmash, level 5** | 2.857 | **414** | **335** | **255** | **196** | **286** | **267** | **199** | **204** | **145** | **355** | **256** | **187** | **154** | **89** | **35** |
| ferroflate, level 8 | 2.866 | 254 | 205 | 156 | 118 | 186 | 177 | - | 132 | - | 231 | 159 | 151 | 124 | 67 | 29 |
| **zmash, level 6** | 2.875 | **373** | **301** | **227** | **173** | **253** | **235** | **177** | **182** | **128** | **309** | **224** | **165** | **133** | **77** | **30** |
| **zmash, level 7** | 2.883 | **303** | **244** | **182** | **135** | **202** | **188** | **143** | **147** | **98** | **245** | **179** | **133** | **103** | **60** | **22** |
| ferroflate, level 9 | 2.889 | 207 | 167 | 120 | 91 | 146 | 142 | - | 105 | - | 191 | 133 | 113 | 89 | 50 | 19 |
| **zmash, level 8** | 2.889 | **244** | **197** | **146** | **108** | **163** | **152** | **115** | **120** | **77** | **197** | **143** | **108** | **82** | **48** | **17** |
| ferroflate, level 10 | 2.917 | 125 | 101 | 76 | 61 | 89 | 88 | - | 67 | - | 121 | 85 | 74 | 60 | 35 | 14 |
| lastpng-deflate, level 5 | 2.918 | 17 | 12 | 11 | 8.8 | 12 | 11 | - | 8.7 | - | 17 | 13 | 13 | 10 | 5.9 | 2.7 |
| libdeflate + PRs, level 10 | 2.928 | 31 | 26 | 20 | 17 | 20 | 20 | 15 | 15 | 9.2 | 32 | 23 | 23 | 20 | 10 | 4.9 |
| zflate, level 10 | 2.928 | 21 | 16 | 14 | 12 | 14 | 14 | - | 11 | - | 20 | 15 | 17 | 15 | 7.9 | 4.2 |
| zenflate, level 23 | 2.931 | 20 | 16 | 14 | 12 | 14 | 13 | - | 11 | - | 21 | 15 | 16 | 14 | 7.5 | 3.7 |
| **zmash, level 9** | 2.931 | **77** | **59** | **45** | **35** | **45** | **43** | **30** | **34** | **19** | **72** | **51** | **38** | **32** | **15** | **5.0** |
| libdeflate + PRs, level 11 | 2.934 | 23 | 19 | 15 | 13 | 16 | 15 | 12 | 12 | 6.6 | 24 | 17 | 17 | 15 | 7.7 | 3.5 |
| zflate, level 12 | 2.934 | 12 | 9.9 | 8.3 | 7.0 | 8.1 | 8.0 | - | 6.5 | - | 10 | 7.5 | 8.7 | 7.5 | 4.0 | 2.1 |
| libdeflate + PRs, level 12 | 2.934 | 19 | 16 | 12 | 10 | 12 | 12 | 9.3 | 9.4 | 5.0 | 19 | 13 | 13 | 11 | 6.0 | 2.8 |
| zenflate, level 26 | 2.934 | 17 | 13 | 11 | 9.5 | 11 | 11 | - | 8.8 | - | 17 | 12 | 13 | 11 | 6.0 | 3.0 |
| zlib-turbo, level 10 | 2.937 | 9.7 | 8.1 | 6.5 | 5.7 | 6.9 | 6.4 | - | 5.6 | - | 11 | 7.8 | 8.3 | 7.0 | 3.9 | 1.9 |
| zenflate, level 30 | 2.937 | 10 | 8.2 | 7.0 | 5.8 | 6.6 | 6.5 | - | 5.2 | - | 10 | 7.3 | 7.8 | 6.4 | 3.4 | 1.6 |
| zlib-turbo, level 11 | 2.939 | 7.8 | 6.5 | 5.2 | 4.5 | 5.5 | 5.1 | - | 4.4 | - | 9.0 | 6.2 | 6.6 | 5.6 | 3.1 | 1.5 |
| Zopfli, level 15 | 2.940 | 0.51 | 0.42 | 0.33 | 0.26 | 0.36 | 0.33 | 0.27 | 0.26 | 0.23 | 0.54 | 0.38 | 0.41 | 0.33 | 0.17 | 0.08 |
| zlib-turbo, level 12 | 2.940 | 5.5 | 4.6 | 3.6 | 3.1 | 3.9 | 3.6 | - | 2.9 | - | 6.3 | 4.2 | 4.5 | 3.8 | 2.1 | 1.0 |
| lastpng-deflate, level 6 | 2.941 | 8.5 | 6.5 | 5.5 | 4.6 | 5.8 | 5.4 | - | 4.4 | - | 8.6 | 6.1 | 6.6 | 5.3 | 3.0 | 1.4 |
| ECT, level 9 | 2.943 | 0.92 | 0.74 | 0.62 | 0.33 | 0.62 | 0.58 | 0.48 | 0.49 | 0.47 | 0.77 | 0.55 | 0.76 | 0.60 | 0.28 | 0.15 |
| **zmash, level 10** | 2.947 | **3.0** | **2.3** | **2.0** | **1.6** | **2.2** | **2.0** | **1.5** | **1.5** | **1.0** | **3.4** | **2.4** | **2.3** | **1.8** | **1.0** | **0.45** |
<!-- end -->

### One file at a time

The numbers above add up the times of 12 files, so the files that take longest count most, and those are the ones that hardly get smaller. Here, each of the 12 files is compared separately. The best settings of the other libraries are those that no other of their settings beats in both speed and size. Each of them is compared with the fastest level of zmash whose output is as small, or at most 0.1% larger. The first tables show the lowest number for each file, which is from the setting where zmash looks worst. Where only level 10 is as small, that number is tiny.

<!-- cpus.py files -->
| The worst case of each file | Ryzen 7 9800X3D | EPYC 9V45 | EPYC 9V74 | EPYC 7763 | Core i5-12400T | Xeon 6975P-C | Xeon 8573C | Xeon 8370C | Core i7-8700B |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `dickens` | **0.11×** | **0.10×** | **0.11×** | **0.11×** | **0.12×** | **0.12×** | **0.11×** | **0.11×** | **0.12×** |
| `mozilla` | **0.13×** | **0.12×** | **0.13×** | **0.13×** | **0.15×** | **0.14×** | **0.13×** | **0.13×** | **0.22×** |
| `mr` | **0.17×** | **0.15×** | **0.16×** | **0.16×** | **0.16×** | **0.16×** | **0.87×** | **0.14×** | **0.69×** |
| `nci` | **0.18×** | **0.17×** | **0.17×** | **0.19×** | **0.17×** | **0.16×** | **0.18×** | **0.16×** | **0.25×** |
| `ooffice` | **0.12×** | **0.11×** | **0.11×** | **0.11×** | **0.12×** | **0.12×** | **0.12×** | **0.11×** | **0.095×** |
| `osdb` | **0.089×** | **0.08×** | **0.086×** | **0.087×** | **0.098×** | **0.091×** | **0.088×** | **0.086×** | **0.081×** |
| `reymont` | **0.12×** | **0.11×** | **0.12×** | **0.11×** | **0.13×** | **0.12×** | **0.12×** | **0.12×** | **0.12×** |
| `samba` | **0.076×** | **0.071×** | **0.081×** | **0.082×** | **0.086×** | **0.081×** | **0.076×** | **0.077×** | **0.083×** |
| `sao` | **0.24×** | **0.28×** | **0.26×** | **0.24×** | **0.25×** | **0.25×** | **0.93×** | **0.23×** | 1.02× |
| `webster` | **0.12×** | **0.11×** | **0.11×** | **0.11×** | **0.13×** | **0.12×** | **0.12×** | **0.11×** | **0.14×** |
| `x-ray` | **0.18×** | **0.19×** | **0.17×** | **0.18×** | **0.19×** | **0.18×** | **0.73×** | **0.17×** | **0.72×** |
| `xml` | **0.17×** | **0.16×** | **0.18×** | **0.18×** | **0.17×** | **0.16×** | **0.19×** | **0.16×** | **0.16×** |

| The worst case of each file | Apple M4 | Apple M1 | Neoverse V3 | Neoverse N2 | Cortex-A76 | Cortex-A72 |
|---|---:|---:|---:|---:|---:|---:|
| `dickens` | **0.13×** | **0.12×** | **0.12×** | **0.10×** | **0.11×** | **0.12×** |
| `mozilla` | **0.14×** | **0.14×** | **0.14×** | **0.13×** | **0.14×** | **0.13×** |
| `mr` | **0.17×** | **0.16×** | **0.15×** | **0.13×** | **0.14×** | **0.14×** |
| `nci` | **0.20×** | **0.21×** | **0.17×** | **0.17×** | **0.16×** | **0.13×** |
| `ooffice` | **0.12×** | **0.11×** | **0.12×** | **0.11×** | **0.11×** | **0.11×** |
| `osdb` | **0.097×** | **0.091×** | **0.089×** | **0.083×** | **0.091×** | **0.088×** |
| `reymont` | **0.14×** | **0.13×** | **0.13×** | **0.11×** | **0.12×** | **0.12×** |
| `samba` | **0.087×** | **0.082×** | **0.081×** | **0.076×** | **0.081×** | **0.08×** |
| `sao` | **0.23×** | **0.22×** | **0.24×** | **0.26×** | **0.25×** | **0.23×** |
| `webster` | **0.14×** | **0.13×** | **0.13×** | **0.11×** | **0.12×** | **0.12×** |
| `x-ray` | **0.19×** | **0.18×** | **0.18×** | **0.17×** | **0.18×** | **0.18×** |
| `xml` | **0.20×** | **0.19×** | **0.16×** | **0.17×** | **0.14×** | **0.11×** |

<details><summary>All 209 settings that are faster somewhere, and zmash's level in brackets</summary>

| File | Faster setting | Ratio | Ryzen 7 9800X3D | EPYC 9V45 | EPYC 9V74 | EPYC 7763 | Core i5-12400T | Xeon 6975P-C | Xeon 8573C | Xeon 8370C | Core i7-8700B | Apple M4 | Apple M1 | Neoverse V3 | Neoverse N2 | Cortex-A76 | Cortex-A72 |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `dickens` | lastpng-deflate -6 | 2.75 | 0.41× (10) | 0.39× (10) | 0.39× (10) | 0.40× (10) | 0.41× (10) | 0.41× (10) |  | 0.37× (10) |  | 0.45× (10) | 0.43× (10) | 0.40× (10) | 0.38× (10) | 0.38× (10) | 0.35× (10) |
| `dickens` | zenflate -30 | 2.75 | 0.32× (10) | 0.30× (10) | 0.30× (10) | 0.29× (10) | 0.33× (10) | 0.32× (10) |  | 0.30× (10) |  | 0.35× (10) | 0.33× (10) | 0.31× (10) | 0.29× (10) | 0.31× (10) | 0.30× (10) |
| `dickens` | zenflate -26 | 2.75 | 0.20× (10) | 0.19× (10) | 0.19× (10) | 0.19× (10) | 0.21× (10) | 0.20× (10) |  | 0.18× (10) |  | 0.22× (10) | 0.21× (10) | 0.19× (10) | 0.17× (10) | 0.18× (10) | 0.17× (10) |
| `dickens` | zenflate -23 | 2.75 | 0.19× (10) | 0.18× (10) | 0.18× (10) | 0.17× (10) | 0.19× (10) | 0.19× (10) |  | 0.17× (10) |  | 0.21× (10) | 0.19× (10) | 0.18× (10) | 0.16× (10) | 0.17× (10) | 0.16× (10) |
| `dickens` | libdeflate + PRs -11 | 2.75 | 0.14× (10) | 0.13× (10) | 0.13× (10) | 0.13× (10) | 0.14× (10) | 0.14× (10) | 0.14× (10) | 0.13× (10) | 0.13× (10) | 0.15× (10) | 0.14× (10) | 0.15× (10) | 0.13× (10) | 0.13× (10) | 0.15× (10) |
| `dickens` | zflate -10 | 2.74 |  |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.13× (10) |
| `dickens` | libdeflate + PRs -10 | 2.74 | 0.11× (10) | 0.10× (10) | 0.11× (10) | 0.11× (10) | 0.12× (10) | 0.12× (10) | 0.11× (10) | 0.11× (10) | 0.12× (10) | 0.13× (10) | 0.12× (10) | 0.12× (10) | 0.10× (10) | 0.11× (10) | 0.12× (10) |
| `dickens` | ferroflate -10 | 2.72 | 0.94× (9) | 0.93× (9) | 0.86× (9) | 0.82× (9) | 0.72× (9) | 0.71× (9) |  | 0.72× (9) |  | 0.87× (9) | 0.90× (9) | 0.68× (9) | 0.72× (9) | 0.55× (9) | 0.45× (9) |
| `dickens` | ferroflate -9 | 2.71 | 0.55× (9) | 0.54× (9) | 0.55× (9) | 0.56× (9) | 0.44× (9) | 0.43× (9) |  | 0.46× (9) |  | 0.53× (9) | 0.56× (9) | 0.47× (9) | 0.52× (9) | 0.41× (9) | 0.35× (9) |
| `dickens` | libdeflate + PRs -1 | 2.29 |  |  |  |  |  |  |  |  |  |  |  |  |  |  | 1.00× (1) |
| `dickens` | lastpng-deflate -1 | 1.73 | 0.55× (1) | 0.55× (1) | 0.58× (1) | 0.54× (1) | 0.54× (1) | 0.53× (1) |  | 0.57× (1) |  | 0.42× (1) | 0.48× (1) | 0.33× (1) | 0.42× (1) | 0.45× (1) | 0.34× (1) |
| `mozilla` | lastpng-deflate -6 | 3.62 | 0.36× (10) | 0.35× (10) | 0.36× (10) | 0.36× (10) | 0.39× (10) | 0.38× (10) |  | 0.35× (10) |  | 0.43× (10) | 0.42× (10) | 0.38× (10) | 0.36× (10) | 0.37× (10) | 0.33× (10) |
| `mozilla` | zlib-turbo -11 | 3.62 |  | 0.34× (10) |  | 0.35× (10) | 0.38× (10) | 0.37× (10) |  | 0.32× (10) |  | 0.36× (10) | 0.38× (10) | 0.34× (10) | 0.31× (10) | 0.32× (10) | 0.30× (10) |
| `mozilla` | zlib-turbo -10 | 3.61 | 0.30× (10) | 0.26× (10) | 0.29× (10) | 0.28× (10) | 0.30× (10) | 0.29× (10) |  | 0.25× (10) |  | 0.29× (10) | 0.29× (10) | 0.27× (10) | 0.25× (10) | 0.25× (10) | 0.23× (10) |
| `mozilla` | zenflate -30 | 3.61 |  |  | 0.29× (10) |  |  |  |  |  |  |  |  |  |  |  |  |
| `mozilla` | zenflate -26 | 3.61 | 0.20× (10) | 0.20× (10) | 0.19× (10) | 0.20× (10) | 0.23× (10) | 0.21× (10) |  | 0.19× (10) |  | 0.23× (10) | 0.23× (10) | 0.20× (10) | 0.19× (10) | 0.20× (10) | 0.18× (10) |
| `mozilla` | libdeflate + PRs -12 | 3.60 | 0.16× (10) | 0.15× (10) | 0.16× (10) | 0.16× (10) | 0.18× (10) | 0.17× (10) | 0.16× (10) | 0.16× (10) | 0.28× (10) | 0.18× (10) | 0.18× (10) | 0.18× (10) | 0.17× (10) | 0.18× (10) |  |
| `mozilla` | libdeflate + PRs -11 | 3.60 | 0.13× (10) | 0.12× (10) | 0.13× (10) | 0.13× (10) | 0.15× (10) | 0.14× (10) | 0.13× (10) | 0.13× (10) | 0.22× (10) | 0.14× (10) | 0.14× (10) | 0.14× (10) | 0.13× (10) | 0.14× (10) | 0.13× (10) |
| `mozilla` | ferroflate -10 | 3.57 | 0.61× (9) | 0.59× (9) | 0.59× (9) | 0.60× (9) | 0.53× (9) | 0.50× (9) |  | 0.52× (9) |  | 0.59× (9) | 0.61× (9) | 0.53× (9) | 0.56× (9) | 0.43× (9) | 0.37× (9) |
| `mozilla` | ferroflate -9 | 3.52 | 0.36× (9) | 0.34× (9) | 0.36× (9) | 0.38× (9) | 0.31× (9) | 0.30× (9) |  | 0.32× (9) |  | 0.36× (9) | 0.37× (9) | 0.33× (9) | 0.34× (9) | 0.28× (9) | 0.25× (9) |
| `mozilla` | ferroflate -8 | 3.49 |  |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.97× (6) |
| `mozilla` | ferroflate -7 | 3.48 |  |  |  |  |  |  |  |  |  |  |  | 0.95× (6) | 0.93× (6) | 0.99× (6) | 0.90× (6) |
| `mozilla` | libdeflate + PRs -6 | 3.46 |  |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.86× (6) |
| `mozilla` | ferroflate -6 | 3.40 |  |  |  |  |  |  |  |  |  |  |  | 0.94× (5) | 0.97× (5) | 0.94× (5) | 0.94× (5) |
| `mozilla` | ferroflate -5 | 3.39 |  |  |  |  |  |  |  |  |  |  |  | 0.92× (5) | 0.95× (5) | 0.91× (5) | 0.92× (5) |
| `mozilla` | ferroflate -4 | 3.37 |  |  |  |  |  |  |  |  |  |  |  | 0.87× (5) | 0.90× (5) | 0.87× (5) | 0.88× (5) |
| `mozilla` | ferroflate -1 | 3.05 |  |  |  |  |  |  |  |  |  |  |  | 0.99× (2) | 1.00× (2) |  | 0.84× (2) |
| `mozilla` | libdeflate + PRs -1 | 3.04 |  |  |  |  |  |  |  |  | 0.89× (2) |  |  | 0.82× (2) | 0.81× (2) | 0.84× (2) | 0.72× (2) |
| `mozilla` | ISA-L -0 | 2.64 |  |  |  |  |  |  |  |  | 0.96× (1) |  |  |  |  |  |  |
| `mozilla` | libslz -1 | 2.39 |  |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.69× (1) |
| `mozilla` | lastpng-deflate -1 | 1.30 | 0.56× (1) | 0.57× (1) | 0.59× (1) | 0.55× (1) | 0.56× (1) | 0.56× (1) |  | 0.61× (1) |  | 0.41× (1) | 0.46× (1) | 0.35× (1) | 0.41× (1) | 0.44× (1) | 0.39× (1) |
| `mr` | lastpng-deflate -6 | 2.82 | 0.25× (10) | 0.22× (10) | 0.24× (10) | 0.24× (10) | 0.25× (10) | 0.24× (10) |  | 0.23× (10) |  | 0.26× (10) | 0.25× (10) | 0.23× (10) | 0.21× (10) | 0.21× (10) | 0.21× (10) |
| `mr` | zlib-turbo -11 | 2.81 | 0.22× (10) | 0.19× (10) | 0.21× (10) | 0.20× (10) | 0.21× (10) | 0.21× (10) |  | 0.20× (10) |  | 0.22× (10) | 0.22× (10) | 0.20× (10) | 0.18× (10) | 0.19× (10) | 0.18× (10) |
| `mr` | zlib-turbo -10 | 2.81 | 0.17× (10) | 0.15× (10) | 0.16× (10) | 0.16× (10) | 0.16× (10) | 0.16× (10) |  | 0.14× (10) |  | 0.17× (10) | 0.16× (10) | 0.15× (10) | 0.13× (10) | 0.14× (10) | 0.14× (10) |
| `mr` | ferroflate -10 | 2.79 | 0.44× (9) | 0.43× (9) | 0.43× (9) | 0.44× (9) | 0.41× (9) | 0.40× (9) |  | 0.42× (9) |  | 0.36× (9) | 0.39× (9) | 0.40× (9) | 0.44× (9) | 0.35× (9) | 0.32× (9) |
| `mr` | ferroflate -8 | 2.78 | 0.22× (9) | 0.22× (9) | 0.23× (9) | 0.24× (9) | 0.21× (9) | 0.21× (9) |  | 0.23× (9) |  | 0.20× (9) | 0.22× (9) | 0.21× (9) | 0.23× (9) | 0.19× (9) | 0.17× (9) |
| `mr` | ferroflate -7 | 2.78 | 0.21× (9) | 0.21× (9) | 0.22× (9) | 0.23× (9) | 0.20× (9) | 0.20× (9) |  | 0.22× (9) |  | 0.18× (9) | 0.20× (9) | 0.21× (9) | 0.22× (9) | 0.19× (9) | 0.16× (9) |
| `mr` | ferroflate -2 | 2.66 | 0.87× (4) | 0.87× (4) | 0.87× (4) | 0.80× (4) | 0.81× (4) | 0.82× (4) |  | 0.80× (4) |  | 0.76× (4) | 0.79× (4) | 0.49× (4) | 0.51× (4) | 0.54× (4) | 0.52× (4) |
| `mr` | ferroflate -1 | 2.61 |  |  |  |  |  |  |  |  |  |  |  | 0.96× (3) | 0.94× (3) | 0.97× (3) | 0.83× (3) |
| `mr` | libdeflate + PRs -1 | 2.55 |  |  |  |  |  |  |  |  | 1.00× (2) |  |  | 0.98× (2) | 0.96× (2) |  | 0.92× (2) |
| `mr` | ISA-L -0 | 2.18 |  |  |  |  |  |  |  |  | 0.96× (2) |  |  |  |  |  |  |
| `mr` | lastpng-deflate -1 | 2.13 | 0.43× (1) | 0.45× (1) | 0.44× (1) | 0.41× (1) | 0.43× (1) | 0.44× (1) |  | 0.45× (1) |  | 0.36× (1) | 0.41× (1) | 0.32× (1) | 0.37× (1) | 0.40× (1) | 0.33× (1) |
| `mr` | libslz -1 | 1.30 |  |  |  |  |  |  | 0.87× (1) |  | 0.69× (2) |  |  |  |  |  |  |
| `nci` | lastpng-deflate -6 | 11.66 | 0.38× (10) | 0.36× (10) | 0.39× (10) | 0.39× (10) | 0.43× (10) | 0.42× (10) |  | 0.38× (10) |  | 0.46× (10) | 0.44× (10) | 0.39× (10) | 0.36× (10) | 0.38× (10) | 0.32× (10) |
| `nci` | libdeflate + PRs -11 | 11.63 | 0.18× (10) | 0.17× (10) | 0.19× (10) | 0.19× (10) | 0.21× (10) | 0.19× (10) | 0.18× (10) | 0.19× (10) | 0.25× (10) | 0.21× (10) | 0.21× (10) | 0.20× (10) | 0.19× (10) | 0.22× (10) | 0.19× (10) |
| `nci` | zenflate -26 | 11.63 |  |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.19× (10) |
| `nci` | ferroflate -10 | 11.31 | 0.30× (9) | 0.29× (9) | 0.30× (9) | 0.31× (9) | 0.28× (9) | 0.26× (9) |  | 0.27× (9) |  | 0.32× (9) | 0.32× (9) | 0.31× (9) | 0.30× (9) | 0.26× (9) | 0.21× (9) |
| `nci` | ferroflate -8 | 11.08 | 0.18× (9) | 0.17× (9) | 0.17× (9) | 0.19× (9) | 0.17× (9) | 0.16× (9) |  | 0.16× (9) |  | 0.20× (9) | 0.21× (9) | 0.17× (9) | 0.17× (9) | 0.16× (9) | 0.13× (9) |
| `nci` | ferroflate -9 | 10.93 | 0.46× (8) | 0.47× (8) | 0.47× (8) | 0.49× (8) | 0.49× (8) | 0.48× (8) |  | 0.49× (8) |  | 0.48× (8) | 0.49× (8) | 0.43× (8) | 0.40× (8) | 0.42× (8) | 0.42× (8) |
| `nci` | ferroflate -7 | 10.70 | 0.62× (5) | 0.62× (5) | 0.65× (5) | 0.71× (5) | 0.66× (5) | 0.66× (5) |  | 0.67× (5) |  | 0.65× (6) | 0.66× (5) | 0.59× (5) | 0.57× (5) | 0.60× (5) | 0.63× (5) |
| `nci` | sirocco -9 | 10.39 |  |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.79× (4) |
| `nci` | libdeflate + PRs -6 | 10.32 |  |  |  |  |  |  | 0.93× (4) |  |  |  |  | 0.68× (4) | 0.72× (4) | 0.72× (4) | 0.70× (4) |
| `nci` | zlib-ng -6 | 10.12 |  |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.69× (4) |
| `nci` | ferroflate -6 | 10.11 | 0.60× (4) | 0.61× (4) | 0.65× (4) | 0.79× (4) | 0.71× (4) | 0.71× (4) |  | 0.67× (4) |  | 0.57× (4) | 0.55× (4) | 0.56× (4) | 0.56× (4) | 0.53× (4) | 0.59× (4) |
| `nci` | ferroflate -5 | 9.95 | 0.57× (4) | 0.56× (4) | 0.62× (4) | 0.76× (4) | 0.69× (4) | 0.68× (4) |  | 0.64× (4) |  | 0.55× (4) | 0.52× (4) | 0.54× (4) | 0.54× (4) | 0.50× (4) | 0.57× (4) |
| `nci` | sirocco -6 | 9.90 |  |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.56× (4) |
| `nci` | libdeflate + PRs -5 | 9.82 |  |  |  |  |  |  | 0.79× (4) |  | 0.95× (4) |  |  |  |  |  |  |
| `nci` | ferroflate -4 | 9.65 | 0.53× (4) | 0.53× (4) | 0.58× (4) | 0.73× (4) | 0.64× (4) | 0.63× (4) |  | 0.60× (4) |  | 0.51× (4) | 0.49× (4) | 0.51× (4) | 0.51× (4) | 0.47× (4) | 0.54× (4) |
| `nci` | sirocco -5 | 9.48 |  |  |  |  |  |  |  |  |  |  |  | 0.49× (4) |  |  | 0.49× (4) |
| `nci` | libdeflate + PRs -4 | 9.31 |  |  |  |  |  |  | 0.68× (4) |  | 0.84× (4) |  |  |  |  |  |  |
| `nci` | zflate -3 | 9.26 |  |  |  |  |  |  |  |  |  |  |  | 0.44× (4) | 0.47× (4) |  | 0.41× (4) |
| `nci` | sirocco -4 | 9.05 |  |  |  | 0.71× (4) |  |  |  |  |  |  |  |  |  |  |  |
| `nci` | libdeflate + PRs -3 | 8.95 |  |  |  | 0.70× (4) |  |  | 0.63× (4) |  | 0.82× (4) |  |  |  |  |  |  |
| `nci` | ferroflate -3 | 8.74 |  |  |  |  |  |  |  |  |  |  |  | 0.81× (1) | 0.87× (1) | 0.96× (1) | 0.87× (1) |
| `nci` | lastpng-deflate -2 | 8.70 |  |  |  |  |  |  |  |  |  |  |  | 0.75× (1) | 0.77× (1) | 0.82× (1) | 0.72× (1) |
| `nci` | ferroflate -2 | 8.58 | 0.96× (2) | 0.94× (2) | 0.89× (1) | 0.85× (1) | 0.95× (1) | 0.94× (2) |  | 0.85× (2) |  |  | 0.99× (1) | 0.67× (1) | 0.71× (1) | 0.76× (1) | 0.68× (1) |
| `nci` | ferroflate -1 | 8.16 | 0.92× (2) | 0.90× (2) | 0.81× (1) | 0.77× (1) | 0.91× (1) | 0.91× (2) |  | 0.80× (2) |  | 0.92× (1) | 0.87× (1) | 0.61× (1) | 0.61× (1) | 0.64× (1) | 0.56× (1) |
| `nci` | ISA-L -2 | 7.98 | 0.78× (2) | 0.77× (2) | 0.67× (1) | 0.66× (1) | 0.76× (1) | 0.73× (2) | 0.73× (2) | 0.66× (2) | 0.59× (2) |  |  |  |  |  |  |
| `nci` | libdeflate + PRs -1 | 7.93 | 0.74× (2) | 0.74× (2) | 0.63× (1) | 0.62× (1) | 0.71× (1) | 0.70× (2) | 0.71× (2) | 0.62× (2) | 0.55× (2) | 0.74× (1) | 0.70× (1) | 0.51× (1) | 0.49× (1) | 0.50× (1) | 0.46× (1) |
| `nci` | ISA-L -1 | 7.91 |  | 0.74× (2) |  |  |  |  | 0.68× (2) |  |  |  |  |  |  |  |  |
| `nci` | ISA-L -0 | 6.70 |  | 0.74× (2) |  |  |  |  |  |  |  |  |  |  |  |  |  |
| `nci` | lastpng-deflate -1 | 3.21 | 0.61× (2) | 0.62× (2) |  | 0.62× (1) | 0.61× (1) | 0.58× (2) |  |  |  | 0.47× (1) | 0.53× (1) | 0.41× (1) |  |  | 0.45× (1) |
| `ooffice` | zlib-turbo -11 | 1.95 | 0.34× (10) | 0.33× (10) | 0.33× (10) | 0.32× (10) | 0.35× (10) | 0.35× (10) |  | 0.33× (10) |  | 0.33× (10) | 0.33× (10) | 0.33× (10) | 0.31× (10) | 0.30× (10) | 0.28× (10) |
| `ooffice` | zlib-turbo -10 | 1.95 | 0.30× (10) | 0.30× (10) | 0.29× (10) | 0.28× (10) | 0.31× (10) | 0.31× (10) |  | 0.27× (10) |  | 0.29× (10) | 0.29× (10) | 0.28× (10) | 0.27× (10) | 0.26× (10) | 0.24× (10) |
| `ooffice` | zenflate -30 | 1.95 | 0.27× (10) | 0.27× (10) | 0.25× (10) | 0.25× (10) | 0.29× (10) | 0.27× (10) |  | 0.26× (10) |  | 0.28× (10) | 0.28× (10) | 0.27× (10) | 0.25× (10) | 0.26× (10) |  |
| `ooffice` | zenflate -26 | 1.95 | 0.16× (10) | 0.16× (10) | 0.15× (10) | 0.15× (10) | 0.17× (10) | 0.16× (10) |  | 0.15× (10) |  | 0.17× (10) | 0.16× (10) | 0.16× (10) | 0.14× (10) | 0.15× (10) | 0.13× (10) |
| `ooffice` | libdeflate + PRs -12 | 1.95 | 0.12× (10) | 0.11× (10) | 0.11× (10) | 0.11× (10) | 0.12× (10) | 0.12× (10) | 0.12× (10) | 0.11× (10) | 0.095× (10) | 0.12× (10) | 0.11× (10) | 0.12× (10) | 0.11× (10) | 0.11× (10) | 0.11× (10) |
| `ooffice` | libdeflate + PRs -10 | 1.95 |  |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.77× (9) |
| `ooffice` | ferroflate -10 | 1.94 | 0.86× (9) | 0.84× (9) | 0.82× (9) | 0.77× (9) | 0.67× (9) | 0.66× (9) |  | 0.68× (9) |  | 0.80× (9) | 0.83× (9) | 0.67× (9) | 0.70× (9) | 0.52× (9) | 0.45× (9) |
| `ooffice` | ISA-L -2 | 1.76 |  |  |  |  |  |  |  | 0.98× (3) | 0.77× (3) |  |  |  |  |  |  |
| `ooffice` | libdeflate + PRs -1 | 1.74 |  |  | 1.00× (3) | 0.91× (3) |  | 0.97× (3) |  | 0.91× (3) | 0.65× (3) |  |  | 0.80× (3) | 0.81× (3) | 0.84× (3) | 0.74× (3) |
| `ooffice` | ISA-L -1 | 1.73 |  |  | 0.98× (3) |  |  | 0.93× (3) | 0.95× (3) |  |  |  |  |  |  |  |  |
| `ooffice` | lastpng-deflate -1 | 1.22 | 0.54× (1) | 0.56× (1) | 0.57× (1) | 0.52× (1) | 0.56× (1) | 0.54× (1) |  | 0.57× (1) |  | 0.44× (1) | 0.50× (1) | 0.42× (1) | 0.47× (1) | 0.50× (1) | 0.41× (1) |
| `osdb` | lastpng-deflate -6 | 2.77 | 0.31× (10) | 0.33× (10) | 0.31× (10) | 0.33× (10) | 0.33× (10) | 0.32× (10) |  | 0.30× (10) |  | 0.35× (10) | 0.33× (10) | 0.30× (10) | 0.32× (10) | 0.33× (10) | 0.31× (10) |
| `osdb` | lastpng-deflate -5 | 2.77 | 0.20× (10) | 0.20× (10) | 0.20× (10) | 0.21× (10) | 0.21× (10) | 0.21× (10) |  | 0.19× (10) |  | 0.22× (10) | 0.21× (10) | 0.20× (10) | 0.22× (10) | 0.22× (10) | 0.21× (10) |
| `osdb` | zenflate -26 | 2.77 | 0.16× (10) | 0.15× (10) | 0.15× (10) | 0.15× (10) | 0.18× (10) | 0.17× (10) |  | 0.15× (10) |  | 0.18× (10) | 0.17× (10) | 0.15× (10) | 0.15× (10) | 0.16× (10) | 0.15× (10) |
| `osdb` | libdeflate + PRs -11 | 2.77 | 0.11× (10) | 0.10× (10) | 0.11× (10) | 0.11× (10) | 0.12× (10) | 0.12× (10) | 0.11× (10) | 0.11× (10) | 0.10× (10) | 0.12× (10) | 0.12× (10) | 0.11× (10) | 0.11× (10) | 0.12× (10) | 0.12× (10) |
| `osdb` | zflate -10 | 2.77 |  |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.11× (10) |
| `osdb` | libdeflate + PRs -10 | 2.77 | 0.089× (10) | 0.08× (10) | 0.086× (10) | 0.087× (10) | 0.098× (10) | 0.091× (10) | 0.088× (10) | 0.086× (10) | 0.081× (10) | 0.097× (10) | 0.091× (10) | 0.089× (10) | 0.083× (10) | 0.091× (10) | 0.088× (10) |
| `osdb` | ferroflate -10 | 2.76 | 0.67× (9) | 0.67× (9) | 0.64× (9) | 0.63× (9) | 0.52× (9) | 0.52× (9) |  | 0.53× (9) |  | 0.65× (9) | 0.67× (9) | 0.55× (9) | 0.59× (9) | 0.44× (9) | 0.39× (9) |
| `osdb` | zflate -9 | 2.74 |  |  |  |  |  |  |  |  |  |  |  |  | 0.93× (7) | 0.93× (7) | 0.68× (7) |
| `osdb` | libdeflate + PRs -9 | 2.74 |  |  |  |  |  |  |  |  |  |  |  | 0.81× (7) |  | 0.79× (7) | 0.62× (7) |
| `osdb` | libdeflate + PRs -8 | 2.74 |  |  |  |  |  |  |  |  |  |  |  |  | 0.77× (7) |  |  |
| `osdb` | sirocco -9 | 2.74 |  |  |  |  |  |  |  |  |  |  |  |  | 0.77× (7) | 0.79× (7) | 0.59× (7) |
| `osdb` | sirocco -8 | 2.74 |  |  |  |  |  |  |  |  |  |  |  |  | 0.75× (7) | 0.78× (7) | 0.58× (7) |
| `osdb` | sirocco -7 | 2.74 |  |  |  |  |  |  |  |  |  |  |  |  | 0.73× (7) | 0.75× (7) | 0.57× (7) |
| `osdb` | libdeflate + PRs -7 | 2.74 |  |  |  |  |  |  |  |  |  |  |  | 0.72× (7) | 0.69× (7) | 0.72× (7) |  |
| `osdb` | libdeflate + PRs -6 | 2.73 |  |  |  |  |  |  |  |  |  |  |  | 0.70× (7) |  | 0.71× (7) | 0.56× (7) |
| `osdb` | sirocco -6 | 2.73 |  |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.55× (7) |
| `osdb` | libdeflate + PRs -5 | 2.73 |  |  |  | 1.00× (7) |  |  |  |  |  |  | 0.97× (7) | 0.67× (7) | 0.65× (7) | 0.69× (7) | 0.54× (7) |
| `osdb` | zlib-ng -6 | 2.72 |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.87× (6) | 0.75× (6) |
| `osdb` | sirocco -5 | 2.72 |  |  |  |  |  |  |  |  |  |  |  | 0.82× (6) | 0.80× (6) | 0.83× (6) | 0.72× (6) |
| `osdb` | zflate -3 | 2.70 |  |  |  |  |  |  |  |  |  |  |  | 0.71× (6) | 0.67× (6) | 0.68× (6) | 0.58× (6) |
| `osdb` | ferroflate -6 | 2.67 |  |  |  |  |  |  |  |  |  |  |  | 0.91× (5) |  | 0.94× (5) |  |
| `osdb` | ferroflate -5 | 2.67 |  |  |  |  |  |  |  |  |  |  |  | 0.88× (5) | 0.93× (5) | 0.92× (5) |  |
| `osdb` | ferroflate -4 | 2.67 |  |  |  |  |  |  |  |  |  |  |  | 0.83× (5) | 0.87× (5) | 0.87× (5) |  |
| `osdb` | ferroflate -3 | 2.66 |  |  |  |  |  |  |  |  |  | 0.70× (4) | 0.70× (4) | 0.47× (5) | 0.49× (5) | 0.58× (5) | 0.57× (5) |
| `osdb` | lastpng-deflate -2 | 2.65 |  |  |  |  |  |  |  |  |  |  |  | 0.96× (3) |  |  | 0.92× (3) |
| `osdb` | ferroflate -2 | 2.65 |  |  |  | 0.98× (3) |  |  |  |  |  |  |  | 0.83× (3) | 0.91× (3) | 0.99× (3) | 0.88× (3) |
| `osdb` | ferroflate -1 | 2.62 |  |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.96× (2) |
| `osdb` | ISA-L -2 | 2.54 |  |  |  |  |  |  |  |  | 0.82× (2) |  |  |  |  |  |  |
| `osdb` | libdeflate + PRs -1 | 2.49 |  |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.99× (1) |
| `osdb` | libslz -1 | 1.97 |  |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.95× (1) |
| `osdb` | lastpng-deflate -1 | 1.21 | 0.65× (1) | 0.66× (1) | 0.70× (1) | 0.64× (1) | 0.68× (1) | 0.65× (1) |  | 0.70× (1) |  | 0.49× (1) | 0.58× (1) | 0.46× (1) | 0.54× (1) | 0.60× (1) | 0.46× (1) |
| `reymont` | lastpng-deflate -6 | 3.94 | 0.38× (10) | 0.38× (10) | 0.38× (10) | 0.37× (10) | 0.40× (10) | 0.40× (10) |  | 0.36× (10) |  | 0.45× (10) | 0.43× (10) | 0.37× (10) | 0.35× (10) | 0.37× (10) | 0.32× (10) |
| `reymont` | zlib-turbo -10 | 3.94 |  |  |  |  |  |  |  |  |  |  |  |  | 0.34× (10) | 0.34× (10) | 0.32× (10) |
| `reymont` | zenflate -30 | 3.94 | 0.33× (10) | 0.31× (10) | 0.31× (10) | 0.30× (10) | 0.38× (10) | 0.33× (10) |  | 0.31× (10) |  | 0.37× (10) | 0.36× (10) | 0.32× (10) | 0.30× (10) | 0.33× (10) | 0.30× (10) |
| `reymont` | zenflate -26 | 3.94 | 0.20× (10) | 0.19× (10) | 0.19× (10) | 0.18× (10) | 0.21× (10) | 0.21× (10) |  | 0.18× (10) |  | 0.23× (10) | 0.22× (10) | 0.19× (10) | 0.17× (10) | 0.18× (10) | 0.16× (10) |
| `reymont` | libdeflate + PRs -12 | 3.94 | 0.14× (10) | 0.12× (10) | 0.14× (10) | 0.13× (10) | 0.15× (10) | 0.14× (10) | 0.14× (10) | 0.14× (10) | 0.12× (10) | 0.16× (10) | 0.15× (10) | 0.15× (10) | 0.13× (10) | 0.14× (10) | 0.15× (10) |
| `reymont` | libdeflate + PRs -11 | 3.94 | 0.14× (10) |  | 0.13× (10) | 0.13× (10) | 0.15× (10) | 0.14× (10) | 0.14× (10) | 0.14× (10) |  | 0.16× (10) | 0.15× (10) | 0.15× (10) | 0.13× (10) | 0.14× (10) | 0.15× (10) |
| `reymont` | zenflate -23 | 3.94 |  |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.15× (10) |
| `reymont` | libdeflate + PRs -10 | 3.94 | 0.12× (10) | 0.11× (10) | 0.12× (10) | 0.11× (10) | 0.13× (10) | 0.12× (10) | 0.12× (10) | 0.12× (10) |  | 0.14× (10) | 0.13× (10) | 0.13× (10) | 0.11× (10) | 0.12× (10) | 0.12× (10) |
| `reymont` | ferroflate -10 | 3.87 | 0.89× (9) | 0.86× (9) | 0.84× (9) | 0.81× (9) | 0.73× (9) | 0.70× (9) |  | 0.71× (9) |  | 0.88× (9) | 0.89× (9) | 0.69× (9) | 0.70× (9) | 0.57× (9) | 0.44× (9) |
| `reymont` | ferroflate -6 | 3.46 |  |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.99× (4) |
| `reymont` | ferroflate -5 | 3.45 |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.98× (4) | 0.95× (4) |
| `reymont` | ferroflate -4 | 3.42 |  |  |  |  |  |  |  |  |  |  |  | 0.97× (4) | 0.96× (4) | 0.92× (4) | 0.88× (4) |
| `reymont` | lastpng-deflate -2 | 3.21 |  |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.99× (3) |
| `reymont` | libdeflate + PRs -1 | 2.83 |  |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.87× (1) |
| `reymont` | ISA-L -0 | 2.59 |  |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.83× (1) |
| `reymont` | lastpng-deflate -1 | 1.66 | 0.58× (1) | 0.59× (1) | 0.63× (1) | 0.58× (1) | 0.58× (1) | 0.57× (1) |  | 0.63× (1) |  | 0.43× (1) | 0.50× (1) | 0.35× (1) | 0.43× (1) | 0.47× (1) | 0.38× (1) |
| `samba` | zlib-turbo -12 | 8.44 | 0.40× (10) | 0.37× (10) | 0.39× (10) | 0.39× (10) | 0.42× (10) | 0.39× (10) |  | 0.34× (10) |  | 0.39× (10) | 0.42× (10) | 0.38× (10) | 0.34× (10) | 0.37× (10) | 0.39× (10) |
| `samba` | zlib-turbo -10 | 8.43 | 0.23× (10) | 0.21× (10) | 0.23× (10) | 0.23× (10) | 0.23× (10) | 0.23× (10) |  | 0.20× (10) |  | 0.24× (10) | 0.24× (10) | 0.22× (10) | 0.20× (10) | 0.21× (10) | 0.22× (10) |
| `samba` | lastpng-deflate -6 | 8.42 | 0.22× (10) |  |  |  | 0.23× (10) | 0.23× (10) |  |  |  |  |  |  |  |  | 0.21× (10) |
| `samba` | lastpng-deflate -5 | 8.38 | 0.13× (10) | 0.14× (10) | 0.14× (10) | 0.15× (10) | 0.14× (10) | 0.14× (10) |  | 0.13× (10) |  | 0.15× (10) | 0.14× (10) | 0.14× (10) | 0.13× (10) | 0.14× (10) | 0.13× (10) |
| `samba` | libdeflate + PRs -11 | 8.32 | 0.095× (10) | 0.089× (10) | 0.10× (10) | 0.10× (10) | 0.11× (10) | 0.10× (10) | 0.095× (10) | 0.096× (10) | 0.12× (10) | 0.11× (10) | 0.10× (10) | 0.10× (10) | 0.097× (10) | 0.10× (10) | 0.11× (10) |
| `samba` | libdeflate + PRs -12 | 8.32 |  |  |  |  |  |  |  |  | 0.12× (10) |  |  |  |  |  |  |
| `samba` | zflate -10 | 8.31 |  |  |  | 0.10× (10) |  |  |  |  |  |  |  |  |  |  | 0.10× (10) |
| `samba` | libdeflate + PRs -10 | 8.31 | 0.076× (10) | 0.071× (10) | 0.081× (10) | 0.082× (10) | 0.086× (10) | 0.081× (10) | 0.076× (10) | 0.077× (10) | 0.083× (10) | 0.087× (10) | 0.082× (10) | 0.081× (10) | 0.076× (10) | 0.081× (10) | 0.08× (10) |
| `samba` | ferroflate -10 | 8.27 | 0.50× (9) | 0.48× (9) | 0.48× (9) | 0.48× (9) | 0.42× (9) | 0.40× (9) |  | 0.42× (9) |  | 0.53× (9) | 0.53× (9) | 0.46× (9) | 0.48× (9) | 0.40× (9) | 0.34× (9) |
| `samba` | ferroflate -7 | 8.23 | 0.18× (9) | 0.17× (9) | 0.17× (9) | 0.18× (9) | 0.16× (9) | 0.15× (9) |  | 0.16× (9) |  | 0.21× (9) | 0.21× (9) | 0.17× (9) | 0.17× (9) | 0.15× (9) | 0.11× (9) |
| `samba` | ferroflate -6 | 7.44 | 0.95× (4) | 0.96× (4) |  |  |  |  |  |  |  | 0.92× (4) | 0.89× (4) | 0.75× (4) | 0.77× (4) | 0.72× (4) | 0.74× (4) |
| `samba` | sirocco -5 | 7.44 |  |  |  |  |  |  |  |  |  |  |  | 0.73× (4) |  |  |  |
| `samba` | ferroflate -5 | 7.44 | 0.91× (4) | 0.92× (4) | 0.98× (4) |  |  |  |  | 0.98× (4) |  | 0.89× (4) | 0.86× (4) | 0.73× (4) | 0.75× (4) | 0.70× (4) | 0.72× (4) |
| `samba` | ferroflate -4 | 7.40 | 0.85× (4) | 0.84× (4) | 0.91× (4) |  |  |  |  | 0.92× (4) |  | 0.83× (4) | 0.80× (4) | 0.68× (4) | 0.70× (4) | 0.65× (4) | 0.68× (4) |
| `samba` | ferroflate -2 | 6.13 |  |  |  |  |  |  |  |  |  |  |  | 0.90× (1) | 0.96× (1) | 0.99× (1) | 0.93× (1) |
| `samba` | ferroflate -1 | 5.87 |  |  |  |  |  |  |  |  |  |  |  | 0.84× (1) | 0.83× (1) | 0.85× (1) | 0.74× (1) |
| `samba` | libdeflate + PRs -1 | 5.69 |  | 0.97× (1) | 0.89× (1) | 0.86× (1) |  | 0.99× (1) | 0.98× (1) | 0.90× (1) | 0.86× (1) |  |  | 0.65× (1) | 0.63× (1) | 0.64× (1) | 0.57× (1) |
| `samba` | ISA-L -1 | 5.55 |  |  |  |  |  |  | 0.97× (1) | 0.89× (1) |  |  |  |  |  |  |  |
| `samba` | ISA-L -2 | 5.55 |  |  |  |  |  |  |  |  | 0.85× (1) |  |  |  |  |  |  |
| `samba` | ISA-L -0 | 4.50 |  |  |  |  |  |  |  | 0.86× (1) | 0.73× (1) |  |  |  |  |  |  |
| `samba` | lastpng-deflate -1 | 1.41 | 0.73× (1) | 0.73× (1) | 0.79× (1) | 0.74× (1) | 0.75× (1) | 0.74× (1) |  | 0.79× (1) |  | 0.52× (1) | 0.60× (1) | 0.42× (1) | 0.52× (1) | 0.56× (1) | 0.48× (1) |
| `sao` | lastpng-deflate -6 | 1.38 | 0.51× (10) | 0.55× (10) | 0.51× (10) | 0.54× (10) | 0.55× (10) | 0.53× (10) |  | 0.50× (10) |  | 0.58× (10) | 0.56× (10) | 0.53× (10) | 0.55× (10) | 0.54× (10) | 0.54× (10) |
| `sao` | zlib-turbo -10 | 1.38 | 0.24× (10) | 0.28× (10) | 0.26× (10) | 0.24× (10) | 0.25× (10) | 0.25× (10) |  | 0.23× (10) |  | 0.23× (10) | 0.22× (10) | 0.24× (10) | 0.26× (10) | 0.25× (10) | 0.23× (10) |
| `sao` | libdeflate + PRs -11 | 1.37 |  |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.84× (9) |
| `sao` | libdeflate + PRs -10 | 1.37 |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.85× (9) | 0.67× (9) |
| `sao` | ferroflate -10 | 1.37 | 1.00× (9) | 0.93× (9) | 0.92× (9) | 0.87× (9) | 0.74× (9) | 0.73× (9) |  | 0.75× (9) |  | 0.88× (9) | 0.91× (9) | 0.75× (9) | 0.78× (9) | 0.57× (9) | 0.53× (9) |
| `sao` | ISA-L -2 | 1.27 |  |  |  | 0.98× (3) |  | 0.96× (3) | 0.95× (3) | 0.93× (3) |  |  |  |  |  |  |  |
| `sao` | libdeflate + PRs -1 | 1.27 | 0.98× (3) | 0.97× (3) | 0.93× (3) | 0.87× (3) | 0.92× (3) | 0.91× (3) | 0.93× (3) | 0.86× (3) |  |  |  | 0.83× (3) | 0.87× (3) | 0.93× (3) | 0.82× (3) |
| `sao` | lastpng-deflate -1 | 1.05 | 0.46× (1) | 0.47× (1) | 0.50× (1) | 0.46× (1) | 0.49× (1) | 0.47× (1) |  | 0.52× (1) |  | 0.38× (1) | 0.42× (1) | 0.37× (1) | 0.43× (1) | 0.46× (1) | 0.38× (1) |
| `webster` | zenflate -30 | 3.51 | 0.32× (10) | 0.31× (10) | 0.30× (10) | 0.29× (10) | 0.35× (10) | 0.33× (10) |  | 0.30× (10) |  | 0.35× (10) | 0.35× (10) | 0.31× (10) | 0.30× (10) | 0.32× (10) | 0.30× (10) |
| `webster` | zenflate -26 | 3.51 | 0.20× (10) | 0.22× (10) | 0.19× (10) | 0.19× (10) | 0.22× (10) | 0.21× (10) |  | 0.19× (10) |  | 0.23× (10) | 0.22× (10) | 0.19× (10) | 0.18× (10) | 0.19× (10) | 0.17× (10) |
| `webster` | libdeflate + PRs -11 | 3.51 | 0.15× (10) | 0.13× (10) | 0.14× (10) | 0.14× (10) | 0.16× (10) | 0.15× (10) | 0.14× (10) | 0.14× (10) | 0.17× (10) | 0.17× (10) | 0.16× (10) | 0.16× (10) | 0.14× (10) | 0.15× (10) | 0.15× (10) |
| `webster` | zenflate -23 | 3.51 |  |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.15× (10) |
| `webster` | libdeflate + PRs -10 | 3.50 | 0.12× (10) | 0.11× (10) | 0.11× (10) | 0.11× (10) | 0.13× (10) | 0.12× (10) | 0.12× (10) | 0.11× (10) | 0.14× (10) | 0.14× (10) | 0.13× (10) | 0.13× (10) | 0.11× (10) | 0.12× (10) | 0.12× (10) |
| `webster` | ferroflate -10 | 3.47 | 0.66× (9) | 0.62× (9) | 0.62× (9) | 0.62× (9) | 0.54× (9) | 0.52× (9) |  | 0.54× (9) |  | 0.67× (9) | 0.67× (9) | 0.55× (9) | 0.56× (9) | 0.44× (9) | 0.38× (9) |
| `webster` | ferroflate -9 | 3.43 | 0.42× (9) | 0.40× (9) | 0.43× (9) | 0.44× (9) | 0.36× (9) | 0.35× (9) |  | 0.37× (9) |  | 0.45× (9) | 0.46× (9) | 0.39× (9) | 0.42× (9) | 0.33× (9) | 0.28× (9) |
| `webster` | ferroflate -8 | 3.40 |  |  |  |  |  |  |  |  |  |  |  | 0.95× (7) | 0.89× (7) | 0.95× (7) | 0.78× (7) |
| `webster` | ferroflate -7 | 3.36 |  |  |  |  |  |  |  |  |  |  |  |  | 0.98× (6) |  | 0.88× (6) |
| `webster` | ferroflate -6 | 3.26 |  |  |  |  |  |  |  |  |  |  |  |  |  | 1.00× (4) | 0.99× (4) |
| `webster` | ferroflate -5 | 3.25 |  |  |  |  |  |  |  |  |  |  |  | 0.99× (4) | 0.99× (4) | 0.97× (4) | 0.96× (4) |
| `webster` | ferroflate -4 | 3.22 |  |  |  |  |  |  |  |  |  |  |  | 0.94× (4) | 0.95× (4) | 0.92× (4) | 0.91× (4) |
| `webster` | libdeflate + PRs -1 | 2.80 |  |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.99× (1) |
| `webster` | lastpng-deflate -1 | 1.58 | 0.60× (1) | 0.62× (1) | 0.65× (1) | 0.60× (1) | 0.62× (1) | 0.61× (1) |  | 0.64× (1) |  | 0.47× (1) | 0.52× (1) | 0.38× (1) | 0.48× (1) | 0.51× (1) | 0.41× (1) |
| `x-ray` | zenflate -30 | 1.42 | 0.18× (10) | 0.19× (10) | 0.17× (10) | 0.18× (10) | 0.19× (10) | 0.18× (10) |  | 0.17× (10) |  | 0.19× (10) | 0.18× (10) | 0.18× (10) | 0.17× (10) | 0.18× (10) | 0.18× (10) |
| `x-ray` | zenflate -26 | 1.41 |  |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.76× (9) |
| `x-ray` | libdeflate + PRs -12 | 1.41 |  |  |  |  |  |  |  |  | 0.95× (9) |  |  |  |  |  |  |
| `x-ray` | libdeflate + PRs -11 | 1.41 |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.79× (9) | 0.64× (9) |
| `x-ray` | libdeflate + PRs -10 | 1.41 |  |  |  |  |  |  |  |  | 0.80× (9) |  |  | 0.79× (9) | 0.80× (9) | 0.60× (9) | 0.48× (9) |
| `x-ray` | ferroflate -10 | 1.41 | 0.62× (9) | 0.62× (9) | 0.60× (9) | 0.57× (9) | 0.47× (9) | 0.46× (9) |  | 0.49× (9) |  | 0.57× (9) | 0.59× (9) | 0.51× (9) | 0.55× (9) | 0.40× (9) | 0.39× (9) |
| `x-ray` | ferroflate -9 | 1.41 | 0.52× (9) | 0.51× (9) | 0.52× (9) | 0.51× (9) | 0.39× (9) | 0.39× (9) |  | 0.43× (9) |  | 0.49× (9) | 0.51× (9) | 0.45× (9) | 0.48× (9) | 0.36× (9) | 0.36× (9) |
| `x-ray` | ferroflate -8 | 1.41 | 0.37× (9) |  | 0.35× (9) | 0.35× (9) |  |  |  | 0.30× (9) |  | 0.35× (9) | 0.36× (9) | 0.29× (9) |  |  |  |
| `x-ray` | ferroflate -7 | 1.41 |  | 0.36× (9) |  |  | 0.26× (9) | 0.27× (9) |  |  |  |  |  |  | 0.30× (9) | 0.24× (9) | 0.19× (9) |
| `x-ray` | ISA-L -2 | 1.27 | 0.91× (3) | 0.91× (3) | 0.87× (3) | 0.83× (3) | 0.83× (3) | 0.73× (3) | 0.73× (3) | 0.79× (3) | 0.72× (3) |  |  |  |  |  |  |
| `x-ray` | lastpng-deflate -1 | 1.22 | 0.51× (1) | 0.52× (1) | 0.58× (1) | 0.53× (1) | 0.55× (1) | 0.54× (1) |  | 0.61× (1) |  | 0.44× (1) | 0.50× (1) | 0.46× (1) | 0.52× (1) | 0.54× (1) | 0.49× (1) |
| `xml` | zenflate -30 | 28.79 | 0.29× (10) | 0.29× (10) | 0.30× (10) | 0.28× (10) | 0.34× (10) | 0.33× (10) |  | 0.31× (10) |  | 0.35× (10) | 0.35× (10) | 0.29× (10) | 0.31× (10) | 0.34× (10) | 0.28× (10) |
| `xml` | lastpng-deflate -6 | 28.78 |  |  |  |  |  |  |  |  |  |  |  |  | 0.30× (10) | 0.31× (10) | 0.25× (10) |
| `xml` | libdeflate + PRs -12 | 28.74 | 0.18× (10) | 0.17× (10) | 0.18× (10) | 0.18× (10) | 0.20× (10) | 0.19× (10) | 0.19× (10) | 0.18× (10) | 0.21× (10) | 0.23× (10) | 0.22× (10) | 0.19× (10) | 0.19× (10) | 0.21× (10) | 0.16× (10) |
| `xml` | zlib-turbo -9 | 27.81 | 0.71× (9) | 0.65× (9) | 0.69× (9) | 0.62× (9) | 0.60× (9) | 0.63× (9) |  | 0.51× (9) |  | 0.51× (9) | 0.49× (9) | 0.43× (9) | 0.39× (9) | 0.35× (9) | 0.27× (9) |
| `xml` | zlib -9 | 27.81 |  |  |  |  |  |  | 0.68× (9) |  | 0.40× (9) |  |  |  |  |  |  |
| `xml` | zlib-ng -9 | 27.80 | 0.30× (9) | 0.27× (9) | 0.26× (9) | 0.25× (9) | 0.24× (9) | 0.24× (9) | 0.23× (9) | 0.21× (9) | 0.16× (9) | 0.27× (9) | 0.23× (9) | 0.19× (9) | 0.17× (9) | 0.16× (9) | 0.11× (9) |
| `xml` | libdeflate + PRs -9 | 27.76 | 0.29× (9) |  |  |  |  |  |  |  |  |  |  |  |  |  |  |
| `xml` | ferroflate -10 | 27.47 | 0.17× (9) | 0.16× (9) | 0.18× (9) | 0.20× (9) | 0.17× (9) | 0.16× (9) |  | 0.16× (9) |  | 0.20× (9) | 0.19× (9) |  |  |  |  |
| `xml` | libdeflate + PRs -8 | 27.43 |  |  |  |  |  |  | 0.19× (9) |  |  |  |  | 0.16× (9) | 0.17× (9) | 0.14× (9) |  |
| `xml` | ferroflate -8 | 26.17 | 0.99× (5) |  |  |  |  |  |  |  |  |  |  |  |  |  |  |
| `xml` | ferroflate -6 | 21.38 | 0.92× (2) | 0.93× (2) |  |  |  |  |  |  |  | 0.90× (2) | 0.86× (2) |  |  |  |  |
| `xml` | ferroflate -5 | 20.21 | 0.91× (2) | 0.93× (2) |  |  |  |  |  |  |  |  | 0.85× (2) |  |  |  |  |
| `xml` | ferroflate -4 | 18.15 | 0.89× (2) | 0.90× (2) |  |  |  |  |  |  |  | 0.85× (2) | 0.84× (2) |  |  |  |  |
| `xml` | zflate -3 | 16.52 |  |  |  |  | 0.97× (2) | 0.97× (2) |  |  |  |  |  | 0.94× (2) |  |  |  |
| `xml` | zlib-ng -3 | 16.32 | 0.71× (2) | 0.69× (2) | 0.69× (2) | 0.71× (2) | 0.67× (2) | 0.67× (2) | 0.69× (2) | 0.72× (2) | 0.69× (2) | 0.68× (2) | 0.68× (2) | 0.69× (2) | 0.73× (2) | 0.74× (2) | 0.74× (2) |
| `xml` | ferroflate -3 | 14.60 | 0.41× (2) | 0.42× (2) | 0.43× (2) | 0.41× (2) | 0.39× (2) | 0.39× (2) |  | 0.41× (2) |  | 0.43× (2) | 0.43× (2) | 0.42× (2) | 0.43× (2) | 0.47× (2) | 0.52× (2) |
| `xml` | zlib-ng -2 | 13.62 |  |  |  |  |  |  | 0.82× (1) |  | 0.79× (1) |  |  |  |  |  |  |
| `xml` | lastpng-deflate -2 | 13.56 |  |  |  |  |  |  |  |  |  |  |  |  |  | 0.56× (1) | 0.49× (2) |
| `xml` | ferroflate -2 | 11.99 | 0.62× (1) | 0.62× (1) | 0.62× (1) | 0.57× (1) | 0.64× (1) | 0.63× (1) |  | 0.59× (1) |  | 0.69× (1) |  | 0.45× (1) | 0.50× (1) | 0.54× (1) | 0.48× (2) |
| `xml` | zlib-ng -1 | 11.55 |  |  |  | 0.57× (1) |  |  | 0.66× (1) |  | 0.57× (1) |  |  |  | 0.49× (1) | 0.50× (1) | 0.43× (2) |
| `xml` | ISA-L -2 | 11.04 | 0.53× (1) | 0.53× (1) | 0.47× (1) | 0.47× (1) | 0.52× (1) | 0.50× (1) | 0.49× (1) | 0.46× (1) | 0.41× (1) |  |  |  |  |  |  |
| `xml` | ISA-L -1 | 10.93 | 0.53× (1) | 0.53× (1) | 0.46× (1) | 0.47× (1) | 0.51× (1) | 0.49× (1) | 0.48× (1) | 0.46× (1) |  |  |  |  |  |  |  |
| `xml` | libdeflate + PRs -1 | 10.84 |  |  |  |  |  |  |  |  |  | 0.61× (1) | 0.58× (1) | 0.39× (1) | 0.38× (1) | 0.40× (1) | 0.34× (2) |
| `xml` | ISA-L -0 | 9.83 | 0.52× (1) | 0.52× (1) |  |  |  |  |  | 0.45× (1) | 0.39× (1) |  |  |  |  |  |  |
| `xml` | lastpng-deflate -1 | 1.65 |  |  |  |  |  |  |  |  |  | 0.43× (1) | 0.50× (1) | 0.36× (1) |  |  |  |

</details>
<!-- end -->

## Smallest output

This table compares level 10 with the strongest settings of the other libraries, for 1 MB of each file. The smallest other output is the best one from libdeflate + PRs -12, 7-Zip -10, Zultra, Zopfli -15, zenflate -30, lastpng-deflate -6, zlib-turbo -12, ferroflate -10 and ECT -9, -10060 and -30250. ECT -30250 takes about 100 times as long as level 10.

<!-- cpus.py smallest -->
With 8 of 30 files, no other library's output is smaller. On average, the output is 0.06% larger than the best of all others for each file, and at most 0.56% larger (table.csv). In total over all files, level 10's output is larger than that of ECT -30250 (by 0.02%), and smaller than that of all other settings, by 0.08% (ECT -10060) to 1.49% (ferroflate -10).

| File | Ratio | zmash, level 10 | Smallest other output | Made by | Difference |
|---|---:|---:|---:|---:|---:|
| dickens | 2.752 | 381,029 | 380,643 | ECT -30250 | **+0.10%** |
| mozilla | 3.635 | 288,462 | 288,314 | ECT -30250 | **+0.05%** |
| mr | 2.814 | 372,664 | 371,816 | ECT -30250 | **+0.23%** |
| nci | 11.668 | 89,871 | 89,843 | ECT -30250 | **+0.03%** |
| ooffice | 1.952 | 537,188 | 536,692 | ECT -30250 | **+0.09%** |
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
| hex | 1.956 | 536,007 | 535,808 | zenflate -30 | **+0.04%** |
| html | 12.036 | 87,120 | 87,196 | ECT -30250 | -0.09% |
| jsonrec | 8.216 | 127,619 | 127,395 | ECT -30250 | **+0.18%** |
| log | 5.081 | 206,374 | 206,057 | ECT -10060 | **+0.15%** |
| manual | 8.440 | 124,233 | 123,901 | ECT -30250 | **+0.27%** |
| period1000 | 171.954 | 6,098 | 6,118 | Zopfli -15 | -0.33% |
| period256 | 241.552 | 4,341 | 4,351 | ECT -10060 | -0.23% |
| period7 | 675.194 | 1,553 | 1,553 | ECT -10060 | +0.00% |
| program | 4.048 | 259,023 | 258,716 | ECT -30250 | **+0.12%** |
| python | 4.553 | 230,314 | 229,764 | ECT -30250 | **+0.24%** |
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
| **zmash** | **2,760** | **2,207** | **1,605** | **1,208** | **2,061** | **1,919** | **1,498** | **1,429** | **1,312** | **3,341** | **2,211** | **1,647** | **1,478** | **734** | **334** |
| libdeflate + PRs | 2,353 | 1,911 | 1,510 | 1,218 | 1,637 | 1,498 | 1,192 | 1,264 | 1,319 | 2,310 | 1,569 | 1,439 | 1,416 | 841 | 340 |
| zlib-ng | 2,136 | 1,762 | 1,339 | 1,022 | 1,640 | 1,496 | 1,178 | 1,256 | 1,256 | 2,048 | 1,604 | 1,601 | 1,427 | 838 | 303 |
| ISA-L | 1,324 | 1,061 | 944 | 808 | 980 | 914 | 714 | 778 | 802 | 1,281 | 948 | 1,050 | 1,008 | 597 | 288 |
| zlib | 1,009 | 816 | 722 | 618 | 724 | 685 | 533 | 638 | 654 | 863 | 633 | 741 | 765 | 481 | 261 |
| sirocco | 2,565 | 2,060 | 1,627 | 1,280 | 1,894 | 1,764 | - | 1,398 | - | 2,348 | 1,585 | 1,778 | 1,453 | 763 | 298 |
| ferroflate | 2,368 | 1,899 | 1,476 | 1,185 | 1,638 | 1,535 | - | 1,222 | - | 2,060 | 1,503 | 1,628 | 1,418 | 790 | 326 |
| zflate | 2,033 | 1,639 | 1,338 | 1,052 | 1,492 | 1,377 | - | 1,114 | - | 1,338 | 987 | 1,066 | 1,031 | 650 | 302 |
| zenflate | 1,215 | 982 | 836 | 690 | 948 | 894 | - | 726 | - | 1,316 | 966 | 1,040 | 969 | 551 | 261 |
| zlib-turbo | 1,092 | 893 | 805 | 686 | 809 | 744 | - | 692 | - | 1,089 | 820 | 864 | 858 | 490 | 308 |
<!-- end -->

<details><summary>Small inputs, compressed by zlib -6 and libdeflate -12</summary>

<!-- cpus.py small decoding table -->
64 bytes:

| MB/s | Ryzen 7 9800X3D | EPYC 9V45 | EPYC 9V74 | EPYC 7763 | Core i5-12400T | Xeon 6975P-C | Xeon 8573C | Xeon 8370C | Core i7-8700B | Apple M4 | Apple M1 | Neoverse V3 | Neoverse N2 | Cortex-A76 | Cortex-A72 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| **zmash** | **645** | **535** | **454** | **367** | **490** | **464** | **349** | **361** | **271** | **729** | **485** | **537** | **464** | **274** | **144** |
| zlib-ng | 349 | 285 | 234 | 178 | 245 | 241 | 190 | 190 | 119 | 336 | 231 | 263 | 225 | 131 | 76 |
| libdeflate + PRs | 330 | 264 | 224 | 162 | 224 | 204 | 165 | 179 | 175 | 256 | 188 | 213 | 207 | 125 | 71 |
| zlib | 267 | 220 | 150 | 125 | 180 | 180 | 131 | 140 | 68 | 228 | 165 | 197 | 168 | 91 | 63 |
| sirocco | 470 | 386 | 308 | 262 | 330 | 317 | - | 248 | - | 478 | 324 | 343 | 308 | 189 | 102 |
| ferroflate | 427 | 346 | 291 | 238 | 315 | 294 | - | 240 | - | 441 | 310 | 322 | 284 | 173 | 96 |
| zenflate | 348 | 287 | 247 | 203 | 254 | 233 | - | 194 | - | 325 | 227 | 253 | 238 | 139 | 77 |
| ISA-L | 202 | 134 | 93 | 78 | 144 | 142 | 115 | 120 | 64 | 150 | 107 | 134 | 114 | 60 | 21 |
| zlib-turbo | 275 | 216 | 176 | 115 | 197 | 177 | - | 127 | - | 233 | 166 | 203 | 168 | 87 | 64 |
| zflate | 192 | 156 | 121 | 96 | 142 | 132 | - | 99 | - | 293 | 213 | 208 | 192 | 114 | 55 |

1 KB:

| MB/s | Ryzen 7 9800X3D | EPYC 9V45 | EPYC 9V74 | EPYC 7763 | Core i5-12400T | Xeon 6975P-C | Xeon 8573C | Xeon 8370C | Core i7-8700B | Apple M4 | Apple M1 | Neoverse V3 | Neoverse N2 | Cortex-A76 | Cortex-A72 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| **zmash** | **568** | **468** | **402** | **327** | **434** | **409** | **307** | **330** | **311** | **623** | **430** | **455** | **420** | **259** | **146** |
| libdeflate + PRs | 475 | 387 | 342 | 262 | 344 | 320 | 253 | 274 | 274 | 433 | 317 | 333 | 318 | 201 | 114 |
| zlib-ng | 431 | 347 | 304 | 248 | 312 | 300 | 233 | 248 | 237 | 455 | 320 | 354 | 321 | 188 | 109 |
| ISA-L | 341 | 262 | 242 | 194 | 256 | 243 | 187 | 201 | 176 | 366 | 259 | 302 | 272 | 152 | 78 |
| zlib | 284 | 235 | 196 | 161 | 198 | 190 | 148 | 164 | 139 | 268 | 188 | 218 | 206 | 117 | 68 |
| sirocco | 529 | 433 | 347 | 275 | 388 | 365 | - | 289 | - | 521 | 373 | 415 | 380 | 226 | 128 |
| ferroflate | 492 | 399 | 329 | 264 | 350 | 332 | - | 261 | - | 495 | 342 | 387 | 354 | 203 | 118 |
| zflate | 430 | 349 | 287 | 220 | 313 | 298 | - | 234 | - | 443 | 321 | 334 | 313 | 188 | 103 |
| zenflate | 373 | 305 | 269 | 221 | 283 | 257 | - | 214 | - | 366 | 258 | 304 | 288 | 170 | 99 |
| zlib-turbo | 292 | 239 | 207 | 164 | 212 | 194 | - | 166 | - | 294 | 204 | 233 | 216 | 122 | 73 |

4 KB:

| MB/s | Ryzen 7 9800X3D | EPYC 9V45 | EPYC 9V74 | EPYC 7763 | Core i5-12400T | Xeon 6975P-C | Xeon 8573C | Xeon 8370C | Core i7-8700B | Apple M4 | Apple M1 | Neoverse V3 | Neoverse N2 | Cortex-A76 | Cortex-A72 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| **zmash** | **967** | **792** | **614** | **493** | **702** | **666** | **505** | **515** | **457** | **1,170** | **738** | **669** | **626** | **386** | **214** |
| libdeflate + PRs | 917 | 738 | 601 | 471 | 619 | 575 | 454 | 498 | 479 | 878 | 601 | 633 | 581 | 342 | 169 |
| zlib-ng | 761 | 619 | 514 | 416 | 556 | 521 | 414 | 439 | 415 | 831 | 575 | 614 | 546 | 311 | 156 |
| ISA-L | 641 | 505 | 460 | 375 | 471 | 447 | 350 | 371 | 345 | 693 | 467 | 533 | 490 | 279 | 143 |
| zlib | 523 | 432 | 376 | 310 | 363 | 345 | 272 | 313 | 290 | 499 | 339 | 393 | 385 | 227 | 129 |
| ferroflate | 897 | 721 | 582 | 455 | 614 | 585 | - | 468 | - | 914 | 606 | 673 | 596 | 345 | 179 |
| zflate | 897 | 735 | 599 | 463 | 645 | 608 | - | 483 | - | 828 | 555 | 597 | 565 | 345 | 195 |
| sirocco | 842 | 679 | 558 | 459 | 611 | 583 | - | 456 | - | 879 | 591 | 660 | 602 | 359 | 195 |
| zenflate | 636 | 518 | 465 | 380 | 491 | 451 | - | 368 | - | 717 | 479 | 541 | 515 | 304 | 174 |
| zlib-turbo | 548 | 452 | 400 | 331 | 394 | 364 | - | 327 | - | 593 | 402 | 443 | 419 | 238 | 146 |
<!-- end -->

</details>

## Sequencing data

Speeding up DNA research is why this library exists. These tests use 4 MiB of each of three kinds of data: aligned reads from a BAM file, and FASTQ files from two Illumina sequencers, a HiSeq with 38 different quality values and a newer NovaSeq with only four. The first two come from NA12878 of the 1000 Genomes Project, and the third from HG002 of Genome in a Bottle, published by Google. Both genomes are public reference samples. [bench/dna.py](bench/dna.py) downloads the data, and [the last section](#how-to-renew-this-page) shows how to repeat the tests, in about two minutes.

BAM files, and some FASTQ files, such as those from bgzip, consist of blocks with up to 64 KB of data, each compressed on its own. Here, each block holds 65,280 bytes, the most that samtools and bgzip put into one. Other FASTQ files are compressed in one piece. All of them also have checksums, which aren't part of these tests.

Each cell shows the speed of zmash on one core, in MB of uncompressed data per second. The number in brackets is how many times as fast that is as the fastest other library. The others are ISA-L, zlib-ng, zlib, ferroflate, zflate, zlib-turbo, sirocco, zenflate, lastpng-deflate and "libdeflate + PRs", which is the newest source of libdeflate with [all open pull requests](docs/design.md#where-it-stands) that make it faster. For compression, a level of theirs only counts if its output is as small, or at most 0.1% larger. **Bold** is a loss of more than 3%.

Decompression of the output of zlib -6 and libdeflate -6, in blocks and in one piece:

<!-- cpus.py sequencing decoding table -->
| MB/s | Ryzen 7 9800X3D | Core i5-12400T | Apple M4 | Apple M1 | Cortex-A76 | Cortex-A72 |
|---|---:|---:|---:|---:|---:|---:|
| **BAM** |  |  |  |  |  |  |
| Blocks, zlib | 2,423&nbsp;(**0.92×**) | 1,706&nbsp;(**0.90×**) | 2,419&nbsp;(1.01×) | 1,664&nbsp;(**0.91×**) | 797&nbsp;(**0.80×**) | 378&nbsp;(**0.87×**) |
| Blocks, libdeflate | 2,259&nbsp;(**0.90×**) | 1,610&nbsp;(**0.91×**) | 2,258&nbsp;(1.02×) | 1,568&nbsp;(**0.91×**) | 781&nbsp;(**0.83×**) | 373&nbsp;(**0.90×**) |
| One piece, zlib | 2,738&nbsp;(**0.96×**) | 2,025&nbsp;(**0.97×**) | 2,719&nbsp;(1.02×) | 1,975&nbsp;(0.99×) | 813&nbsp;(**0.77×**) | 368&nbsp;(**0.84×**) |
| **HiSeq FASTQ** |  |  |  |  |  |  |
| Blocks, zlib | 3,087&nbsp;(**0.95×**) | 2,214&nbsp;(**0.92×**) | 2,887&nbsp;(**0.94×**) | 2,052&nbsp;(**0.91×**) | 1,079&nbsp;(**0.90×**) | 517&nbsp;(0.98×) |
| Blocks, libdeflate | 2,477&nbsp;(**0.90×**) | 1,777&nbsp;(**0.88×**) | 2,365&nbsp;(**0.92×**) | 1,687&nbsp;(**0.87×**) | 952&nbsp;(**0.96×**) | 463&nbsp;(1.00×) |
| One piece, zlib | 3,529&nbsp;(1.00×) | 2,636&nbsp;(0.98×) | 3,384&nbsp;(**0.90×**) | 2,461&nbsp;(**0.91×**) | 1,123&nbsp;(**0.84×**) | 481&nbsp;(**0.93×**) |
| **NovaSeq FASTQ** |  |  |  |  |  |  |
| Blocks, zlib | 3,190&nbsp;(**0.90×**) | 2,284&nbsp;(**0.86×**) | 3,108&nbsp;(**0.93×**) | 2,217&nbsp;(**0.88×**) | 1,139&nbsp;(**0.86×**) | 546&nbsp;(**0.94×**) |
| Blocks, libdeflate | 2,694&nbsp;(**0.88×**) | 1,935&nbsp;(**0.85×**) | 2,539&nbsp;(**0.89×**) | 1,830&nbsp;(**0.85×**) | 1,011&nbsp;(**0.87×**) | 487&nbsp;(**0.92×**) |
| One piece, zlib | 3,806&nbsp;(**0.96×**) | 2,822&nbsp;(**0.93×**) | 3,807&nbsp;(**0.90×**) | 2,713&nbsp;(**0.91×**) | 1,184&nbsp;(**0.82×**) | 505&nbsp;(**0.91×**) |
<!-- end -->

Compression of 32 such blocks from all over each file. The ratio is the size of the data divided by that of the output. Levels 1 to 3 use different code on ARM. Where that changes the ratio, the second number is for ARM:

<!-- cpus.py sequencing level table -->
| MB/s | Ratio | Ryzen 7 9800X3D | Core i5-12400T | Apple M4 | Apple M1 | Cortex-A76 | Cortex-A72 |
|---|---:|---:|---:|---:|---:|---:|---:|
| **BAM** |  |  |  |  |  |  |  |
| Level 1 | 3.54 | 1,244&nbsp;(1.09×) | 893&nbsp;(1.04×) | 1,268&nbsp;(1.49×) | 901&nbsp;(1.40×) | 366&nbsp;(1.13×) | 141&nbsp;(0.98×) |
| Level 2 | 3.61&nbsp;/&nbsp;3.62 | 1,140&nbsp;(1.64×) | 821&nbsp;(1.63×) | 1,169&nbsp;(1.56×) | 825&nbsp;(1.50×) | 332&nbsp;(1.35×) | 126&nbsp;(1.08×) |
| Level 3 | 3.73&nbsp;/&nbsp;3.72 | 816&nbsp;(2.11×) | 574&nbsp;(2.27×) | 835&nbsp;(2.17×) | 602&nbsp;(2.18×) | 234&nbsp;(1.71×) | 92&nbsp;(1.47×) |
| Level 4 | 3.84 | 415&nbsp;(1.32×) | 289&nbsp;(1.29×) | 377&nbsp;(1.30×) | 269&nbsp;(1.31×) | 101&nbsp;(1.19×) | 42&nbsp;(1.11×) |
| Level 6 | 3.87 | 334&nbsp;(1.18×) | 226&nbsp;(1.12×) | 288&nbsp;(1.11×) | 210&nbsp;(1.15×) | 75&nbsp;(0.97×) | 30&nbsp;(**0.88×**) |
| Level 8 | 3.90 | 223&nbsp;(1.27×) | 151&nbsp;(1.23×) | 183&nbsp;(1.10×) | 134&nbsp;(1.15×) | 47&nbsp;(1.00×) | 19&nbsp;(**0.95×**) |
| Level 9 | 3.96 | 58&nbsp;(5.21×) | 42&nbsp;(6.03×) | 47&nbsp;(4.12×) | 35&nbsp;(4.73×) | 15&nbsp;(4.80×) | 5.2&nbsp;(3.40×) |
| **HiSeq FASTQ** |  |  |  |  |  |  |  |
| Level 1 | 4.18&nbsp;/&nbsp;4.24 | 1,207&nbsp;(1.35×) | 864&nbsp;(1.35×) | 1,174&nbsp;(1.59×) | 832&nbsp;(1.48×) | 317&nbsp;(1.05×) | 123&nbsp;(**0.88×**) |
| Level 2 | 4.32&nbsp;/&nbsp;4.37 | 1,023&nbsp;(1.64×) | 711&nbsp;(1.58×) | 986&nbsp;(1.64×) | 701&nbsp;(1.55×) | 263&nbsp;(1.20×) | 103&nbsp;(**0.92×**) |
| Level 3 | 4.55&nbsp;/&nbsp;4.57 | 737&nbsp;(1.89×) | 500&nbsp;(1.94×) | 725&nbsp;(1.84×) | 526&nbsp;(1.86×) | 194&nbsp;(1.48×) | 78&nbsp;(1.37×) |
| Level 4 | 4.93 | 422&nbsp;(3.86×) | 301&nbsp;(3.89×) | 379&nbsp;(3.58×) | 269&nbsp;(3.60×) | 102&nbsp;(3.00×) | 42&nbsp;(2.82×) |
| Level 6 | 4.99 | 342&nbsp;(3.13×) | 239&nbsp;(3.09×) | 298&nbsp;(2.82×) | 216&nbsp;(2.90×) | 77&nbsp;(2.28×) | 31&nbsp;(2.08×) |
| Level 8 | 5.03 | 218&nbsp;(1.99×) | 153&nbsp;(1.98×) | 184&nbsp;(1.74×) | 135&nbsp;(1.80×) | 48&nbsp;(1.40×) | 18&nbsp;(1.24×) |
| Level 9 | 5.19 | 55&nbsp;(4.27×) | 40&nbsp;(4.74×) | 49&nbsp;(3.65×) | 36&nbsp;(3.93×) | 15&nbsp;(3.63×) | 5.1&nbsp;(2.64×) |
| **NovaSeq FASTQ** |  |  |  |  |  |  |  |
| Level 1 | 4.38&nbsp;/&nbsp;4.33 | 1,277&nbsp;(1.07×) | 901&nbsp;(1.03×) | 1,263&nbsp;(1.29×) | 895&nbsp;(1.25×) | 326&nbsp;(**0.82×**) | 125&nbsp;(**0.66×**) |
| Level 2 | 4.53&nbsp;/&nbsp;4.47 | 1,092&nbsp;(1.31×) | 756&nbsp;(1.32×) | 1,024&nbsp;(1.05×) | 726&nbsp;(1.01×) | 264&nbsp;(**0.67×**) | 103&nbsp;(**0.55×**) |
| Level 3 | 4.77&nbsp;/&nbsp;4.68 | 765&nbsp;(1.26×) | 530&nbsp;(1.26×) | 763&nbsp;(1.03×) | 551&nbsp;(1.00×) | 197&nbsp;(**0.66×**) | 78&nbsp;(**0.55×**) |
| Level 4 | 5.19 | 463&nbsp;(2.04×) | 330&nbsp;(2.05×) | 412&nbsp;(2.00×) | 295&nbsp;(2.00×) | 109&nbsp;(1.67×) | 44&nbsp;(1.45×) |
| Level 6 | 5.21 | 356&nbsp;(1.57×) | 249&nbsp;(1.54×) | 314&nbsp;(1.52×) | 228&nbsp;(1.55×) | 80&nbsp;(1.22×) | 32&nbsp;(1.05×) |
| Level 8 | 5.24 | 207&nbsp;(2.64×) | 147&nbsp;(2.63×) | 182&nbsp;(2.36×) | 132&nbsp;(2.42×) | 47&nbsp;(1.78×) | 19&nbsp;(1.57×) |
| Level 9 | 5.48 | 52&nbsp;(4.87×) | 38&nbsp;(5.56×) | 45&nbsp;(4.19×) | 33&nbsp;(4.58×) | 14&nbsp;(4.43×) | 5.0&nbsp;(3.27×) |
<!-- end -->

As with other data, a win at a level doesn't mean that nothing is faster. On the Cortex-A76 and A72, libdeflate + PRs -1 is faster than level 1 with all three kinds of data, but with BAM and HiSeq, its output is 0.3% and 2.4% larger, so it doesn't count. With BAM on x86-64, it's only 0.1% larger and does count, which is why level 1 has a much smaller lead there. [The list above](#what-to-improve-next) shows the worst such case for each kind of data.

That list also covers levels 5 and 7, which aren't in the table: level 5 makes the same output as level 6 here, and level 7's is about half a percent smaller or larger. Level 10 is missing because ECT, Zopfli and 7-Zip, the ones to compare it with, aren't in this test. Of zlib-ng, zlib, zlib-turbo, zflate, zenflate and lastpng-deflate, the test only includes three to five levels, which [cpus.sh](bench/cpus.sh) lists.

## Memory

These tables show how much memory a compressor or decompressor has in use while it works, not counting the input and the room for the output. Memory in use is what it has written to, in whole pages of 4 KB, and the stack. Each number is the largest of the 12 files, or of so many bytes from the middle of each, on x86-64 with Linux. For zmash, the number in brackets is the least that any setting of another library needs, among those whose output is as small, or at most 0.1% larger. **Bold** means that zmash needs more. libdeflate, zflate, ECT and Zopfli don't work in pieces, and zenflate only decompresses in pieces.

<!-- cpus.py memory -->
<picture><source media="(prefers-color-scheme: dark)" srcset="docs/memory-dark.svg"><img alt="Memory in use of every level and of decompression, for zmash and other libraries" src="docs/memory.svg"></picture>

| Compression, KB in use | 1 KB | 4 KB | 64 KB | 1 MB | 1 MB in pieces of 64 KB | 100 messages of 100 bytes |
|---|---:|---:|---:|---:|---:|---:|
| **zmash -0** | 11 (23) | 11 (31) | 11 (31) | 11 (31) | **147** (67) | **27** (7) |
| **zmash -1** | **191** (41) | **219** (57) | **435** (148) | **515** (148) | **631** (271) | **343** (119) |
| **zmash -2** | **191** (41) | **219** (114) | **435** (271) | **515** (271) | **627** (271) | **239** (119) |
| **zmash -3** | 151 (645) | **219** (115) | **435** (271) | **535** (271) | **647** (271) | **259** (119) |
| **zmash -4** | 151 (645) | 155 (251) | 547 (735) | 575 (855) | 747 (2,612) | **159** (119) |
| **zmash -5** | 151 (645) | 315 (575) | 623 (735) | 691 (2,571) | 827 (3,008) | **159** (119) |
| **zmash -6** | 151 (645) | 315 (575) | 667 (1,059) | 703 (2,571) | 887 (3,008) | **159** (119) |
| **zmash -7** | 151 (645) | 331 (575) | 803 (1,059) | 839 (2,571) | 1,023 (3,008) | **159** (119) |
| **zmash -8** | 151 (645) | 343 (575) | 859 (1,059) | 895 (2,571) | 1,079 (3,008) | **159** (119) |
| **zmash -9** | 275 (645) | 491 (575) | **3,083** (1,995) | 4,411 (7,467) | 4,507 (10,542) | **331** (119) |
| **zmash -10** | 631 (-) | 859 (1,293) | 6,759 (-) | 47,699 (-) | 10,375 (10,542) | 615 (-) |
| libslz -1 | 66 | 66 | 66 | 66 | 67 | 7 |
| ISA-L -0 | 23 | 31 | 31 | 31 | 91 | 43 |
| ISA-L -1 | 45 | 57 | 173 | 301 | 365 | 61 |
| ISA-L -2 | 45 | 61 | 217 | 349 | 413 | 109 |
| ISA-L -3 | 49 | 77 | 233 | 365 | 429 | 113 |
| lastpng-deflate -1 | 33 | 41 | 118 | 118 | 118 | - |
| lastpng-deflate -2 | 94 | 102 | 234 | 906 | 1,270 | - |
| lastpng-deflate -3 | 558 | 570 | 952 | 1,194 | 1,254 | - |
| lastpng-deflate -6 | 1,645 | 1,802 | 5,022 | 9,362 | 10,542 | - |
| zenflate -1 to -9 | 148 | 148 | 148 | 148 | - | - |
| zenflate -15 | 220 | 260 | 668 | 860 | - | - |
| zenflate -22 | 472 | 480 | 640 | 860 | - | - |
| zenflate -30 | 716 | 780 | 2,232 | 7,592 | - | - |
| libdeflate + PRs -1 | 67 | 67 | 183 | 183 | - | - |
| libdeflate + PRs -2 | 215 | 227 | 363 | 651 | - | - |
| libdeflate + PRs -3 | 215 | 227 | 363 | 619 | - | - |
| libdeflate + PRs -4 | 215 | 227 | 363 | 635 | - | - |
| libdeflate + PRs -5 to -9 | 223 | 251 | 551 | 855 | - | - |
| libdeflate + PRs -10 | 479 | 575 | 1,995 | 7,443 | - | - |
| libdeflate + PRs -11 | 479 | 575 | 2,091 | 8,227 | - | - |
| libdeflate + PRs -12 | 479 | 575 | 2,111 | 7,467 | - | - |
| zlib-turbo -1 to -9 | 95 | 115 | 271 | 271 | 271 | 119 |
| zlib-turbo -12 | 5,619 | 5,683 | 7,691 | 14,931 | 14,931 | 5,659 |
| zlib -1 to -9 | 99 | 115 | 275 | 275 | 275 | 123 |
| miniz_oxide -1 to -9 | 324 | 324 | 324 | 324 | 324 | 324 |
| zlib-ng -1 to -6 | 219 | 235 | 331 | 331 | 331 | 227 |
| zlib-ng -9 | 219 | 231 | 331 | 331 | 331 | 227 |
| zlib-rs -1 | 319 | 323 | 379 | 379 | 379 | 319 |
| zlib-rs -6 to -9 | 320 | 324 | 344 | 352 | 352 | 320 |
| sirocco -1 to -9 | 291 | 291 | 291 | 291 | 547 | 547 |
| zflate -1 | 1,218 | 1,218 | 1,218 | 1,218 | - | - |
| zflate -6 to -9 | 1,154 | 1,154 | 1,154 | 1,414 | - | - |
| zflate -12 | 630 | 710 | 2,138 | 7,490 | - | - |
| ferroflate -1 | 41 | 127 | 376 | 1,784 | 2,161 | 245 |
| ferroflate -4 | 41 | 114 | 815 | 2,119 | 2,543 | 245 |
| ferroflate -7 | 41 | 255 | 735 | 2,172 | 2,612 | 245 |
| ferroflate -9 | 41 | 255 | 735 | 2,571 | 3,008 | 245 |
| ferroflate -10 | 41 | 311 | 1,059 | 2,648 | 3,044 | 245 |
| ECT -9 | 645 | 1,293 | 2,497 | 26,453 | - | - |
| Zopfli -15 | 1,256 | 1,552 | 6,636 | 67,032 | - | - |

| Decompression, KB in use | 1 KB | 4 KB | 64 KB | 1 MB | 1 MB in pieces of 64 KB |
|---|---:|---:|---:|---:|---:|
| **zmash** | **31** (7) | **147** (7) | **283** (7) | **115** (7) | **347** (47) |
| libslz | 7 | 7 | 7 | 7 | - |
| libdeflate + PRs | 47 | 47 | 47 | 47 | - |
| zlib-turbo | 15 | 15 | 15 | 15 | 47 |
| zlib | 19 | 19 | 19 | 19 | 51 |
| zlib-rs | 55 | 55 | 55 | 55 | 55 |
| zlib-ng | 27 | 59 | 59 | 59 | 87 |
| ISA-L | 38 | 38 | 38 | 38 | 98 |
| miniz_oxide | 19 | 19 | 19 | 19 | 107 |
| zflate | 125 | 125 | 125 | 125 | - |
| ferroflate | 27 | 63 | 63 | 63 | 167 |
| zenflate | 23 | 23 | 43 | 43 | 243 |
| sirocco | 19 | 37 | 37 | 37 | 293 |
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
bench/cpus.sh files >files.tsv       # on any machine, 24 minutes on an Apple M1: the smallest output of each file
bench/cpus.py add files files.tsv
bench/cpus.sh memory >memory.tsv      # with Linux on x86-64, about a minute
bench/cpus.py add memory memory.tsv
bench/sizes.py ~/bench-data/libraries/src out >sizes.tsv   # with Linux on x86-64 and on 64-bit ARM, about ten minutes
bench/cpus.py add sizes x86-64 sizes.tsv
bench/cpus.py                        # writes this page, the tables in docs/design.md and docs/targets.md, and the pictures
```
