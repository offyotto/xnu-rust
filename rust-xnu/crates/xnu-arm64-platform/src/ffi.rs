// Portions derived from Apple XNU; see ../NOTICE and root APPLE_LICENSE.
//! Private C boundary. Pointer ownership stays in arm_vm_init.c.
use crate::{
    aperture::{self, Entry, LinearMap},
    fault, geometry,
};

#[unsafe(no_mangle)]
pub extern "C" fn xnu_arm64_fault_flags(status: u32, t6020: u32) -> u32 {
    fault::classify(status, t6020 != 0)
}

#[unsafe(no_mangle)]
pub extern "C" fn xnu_arm64_inspect_abort(iss: u32, instruction: u32) -> u64 {
    let abort = fault::inspect(iss, instruction != 0);
    u64::from(abort.status) | (u64::from(abort.protection) << 32)
}

#[unsafe(no_mangle)]
pub extern "C" fn xnu_arm64_ttn_index(addr: u64, va_mask: u64, mask: u64, shift: u64) -> u32 {
    geometry::index(addr, va_mask, mask, shift)
}

#[unsafe(no_mangle)]
pub extern "C" fn xnu_arm64_descriptor_flags(entry: u64) -> u32 {
    geometry::descriptor_flags(entry)
}

// Each pointer is aligned, live and initialized for its complete type. The
// entries array is immutable for count entries (count*sizeof(Entry)<=isize::MAX),
// nonnull even for count=0. Outputs are exclusive, do not overlap any input,
// and linear/entries cannot be mutated for the duration of the call. The C
// bootstrap wrappers have a static eight-entry table and local scalar outputs.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xnu_arm64_phystokv(
    entries: *const Entry,
    count: usize,
    linear: *const LinearMap,
    pa: u64,
    out: *mut u64,
) -> u32 {
    // SAFETY: the native wrapper supplies a live, aligned, immutable entry
    // array for count elements within isize::MAX, including a nonnull empty
    // array; that boundary contract guarantees this slice for this call.
    let entries = unsafe { core::slice::from_raw_parts(entries, count) };
    // SAFETY: the native wrapper guarantees linear is aligned, initialized
    // LinearMap storage, live and immutable for the call; only a Copy value
    // is read, not a borrow retained across the boundary.
    match aperture::physical_to_virtual(entries, unsafe { *linear }, pa) {
        Ok(va) => {
            // SAFETY: the native wrapper guarantees out is live aligned exclusive u64
            // storage disjoint from inputs, so this success-only scalar write is valid.
            unsafe {
                *out = va;
            }
            1
        }
        Err(_) => 0,
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn xnu_arm64_phystokv_range(
    entries: *const Entry,
    count: usize,
    linear: *const LinearMap,
    pa: u64,
    page_size: u64,
    max_len: *mut u64,
    out: *mut u64,
) -> u32 {
    // SAFETY: the native wrapper supplies a live, aligned, immutable entry
    // array for count elements within isize::MAX, including a nonnull empty
    // array; that boundary contract guarantees this slice for this call.
    let entries = unsafe { core::slice::from_raw_parts(entries, count) };
    // SAFETY: the native wrapper guarantees linear is aligned, initialized
    // LinearMap storage, live and immutable for the call; only a Copy value
    // is read, not a borrow retained across the boundary.
    let linear = unsafe { *linear };
    // SAFETY: the native wrapper guarantees max_len is initialized, aligned,
    // exclusively writable u64 storage disjoint from entries, linear and out;
    // the temporary mutable borrow ends within this call.
    let max_len = unsafe { &mut *max_len };
    match aperture::physical_to_virtual_range(entries, linear, pa, page_size, max_len) {
        Ok(va) => {
            // SAFETY: the native wrapper guarantees out is live aligned exclusive u64
            // storage disjoint from inputs, so this success-only scalar write is valid.
            unsafe {
                *out = va;
            }
            1
        }
        Err(_) => 0,
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn xnu_arm64_static_vtop(
    entries: *const Entry,
    count: usize,
    linear: *const LinearMap,
    va: u64,
    out: *mut u64,
) -> u32 {
    // SAFETY: the native wrapper supplies a live, aligned, immutable entry
    // array for count elements within isize::MAX, including a nonnull empty
    // array; that boundary contract guarantees this slice for this call.
    let entries = unsafe { core::slice::from_raw_parts(entries, count) };
    // SAFETY: the native wrapper guarantees linear is aligned, initialized
    // LinearMap storage, live and immutable for the call; only a Copy value
    // is read, not a borrow retained across the boundary.
    match aperture::virtual_to_physical(entries, unsafe { *linear }, va) {
        Ok(pa) => {
            // SAFETY: the native wrapper guarantees out is live aligned exclusive u64
            // storage disjoint from inputs, so this success-only scalar write is valid.
            unsafe {
                *out = pa;
            }
            1
        }
        Err(_) => 0,
    }
}
