# Targets

Where zmash is weakest today, and what could help. Everything here is a number that a script can check. [AGENTS.md](../AGENTS.md) has the steps from a target to a pull request, for agents and for people, and [the referee](../ci/referee.py) says whether a change is a win.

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

## Ideas that look promising

None of this is in the library. The numbers come from experiments and can be a bit different in the newest version, so measure first. Measure decompression with files of 4 MB, too: decoding the same 1 MB again and again trains the CPU's branch predictor, which makes it 11 to 17% faster on Zen 5 than with new data. [The design](design.md#how-it-works) explains the names of its parts, and has [some larger plans](design.md#what-is-planned), too.

1. **Half of the list of tokens at levels 1 to 3 (exact).** Levels 4 to 8 only fill half of it, see `learns` in src/deflate/block.rs. The others would need 92 to 96 KB less for 1 MB, for up to 0.1% more output and up to 0.8% more time.
2. **Better sums for the hashes at levels 5 to 8 (exact).** 0.06 to 0.1% less output with the files of the Silesia corpus (0.6 to 0.7% with `mr`), and 0.02 to 0.03% with other kinds of data, for one more multiplication in `hashes` (src/deflate/middle/find.rs). In a simple form, that takes 171 bytes more on x86-64 and 229 on 64-bit ARM, which have to come from elsewhere. For 4 bytes, it adds up the 16-bit numbers that start at bytes 0, 2 and 1, multiplied by 53473, 12635 and 14055. For 5 bytes: 0, 2, 3, 1 and 31225, 57549, 25013, 33345. For 6 bytes: 0, 2, 4, 1 and 43199, 5209, 60805, 31613. For 7 bytes: 0, 2, 5, 3 and 31285, 45741, 37351, 27947.
3. **Header and codes as one shortest path at levels 9 and 10 (exact).** A search over the code lengths that also knows what the header costs: 0.9% less output with 512 bytes, 0.6% with 1 KB, 0.13% with 4 KB. Its time hasn't been measured.
4. **Noise at level 9 (exact).** If each byte value is 0.618 times as common as the one before, 1 to 4 KB get 6 to 10% larger than with libdeflate + PRs -11. First prices that count how often each byte comes bring that down to 1 to 4%, for 176 bytes of code on x86-64 and 96 on ARM.
5. **One table for all lengths at level 9 up to 32 KB (exact and timed).** Such an input is a single region. 18% faster on a Cortex-A76, 5% on a Core i5-12400T, 1% on the M1 and M4, 1.5 MB less memory, 0.02% more output. Up to 4 KB, not fetching memory ahead brings 5% more on the first two.
6. **The finder for long matches at level 1 from the start (exact and timed).** XML gets 38% smaller, and from 6% slower on the M4 to 35% faster on a Cortex-A76. The finder needs 56 KB instead of 120, but also 640 bytes of code on x86-64 and 480 on ARM, and in the form that has been measured, the same file gets 0.8% larger at level 6 and 2.1% at level 8.
7. **Lanes on the Cortex-A76 and similar CPUs (timed).** `Loop::cpu()` asks for the instructions for SHA-3 there. With those for dot products instead, files decompress 1.14 times as fast, and 64 KB 1.08 times. It costs 122 KB of memory, and one file (osdb) gets 5% slower. The Cortex-A55 has these instructions, too, but nobody has measured it.
8. **Blocks that decompress faster at levels 4 to 9 (timed).** Blocks are cut by size alone. With a price for the decoder's time, 670 bits for a block and 3.4 for each symbol in its codes, zmash's own output decompresses 1 to 2% faster at level 6 and 6 to 7% at level 9, and is at most 0.04% larger. The referee only decompresses streams of zlib, so it needs a case for this.
9. **Less memory for decompression (exact).** In pieces: decoding the input where it is, without a copy, and a smaller window save 90 KB. But pieces of 5 to 8 KB take 2 to 3% more time on a Core i5-12400T, which a copy of pieces up to 16 KB may avoid, and all of them 3 to 5% on a Cortex-A72. In one go: a ring of short segments for the records would save 100 to 140 KB, for 5 to 11% more time.
10. **Fewer steps at level 1 (timed).** Checking the room for the output once for many groups of tokens can bring up to 3.5%, collecting only the hits that get chosen 2%, and codes that stay the same for several pieces 4%, with 192 KB less memory.

## Ideas that don't pay

Experiments or calculations show that each of these loses, so trying one again only makes sense with a new reason to expect a different result.

**Decompression**

- **Decoding from all 64 bits of a word at once with AVX-512**: only 5.5 of the 64 results count, and it takes 25 to 30 vector instructions to do what the lanes do in 11 cycles.
- **More than two symbols per table entry**: with 12 bits, a look-up gives 1.22 symbols either way.
- **Another size than 12 bits for the large table**: 11 bits take up to 5% more time. With 13, building the table costs what the look-ups save.
- **Lanes for blocks of 1 KB**: the tables for them take 35 to 38% more time to build.
- **A loop without branches for small ARM cores**: wrong guesses go from 58 per KB to 8, but the time stays the same on a Cortex-A76, and grows by 6% on a Cortex-A72, even in assembly.
- **Two parts of the records replayed at the same time**: 34% of the matches need bytes that don't exist yet.
- **Offsets that are ready in the records**: the replay gets 11 to 15% faster, the lanes 15 to 30% slower.
- **Less room for the records, with the same rounds**: on Zen 5, 12% slower with half of the 163 KB, and 15% with a quarter.
- **Two blocks of a BAM file at once in one thread**: from 10% slower on a Cortex-A72 to 8% faster on a Cortex-A76, in a loop that is much slower than the library's.
- **Lanes in WebAssembly**: 24 to 27% slower in V8, and 11 KB larger.
- **Headers of small blocks with fewer instructions**: for a block of 1 KB, the header takes 7,900 of the 31,700 instructions, 51 for each code length. With half of them, or with SIMD that decodes at every place of the header at once, it takes as long as before on a Core i5-12400T, up to 9% longer on the M4, and up to 7% less time on a Cortex-A76, where that is 2% of the whole. Each code length waits for the counters that the one before has changed.
- **Looking up both successors of a symbol in front of the branch**: with 1 KB, the loop takes as long as before on a Core i5-12400T, 7% longer on the M4, and 15% on a Cortex-A76. **The look-ups of four symbols in front of the output of the last four**: 26 to 75% longer.
- **Table entries for eight symbols at once**: 9% fewer instructions with 1 KB, but building the tables takes 60% longer on the M4.
- **Asking for the input of the next round ahead of time**: 6% faster on Zen 5 if nothing is in the cache, 8% slower on the M4.
- **Two parts of a block at once for 1 KB**: 13 to 21% faster, but for 2,000 to 3,500 bytes of code.

**Levels 1 to 3**

- **Choosing which positions get stored (minimizers, syncmers)**: storing all of them only makes the output 0.6% smaller.
- **Groups of four tokens in the writer**: in XML, 58% of them don't fit into 64 bits. Of groups of three, 29% don't.
- **Codes of the pieces before, without counting**: at most 9.4% less time, but 1.2 to 1.5% more output (mozilla: 5.3%).
- **A set of ready-made codes for small messages**: 3.5 to 15% smaller, but decompression takes 2 to 2.5 times as long.
- **Batches of 8 KB**: 10% slower on the M4.
- **Larger samples or exact counts for the codes of level 1**: 0.2 to 0.3% less output, for 2 to 13% more time. **The counts of the block before** as a start make it 0.04 to 0.24% larger.
- **No codes for bytes from 128 on where a piece has none**: 0.09 to 0.15% less output at level 1, for 2% more time.

**Levels 4 to 8**

- **Hash chains, or two places per table entry, instead of one more round**: 0.93% and 0.64% less output, for the time in which the round brings 1.05%.
- **Later rounds only for positions that have no long match yet**: 6 to 12% slower.
- **The cheaper instead of the longer candidate**: up to 0.8% more output.
- **Long matches as usual candidates of each position**: up to 2.2% more output, and 28% with nci.
- **The best possible borders of blocks**: 0.10 to 0.16% less output. Parts that know what comes after them: 0.06%.

**Levels 9 and 10**

- **Fewer than 8 tables at level 9**: tables of numbers get larger, records of 16 bytes by up to 4.7%. **Comparing a byte for the lengths that have a table, too**: 15% slower, and nothing gets smaller.
- **One pass at level 9**: 0.57% more output with 4 KB. Above 64 KB, the first pass only sees an eighth of the input, so there is at most 3% of the time to save. **Three passes**: less than 0.1% less output.
- **Fractional prices, soft counts, momentum between the rounds of level 10**: no gain, or twice the work for more output.

**Code size**

- **Switches of the compiler**: of about 90, only two make the code clearly smaller, and both are risky. Optimizing everything for size makes it larger.
- **One start for both versions of Adler-32 on ARM**: 292 bytes less, but 8 to 27% slower with 16 to 300 bytes on the M4.
