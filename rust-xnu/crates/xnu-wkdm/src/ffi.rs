// SPDX-License-Identifier: APSL-2.0
//! Opt-in migration ABI. These symbols are not linked into the Apple kernel by
//! this crate. The upstream build must select exactly one implementation.
//!
//! Compressors preserve `-1`/`0`/positive-byte-count returns. A uniform page's
//! value is still read from the source by the VM caller. Decoders have the legacy
//! void return: valid streams decode normally; invalid streams leave output
//! unchanged. Rust callers should use the checked API to receive errors.
//! Because these adapters form Rust slices, output/scratch bytes must already
//! be initialized. This is stronger than native C writable-buffer semantics;
//! native activation needs an initialization proof or a raw/MaybeUninit adapter.

use crate::{Profile, compress, decompress};
use core::slice;

unsafe fn compress_raw(
    source: *const u32,
    destination: *mut u32,
    scratch: *mut u32,
    budget: u32,
    profile: Profile,
) -> i32 {
    if source.is_null() || destination.is_null() || scratch.is_null() {
        return -1;
    }
    // SAFETY: the unsafe caller supplies initialized, aligned, disjoint live
    // input/output/scratch regions of the exact profile extents; writable
    // regions are exclusive for this call, as required by the slice adapters.
    let (input, output, temporary) = unsafe {
        (
            slice::from_raw_parts(source, profile.words()),
            slice::from_raw_parts_mut(destination.cast::<u8>(), profile.max_encoded_bytes()),
            slice::from_raw_parts_mut(scratch.cast::<u8>(), profile.scratch_bytes()),
        )
    };
    compress(input, output, temporary, budget, profile).map_or(-1, |result| result.upstream_size())
}

unsafe fn decompress_raw(source: *const u32, destination: *mut u32, bytes: u32, profile: Profile) {
    if source.is_null() || destination.is_null() {
        return;
    }
    // SAFETY: the unsafe caller supplies initialized, aligned, disjoint live
    // input/output/scratch regions of the exact profile extents; writable
    // regions are exclusive for this call, as required by the slice adapters.
    let (input, output) = unsafe {
        (
            slice::from_raw_parts(source.cast::<u8>(), bytes as usize),
            slice::from_raw_parts_mut(destination, profile.words()),
        )
    };
    let _ = decompress(input, output, profile);
}

macro_rules! define_abi {
    ($compress:ident, $decompress:ident, $profile:expr) => {
        /// Original WKdm compression ABI; see the module-level conventions.
        ///
        /// # Safety
        /// `source` must point to one readable, aligned page of `u32`s for this
        /// profile. `destination` must point to initialized writable storage of at least
        /// `Profile::max_encoded_bytes()` bytes. `scratch` must point to writable
        /// initialized storage of at least one page. The three regions must not overlap and
        /// must remain valid for this entire call. The caller serializes access.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $compress(
            source: *const u32,
            destination: *mut u32,
            scratch: *mut u32,
            budget: u32,
        ) -> i32 {
            // SAFETY: the unsafe export caller guarantees aligned initialized page/
            // stream input and disjoint initialized exclusive output/scratch buffers
            // of the documented profile extents, alive and serialized for the call.
            unsafe { compress_raw(source, destination, scratch, budget, $profile) }
        }

        /// Original WKdm decompression ABI; scratch is no longer needed.
        ///
        /// # Safety
        /// `source` must point to `bytes` readable bytes comprising the complete
        /// compressed stream. `destination` must point to one writable, aligned
        /// initialized page of `u32`s for this profile. These two regions must not overlap and
        /// must remain valid for the call. The caller serializes access. The
        /// `scratch` argument is unused and may be null.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $decompress(
            source: *const u32,
            destination: *mut u32,
            _scratch: *mut u32,
            bytes: u32,
        ) {
            // SAFETY: the unsafe export caller guarantees aligned initialized page/
            // stream input and disjoint initialized exclusive output/scratch buffers
            // of the documented profile extents, alive and serialized for the call.
            unsafe { decompress_raw(source, destination, bytes, $profile) }
        }
    };
}

define_abi!(WKdm_compress_new, WKdm_decompress_new, Profile::X86_64_4K);
define_abi!(WKdm_compress_4k, WKdm_decompress_4k, Profile::Arm64_4K);
define_abi!(WKdm_compress_16k, WKdm_decompress_16k, Profile::Arm64_16K);
