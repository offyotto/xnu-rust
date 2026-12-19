//! Opt-in raw ABI adapters for `qsort`, `kx_qsort` and DTrace `bsearch`.
//!
//! Enabling this feature exports those exact, unmangled symbols. A final kernel
//! build must exclude the corresponding original definitions to avoid duplicate
//! symbols. ABI exports do not imply kernel build, runtime or boot integration.

use core::{cmp::Ordering, ffi::c_void, ptr};

use crate::{search_indices, sort_range, Records};

/// C comparator: negative, zero and positive mean less, equal and greater.
pub type CompareFn = unsafe extern "C" fn(*const c_void, *const c_void) -> core::ffi::c_int;

/// Rejected raw-array dimensions. No array access occurs on either error.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RawError {
    /// A nonempty raw array must have a positive element width.
    ZeroRecordSize,
    /// Total bytes overflow `usize` or exceed `isize::MAX`.
    SizeOverflow,
}

fn dimensions(count: usize, width: usize) -> Result<(), RawError> {
    if count == 0 {
        return Ok(());
    }
    if width == 0 {
        return Err(RawError::ZeroRecordSize);
    }
    match count.checked_mul(width) {
        Some(bytes) if bytes <= isize::MAX as usize => Ok(()),
        _ => Err(RawError::SizeOverflow),
    }
}

struct Raw {
    base: *mut u8,
    width: usize,
    compare: CompareFn,
}

impl Records for Raw {
    fn compare(&mut self, a: usize, b: usize) -> Ordering {
        // SAFETY: Only sort_raw constructs this adapter. Its caller establishes
        // allocation, comparator and aliasing validity; sort_range keeps indices
        // in the original array and dimensions checked their byte products.
        let result = unsafe {
            (self.compare)(
                self.base.add(a * self.width).cast(),
                self.base.add(b * self.width).cast(),
            )
        };
        result.cmp(&0)
    }

    fn swap(&mut self, a: usize, b: usize) {
        if a != b {
            // SAFETY: Distinct element indices identify disjoint live records;
            // u8 has alignment one, and raw byte swap preserves their contents.
            unsafe {
                ptr::swap_nonoverlapping(
                    self.base.add(a * self.width),
                    self.base.add(b * self.width),
                    self.width,
                );
            }
        }
    }
}

/// Checked-dimension raw sorting entry point; no allocation is performed.
///
/// # Safety
/// For nonzero `count` and accepted dimensions, `base` must designate one live,
/// writable allocation containing `count * record_size` bytes. This function
/// requires exclusive access to that storage for its duration. The comparator
/// must accept pointers to any record, satisfy its own alignment/type demands,
/// not mutate the records or retain their pointers, and not unwind across its C
/// ABI. The record representation must permit relocation by bytewise swapping.
/// It must establish a total preorder for meaningful sorted output. Zero count
/// accesses no array memory; `base` may then be null. Invalid dimensions return
/// an error before accessing `base` or calling `compare`.
pub unsafe fn sort_raw(
    base: *mut c_void,
    count: usize,
    record_size: usize,
    compare: CompareFn,
) -> Result<(), RawError> {
    dimensions(count, record_size)?;
    let mut records = Raw {
        base: base.cast(),
        width: record_size,
        compare,
    };
    sort_range(&mut records, 0, count);
    Ok(())
}

/// Checked-dimension raw binary search with original duplicate-key selection.
///
/// # Safety
/// For nonzero count and accepted dimensions, `base` must designate one live,
/// readable allocation of at least `count * record_size` bytes. `compare` must
/// safely accept `key` and pointers to its records and not write through or
/// retain either pointer, or unwind across its C ABI. The records must be in
/// ascending comparator order for meaningful results. The key's representation
/// and alignment are defined by the comparator. No concurrent mutation of the
/// records may occur. Null base is allowed for zero count. Invalid dimensions
/// cause no memory access or comparator call.
pub unsafe fn bsearch_raw(
    key: *const c_void,
    base: *const c_void,
    count: usize,
    record_size: usize,
    compare: CompareFn,
) -> Result<*const c_void, RawError> {
    dimensions(count, record_size)?;
    let base = base.cast::<u8>();
    let found = search_indices(count, |index| {
        // SAFETY: Caller obligations and checked dimensions establish that
        // this indexed record exists and the callback may read it and the key.
        unsafe { compare(key, base.add(index * record_size).cast()).cmp(&0) }
    });
    Ok(match found {
        // SAFETY: The search returns only an in-range index in the allocation.
        Some(index) => unsafe { base.add(index * record_size).cast() },
        None => ptr::null(),
    })
}

/// Original kernel `qsort` symbol. Invalid dimensions are an unchanged no-op.
///
/// # Safety
/// The caller must uphold all the requirements of [`sort_raw`].
#[export_name = "qsort"]
pub unsafe extern "C" fn qsort(
    array: *mut c_void,
    num_elements: usize,
    element_size: usize,
    compare: CompareFn,
) {
    // SAFETY: This ABI wrapper passes through the caller's documented contract.
    let _ = unsafe { sort_raw(array, num_elements, element_size, compare) };
}

/// Original private `kx_qsort` KPI; requirements and behavior match [`qsort`].
///
/// # Safety
/// The caller must uphold all the requirements of [`sort_raw`].
#[export_name = "kx_qsort"]
pub unsafe extern "C" fn kx_qsort(
    array: *mut c_void,
    num_elements: usize,
    element_size: usize,
    compare: CompareFn,
) {
    // SAFETY: This ABI wrapper passes through the caller's documented contract.
    let _ = unsafe { sort_raw(array, num_elements, element_size, compare) };
}

/// Original DTrace `bsearch` symbol. Invalid dimensions return a null pointer.
///
/// # Safety
/// The caller must uphold all the requirements of [`bsearch_raw`].
#[export_name = "bsearch"]
pub unsafe extern "C" fn bsearch(
    key: *const c_void,
    array: *const c_void,
    num_elements: usize,
    element_size: usize,
    compare: CompareFn,
) -> *const c_void {
    // SAFETY: This ABI wrapper passes through the caller's documented contract.
    unsafe { bsearch_raw(key, array, num_elements, element_size, compare) }.unwrap_or(ptr::null())
}

#[cfg(all(target_arch = "aarch64", target_vendor = "apple"))]
compile_error!("Apple AArch64 native callback storage is unverified; use C-owned call shims, not Rust function-pointer loads");
