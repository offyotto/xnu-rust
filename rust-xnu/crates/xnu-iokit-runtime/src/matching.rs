//! Control flow stays in Rust; callbacks preserve C++ virtual dispatch and the
//! registry's synchronized property copy. No object layout is re-created here.
use core::ffi::c_void;

#[repr(C)]
pub struct PropertyOps {
    pub lookup: unsafe extern "C" fn(*mut c_void) -> *const c_void,
    pub copy_property: unsafe extern "C" fn(*mut c_void) -> *mut c_void,
    pub equal: unsafe extern "C" fn(*const c_void, *const c_void) -> u32,
    pub release: unsafe extern "C" fn(*mut c_void),
}

/// # Safety
/// `ops` is valid for this call, every callback is non-unwinding, and context
/// and all returned objects satisfy the ownership contracts in the C header.
/// A missing property is passed to equality as NULL, not short-circuited.
#[no_mangle]
pub unsafe extern "C" fn xnu_iokit_compare_property(
    context: *mut c_void,
    ops: *const PropertyOps,
) -> u32 {
    // SAFETY: the unsafe export caller keeps the immutable operations table
    // and native handles live and valid for the callback sequence, guarantees
    // their native access/lock contracts, and excludes callback unwinding.
    unsafe {
        let ops = &*ops;
        let value = (ops.lookup)(context);
        if value.is_null() {
            return 1;
        }
        let property = (ops.copy_property)(context);
        let equal = (ops.equal)(value, property);
        if !property.is_null() {
            (ops.release)(property);
        }
        u32::from(equal != 0)
    }
}

#[repr(C)]
pub struct PropertiesOps {
    pub create_iterator: unsafe extern "C" fn(*mut c_void) -> *mut c_void,
    pub next_string: unsafe extern "C" fn(*mut c_void) -> *const c_void,
    pub compare: unsafe extern "C" fn(*mut c_void, *const c_void) -> u32,
    pub release: unsafe extern "C" fn(*mut c_void),
}

/// # Safety
/// `ops` and callbacks satisfy the private C ABI contract. If both matching
/// and keys are present this function consumes one reference to keys, even
/// on iterator-allocation failure. It releases the iterator before keys.
#[no_mangle]
pub unsafe extern "C" fn xnu_iokit_compare_properties(
    matching_present: u32,
    keys: *mut c_void,
    context: *mut c_void,
    ops: *const PropertiesOps,
) -> u32 {
    if matching_present == 0 || keys.is_null() {
        return 0;
    }
    // SAFETY: the unsafe export caller keeps the immutable operations table
    // and native handles live and valid for the callback sequence, guarantees
    // their native access/lock contracts, and excludes callback unwinding.
    unsafe {
        let ops = &*ops;
        let iterator = (ops.create_iterator)(context);
        let mut ok = 1;
        if !iterator.is_null() {
            while ok != 0 {
                let key = (ops.next_string)(iterator);
                if key.is_null() {
                    break;
                }
                ok = u32::from((ops.compare)(context, key) != 0);
            }
            (ops.release)(iterator);
        }
        (ops.release)(keys);
        ok
    }
}

#[cfg(all(target_arch = "aarch64", target_vendor = "apple"))]
compile_error!("Apple AArch64 native callback storage is unverified; use C-owned call shims, not Rust function-pointer loads");
