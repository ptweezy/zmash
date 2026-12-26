# zmash

A DEFLATE, zlib and gzip library in Rust.

## Goals

- Better compression ratios than all other libraries
- Faster than all other libraries
- Smaller binary than libdeflate, ISA-L and zlib, with its growth kept extremely limited
- Memory-safe
- As portable as possible, with all solutions applying as widely as possible on all CPUs

## Where it stands

**These are goals, not results. This is an early work in progress, and not ready for use.** What works today:

| Part | State |
|---|---|
| Decompression | Works for whole buffers and for streams in pieces, with preset dictionaries. On x86-64 CPUs with AVX2 and on 64-bit ARM, blocks of more than a few KB are decoded in ten places at once, except on small ARM cores like those of a Raspberry Pi 4 or 5 |
| Compression | Works for whole buffers and for streams in pieces, with flushes and preset dictionaries. There are levels 0 to 10. Level 0 stores the data, 1 to 3 are the fast ones, 4 to 8 look at every position for smaller output, 9 compares far more ways to write the data, and the output of 10 is nearly always the smallest of all levels, however long that takes |
| CRC-32 and Adler-32 | Work, with SIMD on x86-64 and 64-bit ARM, and with plain code on other CPUs |
| Binary size | The library has 78 KB of code and tables on x86-64 and 61 KB on 64-bit ARM, and it won't get larger: that is what libdeflate 1.25 has on x86-64, and what Ubuntu's libdeflate has on 64-bit ARM ([details](docs/design.md#the-library)) |

[The results](RESULTS.md) show how it does beside the best other libraries on each CPU, and [what to improve next](RESULTS.md#what-to-improve-next). [The design](docs/design.md) explains how it works, with first measurements of each part, and what is planned.

## Using it

```rust
use zmash::{Compressor, Decompressor, Format};

let compressed = Compressor::new(6).unwrap().compress_to_vec(Format::Gzip, b"hello");
let mut out = [0; 5];
Decompressor::new().decompress(Format::Gzip, &compressed, &mut out).unwrap();
assert_eq!(&out, b"hello");
```

Data that is too large for memory, or that arrives or is made bit by bit, can go through in pieces. `CompressWriter` compresses everything that is written to it, and `DecompressReader` decompresses files and everything else that is a reader:

```rust
use std::{fs::File, io, io::BufReader};
use zmash::{CompressWriter, DecompressReader, Format};

fn pack(from: &str, to: &str) -> io::Result<()> {
    let mut packed = CompressWriter::new(6, Format::Gzip, File::create(to)?).unwrap();
    io::copy(&mut File::open(from)?, &mut packed)?;
    packed.finish()?;
    Ok(())
}

fn unpack(from: &str, to: &str) -> io::Result<u64> {
    let packed = BufReader::new(File::open(from)?);
    io::copy(&mut DecompressReader::new(Format::Gzip, packed), &mut File::create(to)?)
}
```

Where there is no writer or reader, `StreamCompressor` and `StreamDecompressor` take the pieces as they come, and need no standard library. The first one also has flushes, for messages that have to arrive at once, and both have preset dictionaries.

It isn't on crates.io, so clone the repository to try it. It needs Rust 1.100 or newer, because recent versions can do more without unsafe code. It has no dependencies and works without the standard library. Unsafe code is denied by default, and the few modules that need some are listed in [src/lib.rs](src/lib.rs).

- `cargo test` builds and tests it. [What the tests do](tests/README.md)
- `cargo build --release -p zmash-capi` makes a C library out of it, with [this header](capi/include/zmash.h). That part needs unsafe code for C's pointers. Rust puts functions like `sqrt()` and `fmod()` of its own into every static library, so name `-lm` in front of `libzmash.a` if your program should get those of your system.
- `wasm/` makes [a package for JavaScript](wasm/README.md), with WebAssembly, for browsers, Node.js, Deno and Bun.
- `bench/` compares it with [other libraries](bench/README.md).

A project that has zmash as a dependency doesn't get the compiler settings of this repository. Without them, zmash is as fast, and only checksums of less than 300 bytes can take a few CPU cycles longer. But it takes more room: a program for x86-64 that compresses and decompresses grows by 106 KB instead of 84. For the smallest code, take the `[profile.release]` section of [Cargo.toml](Cargo.toml) and the `[build]` section of [.cargo/config.toml](.cargo/config.toml). With only the second one, it's 89 KB. All of this applies to every crate of your project, and a future compiler may refuse the options for LLVM.

## Licence

You can use it under the [Apache License, Version 2.0](LICENSE-APACHE), or under the [MIT licence](LICENSE-MIT), whichever you prefer.

Unless you explicitly state otherwise, any contribution that you intentionally submit for inclusion in this library, as defined in the Apache-2.0 licence, is licensed under both of them, without any additional terms or conditions.
