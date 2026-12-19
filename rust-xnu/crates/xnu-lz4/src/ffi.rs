//! Optional original C symbols. Never link these with the original definitions.
//!
//! These adapters do not provide an allocator, synchronization, kernel entry
//! policy, panic handler, or platform build integration. Every caller must uphold
//! the documented raw allocation, lifetime, aliasing, and table contracts.
//! These slice-based adapters additionally require initialized output bytes,
//! even though native C may accept uninitialized writable storage. Native
//! activation must establish that invariant or use a raw/MaybeUninit adapter.
use crate::{HashEntry, HashTable, decode_with_history, encode};

unsafe fn source<'a>(ptr: *const u8, len: usize) -> Option<&'a [u8]> {
    if len > isize::MAX as usize || (len != 0 && ptr.is_null()) {
        return None;
    }
    if len == 0 {
        Some(&[])
    } else {
        // SAFETY: each public caller's contract provides a live source allocation.
        Some(unsafe { core::slice::from_raw_parts(ptr, len) })
    }
}
unsafe fn destination<'a>(ptr: *mut u8, len: usize) -> Option<&'a mut [u8]> {
    if len > isize::MAX as usize || (len != 0 && ptr.is_null()) {
        return None;
    }
    if len == 0 {
        Some(&mut [])
    } else {
        // SAFETY: the caller grants live initialized exclusive destination bytes;
        // the guards establish nonnull and len <= isize::MAX before the slice.
        Some(unsafe { core::slice::from_raw_parts_mut(ptr, len) })
    }
}

/// # Safety
/// Source/destination must be live for their declared lengths, disjoint, and
/// respectively readable/exclusively writable and initialized for the call. `table` must point
/// to 1024 aligned writable `HashEntry` objects, disjoint from both buffers.
/// Empty buffers may be null. Scratch is not read until initialized.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lz4raw_encode_buffer(
    dst: *mut u8,
    dst_size: usize,
    src: *const u8,
    src_size: usize,
    table: *mut HashEntry,
) -> usize {
    if src_size == 0 {
        return 0;
    }
    if table.is_null() || !table.is_aligned() {
        return 0;
    }
    // SAFETY: all extents, allocation lifetimes, and exclusive accesses are caller obligations.
    let (Some(input), Some(output)) = (unsafe { source(src, src_size) }, unsafe {
        destination(dst, dst_size)
    }) else {
        return 0;
    };
    // SAFETY: HashTable is repr(transparent) over exactly 1024 repr(C) entries;
    // all bit patterns are valid. Caller owns its full extent and alignment.
    let scratch = unsafe { &mut *table.cast::<HashTable>() };
    encode(input, output, scratch).unwrap_or(0)
}

/// # Safety
/// Source/destination must be live for their declared lengths, disjoint, and
/// respectively readable/exclusively writable and initialized. Empty buffers may be null.
/// The unused `work` pointer is never read. Prefix decoding is successful, as
/// with the original C API; return zero also represents error or empty output.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lz4raw_decode_buffer(
    dst: *mut u8,
    dst_size: usize,
    src: *const u8,
    src_size: usize,
    _work: *mut core::ffi::c_void,
) -> usize {
    // SAFETY: the unsafe export caller keeps input initialized/readable and
    // output exclusively writable for their declared extents, with disjoint
    // scratch/buffers and pointer cells; range checks bound derived accesses.
    let (Some(input), Some(output)) = (unsafe { source(src, src_size) }, unsafe {
        destination(dst, dst_size)
    }) else {
        return 0;
    };
    crate::decode(input, output).map_or(0, |p| p.produced)
}

/// Raw block worker; pointers advance over complete instructions only.
///
/// # Safety
/// `dst_ptr` and `src_ptr` are valid, exclusively accessible pointer cells,
/// disjoint from source, destination and scratch. `*src_ptr` must lie at or after
/// `src_begin` in the same live allocation; source through `*src_ptr+src_size`
/// is readable. `*dst_ptr` points to `dst_size` initialized exclusive writable bytes.
/// Buffers/scratch are disjoint. `table` refers to 1024 aligned live initialized
/// entries belonging to the current immutable source, or initialized to the
/// empty table pattern. Total source extent must fit i32::MAX.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lz4_encode_2gb(
    dst_ptr: *mut *mut u8,
    dst_size: usize,
    src_ptr: *mut *const u8,
    src_begin: *const u8,
    src_size: usize,
    table: *mut HashEntry,
    skip_final_literals: core::ffi::c_int,
) {
    if dst_ptr.is_null() || src_ptr.is_null() || table.is_null() || !table.is_aligned() {
        return;
    }
    // SAFETY: live pointer cells and same-allocation ordered source pointers.
    let (dst, src) = unsafe { (*dst_ptr, *src_ptr) };
    if src.is_null() || src_begin.is_null() {
        return;
    }
    // SAFETY: same-allocation condition is part of the caller contract.
    let start = unsafe { src.offset_from(src_begin) };
    if start < 0 {
        return;
    }
    let start = start as usize;
    let Some(end) = start.checked_add(src_size) else {
        return;
    };
    if end > i32::MAX as usize {
        return;
    }
    // SAFETY: source includes retained history, destination has declared extent.
    let (Some(input), Some(output)) = (unsafe { source(src_begin, end) }, unsafe {
        destination(dst, dst_size)
    }) else {
        return;
    };
    // SAFETY: layout and exclusive 1024-entry table access are required above.
    let scratch = unsafe { &mut *table.cast::<HashTable>() };
    let p = crate::encode::block(
        input,
        start,
        end,
        output,
        scratch,
        skip_final_literals != 0,
        crate::EncodeOptions::default(),
    );
    // SAFETY: offsets are bounded by validated source/destination slices.
    unsafe {
        *src_ptr = src.add(p.consumed);
        *dst_ptr = dst.wrapping_add(p.produced);
    }
}

/// Original decoder worker with retained output history and last-good pointers.
///
/// # Safety
/// All pointer cells must be live, exclusively accessible and disjoint from
/// buffers. `dst_begin <= *dst_ptr <= dst_end` must belong to the same exclusively
/// writable allocation; its prefix through `*dst_ptr` is initialized history.
/// `*src_ptr <= src_end` must belong to one readable allocation. All source,
/// output and pointer-cell storage is mutually disjoint and nonnull.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lz4_decode(
    dst_ptr: *mut *mut u8,
    dst_begin: *mut u8,
    dst_end: *mut u8,
    src_ptr: *mut *const u8,
    src_end: *const u8,
) -> core::ffi::c_int {
    if dst_ptr.is_null()
        || src_ptr.is_null()
        || dst_begin.is_null()
        || dst_end.is_null()
        || src_end.is_null()
    {
        return 1;
    }
    // SAFETY: live pointer cells and same-allocation pointers required by contract.
    let (dst, src) = unsafe { (*dst_ptr, *src_ptr) };
    if dst.is_null() || src.is_null() {
        return 1;
    }
    // SAFETY: caller guarantees the three corresponding allocation relationships.
    let (history, out_len, in_len) = unsafe {
        (
            dst.offset_from(dst_begin),
            dst_end.offset_from(dst_begin),
            src_end.offset_from(src),
        )
    };
    if history < 0 || out_len < history || in_len < 0 {
        return 1;
    }
    // SAFETY: extents and exclusivity are caller guarantees.
    let (Some(input), Some(output)) = (unsafe { source(src, in_len as usize) }, unsafe {
        destination(dst_begin, out_len as usize)
    }) else {
        return 1;
    };
    let (consumed, produced, status) = match decode_with_history(input, output, history as usize) {
        Ok(p) => (p.consumed, p.produced, 0),
        Err(e) => (e.consumed, e.produced, 1),
    };
    // SAFETY: progress remains within corresponding buffer extents.
    unsafe {
        *src_ptr = src.add(consumed);
        *dst_ptr = dst.add(produced);
    }
    status
}
