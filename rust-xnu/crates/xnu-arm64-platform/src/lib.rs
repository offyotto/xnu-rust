// Portions derived from Apple XNU; see ../NOTICE and root APPLE_LICENSE.
//! ARM64 exception decoding, page-table geometry, and boot physical aperture.
//!
//! These are the integer-only portions selected by the opt-in production C
//! adapters. CPU context, permission enforcement, locking, and panic stay in XNU.
#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]

pub mod aperture;
pub mod fault;
mod ffi;
pub mod geometry;
