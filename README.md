<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/logo-dark.svg">
    <img alt="zmash" src="docs/logo.svg" width="566">
  </picture>
</p>

# zmash

A DEFLATE, zlib and gzip library in Rust.

## Goals

These three never end. When one is reached everywhere, the next step takes its place. New designs have to get there, and [donated inference](#donate-inference) helps to find them:

- **Output:** smaller than with any other library, for every single file
- **Speed:** at least twice as fast as every other library with output as small, at every level and size, and in decompression
- **Memory:** at most half of what other libraries need for output as small

These stay as they are:

- Smaller binary than libdeflate and zlib, with its growth kept extremely limited
- Memory-safe
- As portable as possible, with all solutions applying as widely as possible on all CPUs

[The results](RESULTS.md#what-to-improve-next) show how close the goals are, and [the targets](docs/targets.md) what to work on next.

## Direct Comparisons at Every Level

Speed and output size of every level with files of 1 MB, and the speed of decompression from 64 bytes to 1 MB. Higher is faster, and the scale for the speed is logarithmic. For compression, further to the right is smaller.

<!-- cpus.py average -->
The average of all 15 CPUs, in which each one counts the same (geometric mean):

<picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/ptweezy/zmash/main/docs/average-dark.svg"><img alt="Average of all CPUs: speed and ratio of every level, and speed of decompression for each size, of zmash and other libraries" src="docs/average.svg"></picture>
<!-- end -->

Compression on four of these CPUs:

<!-- cpus.py levels -->
<picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/ptweezy/zmash/main/docs/levels-dark.svg"><img alt="Speed and ratio of every level of zmash and other libraries, with a chart for each CPU" src="docs/levels.svg"></picture>
<!-- end -->

"libdeflate + PRs" is libdeflate with all open pull requests that make it faster, which no release has.

See [the results](RESULTS.md#direct-comparisons-at-every-level) for eleven more CPUs, decompression, small inputs and checksums, and what is still slower than in other libraries. [The design](docs/design.md) explains how it works.

## Benchmark your CPU

The results only cover the CPUs at hand. If you have another one, please add it:

```sh
git clone https://github.com/ptweezy/zmash && cd zmash
bench/contribute.sh
```

It shows how zmash does on your computer, and writes a text file for [this form](https://github.com/ptweezy/zmash/issues/new?template=benchmark.yml). It needs Linux, WSL or macOS, with Rust 1.100, Python 3.9, git, cmake, make, and clang or gcc. On x86, nasm lets ISA-L take part. It asks before it downloads the other libraries and the test data, installs nothing, and sends nothing.

These are missing most:

- Apple M2, M3 and M5
- AMD Zen 2, and Zen 3 and Zen 4 in desktops and laptops
- Intel N100, Lunar Lake and Arrow Lake
- Snapdragon X, AWS Graviton 2 and 3, and other 64-bit ARM boards

## Donate inference

Is some of your AI plan left over this week? Paste this into your coding agent:

```text
Help make zmash, a compression library, better. Clone https://github.com/ptweezy/zmash,
read AGENTS.md there, and follow it: pick one open target, and work on it until
ci/referee.py says that your change is a win, or until you have no good idea left.
Then take the next one. After 3 hours, stop and show me all results. Work only in
that clone and in ~/bench-data, the folder for the test data. Ask me before you
download, install or post anything else.
```

Most goals of this project are numbers that a script can check, so your agent can tell by itself whether a change helps. [The referee](ci/referee.py) tests it, measures it beside `main`, and writes the text for the pull request. GitHub's machines then repeat that on other CPUs.

[The open targets](docs/targets.md) are the places where zmash is weakest today. That page also has ideas that look promising, and others that don't pay. Targets about output size, code size and memory don't need a quiet computer, so an agent in the cloud can work on them, too. Attempts without success help as well: there is [a form](https://github.com/ptweezy/zmash/issues/new?template=tried.yml) for them.

## Download

Each version is on [GitHub](https://github.com/ptweezy/zmash/releases) and on [crates.io](https://crates.io/crates/zmash). A release on GitHub has files for:

- **Rust**: the same crate as on crates.io, where `cargo add zmash` takes it from.
- **C and C++**: a package for each of about 300 platforms, among them Linux, Windows, macOS, the BSDs, and CPUs without an operating system. It has the header, a static library and mostly a shared one, and files for pkg-config and CMake.
- **JavaScript**: a package with WebAssembly that `npm install` takes by its address.
- **Swift and Xcode**: an XCFramework for all of Apple's systems.
- **Android**: a package for Gradle, with both libraries for all CPUs.

The text of each release has links to the most common ones. It also says how each platform was tested, and how to check that a file was built from this source.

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

It is an early version, and its interface can still change. It needs Rust 1.100 or newer, because recent versions can do more without unsafe code. It has no dependencies and works without the standard library. Unsafe code is denied by default, and the few modules that need some are listed in [src/lib.rs](src/lib.rs).

- `cargo test` builds and tests it. [What the tests do](tests/README.md)
- `cargo build --release -p zmash-capi` makes a C library out of it, with [this header](capi/include/zmash.h). That part needs unsafe code for C's pointers. Rust puts functions like `sqrt()` and `fmod()` of its own into every static library, so name `-lm` in front of `libzmash.a` if your program should get those of your system.
- `wasm/` makes [a package for JavaScript](wasm/README.md), with WebAssembly, for browsers, Node.js, Deno and Bun.
- `bench/` compares it with [other libraries](bench/README.md).

A project that has zmash as a dependency doesn't get the compiler settings of this repository. Without them, zmash is as fast, and only checksums of less than 300 bytes can take a few CPU cycles longer. But it takes more room: a program for x86-64 that compresses and decompresses grows by 106 KB instead of 84. For the smallest code, take the `[profile.release]` section of [Cargo.toml](Cargo.toml) and the `[build]` section of [.cargo/config.toml](.cargo/config.toml). With only the second one, it's 89 KB. All of this applies to every crate of your project, and a future compiler may refuse the options for LLVM.

## Contributing

AI-assisted contributions are welcome, and [AGENTS.md](AGENTS.md) tells agents how to make them. But this project doesn't accept commits with a "Co-Authored-By" line, or one like it, that names the agent, because it doesn't want to advertise specific agents. [A check](ci/commits.py) looks for such lines in every pull request.

## Motivation

- Speeding up DNA research. Sequencing data is mostly stored and exchanged in formats that use DEFLATE, such as gzipped FASTQ files and BAM, so many of the programs that work with it spend time on compressing and decompressing.
- Doing the same work with less energy and hardware, especially now that AI makes both more expensive.

## License

You can use it under the [Apache License, Version 2.0](LICENSE-APACHE), or under the [MIT license](LICENSE-MIT), whichever you prefer.

Unless you explicitly state otherwise, any contribution that you intentionally submit for inclusion in this library, as defined in the Apache-2.0 license, is licensed under both of them, without any additional terms or conditions.
