//! Network text C ABI. Parse/format logic lives only in the existing xnu-inet
//! crate. All output is staged in bounded initialized local address/text arrays;
//! no reference is formed to potentially uninitialized C destination storage.
use core::{
    ffi::{CStr, c_char, c_void},
    ptr,
};
use xnu_inet as inet;

/// XNU LP64 legacy IPv4 parser. A null destination is a validation-only call.
///
/// # Safety
/// Source points to a live initialized NUL-terminated C string. If destination
/// is nonnull, four bytes there are writable. Buffers must not be concurrently
/// modified. The C string must fit isize. Parsing finishes before output writes,
/// so source and destination may overlap as in the original C function.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xnu_rust_inet_aton(
    source: *const c_char,
    destination: *mut c_void,
) -> i32 {
    let parsed = {
        // SAFETY: the exported function requires a live immutable NUL-terminated
        // source; the caller keeps it valid for this call, as CStr::from_ptr needs.
        let text = unsafe { CStr::from_ptr(source) };
        inet::inet_aton(text.to_bytes())
    };
    match parsed {
        Ok(address) => {
            if !destination.is_null() {
                // SAFETY: the FFI caller guarantees the native source/destination extents
                // and disjointness; address/text scratch is local initialized storage, and
                // the family/capacity checks bound each copy, including the trailing NUL.
                unsafe { ptr::copy_nonoverlapping(address.as_ptr(), destination.cast(), 4) };
            }
            1
        }
        Err(_) => 0,
    }
}

/// Strict IPv4/IPv6 parser. Returns 1, 0, -1 with unchanged output on failure.
/// Unknown Darwin families do not inspect either pointer.
///
/// # Safety
/// For AF_INET/AF_INET6, source is a live initialized NUL-terminated C string
/// fitting isize; destination is writable for 4/16 bytes and not concurrently
/// accessed. Source/output overlap is supported; parsing completes first.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xnu_rust_inet_pton(
    family: i32,
    source: *const c_char,
    destination: *mut c_void,
) -> i32 {
    if family != inet::AF_INET && family != inet::AF_INET6 {
        return -1;
    }
    let mut address = [0u8; 16];
    let parsed = {
        // SAFETY: the exported function requires a live immutable NUL-terminated
        // source; the caller keeps it valid for this call, as CStr::from_ptr needs.
        let text = unsafe { CStr::from_ptr(source) };
        inet::inet_pton(family, text.to_bytes(), &mut address)
    };
    match parsed {
        Ok(length) => {
            // SAFETY: the FFI caller guarantees the native source/destination extents
            // and disjointness; address/text scratch is local initialized storage, and
            // the family/capacity checks bound each copy, including the trailing NUL.
            unsafe { ptr::copy_nonoverlapping(address.as_ptr(), destination.cast(), length) };
            1
        }
        Err(_) => 0,
    }
}

/// Formatter preserving XNU's zero-entire-destination-before-validation rule.
/// Darwin socklen_t is explicitly u32; in_addr storage remains network-order.
///
/// # Safety
/// Destination is writable for capacity bytes (may be null for zero capacity).
/// For a supported family, source is readable for 4/16 bytes after the initial
/// destination zeroing. Overlap is allowed and has the original zero-first
/// semantics. Buffers remain live, with no conflicting concurrent accesses.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xnu_rust_inet_ntop(
    family: i32,
    source: *const c_void,
    destination: *mut c_char,
    capacity: u32,
) -> *const c_char {
    let capacity = capacity as usize;
    if capacity != 0 {
        // SAFETY: the FFI caller grants destination capacity writable bytes;
        // no reference to uninitialized output is formed, and the native length
        // contract keeps pointer arithmetic inside that allocation.
        unsafe { ptr::write_bytes(destination, 0, capacity) };
    }
    let length = match family {
        inet::AF_INET => 4,
        inet::AF_INET6 => 16,
        _ => return ptr::null(),
    };
    let mut address = [0u8; 16];
    // Copy after zeroing, exactly as C reads after memset even on aliasing.
    // SAFETY: the FFI caller guarantees the native source/destination extents
    // and disjointness; address/text scratch is local initialized storage, and
    // the family/capacity checks bound each copy, including the trailing NUL.
    unsafe { ptr::copy_nonoverlapping(source.cast(), address.as_mut_ptr(), length) };
    let mut text = [0u8; inet::INET6_ADDRSTRLEN];
    match inet::inet_ntop(family, &address[..length], &mut text) {
        Ok(written) if written < capacity => {
            // SAFETY: the FFI caller guarantees the native source/destination extents
            // and disjointness; address/text scratch is local initialized storage, and
            // the family/capacity checks bound each copy, including the trailing NUL.
            unsafe { ptr::copy_nonoverlapping(text.as_ptr(), destination.cast(), written + 1) };
            destination
        }
        _ => ptr::null(),
    }
}

/// Truncating IPv4 formatter; the original C inet_ntoa owns its static buffer
/// and calls this same entry. Rust introduces no shared mutable global state.
///
/// # Safety
/// Destination is writable for capacity bytes and not concurrently accessed.
/// It may be null for zero capacity. `address` contains the native in_addr_t
/// value whose in-memory bytes are already network-order, not a host-order IP.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xnu_rust_inet_ntoa_r(
    address: u32,
    destination: *mut c_char,
    capacity: usize,
) -> *mut c_char {
    if capacity != 0 {
        let text = inet::inet_ntoa(address.to_ne_bytes());
        let copied = text.as_bytes().len().min(capacity - 1);
        // SAFETY: the FFI caller guarantees the native source/destination extents
        // and disjointness; address/text scratch is local initialized storage, and
        // the family/capacity checks bound each copy, including the trailing NUL.
        unsafe {
            ptr::copy_nonoverlapping(text.as_bytes().as_ptr(), destination.cast(), copied);
            destination.add(copied).write(0);
        }
    }
    destination
}
