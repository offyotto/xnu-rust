//! Private original-entry bridge for `libkern/OSKextVersion.c`.
//! No heap, locks, native service hooks or unbounded C-string scan.
#![deny(unsafe_op_in_unsafe_fn)]

#[cfg(not(target_pointer_width = "64"))]
compile_error!("native kext version candidate has no reviewed non-LP64 ABI");

use crate::version::{self, KextVersion, MAX_LENGTH};
use core::{ffi::c_char, ptr};

/// Parse using the original native readable-prefix behavior and grammar.
/// Null is accepted and returns -1, just as the original native function.
///
/// # Safety
/// A nonnull input must provide immutable readable bytes through every prefix
/// byte examined by the original `OSKextParseVersionString` grammar. Normally
/// this is a NUL-terminated string; parsing stops at invalid syntax, whitespace
/// or NUL and does not read the ignored tail. The storage must remain alive and
/// cannot be mutated concurrently. No pointer or borrow is retained.
#[no_mangle]
pub unsafe extern "C" fn xnu_kext_parse_version(input: *const c_char) -> KextVersion {
    if input.is_null() {
        return version::INVALID;
    }
    version::parse_with_reader(|position| {
        // SAFETY: the caller supplies the readable prefix, and the shared parser
        // requests only positions needed to decide the original bounded grammar.
        unsafe { input.add(position).read() as u8 }
    })
}

/// Format without making a Rust reference to potentially uninitialized C data.
/// Return an explicit uint8 0/1; the native entry converts it to its own Boolean.
///
/// # Safety
/// If nonnull and `length >= MAX_LENGTH`, the output must be exclusively
/// writable for exactly `length` bytes (it need not be initialized). It must
/// remain alive through the call. Short or null outputs are not touched.
#[no_mangle]
pub unsafe extern "C" fn xnu_kext_format_version(
    version: KextVersion,
    output: *mut c_char,
    length: u32,
) -> u8 {
    if output.is_null() || (length as usize) < MAX_LENGTH {
        return 0;
    }
    // A fixed initialized scratch buffer reuses the safe formatter without
    // imposing Rust's initialized-slice contract on a native output buffer.
    // Its complete prefix, including residual bytes after an invalid-stage
    // overwrite, is copied so every native output byte is preserved.
    let mut scratch = [0_u8; MAX_LENGTH];
    let formatted = version::format_into(version, &mut scratch);
    debug_assert!(formatted);
    // SAFETY: caller promises length writable bytes; MAX_LENGTH <= length,
    // pointer width is 64 while length is u32, and the scratch is disjoint.
    unsafe {
        ptr::write_bytes(output.cast::<u8>(), 0, length as usize);
        ptr::copy_nonoverlapping(scratch.as_ptr(), output.cast::<u8>(), MAX_LENGTH);
    }
    1
}
