//! The only unsafe boundary. Strings are immutable NUL-terminated inputs;
//! destination storage is caller-owned and disjoint from inputs and service
//! metadata. No references to boot_args, PE_state, or DT nodes cross the ABI.
use crate::parse::{self, Output};
use core::{ffi::c_void, ptr, slice};

/// Native SecureDT/IOKit adapters. Return values of the first two callbacks are
/// normalized success booleans; io_default retains native zero-is-success.
#[repr(C)]
pub struct Services {
    pub lookup_defaults: unsafe extern "C" fn(*mut *const c_void) -> u32,
    pub get_property:
        unsafe extern "C" fn(*const c_void, *const u8, *mut *const c_void, *mut u32) -> u32,
    pub io_default: unsafe extern "C" fn(*const u8, *mut c_void, u32) -> i32,
}
const _: () = {
    assert!(core::mem::size_of::<Services>() == 3 * core::mem::size_of::<usize>());
    assert!(core::mem::align_of::<Services>() == core::mem::align_of::<usize>());
    assert!(core::mem::offset_of!(Services, lookup_defaults) == 0);
    assert!(core::mem::offset_of!(Services, get_property) == core::mem::size_of::<usize>());
    assert!(core::mem::offset_of!(Services, io_default) == 2 * core::mem::size_of::<usize>());
};

// SAFETY: the caller supplies a live NUL-terminated byte string, no mutations
// for the call, and no overlapping output writes. Length cannot exceed isize.
unsafe fn string<'a>(p: *const u8) -> &'a [u8] {
    let mut len = 0;
    while unsafe { *p.add(len) } != 0 {
        len += 1;
    }
    unsafe { slice::from_raw_parts(p, len) }
}
struct RawOutput(*mut u8);
impl Output for RawOutput {
    fn string(&mut self, source: &[u8], limit: usize) {
        let mut n = 0;
        for c in source.iter().copied().take(limit) {
            if matches!(c, 0 | b' ' | b'\t') {
                break;
            }
            // SAFETY: constructed only by parse's FFI with the native buffer
            // capacity contract, including the historical extra NUL case.
            unsafe { self.0.add(n).write(c) };
            n += 1;
        }
        unsafe { self.0.add(n).write(0) };
    }
    fn number(&mut self, value: u64, width: u32) {
        let count = match width {
            0 => 0,
            1..=4 | 8 => width,
            _ => 4,
        };
        // Supported XNU LP64 targets are little endian. Writing the three data
        // bytes preserves the fourth byte exactly as native i24's bitfield.
        for i in 0..count {
            unsafe { self.0.add(i as usize).write((value >> (8 * i)) as u8) };
        }
    }
}

/// Called by the original PE_parse_boot_argn_internal production entry.
///
/// # Safety
/// Both inputs must be readable immutable NUL-terminated strings. `out` must
/// satisfy the original C caller's capacity/alignment/aliasing contract. For
/// boolean/bare forced strings, even max_len=1 writes "1\0". x86 max_len=-1
/// requires room for the complete value plus NUL. Underscore names retain
/// the original max(17,max_len) capacity rule, including the terminator.
/// max_len<=0 otherwise writes
/// nothing and permits null out. Inputs/out must not overlap. x86_legacy is
/// set only by the native architecture wrapper, never from boot input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xnu_bootargs_parse(
    args: *const u8,
    name: *const u8,
    out: *mut c_void,
    max_len: i32,
    force_string: u32,
    x86_legacy: u32,
) -> u32 {
    let args = unsafe { string(args) };
    if args.iter().all(|c| matches!(*c, 0 | b' ' | b'\t')) || (x86_legacy == 0 && max_len == -1) {
        return 0;
    }
    let name = unsafe { string(name) };
    parse::parse(
        args,
        name,
        max_len,
        force_string != 0,
        x86_legacy != 0,
        &mut RawOutput(out.cast()),
    ) as u32
}

/// Called by the original get_range_bounds production entry.
///
/// # Safety
/// Any non-null string must be readable and NUL-terminated; non-null outputs
/// must be writable aligned i64 storage, disjoint from the string. Lower and
/// upper MAY alias: writes occur in original order, so aliased success ends
/// with the upper value. Null arguments produce false without reads/writes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xnu_bootargs_range(
    input: *const u8,
    lower: *mut i64,
    upper: *mut i64,
) -> u32 {
    if input.is_null() || lower.is_null() || upper.is_null() {
        return 0;
    }
    let s = unsafe { string(input) };
    let (lo, hi) = parse::range_values(s);
    if let Some(value) = lo {
        unsafe { lower.write(value) };
    }
    if let Some(value) = hi {
        unsafe { upper.write(value) };
        1
    } else {
        0
    }
}

/// Called by PE_get_default; the actual native DT and IOKit services remain
/// authoritative. Missing property or oversized data NEVER falls back to IOKit.
///
/// # Safety
/// Services is a live immutable table of native compatible function pointers.
/// Name/output obey their native service contracts. Successful get_property
/// yields a live nonoverlapping source for size bytes; output has max bytes.
/// Callback behavior must not unwind. Zero-size success performs no copy.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xnu_bootargs_get_default(
    name: *const u8,
    output: *mut c_void,
    max: u32,
    services: *const Services,
) -> u32 {
    let services = unsafe { &*services };
    let mut entry = ptr::null();
    if unsafe { (services.lookup_defaults)(&mut entry) } != 0 {
        let mut data = ptr::null();
        let mut size = 0;
        if unsafe { (services.get_property)(entry, name, &mut data, &mut size) } == 0 || size > max
        {
            return 0;
        }
        if size != 0 {
            unsafe {
                ptr::copy_nonoverlapping(data.cast::<u8>(), output.cast::<u8>(), size as usize)
            };
        }
        return 1;
    }
    (unsafe { (services.io_default)(name, output, max) } == 0) as u32
}

#[cfg(all(target_arch = "aarch64", target_vendor = "apple"))]
compile_error!("Apple AArch64 native callback storage is unverified; use C-owned call shims, not Rust function-pointer loads");
