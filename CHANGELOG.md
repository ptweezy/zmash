# Changes

What is new in each version, for people who use the library.

## Unreleased

## 0.0.4 (2027-01-02)

- **Faster:** level 9 takes 10 to 28% less time for up to 1 KB, and 3 to 12% less for 256 KB. Decompression takes up to 8% less in pieces, and on Apple's CPUs 4 to 6% less in one go from 16 KB on.
- **Less memory:** for 1 MB on x86-64, levels 1 to 8 ask for 22 to 42% less, level 9 for 5.6 MB instead of 12.4, and decompression in one go has half as much in use.
- The interface is the same as in 0.0.3.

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
