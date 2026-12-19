// Copyright (c) 2016-2016 Apple Inc. All rights reserved.
// Rust implementation derived from XNU's raw LZ4 codec; see ../NOTICE.
#![no_std]
#![cfg_attr(not(feature = "ffi"), forbid(unsafe_code))]

//! XNU's raw LZ4 codec with caller-owned buffers and scratch.
//!
//! The encoder preserves the pinned x86_64 C encoder's match selection,
//! 32-byte expansion granularity and 128-byte budget margin. The same portable
//! implementation runs on other targets; ARM64 assembly may choose a different
//! but interoperable encoding. No framing, allocation, SIMD, or kernel globals.
//! Output beyond the returned byte count is not part of the stream.

mod decode;
mod encode;
#[cfg(feature = "ffi")]
pub mod ffi;

pub use decode::{
    DecodeError, DecodeErrorKind, DecodeProgress, DecodeStop, decode, decode_with_history,
};
pub use encode::{
    EncodeError, EncodeOptions, EncodeProgress, EncodeStop, Encoder, HashEntry, HashTable, encode,
    encode_with_options,
};

/// Constants from `osfmk/vm/lz4_constants.h`.
pub const HASH_BITS: u32 = 10;
pub const HASH_ENTRIES: usize = 1 << HASH_BITS;
pub const HASH_MULTIPLY: u32 = 2_654_435_761;
pub const HASH_SHIFT: u32 = 32 - HASH_BITS;
pub const SAFETY_MARGIN: usize = 128;
pub const DISTANCE_BOUND: usize = 65_536;
/// Maximum source block used by the original raw buffer encoder.
pub const BLOCK_SIZE: usize = 0x7fff_f000;
pub const ENCODE_SCRATCH_SIZE: usize = core::mem::size_of::<HashTable>();
pub const DECODE_SCRATCH_SIZE: usize = 0;

/// Sufficient destination length for a nonempty input encoded as one block.
/// Includes XNU's internal output margin, not just LZ4 wire overhead.
/// Multi-block inputs may fail the original codec's trailing-literal rule.
pub const fn encode_bound(input_size: usize) -> Option<usize> {
    if input_size == 0 {
        return Some(0);
    }
    let extension = if input_size < 15 {
        0
    } else {
        (input_size - 15) / 255 + 1
    };
    match input_size.checked_add(extension) {
        Some(n) => n.checked_add(SAFETY_MARGIN + 2),
        None => None,
    }
}
