# Changes

What is new in each version, for people who use the library.

## Unreleased

- Has an interface for C, and comes as a C library for almost every platform that Rust knows. The list of platforms says for each whether it was tested on a real CPU, in an emulator, or not at all.
- Comes as a package for JavaScript, with WebAssembly, for browsers, Node.js, Deno and Bun.

## 0.0.1 (2026-12-26)

An early version, only for Rust. Its interface and what each level does can still change.

- Decompresses DEFLATE, zlib and gzip data that is in memory as a whole or comes in pieces (`StreamDecompressor`), also with preset dictionaries.
- Compresses such data at ten levels, as a whole or in pieces (`StreamCompressor`), with flushes and preset dictionaries.
- `CompressWriter` and `DecompressReader` do both for everything that is written or read.
- Computes CRC-32 and Adler-32 checksums.
- Needs no other library, and works without Rust's standard library.
