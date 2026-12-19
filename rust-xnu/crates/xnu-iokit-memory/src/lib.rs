//! Native IOKit memory lifecycle control. No private C++ object layout is read.
//!
//! # Safety contract
//! Every exported function requires a live callback table and serialized native
//! context for its duration. Callbacks may reenter other methods but must not
//! unwind, invalidate the table/context, or mutate a multi descriptor's topology.
//! Optional output pointers must be writable and aligned. Outputs may alias.
//! All native virtual dispatch, object ownership, VM and DMA protections remain
//! in callbacks. This candidate does not provide independent storage liveness.
#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]
// All exports share the safety contract above, also stated in the C header.
#![allow(clippy::missing_safety_doc)]

use core::ffi::c_void;
const SUCCESS: i32 = 0;
const INTERNAL: i32 = 0xe00002c9_u32 as i32;
const BUSY: i32 = 0xe00002d5_u32 as i32;
const NOT_READY: i32 = 0xe00002d8_u32 as i32;

#[repr(C)]
pub struct MultiOps {
    pub prepare: unsafe extern "C" fn(*mut c_void, u32, u32) -> i32,
    pub complete: unsafe extern "C" fn(*mut c_void, u32, u32) -> i32,
    pub length: unsafe extern "C" fn(*mut c_void, u32) -> u64,
    pub segment: unsafe extern "C" fn(*mut c_void, u32, u64, *mut u64, u32) -> u64,
    pub purgeable: unsafe extern "C" fn(*mut c_void, u32, u32, *mut u32) -> i32,
    pub ownership: unsafe extern "C" fn(*mut c_void, u32, *mut c_void, i32, u32) -> i32,
    pub page_counts: unsafe extern "C" fn(*mut c_void, u32, *mut u64, *mut u64, *mut u64) -> i32,
    pub preparation_id: unsafe extern "C" fn(*mut c_void, u32) -> u64,
}
#[no_mangle]
pub unsafe extern "C" fn xnu_iokit_multi_prepare(
    c: *mut c_void,
    n: u32,
    d: u32,
    ops: *const MultiOps,
) -> i32 {
    // SAFETY: the caller supplies a live immutable ops table and serialized
    // native context with stable child topology; callbacks keep that storage
    // live, use the declared ABI, and cannot unwind.
    unsafe {
        let o = &*ops;
        let mut status = INTERNAL;
        let mut index = 0;
        while index < n {
            status = (o.prepare)(c, index, d);
            if status != SUCCESS {
                break;
            }
            index += 1;
        }
        if status != SUCCESS {
            for undo in 0..index {
                (o.complete)(c, undo, d);
            }
        }
        status
    }
}
#[no_mangle]
pub unsafe extern "C" fn xnu_iokit_multi_complete(
    c: *mut c_void,
    n: u32,
    d: u32,
    ops: *const MultiOps,
) -> i32 {
    // SAFETY: the module FFI contract requires a live immutable ops table,
    // serialized live context and ABI-compatible non-unwinding callbacks;
    // the native caller supplies valid child topology and aligned writable
    // optional outputs, which are null-checked and written through raw pointers.
    unsafe {
        let mut last = SUCCESS;
        for i in 0..n {
            let status = ((*ops).complete)(c, i, d);
            if status != SUCCESS {
                last = status;
            }
        }
        last
    }
}
#[no_mangle]
pub unsafe extern "C" fn xnu_iokit_multi_segment(
    c: *mut c_void,
    n: u32,
    mut offset: u64,
    length: *mut u64,
    options: u32,
    ops: *const MultiOps,
) -> u64 {
    // SAFETY: the module FFI contract requires a live immutable ops table,
    // serialized live context and ABI-compatible non-unwinding callbacks;
    // the native caller supplies valid child topology and aligned writable
    // optional outputs, which are null-checked and written through raw pointers.
    unsafe {
        for i in 0..n {
            if offset < ((*ops).length)(c, i) {
                return ((*ops).segment)(c, i, offset, length, options);
            }
            // Preserve the second virtual getLength call on skipped children.
            offset = offset.wrapping_sub(((*ops).length)(c, i));
        }
        if !length.is_null() {
            length.write(0);
        }
        0
    }
}
#[no_mangle]
pub unsafe extern "C" fn xnu_iokit_multi_purgeable(
    c: *mut c_void,
    n: u32,
    new_state: u32,
    old_state: *mut u32,
    ops: *const MultiOps,
) -> i32 {
    // SAFETY: the module FFI contract requires a live immutable ops table,
    // serialized live context and ABI-compatible non-unwinding callbacks;
    // the native caller supplies valid child topology and aligned writable
    // optional outputs, which are null-checked and written through raw pointers.
    unsafe {
        let mut total = 2;
        let mut status = SUCCESS;
        for i in 0..n {
            let mut state = 0;
            status = ((*ops).purgeable)(c, i, new_state, &mut state);
            if status != SUCCESS {
                break;
            }
            if state == 4 {
                total = 4;
            } else if total == 4 || total == 3 {
                continue;
            } else if state == 3 {
                total = 3;
            } else {
                total = 2;
            }
        }
        if !old_state.is_null() {
            old_state.write(total);
        }
        status
    }
}
#[no_mangle]
pub unsafe extern "C" fn xnu_iokit_multi_ownership(
    c: *mut c_void,
    n: u32,
    owner: *mut c_void,
    tag: i32,
    options: u32,
    ops: *const MultiOps,
) -> i32 {
    // SAFETY: the module FFI contract requires a live immutable ops table,
    // serialized live context and ABI-compatible non-unwinding callbacks;
    // the native caller supplies valid child topology and aligned writable
    // optional outputs, which are null-checked and written through raw pointers.
    unsafe {
        for i in 0..n {
            let status = ((*ops).ownership)(c, i, owner, tag, options);
            if status != SUCCESS {
                return status;
            }
        }
        SUCCESS
    }
}
#[no_mangle]
pub unsafe extern "C" fn xnu_iokit_multi_page_counts(
    c: *mut c_void,
    n: u32,
    resident: *mut u64,
    dirty: *mut u64,
    swapped: *mut u64,
    ops: *const MultiOps,
) -> i32 {
    // SAFETY: the module FFI contract requires a live immutable ops table,
    // serialized live context and ABI-compatible non-unwinding callbacks;
    // the native caller supplies valid child topology and aligned writable
    // optional outputs, which are null-checked and written through raw pointers.
    unsafe {
        let (mut tr, mut td, mut ts) = (0u64, 0u64, 0u64);
        let mut status = SUCCESS;
        for i in 0..n {
            let (mut r, mut d, mut s) = (0, 0, 0);
            status = ((*ops).page_counts)(c, i, &mut r, &mut d, &mut s);
            if status != SUCCESS {
                break;
            }
            tr = tr.wrapping_add(r);
            td = td.wrapping_add(d);
            ts = ts.wrapping_add(s);
        }
        // Raw sequential stores deliberately permit aliased output pointers.
        if !resident.is_null() {
            resident.write(tr);
        }
        if !dirty.is_null() {
            dirty.write(td);
        }
        if !swapped.is_null() {
            swapped.write(ts);
        }
        status
    }
}
#[no_mangle]
pub unsafe extern "C" fn xnu_iokit_multi_preparation(
    c: *mut c_void,
    n: u32,
    ops: *const MultiOps,
) -> u64 {
    // SAFETY: the module FFI contract requires a live immutable ops table,
    // serialized live context and ABI-compatible non-unwinding callbacks;
    // the native caller supplies valid child topology and aligned writable
    // optional outputs, which are null-checked and written through raw pointers.
    unsafe {
        for i in 0..n {
            let id = ((*ops).preparation_id)(c, i);
            if id <= 1 {
                return id;
            }
        }
        2
    }
}
pub type SegmentFn = unsafe extern "C" fn(*mut c_void, u64, *mut u64, u32) -> u64;
#[no_mangle]
pub unsafe extern "C" fn xnu_iokit_sub_segment(
    parent: *mut c_void,
    start: u64,
    size: u64,
    offset: u64,
    length: *mut u64,
    options: u32,
    segment: SegmentFn,
) -> u64 {
    // SAFETY: the module FFI contract requires a live immutable ops table,
    // serialized live context and ABI-compatible non-unwinding callbacks;
    // the native caller supplies valid child topology and aligned writable
    // optional outputs, which are null-checked and written through raw pointers.
    unsafe {
        if !length.is_null() {
            length.write(0);
        }
        if offset >= size {
            return 0;
        }
        let mut actual = 0;
        let address = segment(parent, offset.wrapping_add(start), &mut actual, options);
        if address != 0 && !length.is_null() {
            length.write(core::cmp::min(size - offset, actual));
        }
        address
    }
}

#[repr(C)]
pub struct DmaSetOps {
    pub memory: unsafe extern "C" fn(*mut c_void) -> *const c_void,
    pub active: unsafe extern "C" fn(*mut c_void) -> u32,
    pub complete: unsafe extern "C" fn(*mut c_void) -> i32,
    pub clear: unsafe extern "C" fn(*mut c_void) -> i32,
    pub install: unsafe extern "C" fn(*mut c_void, *const c_void) -> i32,
    pub prepare: unsafe extern "C" fn(*mut c_void) -> i32,
}
#[no_mangle]
pub unsafe extern "C" fn xnu_iokit_dma_set(
    c: *mut c_void,
    memory: *const c_void,
    auto_prepare: u32,
    ops: *const DmaSetOps,
) -> i32 {
    // SAFETY: the module FFI contract requires a live immutable ops table,
    // serialized live context and ABI-compatible non-unwinding callbacks;
    // the native caller supplies valid child topology and aligned writable
    // optional outputs, which are null-checked and written through raw pointers.
    unsafe {
        let o = &*ops;
        if memory == (o.memory)(c) {
            if auto_prepare == 0 {
                while (o.active)(c) != 0 {
                    (o.complete)(c);
                }
            }
            return SUCCESS;
        }
        if !(o.memory)(c).is_null() {
            if (o.active)(c) != 0 {
                return BUSY;
            }
            (o.clear)(c);
        }
        if !memory.is_null() {
            let status = (o.install)(c, memory);
            if status != SUCCESS {
                return status;
            }
            if auto_prepare != 0 {
                let status = (o.prepare)(c);
                if status != SUCCESS {
                    (o.clear)(c);
                }
                return status;
            }
        }
        SUCCESS
    }
}
#[repr(C)]
pub struct DmaClearOps {
    pub active: unsafe extern "C" fn(*mut c_void) -> u32,
    pub has_memory: unsafe extern "C" fn(*mut c_void) -> u32,
    pub complete: unsafe extern "C" fn(*mut c_void) -> i32,
    pub release_memory: unsafe extern "C" fn(*mut c_void),
}
#[no_mangle]
pub unsafe extern "C" fn xnu_iokit_dma_clear(
    c: *mut c_void,
    auto_complete: u32,
    ops: *const DmaClearOps,
) -> i32 {
    // SAFETY: the module FFI contract requires a live immutable ops table,
    // serialized live context and ABI-compatible non-unwinding callbacks;
    // the native caller supplies valid child topology and aligned writable
    // optional outputs, which are null-checked and written through raw pointers.
    unsafe {
        let o = &*ops;
        if (o.active)(c) != 0 && auto_complete == 0 {
            return NOT_READY;
        }
        if (o.has_memory)(c) != 0 {
            while (o.active)(c) != 0 {
                (o.complete)(c);
            }
            (o.release_memory)(c);
        }
        SUCCESS
    }
}
#[repr(C)]
pub struct DmaCompleteOps {
    pub active: unsafe extern "C" fn(*mut c_void) -> u32,
    pub decrement: unsafe extern "C" fn(*mut c_void) -> u32,
    pub capture_copy: unsafe extern "C" fn(*mut c_void),
    pub noncoherent: unsafe extern "C" fn(*mut c_void) -> u32,
    pub flush: unsafe extern "C" fn(*mut c_void),
    pub cursor: unsafe extern "C" fn(*mut c_void) -> u32,
    pub walk: unsafe extern "C" fn(*mut c_void, u32) -> i32,
    pub mapped: unsafe extern "C" fn(*mut c_void) -> u32,
    pub unmap: unsafe extern "C" fn(*mut c_void) -> i32,
    pub finish: unsafe extern "C" fn(*mut c_void),
}
#[no_mangle]
pub unsafe extern "C" fn xnu_iokit_dma_complete(
    c: *mut c_void,
    invalidate: u32,
    synchronize: u32,
    ops: *const DmaCompleteOps,
) -> i32 {
    // SAFETY: the module FFI contract requires a live immutable ops table,
    // serialized live context and ABI-compatible non-unwinding callbacks;
    // the native caller supplies valid child topology and aligned writable
    // optional outputs, which are null-checked and written through raw pointers.
    unsafe {
        let o = &*ops;
        if (o.active)(c) < 1 {
            return NOT_READY;
        }
        let mut status = SUCCESS;
        if (o.decrement)(c) == 0 {
            (o.capture_copy)(c);
            // Evaluate native mode before the flag, as in the original method.
            if (o.noncoherent)(c) != 0 && invalidate != 0 {
                (o.flush)(c);
            }
            if (o.cursor)(c) == 0 {
                status = (o.walk)(c, 0x40 | u32::from(synchronize != 0));
            }
            if (o.mapped)(c) != 0 {
                status = (o.unmap)(c);
            }
            (o.finish)(c);
        }
        status
    }
}

const _: () = {
    assert!(core::mem::size_of::<MultiOps>() == 8 * core::mem::size_of::<usize>());
    assert!(core::mem::size_of::<DmaSetOps>() == 6 * core::mem::size_of::<usize>());
    assert!(core::mem::size_of::<DmaClearOps>() == 4 * core::mem::size_of::<usize>());
    assert!(core::mem::size_of::<DmaCompleteOps>() == 10 * core::mem::size_of::<usize>());
};

#[cfg(all(target_arch = "aarch64", target_vendor = "apple"))]
compile_error!("Apple AArch64 native callback storage is unverified; use C-owned call shims, not Rust function-pointer loads");
