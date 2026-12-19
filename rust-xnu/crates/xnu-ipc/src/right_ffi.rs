// Copyright (c) 2000-2007 Apple Inc. All rights reserved.
// Copyright (c) 1991,1990,1989 Carnegie Mellon University. All rights reserved.
// Derived from osfmk/ipc/ipc_right.c. See LICENSES.
//! Native Mach right lifecycle. Every kernel address is an opaque handle.
//!
//! SMR/PAC loads, barriers, actual locks, refcounts, guard exceptions, reverse
//! mapping and notifications stay in typed native callbacks. The algorithm
//! does not retain any Rust borrow of native storage across those operations.
//! Native callers must provide precisely the original ipc_right_* preconditions
//! and a panic-abort runtime. A callback may not unwind into Rust.

use core::{ffi::c_void, ptr};
use xnu_ipc_hash::{
    GENERATION_MASK, ROLLOVER_MASK, TYPE_MASK, entry_generation, name_generation, name_index,
};

use crate::{KERN_INVALID_TASK, KERN_SUCCESS};
type Handle = *mut c_void;
const INVALID_NAME: i32 = 15;
const INVALID_RIGHT: i32 = 17;
const INVALID_CAPABILITY: i32 = 20;
const SEND: u32 = 1 << 16;
const RECEIVE: u32 = 1 << 17;
const SEND_ONCE: u32 = 1 << 18;
const PORT_SET: u32 = 1 << 19;
const DEAD_NAME: u32 = 1 << 20;
const SEND_RECEIVE: u32 = SEND | RECEIVE;
const UREFS: u32 = 0xffff;
const PINNED_SEND: u32 = 0x0040_0000;
const KMSG_DESTINATION: u16 = 1;

#[repr(C)]
struct NoSenders {
    port: Handle,
    mscount: u32,
    is_kobject: i32,
}
impl NoSenders {
    fn empty() -> Self {
        Self {
            port: ptr::null_mut(),
            mscount: 0,
            is_kobject: 0,
        }
    }
}
unsafe extern "C" {
    fn xnu_ipc_right_smr_enter();
    fn xnu_ipc_right_smr_leave();
    fn xnu_ipc_right_table(space: Handle) -> Handle;
    fn xnu_ipc_right_table_entry(table: Handle, index: u32, checked: bool) -> Handle;
    fn xnu_ipc_right_volatile_object(entry: Handle) -> Handle;
    fn xnu_ipc_right_before_lock();
    fn xnu_ipc_right_object_lock(object: Handle) -> bool;
    fn xnu_ipc_right_object_unlock(object: Handle);
    fn xnu_ipc_right_space_lock(space: Handle);
    fn xnu_ipc_right_space_unlock(space: Handle);
    fn xnu_ipc_right_space_active(space: Handle) -> bool;
    fn xnu_ipc_right_lookup(space: Handle, name: u32) -> Handle;
    fn xnu_ipc_right_entry_bits(entry: Handle) -> u32;
    fn xnu_ipc_right_entry_request(entry: Handle) -> u32;
    fn xnu_ipc_right_entry_object(entry: Handle) -> Handle;
    fn xnu_ipc_right_entry_port(entry: Handle) -> Handle;
    fn xnu_ipc_right_entry_pset(entry: Handle) -> Handle;
    fn xnu_ipc_right_port_object(port: Handle) -> Handle;
    fn xnu_ipc_right_pset_object(pset: Handle) -> Handle;
    fn xnu_ipc_right_set_bits(entry: Handle, bits: u32);
    fn xnu_ipc_right_set_request(entry: Handle, request: u32);
    fn xnu_ipc_right_clear_object(entry: Handle);
    fn xnu_ipc_right_port_lock(port: Handle);
    fn xnu_ipc_right_port_unlock(port: Handle);
    fn xnu_ipc_right_port_active(port: Handle) -> bool;
    #[cfg(xnu_mach_assert)]
    fn xnu_ipc_right_port_valid(port: Handle) -> bool;
    fn xnu_ipc_right_port_held(port: Handle);
    fn xnu_ipc_right_require_active(port: Handle);
    fn xnu_ipc_right_in_space(port: Handle, space: Handle) -> bool;
    fn xnu_ipc_right_receiver_name(port: Handle) -> u32;
    fn xnu_ipc_right_hash_lookup(
        space: Handle,
        port: Handle,
        name: *mut u32,
        entry: *mut Handle,
    ) -> bool;
    fn xnu_ipc_right_hash_delete(space: Handle, port: Handle, name: u32, entry: Handle);
    fn xnu_ipc_right_cancel(port: Handle, name: u32, request: u32) -> Handle;
    fn xnu_ipc_right_request_type(port: Handle, name: u32, request: u32) -> u32;
    fn xnu_ipc_right_send_dec(port: Handle) -> u32;
    fn xnu_ipc_right_sonce_dec(port: Handle);
    fn xnu_ipc_right_modified(space: Handle, name: u32, entry: Handle);
    fn xnu_ipc_right_dealloc(space: Handle, port: Handle, name: u32, entry: Handle);
    fn xnu_ipc_right_pset_lock(pset: Handle);
    #[cfg(xnu_mach_assert)]
    fn xnu_ipc_right_pset_active(pset: Handle) -> bool;
    fn xnu_ipc_right_pset_destroy(space: Handle, pset: Handle);
    fn xnu_ipc_right_port_destroy(port: Handle);
    fn xnu_ipc_right_sonce_notify_unlock(port: Handle);
    fn xnu_ipc_right_release(port: Handle);
    fn xnu_ipc_right_no_senders_prepare(port: Handle, request: *mut NoSenders);
    fn xnu_ipc_right_no_senders_emit(request: *const NoSenders);
    fn xnu_ipc_right_deleted(request: Handle, name: u32);
    fn xnu_ipc_right_guarded(port: Handle) -> bool;
    fn xnu_ipc_right_context(port: Handle) -> u64;
    fn xnu_ipc_right_invalid_name(name: u32);
    fn xnu_ipc_right_guard_destroy(name: u32, context: u64);
    fn xnu_ipc_right_guard_pinned(space: Handle, name: u32);
    fn xnu_ipc_right_unreachable(operation: u32) -> !;
}

/// # Safety
/// Same live-space/object and writable nonaliasing output contracts as
/// ipc_right_lookup_read. No caller lock; successful object is returned locked.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xnu_rs_ipc_right_lookup_read(
    space: Handle,
    name: u32,
    bitsp: *mut u32,
    objectp: *mut Handle,
) -> i32 {
    // SAFETY: the unsafe native caller supplies the live space/port/entry
    // and valid output slots described above. Native callbacks enforce the
    // original SMR, lock and reference protocol; this block retains only opaque
    // handles, never Rust object borrows across unlock, destruction or callbacks.
    unsafe {
        let index = name_index(name);
        if index == 0 {
            bitsp.write(0);
            objectp.write(ptr::null_mut());
            return INVALID_NAME;
        }
        xnu_ipc_right_smr_enter();
        let table = xnu_ipc_right_table(space);
        if table.is_null() {
            xnu_ipc_right_smr_leave();
            return KERN_INVALID_TASK;
        }
        let entry = xnu_ipc_right_table_entry(table, index, true);
        if entry.is_null() {
            xnu_ipc_right_smr_leave();
            return INVALID_NAME;
        }
        let object = xnu_ipc_right_volatile_object(entry);
        xnu_ipc_right_before_lock();
        if object.is_null() || !xnu_ipc_right_object_lock(object) {
            xnu_ipc_right_smr_leave();
            return INVALID_NAME;
        }
        let table = xnu_ipc_right_table(space);
        let mut result = KERN_INVALID_TASK;
        if !table.is_null() {
            let entry = xnu_ipc_right_table_entry(table, index, false);
            result = INVALID_NAME;
            if xnu_ipc_right_entry_object(entry) == object {
                let bits = xnu_ipc_right_entry_bits(entry);
                if entry_generation(bits) == name_generation(name) && bits & TYPE_MASK != 0 {
                    xnu_ipc_right_smr_leave();
                    bitsp.write(bits);
                    objectp.write(object);
                    return KERN_SUCCESS;
                }
            }
        }
        xnu_ipc_right_object_unlock(object);
        xnu_ipc_right_smr_leave();
        result
    }
}

/// # Safety
/// Live nonnull space, no lock held; valid entry output. Success retains the
/// space write lock; failure leaves output untouched and space unlocked.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xnu_rs_ipc_right_lookup_write(
    space: Handle,
    name: u32,
    entryp: *mut Handle,
) -> i32 {
    // SAFETY: the unsafe native caller supplies the live space/port/entry
    // and valid output slots described above. Native callbacks enforce the
    // original SMR, lock and reference protocol; this block retains only opaque
    // handles, never Rust object borrows across unlock, destruction or callbacks.
    unsafe {
        // C assert: compiled only when the native MACH_ASSERT setting is 1.
        #[cfg(xnu_mach_assert)]
        assert!(!space.is_null());
        xnu_ipc_right_space_lock(space);
        if !xnu_ipc_right_space_active(space) {
            xnu_ipc_right_space_unlock(space);
            return KERN_INVALID_TASK;
        }
        let entry = xnu_ipc_right_lookup(space, name);
        if entry.is_null() {
            xnu_ipc_right_space_unlock(space);
            return INVALID_NAME;
        }
        entryp.write(entry);
        KERN_SUCCESS
    }
}

/// # Safety
/// As lookup_write, with two writable output handles. Native signature permits
/// aliased outputs, which preserve the original ordered writes on success.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xnu_rs_ipc_right_lookup_two_write(
    space: Handle,
    name1: u32,
    entryp1: *mut Handle,
    name2: u32,
    entryp2: *mut Handle,
) -> i32 {
    // SAFETY: the unsafe native caller supplies the live space/port/entry
    // and valid output slots described above. Native callbacks enforce the
    // original SMR, lock and reference protocol; this block retains only opaque
    // handles, never Rust object borrows across unlock, destruction or callbacks.
    unsafe {
        // C assert: compiled only when the native MACH_ASSERT setting is 1.
        #[cfg(xnu_mach_assert)]
        assert!(!space.is_null());
        xnu_ipc_right_space_lock(space);
        if !xnu_ipc_right_space_active(space) {
            xnu_ipc_right_space_unlock(space);
            return KERN_INVALID_TASK;
        }
        let first = xnu_ipc_right_lookup(space, name1);
        if first.is_null() {
            xnu_ipc_right_space_unlock(space);
            xnu_ipc_right_invalid_name(name1);
            return INVALID_NAME;
        }
        let second = xnu_ipc_right_lookup(space, name2);
        if second.is_null() {
            xnu_ipc_right_space_unlock(space);
            xnu_ipc_right_invalid_name(name2);
            return INVALID_NAME;
        }
        entryp1.write(first);
        entryp2.write(second);
        KERN_SUCCESS
    }
}

/// # Safety
/// Active read/write-locked space and active locked port; valid outputs.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xnu_rs_ipc_right_reverse(
    space: Handle,
    port: Handle,
    namep: *mut u32,
    entryp: *mut Handle,
) -> bool {
    // SAFETY: the unsafe native caller supplies the live space/port/entry
    // and valid output slots described above. Native callbacks enforce the
    // original SMR, lock and reference protocol; this block retains only opaque
    // handles, never Rust object borrows across unlock, destruction or callbacks.
    unsafe {
        // C assert: compiled only when the native MACH_ASSERT setting is 1.
        #[cfg(xnu_mach_assert)]
        assert!(xnu_ipc_right_space_active(space));
        xnu_ipc_right_require_active(port);
        xnu_ipc_right_port_held(port);
        if xnu_ipc_right_in_space(port, space) {
            let name = xnu_ipc_right_receiver_name(port);
            // C assert: compiled only when the native MACH_ASSERT setting is 1.
            #[cfg(xnu_mach_assert)]
            assert_ne!(name, 0);
            let entry = xnu_ipc_right_lookup(space, name);
            // C assert: compiled only when the native MACH_ASSERT setting is 1.
            #[cfg(xnu_mach_assert)]
            assert!(!entry.is_null());
            // C assert: compiled only when the native MACH_ASSERT setting is 1.
            #[cfg(xnu_mach_assert)]
            assert_ne!(xnu_ipc_right_entry_bits(entry) & RECEIVE, 0);
            // C assert: compiled only when the native MACH_ASSERT setting is 1.
            #[cfg(xnu_mach_assert)]
            assert_eq!(xnu_ipc_right_entry_port(entry), port);
            namep.write(name);
            entryp.write(entry);
            return true;
        }
        if xnu_ipc_right_hash_lookup(space, port, namep, entryp) {
            #[cfg(xnu_mach_assert)]
            let entry = entryp.read();
            // C assert: compiled only when the native MACH_ASSERT setting is 1.
            #[cfg(xnu_mach_assert)]
            assert!(!entry.is_null());
            // C assert: compiled only when the native MACH_ASSERT setting is 1.
            #[cfg(xnu_mach_assert)]
            assert_eq!(xnu_ipc_right_entry_bits(entry) & TYPE_MASK, SEND);
            // C assert: compiled only when the native MACH_ASSERT setting is 1.
            #[cfg(xnu_mach_assert)]
            assert_eq!(xnu_ipc_right_entry_port(entry), port);
            return true;
        }
        false
    }
}

/// # Safety
/// Space write-locked and active port locked; valid entry for this port/name.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xnu_rs_ipc_right_request_cancel(
    port: Handle,
    name: u32,
    entry: Handle,
) -> Handle {
    // SAFETY: the unsafe native caller supplies the live space/port/entry
    // and valid output slots described above. Native callbacks enforce the
    // original SMR, lock and reference protocol; this block retains only opaque
    // handles, never Rust object borrows across unlock, destruction or callbacks.
    unsafe {
        let request = xnu_ipc_right_entry_request(entry);
        if request != 0 {
            xnu_ipc_right_set_request(entry, 0);
            return xnu_ipc_right_cancel(port, name, request);
        }
        ptr::null_mut()
    }
}

/// # Safety
/// Valid entry in an active write-locked space.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xnu_rs_ipc_right_inuse(entry: Handle) -> bool {
    // SAFETY: the unsafe native caller supplies the live space/port/entry
    // and valid output slots described above. Native callbacks enforce the
    // original SMR, lock and reference protocol; this block retains only opaque
    // handles, never Rust object borrows across unlock, destruction or callbacks.
    unsafe { xnu_ipc_right_entry_bits(entry) & TYPE_MASK != 0 }
}

/// # Safety
/// Active write-locked space; entry denotes port, initially unlocked. False
/// retains port lock. True leaves port unlocked and a reference for caller.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xnu_rs_ipc_right_check(
    space: Handle,
    port: Handle,
    name: u32,
    entry: Handle,
    reason: u16,
) -> bool {
    // SAFETY: the unsafe native caller supplies the live space/port/entry
    // and valid output slots described above. Native callbacks enforce the
    // original SMR, lock and reference protocol; this block retains only opaque
    // handles, never Rust object borrows across unlock, destruction or callbacks.
    unsafe {
        // C assert: compiled only when the native MACH_ASSERT setting is 1.
        #[cfg(xnu_mach_assert)]
        assert!(xnu_ipc_right_space_active(space));
        // C assert: compiled only when the native MACH_ASSERT setting is 1.
        #[cfg(xnu_mach_assert)]
        assert_eq!(xnu_ipc_right_entry_port(entry), port);
        xnu_ipc_right_port_lock(port);
        if xnu_ipc_right_port_active(port)
            || (reason == KMSG_DESTINATION
                && xnu_ipc_right_entry_request(entry) == 0
                && xnu_ipc_right_entry_bits(entry) & SEND_ONCE != 0)
        {
            return false;
        }
        let mut bits = xnu_ipc_right_entry_bits(entry);
        // C assert: compiled only when the native MACH_ASSERT setting is 1.
        #[cfg(xnu_mach_assert)]
        assert_eq!(bits & RECEIVE, 0);
        // C assert: compiled only when the native MACH_ASSERT setting is 1.
        #[cfg(xnu_mach_assert)]
        assert_ne!(bits & UREFS, 0);
        if bits & SEND != 0 {
            // C assert: compiled only when the native MACH_ASSERT setting is 1.
            #[cfg(xnu_mach_assert)]
            assert_eq!(bits & TYPE_MASK, SEND);
            xnu_ipc_right_send_dec(port);
            xnu_ipc_right_hash_delete(space, port, name, entry);
        } else {
            // C assert: compiled only when the native MACH_ASSERT setting is 1.
            #[cfg(xnu_mach_assert)]
            assert_eq!(bits & TYPE_MASK, SEND_ONCE);
            // C assert: compiled only when the native MACH_ASSERT setting is 1.
            #[cfg(xnu_mach_assert)]
            assert_eq!(bits & UREFS, 1);
            xnu_ipc_right_sonce_dec(port);
        }
        bits = (bits & !(TYPE_MASK | PINNED_SEND)) | DEAD_NAME;
        let request = xnu_ipc_right_entry_request(entry);
        if request != 0 {
            if xnu_ipc_right_request_type(port, name, request) != 0 && bits & UREFS < UREFS {
                bits += 1;
            }
            xnu_ipc_right_set_request(entry, 0);
        }
        xnu_ipc_right_set_bits(entry, bits);
        xnu_ipc_right_clear_object(entry);
        xnu_ipc_right_port_unlock(port);
        xnu_ipc_right_modified(space, name, entry);
        true
    }
}

/// # Safety
/// Dead unlocked space and live termination entry. Consumes precisely the
/// entry's object reference; caller retains exclusive termination access.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xnu_rs_ipc_right_terminate(space: Handle, name: u32, entry: Handle) {
    // SAFETY: the unsafe native caller supplies the live space/port/entry
    // and valid output slots described above. Native callbacks enforce the
    // original SMR, lock and reference protocol; this block retains only opaque
    // handles, never Rust object borrows across unlock, destruction or callbacks.
    unsafe {
        let kind = xnu_ipc_right_entry_bits(entry) & TYPE_MASK;
        // C assert: compiled only when the native MACH_ASSERT setting is 1.
        #[cfg(xnu_mach_assert)]
        assert!(!xnu_ipc_right_space_active(space));
        match kind {
            DEAD_NAME => {
                // C assert: compiled only when the native MACH_ASSERT setting is 1.
                #[cfg(xnu_mach_assert)]
                assert_eq!(xnu_ipc_right_entry_request(entry), 0);
                // C assert: compiled only when the native MACH_ASSERT setting is 1.
                #[cfg(xnu_mach_assert)]
                assert!(xnu_ipc_right_entry_object(entry).is_null());
            }
            PORT_SET => {
                let pset = xnu_ipc_right_entry_pset(entry);
                // C assert: compiled only when the native MACH_ASSERT setting is 1.
                #[cfg(xnu_mach_assert)]
                assert_eq!(xnu_ipc_right_entry_request(entry), 0);
                xnu_ipc_right_pset_lock(pset);
                xnu_ipc_right_pset_destroy(space, pset);
            }
            SEND | RECEIVE | SEND_RECEIVE | SEND_ONCE => {
                let port = xnu_ipc_right_entry_port(entry);
                let mut request = ptr::null_mut();
                let mut ns = NoSenders::empty();
                xnu_ipc_right_port_lock(port);
                if xnu_ipc_right_port_active(port) {
                    request = xnu_rs_ipc_right_request_cancel(port, name, entry);
                }
                if kind & SEND != 0 && xnu_ipc_right_send_dec(port) == 0 {
                    xnu_ipc_right_no_senders_prepare(port, &mut ns);
                }
                if kind & RECEIVE != 0 {
                    // C assert: compiled only when the native MACH_ASSERT setting is 1.
                    #[cfg(xnu_mach_assert)]
                    assert_eq!(xnu_ipc_right_receiver_name(port), name);
                    // C assert: compiled only when the native MACH_ASSERT setting is 1.
                    #[cfg(xnu_mach_assert)]
                    assert!(xnu_ipc_right_in_space(port, space));
                    xnu_ipc_right_port_destroy(port);
                } else if kind & SEND_ONCE != 0 {
                    xnu_ipc_right_sonce_notify_unlock(port);
                } else {
                    // C assert: compiled only when the native MACH_ASSERT setting is 1.
                    #[cfg(xnu_mach_assert)]
                    assert!(!xnu_ipc_right_in_space(port, space));
                    xnu_ipc_right_port_unlock(port);
                    xnu_ipc_right_release(port);
                }
                xnu_ipc_right_no_senders_emit(&ns);
                if !request.is_null() {
                    xnu_ipc_right_deleted(request, name);
                }
            }
            _ => xnu_ipc_right_unreachable(1),
        }
        xnu_ipc_right_clear_object(entry);
        xnu_ipc_right_set_bits(
            entry,
            xnu_ipc_right_entry_bits(entry) & (GENERATION_MASK | ROLLOVER_MASK),
        );
    }
}

/// # Safety
/// Active write-locked space and valid entry. Always unlocks the space;
/// successful destruction consumes entry/object rights; errors consume none.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xnu_rs_ipc_right_destroy(space: Handle, name: u32, entry: Handle) -> i32 {
    // SAFETY: the unsafe native caller supplies the live space/port/entry
    // and valid output slots described above. Native callbacks enforce the
    // original SMR, lock and reference protocol; this block retains only opaque
    // handles, never Rust object borrows across unlock, destruction or callbacks.
    unsafe {
        let bits = xnu_ipc_right_entry_bits(entry);
        let kind = bits & TYPE_MASK;
        // C assert: compiled only when the native MACH_ASSERT setting is 1.
        #[cfg(xnu_mach_assert)]
        assert!(xnu_ipc_right_space_active(space));
        match kind {
            DEAD_NAME => {
                // C assert: compiled only when the native MACH_ASSERT setting is 1.
                #[cfg(xnu_mach_assert)]
                assert_eq!(xnu_ipc_right_entry_request(entry), 0);
                // C assert: compiled only when the native MACH_ASSERT setting is 1.
                #[cfg(xnu_mach_assert)]
                assert!(xnu_ipc_right_entry_object(entry).is_null());
                xnu_ipc_right_dealloc(space, ptr::null_mut(), name, entry);
                xnu_ipc_right_space_unlock(space);
            }
            PORT_SET => {
                let pset = xnu_ipc_right_entry_pset(entry);
                // C assert: compiled only when the native MACH_ASSERT setting is 1.
                #[cfg(xnu_mach_assert)]
                assert_eq!(xnu_ipc_right_entry_request(entry), 0);
                // C assert: compiled only when the native MACH_ASSERT setting is 1.
                #[cfg(xnu_mach_assert)]
                assert!(!pset.is_null());
                xnu_ipc_right_pset_lock(pset);
                // C assert: compiled only when the native MACH_ASSERT setting is 1.
                #[cfg(xnu_mach_assert)]
                assert!(xnu_ipc_right_pset_active(pset));
                xnu_ipc_right_dealloc(space, xnu_ipc_right_pset_object(pset), name, entry);
                xnu_ipc_right_space_unlock(space);
                xnu_ipc_right_pset_destroy(space, pset);
            }
            SEND | RECEIVE | SEND_RECEIVE | SEND_ONCE => {
                let port = xnu_ipc_right_entry_port(entry);
                let mut ns = NoSenders::empty();
                let mut request = ptr::null_mut();
                xnu_ipc_right_port_lock(port);
                if kind & RECEIVE != 0 && xnu_ipc_right_guarded(port) {
                    let context = xnu_ipc_right_context(port);
                    if context != 0 {
                        xnu_ipc_right_port_unlock(port);
                        xnu_ipc_right_space_unlock(space);
                        xnu_ipc_right_guard_destroy(name, context);
                        return INVALID_RIGHT;
                    }
                }
                if bits & PINNED_SEND != 0 && xnu_ipc_right_port_active(port) {
                    xnu_ipc_right_port_unlock(port);
                    xnu_ipc_right_space_unlock(space);
                    xnu_ipc_right_guard_pinned(space, name);
                    return INVALID_CAPABILITY;
                }
                if xnu_ipc_right_port_active(port) {
                    request = xnu_rs_ipc_right_request_cancel(port, name, entry);
                } else {
                    // C assert: compiled only when the native MACH_ASSERT setting is 1.
                    #[cfg(xnu_mach_assert)]
                    assert_eq!(kind & RECEIVE, 0);
                    xnu_ipc_right_set_request(entry, 0);
                }
                if kind == SEND {
                    xnu_ipc_right_hash_delete(space, port, name, entry);
                }
                xnu_ipc_right_dealloc(space, xnu_ipc_right_port_object(port), name, entry);
                xnu_ipc_right_space_unlock(space);
                if kind & SEND != 0 && xnu_ipc_right_send_dec(port) == 0 {
                    xnu_ipc_right_no_senders_prepare(port, &mut ns);
                }
                if kind & RECEIVE != 0 {
                    xnu_ipc_right_require_active(port);
                    // C assert: compiled only when the native MACH_ASSERT setting is 1.
                    #[cfg(xnu_mach_assert)]
                    assert!(xnu_ipc_right_in_space(port, space));
                    xnu_ipc_right_port_destroy(port);
                } else if kind & SEND_ONCE != 0 {
                    xnu_ipc_right_sonce_notify_unlock(port);
                } else {
                    // C assert: compiled only when the native MACH_ASSERT setting is 1.
                    #[cfg(xnu_mach_assert)]
                    assert!(!xnu_ipc_right_in_space(port, space));
                    xnu_ipc_right_port_unlock(port);
                    xnu_ipc_right_release(port);
                }
                xnu_ipc_right_no_senders_emit(&ns);
                if !request.is_null() {
                    xnu_ipc_right_deleted(request, name);
                }
            }
            _ => xnu_ipc_right_unreachable(2),
        }
        KERN_SUCCESS
    }
}

/// # Safety
/// Active write-locked space, valid entry and writable type/urefs outputs.
/// Space is unlocked; a dead port's entry reference is released before return.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xnu_rs_ipc_right_info(
    space: Handle,
    name: u32,
    entry: Handle,
    typep: *mut u32,
    urefsp: *mut u32,
) -> i32 {
    // SAFETY: the unsafe native caller supplies the live space/port/entry
    // and valid output slots described above. Native callbacks enforce the
    // original SMR, lock and reference protocol; this block retains only opaque
    // handles, never Rust object borrows across unlock, destruction or callbacks.
    unsafe {
        let mut bits = xnu_ipc_right_entry_bits(entry);
        let request = xnu_ipc_right_entry_request(entry);
        let port = xnu_ipc_right_entry_port(entry);
        let mut kind = 0;
        if bits & RECEIVE != 0 {
            // C assert: compiled only when the native MACH_ASSERT setting is 1.
            #[cfg(xnu_mach_assert)]
            assert!(xnu_ipc_right_port_valid(port));
            if request != 0 {
                xnu_ipc_right_port_lock(port);
                xnu_ipc_right_require_active(port);
                kind |= xnu_ipc_right_request_type(port, name, request);
                xnu_ipc_right_port_unlock(port);
            }
            xnu_ipc_right_space_unlock(space);
        } else if bits & (SEND | SEND_ONCE) != 0 {
            if !xnu_rs_ipc_right_check(space, port, name, entry, 0) {
                if request != 0 {
                    kind |= xnu_ipc_right_request_type(port, name, request);
                }
                xnu_ipc_right_port_unlock(port);
                xnu_ipc_right_space_unlock(space);
            } else {
                bits = xnu_ipc_right_entry_bits(entry);
                // C assert: compiled only when the native MACH_ASSERT setting is 1.
                #[cfg(xnu_mach_assert)]
                assert_eq!(bits & TYPE_MASK, DEAD_NAME);
                xnu_ipc_right_space_unlock(space);
                xnu_ipc_right_release(port);
            }
        } else {
            xnu_ipc_right_space_unlock(space);
        }
        kind |= bits & TYPE_MASK;
        typep.write(kind);
        urefsp.write(bits & UREFS);
        KERN_SUCCESS
    }
}
