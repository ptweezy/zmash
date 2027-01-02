# Changes

What is new in each version, for people who use the library.

## Unreleased

- Level 10 is new. With SIMD instructions, it is 3 to 11 times as fast as before for large inputs, depending on the CPU and the data, and about 1.8 to 3.6 times as fast for up to 4 KB. Without AVX2 or NEON, it is 1.1 to 4 times as fast on average. Its output is 0.2 to 0.8% smaller on average, depending on the size of the input. For some tables of numbers or records and some repetitions, it is up to a fifth larger: mostly where less than 300 bytes are left, and for a few with counters, grids or steps of floating-point numbers also where many KB are left. It has at most 12 MB of memory in use, and no longer up to 49 MB.
- Without AVX2 or NEON, and in 32-bit programs for x86, level 9 is 1.4 to 6 times as fast on average, and its output is 0.3 to 0.7% smaller. For a few tables of records, it is up to 40% larger.
- Data that only repeats a few bytes, such as zeros, can take longer than before. At level 10 with AVX2 or NEON, that is only so for a few KB of it: from 1 to 8 KB, it takes up to 1.6 times as long on a Ryzen 7 9800X3D and on CPUs from Apple, and up to 1.9 times on a Cortex-A72. Without these instructions, levels 9 and 10 take up to 4 times as long for 1 to 10 KB of such data. Without any SIMD, they take up to 9 times as long for up to 8 KB, and up to 5 times for more. Some messages of 60 to 130 bytes that hardly compress take up to twice as long with AVX2, and 2.5 times without it, but on average, such messages take 20 to 45% less time.
- As a dependency of another project, which doesn't get the compiler settings of this repository, levels 1 to 3 take up to 14% less time on x86-64 with AVX2.
- Needs less memory. For 1 MB of data on x86-64, levels 1 to 8 ask for 22 to 42% less and have 11 to 18% less of it in use, and level 9 asks for 5.6 MB instead of 12.4. Decompression in one go has half as much in use there, and in pieces, 17% less.
- The library is larger: it has 93 KB of code and read-only data on x86-64 instead of 78, and 78 KB on 64-bit ARM instead of 61. Most of that is level 10. A Rust program for x86-64 that compresses and decompresses grows by 132 KB instead of 109, and by 101 instead of 85 with the compiler settings of this repository.
- Decompression takes less time in WebAssembly and on 64-bit ARM CPUs without SHA-3 instructions, such as the Cortex-A72 and A76, if there is room for 33 KB of output or more, and at least 3 KB of compressed data, or 2 KB in WebAssembly. Files of 1 MB take 30% less on a Raspberry Pi 5, 31% less on a Raspberry Pi 4, and 28% less with Node.js on an M1. Some data takes longer, such as a small table whose rows are nearly the same: mostly up to a quarter, and up to 45% at worst.

## 0.0.3 (2026-12-27)

- Level 9 is about 10% faster with large inputs. It finds matches with tables for eight lengths of strings, and has at most 5.1 MB of memory in use.
- The interface is the same as in 0.0.2. It can still change before version 1.0.

## 0.0.2 (2026-12-26)

- Has an interface for C, and comes as a C library for almost every platform that Rust knows. The list of platforms says for each whether it was tested on a real CPU, in an emulator, or not at all.
- Comes as a package for JavaScript, with WebAssembly, for browsers, Node.js, Deno and Bun.
- Every version is a release on GitHub, too, with ready-made files for all platforms, the crate, checksums, and a proof for each file that GitHub's machines have built it from this source.
- Levels 1, 2 and 9 and the decompressor have new inner loops, and levels 3 to 8 give messages from 64 bytes on codes of their own where that makes them smaller. [The results](https://github.com/ptweezy/zmash/blob/main/RESULTS.md) say how fast each level is beside other libraries.
- Low memory use is one of the goals. The results also have how much memory each level and the decompressor have in use, beside other libraries.
- `bench/contribute.sh` measures all of this on your computer, for a CPU that isn't in the results yet.

## 0.0.1 (2026-12-26)

An early version, only for Rust. Its interface and what each level does can still change.

- Decompresses DEFLATE, zlib and gzip data that is in memory as a whole or comes in pieces (`StreamDecompressor`), also with preset dictionaries.
- Compresses such data at ten levels, as a whole or in pieces (`StreamCompressor`), with flushes and preset dictionaries.
- `CompressWriter` and `DecompressReader` do both for everything that is written or read.
- Computes CRC-32 and Adler-32 checksums.
- Needs no other library, and works without Rust's standard library.
