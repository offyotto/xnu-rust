//! Mechanical no_std candidate for XNU's eleven zlib translation units.
//!
//! This is not an activated native kernel replacement. Raw APIs retain C's
//! unsafe contracts and additionally require initialized allocation contents.
//! No native authenticated-callback ABI support is claimed.
#![no_std]
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals)]
#![allow(
    unused_assignments,
    unused_mut,
    dead_code,
    clashing_extern_declarations
)]
#![deny(static_mut_refs)]

#[cfg(target_vendor = "apple")]
compile_error!("XNU zlib candidate has no reviewed Apple callback/PAC ABI; native use is blocked");

pub mod adler32;
pub mod compress;
pub mod deflate;
pub mod infback;
pub mod inffast;
pub mod inflate;
pub mod inftrees;
pub mod trees;
pub mod uncompr;
pub mod z_crc32;
pub mod zutil;

/// Adler-32 of initialized bytes; large inputs are processed in u32-sized chunks.
pub fn adler32_bytes(mut initial: u32, bytes: &[u8]) -> u32 {
    if bytes.is_empty() {
        // SAFETY: the non-null slice pointer is never dereferenced for zero length.
        return unsafe { adler32::adler32(initial as _, bytes.as_ptr(), 0) } as u32;
    }
    for chunk in bytes.chunks(u32::MAX as usize) {
        // SAFETY: each chunk is a valid initialized byte slice of the passed length.
        initial =
            unsafe { adler32::adler32(initial as _, chunk.as_ptr(), chunk.len() as _) } as u32;
    }
    initial
}

/// CRC-32 of initialized bytes, preserving zlib's incremental checksum contract.
pub fn crc32_bytes(mut initial: u32, bytes: &[u8]) -> u32 {
    for chunk in bytes.chunks(u32::MAX as usize) {
        // SAFETY: each chunk is a valid initialized byte slice of the passed length.
        initial =
            unsafe { z_crc32::z_crc32(initial as _, chunk.as_ptr(), chunk.len() as _) } as u32;
    }
    initial
}

#[cfg(all(test, feature = "oracle"))]
extern crate std;
#[cfg(all(test, feature = "oracle"))]
mod tests;
