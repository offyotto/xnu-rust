//! Allocation-free kernel support, migrated against the pinned public XNU tree.
//!
//! This crate is not a kernel image. See `README.md` for exact coverage and
//! source provenance. C-reference tests are an opt-in host-only oracle.
#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]

pub mod bytes;
pub mod queue;
pub mod version;

#[cfg(feature = "kext-version-ffi")]
pub mod kext_version_ffi;
