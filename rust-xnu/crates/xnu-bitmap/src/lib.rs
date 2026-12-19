//! Bit operations and caller-owned bitmaps used by the XNU kernel.
//!
//! The [`bits`] and [`bitmap`] modules preserve the bit numbering, scan order,
//! padding semantics and atomic return values of `osfmk/kern/bits.h`.
//! [`bitstring`] preserves the byte representation and inclusive ranges in
//! `bsd/sys/bitstring.h`. No native allocator or platform headers are required.
//!
//! Slice bounds and ranges are checked before mutation. Empty maps are defined
//! safely even where the original C requires a nonempty allocation. A bitmap
//! is not a synchronization primitive: use its atomic API or external locking
//! when multiple execution contexts access the same storage.
#![no_std]
#![forbid(unsafe_code)]

#[cfg(feature = "alloc")]
extern crate alloc;

pub mod bitmap;
pub mod bits;
pub mod bitstring;

/// A checked replacement for a C precondition violation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    /// The caller's storage does not contain the requested number of units.
    StorageTooSmall { required: usize, actual: usize },
    /// The index is not represented by the supplied storage or scalar.
    IndexOutOfBounds,
    /// An inclusive range is reversed, or a scalar field is outside its word.
    InvalidRange,
}

pub type Result<T> = core::result::Result<T, Error>;

pub(crate) fn require_len(actual: usize, required: usize) -> Result<()> {
    if actual < required {
        Err(Error::StorageTooSmall { required, actual })
    } else {
        Ok(())
    }
}
