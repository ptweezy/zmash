//! A small program for sizes.py. It has one of the libraries, or none, and turns its input into zlib data (feature "c"),
//! back again ("d"), or either of them.
//!   size c LEVEL <data >stream, size d SIZE <stream >data
#![allow(dead_code, unused_variables)] // what is needed depends on the features
use std::io::{stdin, stdout, Read, Write};

#[cfg(feature = "zmash")]
mod library {
    use zmash::{Compressor, Decompressor, Format};
    pub fn pack(data: &[u8], level: usize) -> Vec<u8> {
        Compressor::new(level as u32).unwrap().compress_to_vec(Format::Zlib, data)
    }
    pub fn unpack(data: &[u8], size: usize) -> Vec<u8> {
        let mut out = vec![0; size];
        Decompressor::new().decompress(Format::Zlib, data, &mut out).unwrap();
        out
    }
}
#[cfg(feature = "miniz_oxide")]
mod library {
    pub fn pack(data: &[u8], level: usize) -> Vec<u8> {
        miniz_oxide::deflate::compress_to_vec_zlib(data, level as u8)
    }
    pub fn unpack(data: &[u8], size: usize) -> Vec<u8> {
        miniz_oxide::inflate::decompress_to_vec_zlib_with_limit(data, size).unwrap()
    }
}
#[cfg(feature = "zlib-rs")]
mod library {
    use zlib_rs::{compress_bound, compress_slice, decompress_slice, DeflateConfig, InflateConfig};
    pub fn pack(data: &[u8], level: usize) -> Vec<u8> {
        let mut out = vec![0; compress_bound(data.len())];
        compress_slice(&mut out, data, DeflateConfig::new(level as i32)).0.to_vec()
    }
    pub fn unpack(data: &[u8], size: usize) -> Vec<u8> {
        let mut out = vec![0; size];
        decompress_slice(&mut out, data, InflateConfig::default()).0.to_vec()
    }
}
#[cfg(feature = "fdeflate")]
mod library {
    pub fn pack(data: &[u8], level: usize) -> Vec<u8> {
        fdeflate::compress_to_vec_with_level(data, level as u8)
    }
    pub fn unpack(data: &[u8], _: usize) -> Vec<u8> {
        fdeflate::decompress_to_vec(data).unwrap()
    }
}
#[cfg(feature = "zune-inflate")]
mod library {
    pub fn pack(_: &[u8], _: usize) -> Vec<u8> {
        Vec::new() // it only decompresses
    }
    pub fn unpack(data: &[u8], _: usize) -> Vec<u8> {
        zune_inflate::DeflateDecoder::new(data).decode_zlib().unwrap()
    }
}
#[cfg(feature = "sirocco")]
mod library {
    use sirocco::{deflate::Level, Format};
    pub fn pack(data: &[u8], level: usize) -> Vec<u8> {
        sirocco::compress(Format::Zlib, Level::new(level as u8), data)
    }
    pub fn unpack(data: &[u8], size: usize) -> Vec<u8> {
        sirocco::decompress(Format::Zlib, data, size).unwrap()
    }
}
#[cfg(feature = "zenflate")]
mod library {
    pub fn pack(data: &[u8], level: usize) -> Vec<u8> {
        zenflate::zlib_compress(data, zenflate::CompressionLevel::new(level as u32)).unwrap()
    }
    pub fn unpack(data: &[u8], size: usize) -> Vec<u8> {
        zenflate::zlib_decompress(data, size).unwrap()
    }
}
#[cfg(feature = "lastpng-deflate")]
mod library {
    use lastpng_deflate::{compress, Level, Options};
    pub fn pack(data: &[u8], level: usize) -> Vec<u8> {
        let levels = [Level::Ultrafast, Level::Fast, Level::Balance, Level::High, Level::Extra, Level::MaxEffort];
        compress(data, levels[level - 1], Options::default())
    }
    pub fn unpack(_: &[u8], _: usize) -> Vec<u8> {
        Vec::new() // it only compresses
    }
}
#[cfg(feature = "zflate")]
mod library {
    use zflate::{zlib_compress_bound, CompressionLevel, Compressor, Decompressor};
    pub fn pack(data: &[u8], level: usize) -> Vec<u8> {
        let mut out = vec![0; zlib_compress_bound(data.len())];
        let size = Compressor::new(CompressionLevel::new(level as u8).unwrap()).zlib_compress(data, &mut out).unwrap();
        out.truncate(size);
        out
    }
    pub fn unpack(data: &[u8], size: usize) -> Vec<u8> {
        let mut out = vec![0; size];
        Decompressor::new().zlib_decompress(data, &mut out).unwrap();
        out
    }
}
#[cfg(feature = "ferroflate")]
mod library {
    pub fn pack(data: &[u8], level: usize) -> Vec<u8> {
        ferroflate::zlib(data, level as u8)
    }
    pub fn unpack(data: &[u8], size: usize) -> Vec<u8> {
        ferroflate::unzlib(data, size).unwrap()
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (number, mut data) = (args[2].parse::<usize>().unwrap(), Vec::new());
    stdin().read_to_end(&mut data).unwrap();
    let out = match args[1].as_str() {
        #[cfg(feature = "c")]
        "c" => library::pack(&data, number),
        #[cfg(feature = "d")]
        "d" => library::unpack(&data, number),
        _ => data,
    };
    stdout().write_all(&out).unwrap();
}
