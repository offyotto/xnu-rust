// SPDX-License-Identifier: APSL-2.0
// Derived from Apple log_mem.c; original notices are retained in NOTICE.
//! Private production boundary. The actual native descriptor owns its lock,
//! storage and counters. No Rust global allocator, owned payload slice, fabricated
//! lock layout or callback ABI is introduced. Native exports are default-gated.
#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]

use core::{
    ffi::c_void,
    ptr, slice,
    sync::atomic::{AtomicU32, Ordering},
};
use xnu_logmem::{BuddyTree, Layout};

#[repr(C)]
pub struct View {
    pub memory: *mut u8,
    pub bitmap: *mut u8,
    pub capacity_order: usize,
    pub minimum_order: usize,
    pub maximum_order: usize,
    pub counters: [*mut u32; 5],
}

extern "C" {
    fn xnu_logmem_native_lock(context: *mut c_void);
    fn xnu_logmem_native_unlock(context: *mut c_void);
}

fn layout(view: &View) -> Layout {
    // The candidate ABI requires min <= max < cap < 31. Native initialization
    // only asserts its geometry, so keep this new bridge restriction fail-closed
    // even with MACH_ASSERT=0. This is not a translated upstream C assertion.
    // Page quantum one obtains tree geometry, not a native storage ABI layout.
    assert!(view.capacity_order < 31 && view.maximum_order < view.capacity_order);
    Layout::new(
        view.capacity_order as u32,
        view.minimum_order as u32,
        view.maximum_order as u32,
        1,
    )
    .expect("valid native logmem geometry")
}

unsafe fn counter(view: &View, index: usize) -> &AtomicU32 {
    // SAFETY: every entry points to a live naturally aligned native uint32;
    // native concurrent accesses use the same-width relaxed atomic operations.
    unsafe { AtomicU32::from_ptr(view.counters[index]) }
}

/// Native allocation entry with the original statistics and lock ordering.
///
/// # Safety
/// `context` is the live original descriptor; view fields describe its native
/// storage and naturally aligned counters. `amount` is writable, exclusive, and
/// disjoint from metadata/counters. Initialization and teardown cannot race.
/// If `locked == 0`, the caller serializes metadata access. Otherwise real native
/// hooks acquire/release the descriptor spinlock. No concurrent non-atomic
/// accesses to counters are permitted. All view fields remain immutable.
/// Geometry must satisfy minimum_order <= maximum_order < capacity_order < 31;
/// this narrower candidate restriction is checked even with MACH_ASSERT=0.
#[no_mangle]
pub unsafe extern "C" fn xnu_logmem_allocate(
    context: *mut c_void,
    view: *const View,
    amount: *mut usize,
    locked: u32,
) -> *mut c_void {
    // SAFETY: the native caller keeps the descriptor, immutable View, exact
    // bitmap extent and aligned counters live; metadata is exclusively locked
    // or caller-serialized, and all shared counters use compatible atomics.
    unsafe {
        let view = &*view;
        counter(view, 0).fetch_add(1, Ordering::Relaxed);
        if view.memory.is_null() {
            counter(view, 3).fetch_add(1, Ordering::Relaxed);
            return ptr::null_mut();
        }
        let geometry = layout(view);
        let requested = *amount;
        if requested == 0 || requested > geometry.maximum_size() {
            counter(view, 1).fetch_add(1, Ordering::Relaxed);
            return ptr::null_mut();
        }
        if locked != 0 {
            xnu_logmem_native_lock(context);
        }
        // The borrow covers metadata ONLY, not live allocation bytes. It ends
        // before unlock, counter publication or return to the native caller.
        let reservation = {
            let bitmap = slice::from_raw_parts_mut(view.bitmap, geometry.bitmap_bytes());
            BuddyTree::new(bitmap, geometry)
                .expect("native metadata size")
                .reserve(requested)
        };
        if locked != 0 {
            xnu_logmem_native_unlock(context);
        }
        match reservation {
            Ok((offset, size)) => {
                *amount = size;
                counter(view, 4).fetch_sub(size as u32, Ordering::Relaxed);
                view.memory.add(offset).cast()
            }
            Err(_) => {
                counter(view, 2).fetch_add(1, Ordering::Relaxed);
                ptr::null_mut()
            }
        }
    }
}

/// Release an exact native allocation. Return 0 on success, 1 on invalid
/// geometry; the native caller maps invalid geometry to its assertion policy.
///
/// # Safety
/// Same descriptor/storage/locking contracts as `xnu_logmem_allocate`.
/// `address` and `amount` must be exactly a live allocation returned by that
/// function; all references/accesses to that payload must have ended. The
/// caller must not free twice. This boundary cannot infer allocation ownership.
#[no_mangle]
pub unsafe extern "C" fn xnu_logmem_release(
    context: *mut c_void,
    view: *const View,
    address: *mut c_void,
    amount: usize,
    locked: u32,
) -> u32 {
    // SAFETY: the native caller keeps the descriptor, immutable View, exact
    // bitmap extent and aligned counters live; metadata is exclusively locked
    // or caller-serialized, and all shared counters use compatible atomics.
    unsafe {
        let view = &*view;
        let geometry = layout(view);
        let Some(offset) = (address as usize).checked_sub(view.memory as usize) else {
            return 1;
        };
        if view.memory.is_null()
            || address.is_null()
            || !amount.is_power_of_two()
            || amount < geometry.minimum_size()
            || amount > geometry.maximum_size()
            || !offset.is_multiple_of(amount)
            || offset
                .checked_add(amount)
                .is_none_or(|v| v > geometry.capacity())
        {
            return 1;
        }
        if locked != 0 {
            xnu_logmem_native_lock(context);
        }
        let result = {
            let bitmap = slice::from_raw_parts_mut(view.bitmap, geometry.bitmap_bytes());
            BuddyTree::new(bitmap, geometry)
                .expect("native metadata size")
                .release(offset, amount)
        };
        if locked != 0 {
            xnu_logmem_native_unlock(context);
        }
        if result.is_err() {
            return 1;
        }
        counter(view, 4).fetch_add(amount as u32, Ordering::Relaxed);
        0
    }
}
