# Targets

Where zmash is weakest today. Everything here is a number that a script can check. [AGENTS.md](../AGENTS.md) has the steps from a target to a pull request, for agents and for people, and [the referee](../ci/referee.py) says whether a change is a win.

| A target about | can be worked on with |
|---|---|
| output size **(exact)** | any computer, also a virtual machine or one that is busy: `ci/referee.py -s` |
| code size, memory **(exact)** | the same, but with Linux |
| speed **(timed)** | a computer that has nothing else to do. For another CPU than yours, GitHub's machines measure after the pull request: Neoverse N2, and one of several x86-64 server CPUs |

## Weakest spots

[bench/cpus.py](../bench/cpus.py) makes these tables from the numbers in [bench/cpus](../bench/cpus) and [bench/memory.tsv](../bench/memory.tsv).

**Speed (timed).** "Now" is how many times as fast zmash is as the fastest other library whose output is as small. Only the CPU with the lowest number counts. [The results](../RESULTS.md#what-to-improve-next) have all the others. BAM and FASTQ are [sequencing data](#sequencing-data).

<!-- cpus.py weakest -->
| What | Weakest on | Now | Beside | A clear success there | Next weakest |
|---|---|---|---|---|---|
| Compression, NovaSeq FASTQ, blocks of 64 KB, level 2 | Cortex-A72 | **0.53×** | libdeflate + PRs -1 | 1.03×: 48% less time | Cortex-A76 0.65×, Apple M1 0.98× |
| Compression, NovaSeq FASTQ, blocks of 64 KB, level 1 | Cortex-A72 | **0.65×** | libdeflate + PRs -1 | 1.03×: 37% less time | Cortex-A76 0.81×, Core i5-12400T 1.01× |
| Checksums, CRC-32, 64 bytes | Core i7-8700B (Coffee Lake) | **0.69×** | libdeflate + PRs | 1.03×: 33% less time | EPYC 7763 1.00×, Neoverse N2 1.04× |
| Decompression, BAM, one piece from zlib -6 | Cortex-A76 | **0.75×** | libdeflate + PRs | 1.03×: 27% less time | Cortex-A72 0.87×, Ryzen 7 9800X3D 0.92× |
| Checksums, CRC-32, 1 KB | Core i7-8700B (Coffee Lake) | **0.77×** | ISA-L | 1.03×: 25% less time | Apple M1 0.93×, EPYC 7763 1.01× |
| Checksums, CRC-32, 1 to 64 bytes | Core i7-8700B (Coffee Lake) | **0.78×** | zlib | 1.03×: 24% less time | EPYC 7763 1.09×, Core i5-12400T 1.09× |
| Decompression, BAM, blocks of 64 KB from zlib -6 | Cortex-A76 | **0.79×** | libdeflate + PRs | 1.03×: 24% less time | Cortex-A72 0.86×, Ryzen 7 9800X3D 0.87× |
| Decompression, BAM, blocks of 64 KB from libdeflate -6 | Cortex-A76 | **0.82×** | libdeflate + PRs | 1.03×: 21% less time | Ryzen 7 9800X3D 0.86×, Cortex-A72 0.89× |
| Decompression, NovaSeq FASTQ, one piece from zlib -6 | Cortex-A76 | **0.82×** | libdeflate + PRs | 1.03×: 21% less time | Apple M4 0.88×, Apple M1 0.91× |
| Checksums, CRC-32, 1 to 1024 bytes | Core i7-8700B (Coffee Lake) | **0.83×** | libdeflate + PRs | 1.03×: 20% less time | Cortex-A72 1.06×, Cortex-A76 1.09× |
| Decompression, HiSeq FASTQ, one piece from zlib -6 | Cortex-A76 | **0.84×** | libdeflate + PRs | 1.03×: 19% less time | Apple M4 0.86×, Apple M1 0.90× |
| Decompression, NovaSeq FASTQ, blocks of 64 KB from zlib -6 | Cortex-A76 | **0.85×** | libdeflate + PRs | 1.03×: 18% less time | Apple M1 0.86×, Ryzen 7 9800X3D 0.88× |
| Decompression, NovaSeq FASTQ, blocks of 64 KB from libdeflate -6 | Apple M1 | **0.86×** | libdeflate + PRs | 1.03×: 17% less time | Cortex-A76 0.86×, Ryzen 7 9800X3D 0.86× |
| Decompression, files of 1 MB | Cortex-A76 | **0.88×** | libdeflate + PRs | 1.03×: 15% less time | EPYC 7763 0.98×, Cortex-A72 0.99× |
| Decompression, HiSeq FASTQ, blocks of 64 KB from zlib -6 | Cortex-A76 | **0.89×** | libdeflate + PRs | 1.03×: 14% less time | Apple M1 0.93×, Cortex-A72 0.97× |
| Decompression, HiSeq FASTQ, blocks of 64 KB from libdeflate -6 | Apple M1 | **0.91×** | libdeflate + PRs | 1.03×: 12% less time | Ryzen 7 9800X3D 0.94×, Cortex-A76 0.94× |
| Checksums, Adler-32, 64 bytes | EPYC 9V45 (Zen 5) | **0.91×** | zlib-ng | 1.03×: 12% less time | Cortex-A76 0.92×, Apple M4 1.00× |
| Checksums, Adler-32, 1 KB | Ryzen 7 9800X3D (Zen 5) | **0.91×** | zlib-ng | 1.03×: 12% less time | Cortex-A72 0.96×, Cortex-A76 0.98× |
| Decompression, 64 KB | Cortex-A76 | **0.92×** | libdeflate + PRs | 1.03×: 11% less time | EPYC 7763 0.95×, Neoverse V3 0.97× |
| Checksums, CRC-32, 1 MB | Xeon 8573C (Emerald Rapids) | **0.94×** | zlib-ng | 1.04×: 10% less time | Xeon 8370C 0.96×, Xeon 6975P-C 0.99× |
| Decompression in pieces, pieces of 1 KB | EPYC 9V45 (Zen 5) | **0.95×** | zlib-ng | 1.05×: 10% less time | Ryzen 7 9800X3D 0.99×, EPYC 9V74 1.00× |
| Decompression in pieces, pieces of 64 KB | Cortex-A76 | **0.95×** | zlib-ng | 1.05×: 9% less time | Neoverse N2 1.02×, Core i7-8700B 1.06× |
| Decompression, 4 KB | Core i7-8700B (Coffee Lake) | **0.95×** | libdeflate + PRs | 1.05×: 9% less time | EPYC 9V74 1.00×, Xeon 8370C 1.00× |
| Checksums, Adler-32, 1 MB | Cortex-A72 | **1.00×** | zlib | 1.10×: 9% less time | EPYC 7763 1.01×, Ryzen 7 9800X3D 1.03× |
| Compression, BAM, blocks of 64 KB, level 1 | Core i5-12400T (Alder Lake) | **1.03×** | libdeflate + PRs -1 | 1.13×: 9% less time | Ryzen 7 9800X3D 1.08×, Cortex-A72 1.85× |
| Decompression in pieces, pieces of 4 KB | Neoverse N2 | **1.04×** | zlib-ng | 1.14×: 9% less time | Neoverse V3 1.04×, EPYC 7763 1.05× |
<!-- end -->

**Memory (exact)**, on x86-64 with Linux. "Least of the others" is the lowest use of any other library whose output is as small. The goal is half of that. [All numbers](../RESULTS.md#memory)

<!-- cpus.py hungriest -->
| KB in use | Now | Least of the others | Which one | A clear success: half of the difference |
|---|---:|---:|---:|---:|
| Decompression, 64 KB | **343** | 7 | libslz | 175 |
| Decompression, 4 KB | **247** | 7 | libslz | 127 |
| Decompression, 1 MB | **219** | 7 | libslz | 113 |
| Level 0, 100 messages of 100 bytes | **143** | 7 | libslz -1 | 75 |
| Decompression, 1 MB in pieces of 64 KB | **411** | 51 | zlib | 231 |
| Level 1, 1 KB | **207** | 41 | ISA-L -1 | 124 |
| Level 1, 4 KB | **251** | 53 | ISA-L -1 | 152 |
| Level 9, 100 messages of 100 bytes | **503** | 123 | zlib -6 | 313 |
| Decompression, 1 KB | **27** | 7 | libslz | 17 |
| Level 0, 1 MB in pieces of 64 KB | **239** | 67 | libslz -1 | 153 |
<!-- end -->

**Output size (exact).** Level 10 should have the smallest output of all libraries with every file. [This table](../RESULTS.md#smallest-output) has the files where it doesn't, and by how much. These differences are too small for the referee, so one more file where it does is a win even if the referee says "no gain", unless the output for all files together is larger.

**Code size and unsafe code (exact).** The library has nearly reached its limits, so whatever needs more code has to find it elsewhere first. 64 bytes less on x86-64 or 64-bit ARM are a win. `bench/symbols.py` shows where the bytes are.

<!-- cpus.py limits -->
The limits in bytes are 78,343 for `x86_64-unknown-linux-gnu`, 61,052 for `aarch64-unknown-linux-gnu`, 59,300 for `armv7-unknown-linux-gnueabihf`, 58,600 for `riscv64gc-unknown-linux-gnu`, 59,400 for `wasm32-unknown-unknown`. 167 lines are unsafe code: 88 in `mem`, 65 in `inflate/lanes_x86`, 8 in `cpu`, 6 in `prof`.
<!-- end -->

## Break it

An input whose output can't be read back, or that makes the library crash, hang, or give a different result because of what it has worked on before, is always a win, whatever the referee says about speed. Add a test that fails on `main`. [The tests](../tests/README.md) and [the fuzzers](../fuzz) show what gets tried already. Kinds of data that nobody has thought of are more useful than more time for the same fuzzers.

One case is open: compiled for `riscv64gc` with `-Ctarget-feature=+v`, levels 9 and 10 never finish. A fix is a win, and so is a small example that shows where the mistake is.

## Sequencing data

Faster DNA research is why this library exists. `bench/dna.py ~/bench-data` downloads 12 MB: FASTQ from two kinds of sequencers, and BAM. `ci/referee.py -c own -f ~/bench-data/dna/*` measures a change with them, or with files of your own. [The results](../RESULTS.md#sequencing-data) have the numbers of all three. The hardest is FASTQ from a NovaSeq, with only four different quality values, as newer sequencers write it:

- **Decompression (timed)**: 1 KB of it is 81 matches of 12 bytes on average, and 29 literals. Each look-up takes about 20 cycles. More symbols per look-up don't help there, so the matches have to get cheaper, especially those from far away.
- **Compression (exact)**: level 7's output is larger than level 6's, and level 9's is 0.7% larger than that of libdeflate + PRs -11. Level 1's output is 2.6% larger than that of libdeflate + PRs -1, and 3.9% larger on ARM.
