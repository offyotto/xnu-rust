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
    let entries = unsafe { core::slice::from_raw_parts(entries, count) };
    match aperture::physical_to_virtual(entries, unsafe { *linear }, pa) {
        Ok(va) => {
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
    let entries = unsafe { core::slice::from_raw_parts(entries, count) };
    match aperture::physical_to_virtual_range(entries, unsafe { *linear }, pa, page_size, unsafe {
        &mut *max_len
    }) {
        Ok(va) => {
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
    let entries = unsafe { core::slice::from_raw_parts(entries, count) };
    match aperture::virtual_to_physical(entries, unsafe { *linear }, va) {
        Ok(pa) => {
            unsafe {
                *out = pa;
            }
            1
        }
        Err(_) => 0,
    }
}
