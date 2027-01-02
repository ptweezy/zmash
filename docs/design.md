# zmash: design

zmash is a DEFLATE, zlib and gzip library. The goal is to beat every existing library by a clear margin, in both directions, at every level and size. [The README](../README.md) has all goals, and shows how to use it. This page explains how the library works, and how it compares with the best other libraries in first measurements.

## Where it stands

The charts show how many times as fast zmash is as the best other library, on each CPU. "Best other library" is the fastest one whose output is at least as small. Where nothing else is as small, the charts say "smallest".

<!-- cpus.py cpus -->
**x86-64**

<picture><source media="(prefers-color-scheme: dark)" srcset="cpus-x86-dark.svg"><img alt="How many times as fast zmash is as the best other library, for each task and CPU, x86-64" src="cpus-x86.svg"></picture>

**64-bit ARM**

<picture><source media="(prefers-color-scheme: dark)" srcset="cpus-arm-dark.svg"><img alt="How many times as fast zmash is as the best other library, for each task and CPU, 64-bit ARM" src="cpus-arm.svg"></picture>
<!-- end -->

[The results](../RESULTS.md) have the same numbers as a table, and a list of [what to improve next](../RESULTS.md#what-to-improve-next). "libdeflate + PRs" is the newest source of libdeflate with all open pull requests that make it faster: [#478](https://github.com/ebiggers/libdeflate/pull/478), [#486](https://github.com/ebiggers/libdeflate/pull/486), [#501](https://github.com/ebiggers/libdeflate/pull/501), [#504](https://github.com/ebiggers/libdeflate/pull/504), [#505](https://github.com/ebiggers/libdeflate/pull/505), [#509](https://github.com/ebiggers/libdeflate/pull/509) and [#511](https://github.com/ebiggers/libdeflate/pull/511), and on Macs also [#488](https://github.com/ebiggers/libdeflate/pull/488), because #511 alone is faster elsewhere. No release has any of these yet.

The library to beat is always the best one there is, including zmash itself. So the goals are twice the speed of the fastest library whose output is as small, half of the memory of the most frugal one, and output smaller than the smallest of all for every single file. [The list](../RESULTS.md#what-to-improve-next) has the goal for the speed of each test.

### Speed and size of every level

Higher is faster, and further to the right is smaller output. The scale for the speed is logarithmic.

<!-- cpus.py levels -->
<picture><source media="(prefers-color-scheme: dark)" srcset="levels-dark.svg"><img alt="Speed and ratio of every level of zmash and other libraries, with a chart for each CPU" src="levels.svg"></picture>
<!-- end -->

<!-- cpus.py level table -->
| MB/s | Ratio | Ryzen 7 9800X3D | EPYC 9V74 | Core i5-12400T | Xeon 6975P-C | Apple M4 | Neoverse N2 | Cortex-A76 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| lastpng-deflate, level 1 | 1.481 | 2,282 | 1,246 | 1,624 | 1,531 | 2,950 | 1,262 | 660 |
| libslz, level 1 | 1.892 | 921 | 593 | 707 | 636 | 908 | 642 | 363 |
| ISA-L, level 0 | 2.153 | 890 | 564 | 644 | 600 | 590 | 418 | 230 |
| zlib-ng, level 1 | 2.429 | 405 | 267 | 286 | 269 | 387 | 294 | 174 |
| ISA-L, level 1 | 2.450 | 887 | 570 | 662 | 651 | 372 | 244 | 131 |
| sirocco, level 1 | 2.478 | 441 | 289 | 308 | 296 | 463 | 293 | 161 |
| libdeflate + PRs, level 1 | 2.490 | 909 | 577 | 686 | 645 | 828 | 550 | 296 |
| **zmash, level 1** | 2.509 | **1,272** | **751** | **929** | **850** | **1,280** | **579** | **327** |
| lastpng-deflate, level 2 | 2.511 | 531 | 336 | 380 | 350 | 597 | 351 | 186 |
| ferroflate, level 1 | 2.514 | 692 | 437 | 495 | 458 | 659 | 454 | 247 |
| zlib-turbo, level 1 | 2.515 | 231 | 154 | 175 | 161 | 249 | 173 | 98 |
| ISA-L, level 3 | 2.537 | 541 | 306 | 323 | 461 | 234 | 146 | 79 |
| zenflate, level 9 | 2.551 | 309 | 205 | 218 | 209 | 347 | 232 | 129 |
| zflate, level 1 | 2.585 | 293 | 210 | 215 | 210 | 316 | 228 | 122 |
| **zmash, level 2** | 2.611 | **1,108** | **653** | **806** | **743** | **1,098** | **511** | **288** |
| libdeflate + PRs, level 2 | 2.677 | 264 | 173 | 186 | 182 | 253 | 169 | 97 |
| **zmash, level 3** | 2.743 | **799** | **461** | **572** | **527** | **791** | **361** | **204** |
| sirocco, level 6 | 2.745 | 162 | 111 | 123 | 116 | 190 | 119 | 66 |
| ferroflate, level 4 | 2.755 | 364 | 224 | 230 | 218 | 359 | 189 | 112 |
| sirocco, level 9 | 2.770 | 119 | 80 | 90 | 84 | 140 | 89 | 51 |
| zlib, level 6 | 2.780 | 44 | 28 | 33 | 31 | 50 | 34 | 20 |
| zlib-turbo, level 6 | 2.780 | 53 | 32 | 42 | 38 | 67 | 41 | 24 |
| libdeflate + PRs, level 5 | 2.782 | 206 | 136 | 144 | 139 | 197 | 133 | 75 |
| libdeflate + PRs, level 6 | 2.813 | 182 | 120 | 128 | 124 | 174 | 118 | 69 |
| zflate, level 6 | 2.813 | 136 | 87 | 104 | 96 | 152 | 99 | 57 |
| zenflate, level 15 | 2.821 | 143 | 91 | 99 | 94 | 134 | 82 | 45 |
| libdeflate + PRs, level 7 | 2.827 | 149 | 97 | 106 | 101 | 141 | 100 | 59 |
| libdeflate + PRs, level 9 | 2.844 | 88 | 57 | 65 | 60 | 85 | 61 | 38 |
| **zmash, level 4** | 2.844 | **482** | **297** | **335** | **313** | **419** | **185** | **107** |
| ferroflate, level 7 | 2.853 | 287 | 174 | 207 | 198 | 267 | 138 | 74 |
| **zmash, level 5** | 2.857 | **414** | **255** | **286** | **267** | **355** | **154** | **89** |
| **zmash, level 6** | 2.875 | **373** | **227** | **253** | **235** | **309** | **133** | **77** |
| **zmash, level 7** | 2.883 | **303** | **182** | **202** | **188** | **245** | **103** | **60** |
| ferroflate, level 9 | 2.889 | 207 | 120 | 146 | 142 | 191 | 89 | 50 |
| **zmash, level 8** | 2.889 | **244** | **146** | **163** | **152** | **197** | **82** | **48** |
| ferroflate, level 10 | 2.917 | 125 | 76 | 89 | 88 | 121 | 60 | 35 |
| libdeflate + PRs, level 10 | 2.928 | 31 | 20 | 20 | 20 | 32 | 20 | 10 |
| **zmash, level 9** | 2.931 | **77** | **45** | **45** | **43** | **72** | **32** | **15** |
| zflate, level 12 | 2.934 | 12 | 8.3 | 8.1 | 8.0 | 10 | 7.5 | 4.0 |
| libdeflate + PRs, level 12 | 2.934 | 19 | 12 | 12 | 12 | 19 | 11 | 6.0 |
| zenflate, level 30 | 2.937 | 10 | 7.0 | 6.6 | 6.5 | 10 | 6.4 | 3.4 |
| Zopfli, level 15 | 2.940 | 0.51 | 0.33 | 0.36 | 0.33 | 0.54 | 0.33 | 0.17 |
| zlib-turbo, level 12 | 2.940 | 5.5 | 3.6 | 3.9 | 3.6 | 6.3 | 3.8 | 2.1 |
| lastpng-deflate, level 6 | 2.941 | 8.5 | 5.5 | 5.8 | 5.4 | 8.6 | 5.3 | 3.0 |
| ECT, level 9 | 2.943 | 0.92 | 0.62 | 0.62 | 0.58 | 0.77 | 0.60 | 0.28 |
| **zmash, level 10** | 2.947 | **3.0** | **2.0** | **2.2** | **2.0** | **3.4** | **1.8** | **1.0** |
<!-- end -->

The ratios are those on the first CPU that has the level. On ARM, those of ISA-L and of levels 1 to 3 of zmash differ by up to 1.5%, because they have different code there. ECT reaches 2.946 with its strongest settings (-30250), at 0.03 MB/s. The results have [the smallest output for each file](../RESULTS.md#smallest-output).

### Decoding zlib -6 streams of the same files

<!-- cpus.py decoding table -->
| MB/s | Ryzen 7 9800X3D | EPYC 9V74 | Core i5-12400T | Xeon 6975P-C | Apple M4 | Neoverse N2 | Cortex-A76 |
|---|---:|---:|---:|---:|---:|---:|---:|
| **zmash** | **2,760** | **1,605** | **2,061** | **1,919** | **3,341** | **1,478** | **734** |
| sirocco | 2,565 | 1,627 | 1,894 | 1,764 | 2,348 | 1,453 | 763 |
| libdeflate + PRs | 2,353 | 1,510 | 1,637 | 1,498 | 2,310 | 1,416 | 841 |
| ferroflate | 2,368 | 1,476 | 1,638 | 1,535 | 2,060 | 1,418 | 790 |
| zlib-ng | 2,136 | 1,339 | 1,640 | 1,496 | 2,048 | 1,427 | 838 |
| zflate | 2,033 | 1,338 | 1,492 | 1,377 | 1,338 | 1,031 | 650 |
| ISA-L | 1,324 | 944 | 980 | 914 | 1,281 | 1,008 | 597 |
| zenflate | 1,215 | 836 | 948 | 894 | 1,316 | 969 | 551 |
| zlib-turbo | 1,092 | 805 | 809 | 744 | 1,089 | 858 | 490 |
| zlib | 1,009 | 722 | 724 | 685 | 863 | 765 | 481 |
<!-- end -->

## How the numbers are made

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

The servers and the i7-8700B are GitHub's machines. Others may use them at the same time, so their numbers can vary by a few percent. The rest are machines of our own, where no other measurement, build or test runs at the same time.

The memory that a process gets from the system can change its speed, on a Cortex-A72 by up to 15%. So four processes do each test, one after the other, and 16 for decompression on the Cortex-A72. The result is their median.

**Other libraries** are built from the newest source of each, released or not. For libdeflate, ISA-L and zlib-ng, that includes open pull requests that make them faster. [bench/setup.sh](../bench/setup.sh) lists all versions. They are compiled for the CPU at hand (`-march=native`, or `-mcpu=native` on ARM), with clang, or with gcc where clang can't build them, and on a Cortex-A72: libdeflate, ISA-L, zlib-ng, zlib-rs, zlib, Cloudflare zlib, Chromium zlib, miniz_oxide, zlib-turbo, zflate, ferroflate, sirocco, zenflate, lastpng-deflate, libslz, Intel QPL (software path), 7-Zip, Zopfli and ECT. lastpng-deflate only makes zlib streams: for raw data, the benchmark takes off their header and checksum, but the time for the checksum counts. The levels of zenflate are its efforts, which go up to 200. Those above 30 take no part, because the output of version 0.6.1 can be wrong there. zlib-turbo works without its threads. zflate is a libdeflate in Rust whose output differs by a few bytes, so the charts leave it out. A first comparison that picks the fastest ones also has miniz, zultra, klauspost/compress, Wuffs, zune-inflate, fdeflate, dougallj's zlib, AOCL-Compression, Apple's zlib and libcompression, crc32fast, simd-adler32 and crc-fast.

**Data** are the Silesia files, 18 other kinds (JSON, CSV, logs, HTML, DNA, base64, Python code, a program, periods and so on), and pieces of 64 bytes to 64 KB. "Whole files" on this page means 1 MiB from the middle of each of the 12 Silesia files. Speeds are total bytes divided by total time, so slow files count most.

All libraries in a table take turns in the same process, and another decoder checks every output. With small inputs, it matters how many different ones there are: if only two libraries take turns with the same 96 messages of 4 KB, the CPU memorizes which way their branches go. Then zmash is 1.49 times as fast as libdeflate + PRs at level 1 on the Ryzen 7 9800X3D, and 0.91 times in decompression. With 3072 different messages, it is 1.88 and 0.99 times as fast, close to the numbers in the tables.

What this page calls expected is calculated from measured parts, and can be wrong.

## Where the time goes in other libraries

Profiles are from Alder Lake, where hardware counters are available, on four of the files (`dickens`, `mozilla`, `samba`, `x-ray`).

| | Main cost | Instructions per cycle | Cycles between mispredictions |
|---|---|---|---|
| libdeflate + PRs, decoding | 95% main loop, 3% building tables | 3.1 | 203 |
| ISA-L, decoding | 96% main loop and copies, 4% headers | 2.7 | 77 |
| libdeflate + PRs, level 1 | 83% finding matches, 15% writing | 2.8 | 102 |
| ISA-L, level 1 | at least 63% finding matches, 19% writing | 2.8 | 116 |
| libdeflate + PRs, level 6 | 87% searching, 9% writing | 2.9 | 67 |
| libdeflate + PRs, level 9 | 93% searching, 6% writing | 3.0 | 88 |
| libdeflate + PRs, level 10 | 66% binary trees, 29% choosing the best path | 3.4 | 101 |
| libdeflate + PRs, level 12 | 49% binary trees, 46% choosing the best path | 3.4 | 98 |

Small inputs are different. With 1 KB, libdeflate + PRs spends at least 21% of its decoding time on building tables, and 38% of level 1 on Huffman codes and the block header.

These CPUs can run 6 or more instructions per cycle. These libraries reach 2 to 3.4, for three reasons:

1. **One thing at a time.** A Huffman decoder must finish one symbol to know where the next one starts. That takes 17 to 20 cycles per symbol, whatever else the CPU could do meanwhile.
2. **Unpredictable branches.** One misprediction every 60 to 100 cycles costs roughly a fifth of the time.
3. **Work per byte.** Without waiting and mispredictions, only the number of instructions counts. Running several searches side by side keeps a CPU busy, but gains nothing if it takes twice as many instructions.

So everything in zmash that takes much time works on many positions at once, with few branches that depend on the data, and with as few instructions per byte as possible.

CRC-32 has a different limit: the carry-less multiplier. Every fast library reaches the same 82 to 84 GB/s on Zen 5, exactly 16 bytes per cycle.

## How it works

### 1. Decoding: lanes in each block

Lanes start at guessed bit positions in one block. A DEFLATE decoder that starts in the wrong place falls into step with the right one after 8 to 15 symbols on average (99% within 66, or 117 on `samba`). Each lane only finds symbols and records them. The lanes are then joined where they meet, and the records are replayed to write the output.

On Macs, libdeflate + PRs also works with lanes: 6 of them, in short rounds. zmash gives every lane one long stretch of the block, so that less work is done twice where lanes meet, and more lanes pay off. There are ten on x86-64 CPUs with AVX2 and on Apple's systems, and five on other systems with 64-bit ARM CPUs. There, the state of more than six wouldn't fit into the registers, and only Apple's cores are wide enough to make up for that. ARM's cores before Neoverse V1 and Cortex-X2, such as the Cortex-A72 and A76, decode without lanes: they take at most four instructions per cycle, so one symbol after the other is faster there. They are told from others by missing SHA-3 instructions. WebAssembly has no lanes either, because they would only pay off in some of its engines.

**Block ends.** The code for the end comes up once in a block, so if it has n bits, there are about 2ⁿ symbols. That, and how many the previous block had, tells the lanes how far to go. The first one that reaches the end stops those behind it.

**The loop.** One step takes up to three literals, or a literal and a match, and has no branch. A lane that reaches something the tables can't resolve stays there until the batch of steps is over. That is mostly the offset code of a rare distance, about once in 400 steps. On average over 25 files, 87% of the steps are useful. In 7%, a lane waits for the end of the batch, in 3% it has nothing to do, and 3% are wasted: where two lanes meet, and past the end of a block. So lanes that go on into the next block could save at most 2% of the time, and aren't worth their code.

| | Zen 5 | Alder Lake | M4 | M1 |
|---|---:|---:|---:|---:|
| Cycles per step, of all lanes together | 4.0 | 4.4 | 3.3 | 3.4 |
| Cycles for writing 1 KB of output | 690 | 760 | 440 | 520 |

These are averages over the files of 1 MB in a set of 20 whose blocks go through the lanes, with everything around the loop. `examples/profile.rs` shows the time of each stage for any file.

**Writing the output.** A lane doesn't know where its output goes. So for each step, it only leaves a record: what the tables say, and the bits of the offset. When it is clear which records are part of the block, SIMD instructions find out for 8 or 16 of them at once where their output goes and where their matches come from, so that no record has to wait for the one before. Then each one does the same, needed or not: it writes four bytes for its literals, and copies 16, 32 or 64 bytes for its match. How many is chosen for a whole group of records, and on 64-bit ARM for the whole block if its codes say that longer matches are frequent, because the CPU couldn't guess it. What a group does follows from a long chain of calculations. Apple's cores look so far ahead that they write the output of the previous group in the meantime. On all other systems with 64-bit ARM CPUs, these writes are placed between the instructions of that chain, and the replay takes 16% less time on Neoverse N2 and 5% less on V3. Some entries of the tables leave out the extra bits of a length, because their index has no room for them. The lane goes on all the same, and the replay adds these bits. Only the loop of the lanes on x86-64 is in assembly. Everything else in the decoder is safe code, on top of small wrappers for SIMD loads and stores.

**One symbol after the other.** A second loop handles small blocks, the end of an input, invalid data, and blocks where most of the work is copying long matches. An entry of its tables has one or two symbols, and a single test decides between the short path (write two bytes, look up the next entry) and the path for matches. CPUs with 32-bit registers have a loop of their own for this, which works with 32 bits of the input at a time, because shifts of 64-bit numbers take them several instructions. In static blocks, up to seven literals are found and written at once, with a few operations on one 64-bit number.

**Which tables a block gets** depends on how long it probably is, because larger ones take longer to build. Its codes give an idea of that, as above, and so does the previous block, because many compressors end each block after the same number of symbols. If the header says that this is the last block, it probably ends with the input.

**Messages that can't get any smaller** are often a single stored block. If the header of such a stream says exactly how long the input is, the bytes behind it are copied, without any tables, buffers or states.

### 2. Small inputs

Small inputs have a match finder of their own at levels 1 to 8, on all CPUs and without AVX-512: up to 128 bytes at level 1, 512 at level 2, 1 KB at level 3, 4 KB at level 4, and 2 KB above that. (Without SIMD, it is 512 bytes, 2 KB, 2 KB, and then always 4 KB.) There, everything that has to be done once per input costs as much as the data itself, and branches are hardly ever predicted. So nothing is cleared that isn't used, and the finder works in stages, with a dynamic program over all matches. Blocks with only a few literals and matches are written with static codes right from the list of matches, without counting symbols first. From level 3 on, such blocks have at most 64 literals and matches, and the last 64 bytes matter, too: the fewer different values they have, the more a block saves with codes of its own, and the shorter its header gets. A set of 64 bits counts these values, with four neighbors as one, in a fraction of the time it would take to make the codes and see. With this rule, one message of 64 bytes in twelve gets codes of its own, and that saves two thirds of what trying them on all messages would save.

**Level 1 up to 4 KB** is for speed alone. For a block of 1 KB, making codes takes about twice as long as everything else. So such an input mostly becomes one block with the static codes. The matches come from the passes of the next section, which look up every position up to 384 bytes, and one of two above that: static codes don't make literals any cheaper, so each match counts more. If the input begins with capital letters, like a sequence of DNA, every position is looked up at any of these sizes. The matches are written at once, without counting symbols. The size of such a block isn't known before it is written, so if stored bytes would have taken less, the encoder goes back and stores them. Random data is mostly stored at once, which takes half of the time: where there are hardly any matches, a look at how many bytes would get 9 bits is enough. The output is smaller than that of libslz and of level 0 of ISA-L at each size, and at 1 KB about 20% larger than that of level 2, in less than half of the time. Data with few different bytes and no matches, such as numbers in hexadecimal digits, only gets smaller from level 2 on.

**Codes** have to be made for every other block, and that is most of the work in a small one. Symbols next to each other that occur about as often form a run and get the same length. So there are fewer lengths to find, and fewer to write into the header. Each run starts with the length that fits its share of the block, rounded so that there is always enough space, and what is left of the space goes to the runs that gain the most from a shorter codeword. Eight lists, one for each fraction of a bit, do that without sorting, and hardly any branch depends on the data. Then the table for writing gets its entries, eight at a time, only for symbols that are in use.

<!-- cpus.py small table -->
| Ratio: MB/s on Ryzen 7 9800X3D, Core i5-12400T, Apple M4 | 64 bytes | 256 bytes | 1 KB | 4 KB |
|---|---|---|---|---|
| **zmash, level 1** | 1.18: 360, 264, 402 | 1.37: 564, 433, 610 | 1.53: 1,096, 844, 1,199 | 1.71: 1,203, 880, 1,390 |
| **zmash, level 3** | 1.18: 271, 189, 293 | 1.55: 205, 141, 223 | 1.94: 314, 222, 339 | 2.19: 581, 417, 632 |
| **zmash, level 8** | 1.18: 272, 186, 290 | 1.55: 213, 142, 225 | 1.94: 307, 223, 335 | 2.22: 207, 148, 212 |
| **zmash, level 9** | 1.18: 18, 13, 20 | 1.55: 42, 29, 46 | 1.95: 64, 43, 65 | 2.24: 82, 54, 80 |
| **zmash, level 10** | 1.19: 0.77, 0.55, 0.80 | 1.57: 0.84, 0.61, 0.91 | 1.97: 1.7, 1.2, 1.8 | 2.26: 2.8, 2.0, 3.0 |
| libslz, level 1 | 1.12: 171, 65, 74 | 1.31: 449, 213, 249 | 1.46: 762, 488, 551 | 1.52: 975, 724, 870 |
| libdeflate + PRs, level 1 | 1.18: 168, 118, 150 | 1.50: 207, 155, 197 | 1.84: 394, 298, 376 | 2.07: 614, 462, 563 |
| libdeflate + PRs, level 6 | 1.17: 82, 56, 80 | 1.52: 132, 88, 139 | 1.90: 169, 105, 184 | 2.20: 185, 125, 181 |
| libdeflate + PRs, level 12 | 1.18: 19, 14, 16 | 1.53: 32, 22, 30 | 1.92: 35, 23, 36 | 2.24: 27, 17, 28 |
| sirocco, level 6 | 1.15: 44, 29, 42 | 1.51: 78, 55, 86 | 1.87: 135, 95, 158 | 2.16: 177, 125, 215 |
| zenflate, level 26 | 1.18: 0.87, 0.58, 0.80 | 1.54: 1.9, 1.3, 1.8 | 1.95: 4.1, 2.7, 4.0 | 2.25: 9.3, 6.3, 9.2 |
| lastpng-deflate, level 6 | 1.18: 0.56, 0.32, 0.46 | 1.55: 1.5, 0.87, 1.2 | 1.95: 3.1, 1.9, 2.5 | 2.25: 6.0, 4.0, 5.2 |
| zlib-turbo, level 12 | 1.06: 1.6, 1.1, 1.4 | 1.33: 5.6, 3.6, 4.8 | 1.89: 8.3, 5.2, 7.8 | 2.23: 9.3, 6.2, 9.9 |
| ferroflate, level 10 | 1.18: 70, 48, 67 | 1.52: 117, 82, 130 | 1.90: 188, 125, 224 | 2.22: 121, 87, 121 |
| Zopfli, level 15 | 1.19: 0.05, 0.03, 0.04 | 1.55: 0.04, 0.03, 0.04 | 1.96: 0.03, 0.02, 0.03 | 2.26: 0.12, 0.08, 0.12 |
| ECT, level 9 | 1.18: 9.4, 4.2, 6.3 | 1.56: 0.22, 0.15, 0.20 | 1.97: 0.35, 0.23, 0.33 | 2.26: 0.67, 0.43, 0.59 |
<!-- end -->

### 3. Fast levels: a pipeline of SIMD passes

Other compressors handle one position at a time: look up, compare, decide, write. What comes next depends on what they have just found, so the CPU guesses wrong about once per match, and that takes longer than the work itself. zmash runs each of those steps over a whole batch of 16 KB before the next one starts, and hardly any branch depends on the data:

1. **Look up** one position out of 3, one out of 2, or all of them, which makes three levels above 4 KB. Out of 2 or 3 positions, it is the one whose next 4 bytes form the largest number. In equal text, that is mostly the same place, so matches are still found. At level 1, every eighth batch looks up one out of 2: that makes the output 0.4% smaller in 1 to 2% more time, because the batches behind it find more in the table, too. An entry of the hash table has the position and 10 bits of what is there, so wrong candidates drop out without looking at the input. Of hits in a row with the same offset, only the first one counts.
2. **Compare** 7 bytes in front of each hit, and 24 from there on.
3. **Choose** with a small dynamic program over the hits. It keeps the best three ways up to each one. Costs fit in 8 bits, so it works on 32 parts of the list at once. A match costs as much as 2.8 to 3.6 literals, depending on its offset. If there are only a few different bytes, as in DNA or in columns of digits, literals have short codes, and a match costs as much as up to 6.4 of them. A small sample says how many different ones there are: 8 bytes at each of up to 14 places, for each batch of 1000 bytes or more. The sampling ends as soon as there are enough of them, so in a message of 1 KB, it takes 1 to 3% of the time.
4. **Follow** the chosen matches to their real ends, and hand them to the block encoder.

With AVX2, after a batch with long matches, only one position out of 3 is looked up in the next one, at every level. That makes the search faster there, and hardly changes the output. Batches of less than 8 KB, such as short messages, neither get this nor decide about it.

Tables of numbers need look-ups for 3 bytes instead of 4: in their columns, many strings of 3 bytes recur some records later, followed by a different byte. A look at 128 to 320 positions decides that for each 16 KB, until one batch isn't a table. It counts how many strings of 3 bytes recur, and whether that is at the same distance as the last time, or at a multiple of 8 bytes. Level 3 looks with more care where a segment starts and where data hardly gets smaller. Text in letters outside of ASCII would look like a table then, because most of its letters have 2 or 3 bytes and begin with the same ones. But tables have control characters beside bytes from 128 on, and text has none, except for tabs and the ends of lines.

The same passes run with NEON, with small differences: 11 and 20 bytes are compared, and the 3rd and 4th byte decide which position of a group it is. There, the first pass has five parts, and each of them works on another group of 8 positions at the same time, so that an ARM server's CPU always has something to do while it waits for a result. Small cores, such as the Cortex-A72, only choose between the next few instructions. So most of that loop is one piece of code without branches, in which the compiler mixes all five parts.

Files that consist of long matches have [another finder](#5-long-matches-one-finder-for-levels-1-to-8). About half of the time goes into the block encoder, and two thirds for data with few matches. For less of that, levels 1 and 2 only count a sample of the symbols in segments of more than 32 KB: one in six where a piece of 16 KB has 3000 of them or more.

CPUs without AVX2 or NEON use a simpler method: they take the first match that they find. Two positions are looked up at once, and the longer match of both counts. So only one branch is left that the CPU can guess wrong, which is whether there is a match. The match is extended as far as possible in both directions, and the next look-up comes after it. Level 1 has one table there, and levels 2 and 3 have a second one that finds longer matches.

### 4. From level 4 on: the cheapest way through all matches

**Levels 4 to 8** know one candidate for each position. Hash chains and binary trees jump around in memory, and the CPU guesses wrong at many of the steps. These levels use neither. They have the same structure as the fast ones: a chunk of 8 KB goes through one stage after the other. But no position is left out:

1. **Look up** every position in a table that knows where the same 3 bytes were last, then in one for 5 bytes, and so on. Each length is a round. Only 8 bytes in both directions are compared, and the position keeps the longest of its matches.
2. **Long matches**, from 9 bytes on, are mostly found at many positions next to each other. Their ends are looked up once for all of them.
3. **Prices.** What a literal or an offset costs is known from the blocks before.
4. **Choose** the cheapest way to write the chunk, from back to front. The chunk is cut into 32 parts of 256 positions, and all parts do the same steps at the same time. Each position takes the same few SIMD instructions and no branch. That works because gains and losses compared to the average fit in 8 bits. One register of AVX2 has all 32 parts. With NEON, they take two, but the parts of a chunk of up to 4 KB are all in the first one, so short messages leave the second one out. All 32 parts begin at the same time, so what comes after the end of a part isn't known yet. Of a match that ends far beyond it, only 15 bytes there count. If all of them did, its gain would be the largest number that 8 bits can hold, and so would the gain of every way that leads to it: a short match in front of a very long one would seem to cost nothing.

One candidate for each position is enough, because a match can also end earlier, or begin earlier if the bytes in front of it fit, too. The levels differ only in the rounds: level 4 has one, level 6 two, level 7 three, and level 8 four. In texts, a literal takes about 5 bits, and a match of 3 bytes hardly saves anything. There, a look-up for 4 or 5 bytes finds better candidates. So where literals are cheap, level 4 looks for 5 bytes instead of 3, and level 6 for 4 and 6 instead of 3 and 5. That is worth 2.1% of the output at level 4, and 0.3% at level 6. Level 5 does the same as level 6 in texts, and the same as level 4 elsewhere, because a second look-up makes a bigger difference to the size of most texts than to that of programs. Level 7 looks for 3, 5 and 7 bytes in all data. The fourth round of level 8 is for 18 bytes in texts, and for 4 bytes elsewhere. Getting smaller output than that takes several candidates for each position, and several passes. Nearly all tables have 65,536 entries. Smaller ones save little time and miss many matches. But while it isn't known yet whether literals are cheap, which takes 16 KB of the input, levels 4 to 6 also look up 3 bytes, and 8192 entries are enough for that. The last look-up of level 8, for 7 or 18 bytes, has 32,768, because the others find most of these matches, too. Inputs below 32 KB only use one or two entries for each of their bytes.

Whether literals are cheap is decided every 16 KB. What one costs doesn't say enough: in texts with two or three bytes for each letter, it can take 7 bits, as in many tables of numbers. But matches take most of the bytes of such texts. So the bits for a literal and those for a byte on average are added up, and up to 10 together are cheap. Where literals have been expensive, only up to 8 are, because each change of the look-ups costs matches: their tables have to be filled again. For the first chunk, the number of different bytes in a sample says what a literal costs.

Tables of numbers look like texts at first, because most of their bytes are the same few. But they consist of matches of 3 bytes, and once these are looked up, every other symbol is one. Where that is so, only up to 8 bits are cheap, too, and tables take more. So at the start, unless it looks like the start of a text, and wherever the block encoder finds that the data has changed, there is one more look-up for the next 16 KB, for strings of 3 bytes. In such tables, it is worth 5 to 40% of the output in pieces of 4 KB, and 14 to 46% in whole files. In other data, it hardly ever happens.

CPUs without AVX2 or NEON go through the same stages with ordinary instructions, one position after the other, in parts of 2 KB. On x86-64, where only old CPUs need this, there is one look-up for each position, so levels 4 to 8 are nearly the same. Everywhere else, levels 6 and 7 have two of them, and level 8 has three. A position's best way to the end is one 64-bit number: its cost on top, then where its match comes from, then how long that is. So the better way is the smaller number, and extending a match by one byte at its start is an addition. CPUs with 32 bits have two numbers instead, and make the same output as other CPUs without SIMD, except for x86-64.

**WebAssembly** has no way to ask for the instructions of the CPU. A module that has SIMD instructions only loads where they exist, which is in all browsers since 2023. So whether to use them is decided when it is built, and the package for JavaScript is built with them. Such a module has the match finders of 64-bit ARM, for the fast levels and for these, and makes the same output. Its instructions are nearly those of NEON, also with 16 bytes at a time, so a few functions with NEON's names are enough. Only some things are done differently: the exponent of a float says which symbol an offset has, and columns become rows with shuffles.

**Level 9** knows the nearest match of each length up to 16 for each position, so it can compare many more ways. But all of them are found with the same few steps for each position. It works on 32 KB at a time:

1. **Look up** every position in 8 tables: one for each length from 3 to 7 bytes, and those for 9, 12 and 16. Inputs of less than 16 KB only have those for 3, 4, 6, 9 and 16 bytes. The tables take turns: all positions of the 32 KB go through one, and then through the next. So only one of them has to be in the cache. If an input has no more than 32 KB, they even take turns in the same memory. Those for 3, 4 and 7 bytes have 512 KB, and the others 256 KB. A table has four places for each string, those of the last four strings with the same index. An entry is the hash value of its string, moved up by 15 bits, plus its position. So the difference between a new entry and an old one is the distance of the two strings if they are the same, and almost always a much larger number if they aren't. The smallest of the four differences is the nearest match: a few SIMD instructions for four positions at a time, and no branch. The hash value for one more byte comes from the one before. A string that begins in one segment and ends in the next one gets into the tables with the second, so matches between short messages are found, too.
2. **The other lengths** come from their neighbors. A match with one more byte can't be nearer than the nearest ones with one byte less, neither than that of this position nor than that of the next one. If both are equally far away, they are parts of the same match, which has one more byte. Otherwise, it's the one that is farther away if a single byte more is the same there. If it isn't, the nearest match in the table of the next length counts, which has enough bytes in any case. Often, that's the one that is farther away, too, and then nothing has to be compared. So there is one byte to compare for about every 11 positions. These go into a list first, so that no branch depends on the data. The rest is one comparison for 8 or 16 positions, with SIMD. Lengths with a table go through it, too, because an index with many different strings loses some of them. Only what the tables have found is kept for all of the 32 KB. This step is done when step 4 gets there, for 512 positions at a time. What the first pass makes stays there for the second one, which needs it, too: that's up to half of all such parts. The others are made in the second pass, and take the places of those that it has used already.
3. **Longer matches** come from the last table. It gives the last place with the same 16 bytes, from there the one before that, and so on, and the longest match of up to 32 places counts. Mostly, that isn't necessary: there is no such place, or the match of the next position begins here, too. If that one has 258 bytes, a nearer one with as many takes its place. Nobody needs the hash values of the strings any more by then, so these matches take their memory.
4. **The cheapest way**, from back to front, if every symbol has a certain price. What a match of each length costs, together with the way behind it, is in one register, or two with NEON, and the lowest of these costs wins. The lowest 4 bits of a cost say which step it was. A longer match can also end earlier. Of all places where it could, only the best one is kept from position to position.
5. **Prices** come from how often each symbol occurs nearby. The farther away it is, the less it counts: an eighth less with each 4096 positions. They begin with a guess: the bytes that occur among the first 1024 are more likely than all others. Otherwise, noise with few symbols would become matches. None of this needs blocks, which are only made at the end, by the same block encoder as at all other levels. A message of less than 128 bytes gets the prices of the static codes instead, because it nearly always becomes a block with these.

Steps 4 and 5 are done twice. The first pass is only there for the prices, so a part of each group of 4096 positions is enough: its first eighth if the input has more than 64 KB, a quarter above 32 KB, and otherwise half. In an eighth or a quarter, each symbol counts twice, because there are fewer of them. It goes through the groups from the last to the first one. What comes after such a part isn't known yet, so all places there are equally good. The second pass goes from the first group to the last. Its prices come from both sides: from what it has found itself in the groups before, and from what the first pass has found in this one and those behind it. And the ways that begin in the next group are known. A third pass would take an eighth more time, and make the output less than 0.1% smaller.

Now and then, two strings have the same hash value. So each match of the way is compared before it counts. If it turns out not to be one, a literal takes its place.

The ratio is 2.931. That of libdeflate + PRs is 2.928 at level 10, and 2.934 at level 12. Inputs of up to 64 KB have smaller tables, because all of them have to be cleared first. A stream begins with those for 4 KB. As soon as it has 16 KB, it gets the large ones, and everything in the window goes through them again. So until then, a stream of short messages uses 0.2 MB of the 4.5 that this level asks for. CPUs without AVX2 or NEON do the same as at level 10, but with three passes instead of seven. That takes half as long, and the ratio is 2.935.

Every position takes the same steps, also inside of a long match. So data that consists of very long matches is no faster than other data. With a bitmap, a disk image and runs of bytes on an Apple M4, level 10 of libdeflate + PRs takes 34 to 45% of the time, with 5 to 18% larger output, and level 12 takes 1.7 to 3.8 times as long, with 3 to 8% larger output.

**Level 10** only has to be small. It works on up to 1 MB at a time:

1. **Every match that could be useful.** There is a binary tree for each hash of 3 bytes. On the way down to where a position belongs, it meets the nearest match of every length. This is done once.
2. **The cheapest way**, from back to front, if every symbol has a certain price. All useful lengths of these matches are tried for each position, but not one after the other: lengths with the same symbol cost the same, and a table knows the cheapest of the next 1, 2, 4, 8, 16 and 32 positions. This is done for four kinds of prices at once, which fit into one register of nearly all CPUs with SIMD.
3. **Blocks.** Everywhere, a way may go on with other prices, if that is worth the header of a new block. So the ends of blocks are found together with the matches. The next pass has the prices of the blocks that came out, and each position can choose between those of four blocks around it. There are seven passes, in which blocks may get longer and longer. The last one starts a new block wherever that pays, if it has at least 8 bytes.
4. **Codes that take less space.** What a code itself takes is a price, too. For each block, a dynamic program finds lengths of codewords that make the header smaller by more than they make the data larger. The prices are the lengths of these codewords.

Where prices start makes a difference. In the first pass, the four ways have nothing to do with each other: matches are cheap in one of them, and more and more expensive in the others. The blocks that come from it take turns with them, and from then on, the better prices win.

In inputs of up to 4 KB, each of the four ways has the whole input for itself in the first two passes. So there are four complete attempts that begin with different prices, for hardly more time than one. Then they compete, and blocks may begin.

Nothing here estimates what the block encoder does: prices are read from the table that writes the block, and the price of a new block is the size of its header, which comes from the encoder, too. Symbols that a block doesn't use yet cost 4 bits more than with the static codes.

The ratio is 2.947. Among other libraries, the smallest outputs are 2.946 (ECT -30250, at about a hundredth of the speed), 2.941 (lastpng-deflate -6) and 2.940 (zlib-turbo -12 and Zopfli). All CPUs make the same output, with the same code.

### 5. Long matches: one finder for levels 1 to 8

In tables, XML, disk images and screenshots, most bytes can be in matches of some hundred bytes. Methods that do the same work for each position waste most of it there. So there is one more finder. It only looks something up between matches, and at the end of each one, and its time depends on the number of matches, not on the number of bytes:

1. **Between matches**, it looks at the last place with the same 16 bytes and at the last one with the same 5 bytes, follows both matches in both directions, and takes the longer one.
2. **At the end of a match**, 4 positions, or 12 at level 8, are looked up for a match that goes on farther. There, it tries as many earlier places as the number of the level says at every fourth position, and one at the others. What the new match covers is dropped, and the one before ends earlier.
3. **Inside of a match**, only one position out of 32 at level 1 to one out of 4 at levels 7 and 8 gets into the tables, and none is looked up.

Large offsets are only good if they save something. Where a match repeats a few bytes, a better one may not come from more than 1024 times as far away, or a bitmap would take nearly three times as many bytes. And in a run of the same byte, the last byte is the best place to copy from.

The block encoder decides which finder is at work. It knows how many bytes a literal or a match stands for on average. From 22 on, or from 50 at level 1, where the other finder is faster, the one for long matches does the same piece of 16 KB again and goes on from there. When the average is less than three quarters of that limit, the other one takes over again, and level 1 requires twice as much the next time. In a stream with short segments, that happens after four of them in a row without long matches: a table can come in pieces with a message behind each one, and switching takes longer than such a message. To see that, the finder for long matches has to go through a piece that the other one then does again. So a piece ends as soon as its matches stand for fewer than 24 bytes each, not counting its first 2 KB. In text, that is after about 3 KB. Most ordinary files never reach these limits, so their output is that of the usual finder, in the same time. Five of the 12 files of Silesia have parts that do, such as `xml` and `nci`.

| 1 MB of each on the M4: bytes, MB/s | Level 4 | Level 2 | The fastest other library with less output than level 4 |
|---|---|---|---|
| A bitmap | 2261, 2925 | 2267, 4252 | ferroflate -5: 2057, 4540 |
| A disk image | 8982, 2461 | 8981, 3318 | ferroflate -4: 8826, 4193 |
| Runs of bytes | 4567, 2145 | 4533, 2750 | fdeflate -4: 4541, 5673 |
| A table in HTML | 25399, 1056 | 29560, 1176 | ferroflate -8: 24968, 659 |
| A screenshot | 17763, 1048 | 18074, 1285 | ferroflate -7: 17638, 642 |
| The same, prepared for PNG | 20776, 1048 | 20658, 1297 | ferroflate -4: 19884, 1283 |
| `xml` | 40228, 667 | 42361, 761 | ferroflate -8: 40065, 543 |

### 6. Checksums

**CRC-32 on x86-64** folds with carry-less multiplications, on 16, 32 or 64 bytes at a time, depending on what the CPU has. The message is cut so that it ends in whole vectors, and the bytes before them go into the first one with a single multiplication by a power of x for their number, so no input has a tail. With AVX-512, a load with a mask puts them at the end of a vector instead, so inputs of 2 to 64 bytes all take the same path, without a branch that depends on their length. There, for up to 320 bytes, the state from the bytes before the message moves by itself, too, and only joins at the end. So a call that waits for the result of the last one doesn't have to wait for all of its multiplications. With 16 or 64 bytes at a time, up to 256 bytes move onto the last vector at once, each vector with the keys for its own distance, so that none waits for another. With 32, one pair of vectors moves onto the next. The loops for long inputs with 16 and 32 bytes at a time ask for data 4 KB ahead, because many CPUs only fetch data ahead by themselves up to the end of a page of 4 KB. On an Alder Lake, that is worth 5 to 10% with 2 to 8 MB and more than a third with 16 MB, on a Coffee Lake 10% or more from 512 KB on and more than half with 8 MB. Inputs that aren't in a cache gain from 6 KB on, 14 to 20% at 32 to 128 KB. With 32 bytes at a time, the data goes into the first cache. With 16, it only goes into the second one: the CPUs that have nothing better take longer for each round, and on a Coffee Lake, requests for the first cache would hold up the loads of the present round, which costs all of the gain with 32 to 128 KB. Where fewer than 5 KB are left, the loops ask for nothing: these requests would only hold up those for the first bytes. The loop with 64 bytes at a time does without, because it makes no difference on a Zen 5.

**On 64-bit ARM**, a chain of CRC32 instructions takes eight bytes per cycle, and ARM's own cores fold as many with multiplications, in other units. So from 225 bytes on, one loop does both. Of each 128 bytes, the last 64 are folded, and the chain takes the others. Shorter inputs take one function for all lengths. If they are whole blocks of 64 bytes, they go straight through its first loop, because a taken jump costs as much as up to four instructions on these cores, and everything else is placed behind it, out of their way. There, the bytes left over from whole words go first, at the end of a word of their own, so that no branch depends on their number. The chain alone takes what is more than whole rounds, in short inputs first, so that it overlaps with the first rounds. From 16 KB on, it's 64 of each 160 bytes, because a Neoverse V3 can start two multiplications per cycle. A Neoverse N2 starts one, so shorter inputs are up to 3% faster there with 128 bytes, and from 16 KB on both kinds of rounds take the same time. The order of the instructions matters on the N2, too: a round of 128 bytes takes 3 to 5% longer if it loads all four chunks before it starts to fold them. Cores without the SHA-3 instructions, like the Cortex-A76 of a Raspberry Pi 5, start only one and run up to four instructions per cycle. They keep 128 bytes for all long inputs, and the chain alone takes up to 479. Cores without PMULL, like the Cortex-A72 of a Raspberry Pi 4, only have the chain. It could take eight bytes per cycle for any length, but such a core fetches too little data ahead by itself. So from 1 KB on, the loop asks for data 512 bytes ahead, never for any behind the end. That is worth a quarter of the time for 1 KB that is only in the second cache, and a fifth for 64 KB and 1 MB. On a Cortex-A76, a loop of up to eight instructions has to lie within 32 bytes of code, or each round takes a cycle more, so the loop of the chain begins at a multiple of 32 bytes. Apple's cores start four multiplications per cycle, but an instruction of the chain takes them three. So there, everything from 17 bytes on is folded, up to 16 chunks side by side, and in long inputs, one of five blocks goes through the unit for CRC32, which has time for it. A single block of 64 bytes has a short way of its own, because most of its time would go into getting ready for more.

**Adler-32** adds up bytes, and bytes times their place in a block, with the dot product instructions of the CPU if it has any. It also ends in whole blocks, and the bytes before them are a block with zeros in it. With AVX2, no branch depends on the length from 16 to 64 bytes. With AVX-512, only one does for up to 256 bytes, at 64, and four loads with masks get whatever there is, so that random lengths cause hardly any wrong guesses. The numbers that the masks come from are also the weights of the bytes. With AVX2, the weights of the first bytes come from the same table, 16 places earlier.

On 64-bit ARM, up to 255 bytes go in blocks of 32, and what is more than whole blocks goes first, in two vectors, of which one has zeros for the bytes that the other one has. So there is one branch for all lengths and a loop with up to seven rounds. Longer inputs take that way for what is more than whole blocks of 128 bytes. With the dot product, each block of 128 bytes has 16 products that don't wait for each other. The weights of its second half come from a table, and those of the first half are 64 more, so none waits for another one. That takes a Neoverse V3 up to 14% less time than a constant for each vector. Without it, the bytes at each place of a block of 64 bytes add up in 16-bit lanes first, and the multiplications follow only after 16 KB.

**CPUs without such instructions** use small tables for short inputs of CRC-32. From 48 bytes on, they fold with shifts and XORs alone, because the polynomial has a multiple with only five terms. From 1 KB on, they use the eighth power of that multiple, except on x86-64, where only very old CPUs need this. Its terms are whole bytes apart, so it needs no shifts at all.

64-bit ARM CPUs without CRC32 instructions, which are rare, only have a table of 16 entries for CRC-32.

Some targets are certain to have SIMD with 16 bytes, but nothing in the library is made for their checksums: WebAssembly, 32-bit x86, little-endian POWER, LoongArch and s390x. There, two loops in plain Rust are written so that the compiler makes vectors of them. The CRC-32 folds 16 bytes at a time in the same way, because all terms are farther apart than that. The Adler-32 adds up the bytes in 16 columns of 16 bits, and also these sums, before each row. After up to 22 rows, the columns are weighted, one after the other. So no byte is multiplied.

## The library

- **Language**: Rust, without dependencies and without its standard library. It needs Rust 1.100 or newer, because recent versions can do more without unsafe code. A thin layer (`capi/`) makes a C library out of it.
- **Unsafe code** is denied by default. Most code gets by without it at no cost: arrays of a fixed size with an index that can't be too large, one check in front of a loop instead of one inside, and small wrappers for SIMD loads and stores. What remains is in a few small modules with safe interfaces.
- **CPU support**: every solution should work on as many CPUs as possible. So each part has a good version in plain code for all of them, including 32-bit and big-endian ones, and versions for the instructions that most CPUs have (AVX2, NEON). The best one is chosen at run time. One case is still open: compiled for `riscv64gc` with `-Ctarget-feature=+v`, levels 9 and 10 don't end. `riscv64a23`, which always has these vectors, is fine.
- **Binary size** isn't the primary goal, but a priority. With everything in it, the library has to stay smaller than libdeflate and zlib, the libraries that are most like it, and it may only grow where that clearly pays off in speed or output size. **The goal is at most 78 KB of code and read-only data on x86-64 and 61 KB on 64-bit ARM**, with all levels and decompression in pieces. That is what libdeflate 1.25 has with its own settings on x86-64, and what Ubuntu's libdeflate has on 64-bit ARM. zmash has 78 KB and 61 KB, so there is no room for more unless something else gets smaller.

  | KB of code and read-only data | x86-64 | 64-bit ARM |
  |---|---:|---:|
  | zmash | 78 | 61 |
  | libdeflate 1.25, its own settings with gcc | 78 | 58 |
  | libdeflate, newest source, its own settings with gcc | 90 | 62 |
  | libdeflate 1.23 in Ubuntu 26.04 (for newer CPUs) | 79 (73) | 61 |
  | zlib 1.3.1 in Ubuntu 26.04 (for newer CPUs) | 94 (96) | 88 |
  | ISA-L, only its DEFLATE part | about 200 | |

  Some builds are smaller than that: if a compiler makes everything as small as possible (`-Os`), libdeflate has 63 KB and zlib 58 KB on x86-64, the older libdeflate in Ubuntu 24.04 has 62 KB, and on macOS, libdeflate has 52 KB and zmash 62 KB. zmash's compiler gets settings that keep it from making copies of loops and larger functions (`.cargo/config.toml`). Without them, the library would be about 16 KB larger, and nothing would be faster by more than a few percent.

  Speed comes from a few loops, and only these exist more than once. Everything that happens once per block or per call has a single version for all CPUs and levels. Beyond that, these habits keep the library small:

  - A range check that the compiler can't leave out costs a call with three arguments that says what was wrong. So functions ask with `get`, and all checks of a function share one call without arguments.
  - Loops that aren't hot run one step at a time. Compilers write out loops with few rounds, or make a second version with SIMD, which can take ten times the bytes.
  - A function with a single caller is part of it, and one with two callers has to save more than it costs: on x86-64, each function starts at a multiple of 16 bytes and saves registers.
  - What only some messages need is behind a call. What each message of 64 bytes needs isn't.
  - Conditions that are only comparisons are joined with `&` and `|`. Then there is one jump for all of them. But if a jump is hard to predict, `&&` and `||` are faster, because the first comparison often is enough to know where it goes.
- **One kind of object for each direction.** Compression in one go and in pieces work with the same object inside, and so does decompression. The part for streams takes no memory until a stream needs it.
- **API**: compression and decompression in one go, like libdeflate, and both in pieces ([compression](#compression-in-pieces), [decompression](#decompression-in-pieces)).
- **Levels**: 0 stored, 1 to 3 the pipeline (section 3), 4 to 8 the cheapest way through one candidate for each position, 9 the cheapest way through a match of each length, and 10 the smallest output (section 4). At levels 1 to 8, data with long matches has the same finder (section 5). Levels 4 to 9 make the same output with AVX2 and with NEON, and level 10 on every CPU. At the others, the output depends on the CPU, because each CPU gets the method that suits it best.
- **Safety**: the decoder never reads or writes outside its buffers, for any input. Compression output never exceeds a bound known in advance.

## Compression in pieces

There is only one encoder here, too. A match finder gets a segment: a slice, and the place in it where the new bytes begin. It compresses all of them into complete blocks, and can refer to the 32 KB in front of them. Compression in one go is a single segment with everything in it. So pieces cost nothing there, and a stream that ends before its first segment is full gives the same output as in one go.

**Input** waits behind the last 32 KB of the stream until there are 96 KB, or until the caller wants a flush. Then all of that is compressed as one segment, which ends with a whole block. So the match finders and the block encoder never have to stop halfway, and nothing they do has to be kept for the next call except what they know about the last 32 KB. The price is up to 0.15% of size on average (all 12 files of Silesia), because the block encoder can't join what comes before the end of a segment with what comes after it, and because the fast levels find less at the start of one. With segments of 128 KB, it would be up to 0.07% less than that, but a stream would use up to 0.1 MB more memory. A single file can lose up to 0.5%, and at level 3 more: 1.2% with AVX2 (`mr`), and 5.1% with NEON (`osdb`). The tables of the match finders have positions in the stream, modulo 64 KB or more, so they are still right when the last 32 KB move to the front of the buffer. A preset dictionary is a history that is there from the start: with the first segment, the match finder goes through it, too, and nothing of it is encoded. If all of a stream comes in one call, and it isn't larger than a segment, it doesn't have to wait: it is compressed where the caller has it. At levels 1 to 3, this only goes for up to 8,000 bytes: the finders there copy the end of such an input, up to 64 KB, and that would be in use in addition to the large buffer of other streams. Level 0 never looks back, and its segments are single blocks of up to 65,535 bytes. So there, this also goes for a message, or for a block in the middle of a stream, if nothing waits in front of it, and those 32 KB don't stay. From level 4 on, a short stream waits in a smaller buffer of 14 KB. When it has more than 12,000 bytes, or the caller doesn't have enough room for its output, all of it moves to the large one. The finders of levels 1 to 3 copy whatever has less than 64 KB behind it, so there, everything waits in the large one.

**Output** goes right to the caller if there is enough room for the worst case. Otherwise, it goes into the same buffer as the input, behind the part where that waits, and the caller gets it from there in as many pieces as it takes, or reads it where it is. If nothing ever gets into that part, the system doesn't have to find memory for it. All of a separate buffer would be in use, because the usual allocator of Linux writes the zeros itself into pieces of that size. At level 0, the output goes next to the input that waits: a block of it takes so little that both fit into the part for the input. If all of a stream is where the caller has it, its output begins near the start of the buffer, too. Only the bits of an incomplete byte have to go on in the next segment.

**A flush** ends the segment, and puts an empty stored block behind it, like zlib. So everything so far comes out in whole bytes. After a full flush, the next segment has no history. So a segment with a full flush behind it is treated like an input of its own.

**Short messages** with a flush after each are common, and there, what has to be done once per segment takes more time than the data. So a block with only a few literals and matches gets the static codes without trying others, which are hardly ever smaller there. Behind the first segment, levels 1 to 8 clear no table and copy no window, and the history only moves when there is twice as much as needed. Levels 9 and 10 have larger fixed costs: about 64,000 and 670,000 instructions for each segment with AVX2. The match finder for small inputs has the smallest fixed costs. For messages of up to 256 bytes, it takes 4 to 14 times fewer instructions than the middle levels, and its output is about as small. Compared to the fast levels, messages get 6 to 21% smaller, with 1.2 to 2 times as many instructions. So from level 2 on, it takes over a stream when five segments in a row have at most 256 new bytes, and it keeps the stream until a segment has more than 4 KB. It also gets the start of a stream, up to 256 bytes at level 1, 512 at levels 2 and 3, and 2 KB from level 4 on, where the others would have to clear their tables. The fast finders never do that for a new stream: positions in their table go on from one stream to the next one, so everything from earlier streams is too far away to be found. If that first segment has more than 256 bytes, the next one goes to the usual finder, which finds more behind it. The finder that takes over first has to go through the end of the history, up to 32 KB. So each time that the other one gets the stream back, twice as many short segments are needed for the next change. With a single limit for both, messages of 20 to 2000 bytes would take 1.7 times as many instructions at the middle levels as without all this. With these rules, they take less than half as many.

At level 1, each segment of up to 4 KB mostly becomes one block with the static codes, as if it were an input of its own, but with matches in the 32 KB before it. Without counts and codes, the usual finder is as fast as the one for small inputs, and it goes through a history in a third of the time. So the one for small inputs only has the start of a stream: a first message of up to 256 bytes, and then messages of up to 7 bytes, in which the usual finder looks up nothing. It hands the stream over with the first longer one, and doesn't take it back from there. If the finder for long matches is at work, or if the last match of the segment before goes on for 64 bytes or more, the segment gets codes of its own like a longer one, because that says that there is more to gain.

The finder for small inputs only knows the last 16 KB, and forgets most of what is more than a few KB away. So behind a preset dictionary of more than 8 KB, levels 4 to 8 use their own finders for the first segment. A message of 100 bytes takes them 3 to 30 times as long there, and the larger the dictionary, the longer. But whoever chooses one of these levels and a large dictionary wants small messages.

**Memory** comes when it is first needed, all of it as zeros, and what is never written to takes no room in the system. Each structure begins at a multiple of 64 bytes, so that no vector lies in two lines of the cache. Rust's own allocator would write all the zeros itself to align a block like that. So the library asks for 64 bytes more, and finds the place on its own. One of 4 MB or more begins where a page of memory does. Then its lists can do that, too, and a short input uses few pages. A stream has up to 0.25 MB for what waits: 14 KB for a short one, and a buffer for all others, with 130 KB for input, of which a stream with flushes hardly ever uses more than 98, and 100 KB for output that the caller has no room for. It asks for each of the two when it first needs it. The tables of the static codes, 23 KB for compression and 17 KB for decompression, serve all contexts. They come with the first one that needs them, and stay until the program ends. The match finder for small inputs and the block encoder have 0.15 MB together, those of the fast levels 0.25 MB, and that of the middle levels 0.55 MB, with 0.2 MB more for the other tables of levels 7 and 8. The one for long matches has none of its own. It works in the memory of the usual one, because the two take turns. Level 9 asks for 5.3 MB at once, and uses 0.1 MB of them and 20 to 80 bytes for each byte of the input: 0.3 MB for 4 KB, 1 MB for 16 KB, 2.9 MB for 60 KB, and 4.2 MB from 100 KB on. With short messages, a stream uses 0.2 MB of them until it has 16 KB, because it begins with small tables, and then 3.4 MB. With a dictionary of 32 KB, it's 3.7 MB from the start. Level 10 asks for 56 MB, and uses 0.4 MB of them and 20 to 100 bytes for each byte of the input: 0.5 MB for 1 KB, 3 to 10 MB for 100 KB, and 20 to 49 MB for 1 MB or more. The block encoder needs 50 KB of the 0.15. What it works with while it makes codes is where the table gets its entries after that, and the codes are in the part of the table that has none. Until there are matches, all of this belongs to the match finder for small inputs. The rest is 37 KB for what that one has to remember, 33 KB for its text, and 34 KB for the tokens of up to 4 KB of input. All of it is in one structure, because the usual allocator of Linux writes the zeros itself into pieces of up to 128 KB, and then all of such a piece is in use. More input at once needs another structure, with 0.33 MB: a list for 65,536 tokens, and those 50 KB once more, so that a program whose inputs are all larger than that doesn't need the first one. When the list is full, blocks get written. With twice as much room, the output would hardly be any smaller, but with less, there are more blocks in data with few matches, and their codes take time. Level 9 has a list like this of its own. Of all that, 0.15 to 0.35 MB are in use with messages of 100 bytes, and with large pieces, 0.5 to 0.7 MB at levels 1 to 3, and 0.6 to 1.1 MB at levels 4 to 8, where the larger numbers are those of streams.

Most other libraries [need less](../RESULTS.md#memory). The goal is half of what the best of them needs for output of the same size. The parts to shrink for that are the lists and tables of the middle levels and of level 9, the list of tokens, the buffers of a stream, and for decompression, the window and the records of the lanes.

Many programs make a new compressor for every message, and for a small one, getting that memory from the system takes longer than everything else. So when a compressor is gone, its match finders, its block encoder and the buffers of a stream wait for the next one, which takes them with an atomic exchange. There is no lock, and nothing waits for another thread: a compressor that finds nothing there gets new memory. The whole program has one place for each of them, so what waits is never more than a single compressor needs, up to 0.8 MB after levels 1 to 3, 1.2 MB after levels 4 to 8, and 0.5 MB after levels 9 and 10, whose tables and trees don't wait. Streams have 0.25 MB more. What the last user has left there can't change the output: tables have positions in a sequence of all streams, so old entries are too far away, and a stream clears what is left behind the end of its input. Tests fill everything with junk between two streams. Decompressors do the same with their tables and lanes, up to 0.4 MB, or 0.5 MB on Apple's systems. `free_unused_memory` gives all of it back.

## Decompression in pieces

There is only one decoder. It can stop in front of a header, a symbol or the checksum, and inside of a stored block, and go on from there later. What it has to remember then is the place, the tables of the block, and the few bytes of input that it couldn't use yet. Decompression in one go is the same with all of the input there, so that the end of the input is an error and no reason to wait.

**Output** goes into a window. It has the 32 KB that matches can go back to, and room for about 100 KB more behind them, so no match is ever cut, and the loops don't notice where the caller's pieces end. When the room is used up, or there probably is too little for the next piece, the last 32 KB move to the front. The caller gets a copy of what is new, or reads it in place. Many programs use a new decompressor for every small stream, so the first window has only 4 KB. The large one comes when that is full, or with the first piece of more than 1 KB. It then stays for later streams. How much of the input a call takes doesn't depend on that: a small piece still stops where the first window would be full, unless the caller has room for more. And a full window always ends behind the same symbol, wherever the loops have begun.

**Input.** Whoever sends messages waits for the answer, so everything that a piece allows comes out right away. The loops load 8 bytes or more at a time, and would have to stop well before the end of a piece. So a piece is decoded where it is, but its last 32 bytes or more go to a small buffer, with zeros behind them, and the loops go on into those. As soon as they are past the end, they undo the last round, and the literals in it that are complete are decoded one by one. What is left, at most a part of a symbol or of a header, waits there for the next piece. As many bytes of that one as it can take to complete it go behind it: 16, or 300 where a block's header can be. From where the decoder is then, it goes on in the piece itself. Pieces of up to 5 KB go there as a whole. But behind a stream of up to 1 KB, only the first 1 KB of a piece does: there can be many such streams in one piece, and the decoder would take all that follows the next one for a part of it, and get ready for a long block. An entry of the tables can stand for two symbols, and a piece can end between them. Then the first one goes out, and the next piece starts with the second one. What the loops make of the zeros can stay in the caller's buffer behind the end of the output, so it must never be anything that is left of another stream.

**Tables.** Entries with two symbols pay off from about 1.5 KB of input on, and on ARM cores without lanes from about 3 KB. With small pieces, it isn't known how much of a block is still to come. So the size of the last block says which tables to build, and in front of the first one of a stream, its own code for the end does (see section 1). If a block turns out to be larger, it gets the other ones when the next piece comes.

**Lanes.** Each time the decoder starts or goes on with a large block, one function decides whether it does so in lanes (`Parallel::block`). They need at least 1 KB of input in front of them (1.25 KB on x86-64 if it comes in pieces, 6 KB on 64-bit ARM servers, where the single loop is better), and a block that probably has 1.5 KB or more (7.75 KB there). With some codes, lanes practically never meet, or need help at every step, so a round is over when it has cost four times what it should. Their wasted work is counted, too: while there is too much of it for what has been decoded since then, there are no lanes. So nobody can make a stream that takes them much longer than the single loop. In small pieces, the single loop does everything, and in larger ones, the lanes do more and more: on the M4, gzip files are decompressed at 1.4 GB/s in pieces of 1 KB, 2.1 with 4 KB, and 2.6 with 64 KB. In one go, no round ends because a window is full, and that is faster still. What the lanes have learned about the stream is part of its state. A round only takes as much input as there probably is room for. If its output doesn't fit after all, the rest of its records is dropped, and the next round starts there. So no records have to wait between two calls. The records of a round take up to 156 KB on x86-64, and 233 KB on Apple's CPUs. In one go on x86-64, an output of 1000 KB or more has them at the end of its buffer. When the output comes to them, it goes on over those that it has used already, and the rest of the round is only dropped if these are too few. So the lanes only need memory of their own for the last part of the output, and there, 57 KB are enough for shorter rounds. An output of up to 6 KB never has longer ones, so it doesn't need more, either. If the caller's buffer is more than 32 times as large as the input, the output probably ends long before it does. Then the records don't go to its end, because nothing else would ever get into these pages, and the system would have to find memory for them. A decompressor that has all of the 156 KB already, from an output of another size, uses a part of them for these shorter rounds. All else stays the same, so what changes in the buffer behind an output doesn't depend on what the decompressor did before, either. What the lanes have decoded needs a buffer of 64 KB or more. So a smaller output goes on in a window when they begin, and gets copied at the end. In one go, nothing asks for a window or for records before that.

## Tests and results

**Checking.** Whatever the compressor makes is decoded by at least two other decoders. The decoder has to agree with zlib and with a simple one, for valid, damaged and random streams, in every version of the code for other CPUs, and with buffers that lie right beside memory that can't be accessed. There are also runs with fuzzers, with Miri and on other kinds of CPUs. [tests/README.md](../tests/README.md) explains all of it.

**Results.** [RESULTS.md](../RESULTS.md) has the fastest other libraries beside zmash on every CPU at hand, and lists what is below its goal, losses first. The full benchmark is going to list every area, size, level and machine, beside every other library, with the binary sizes and the unsafe code. A win is more than 3% faster at the same or smaller size. Scripts write both from raw numbers. [bench/README.md](../bench/README.md) explains how.
