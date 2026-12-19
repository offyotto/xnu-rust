//! Opt-in C boundary. Kernel objects and spaces are opaque pointers; every
//! layout-dependent access and pointer-authenticated assignment remains in C.
//!
//! # Safety contract
//! Every exported routine has the same live-object, lock, output-pointer and
//! active-space preconditions as its `ipc_entry_*` C caller. No C exception or
//! Rust unwind may cross this ABI. The kernel supplies a panic-abort runtime.
//! A local wrapper exists for each call, but no Rust reference to C kernel
//! storage is ever created or retained across lock/grow transitions.

use crate::*;
use core::{ffi::c_void, ptr};

#[repr(C)]
struct Snapshot {
    object: *mut c_void,
    bits: u32,
    request: u32,
}

unsafe extern "C" {
    fn xnu_ipc_space_lock(space: *mut c_void);
    fn xnu_ipc_space_unlock(space: *mut c_void);
    fn xnu_ipc_space_active(space: *mut c_void) -> bool;
    fn xnu_ipc_space_state(space: *mut c_void, out: *mut State);
    fn xnu_ipc_entry_maximum_count() -> u32;
    fn xnu_ipc_entry_read(space: *mut c_void, index: u32, out: *mut Snapshot) -> bool;
    fn xnu_ipc_entry_set_bits(space: *mut c_void, index: u32, bits: u32);
    fn xnu_ipc_entry_set_request(space: *mut c_void, index: u32, request: u32);
    fn xnu_ipc_entry_set_object(space: *mut c_void, index: u32, object: *mut c_void);
    fn xnu_ipc_space_set_free(space: *mut c_void, free: u32);
    fn xnu_ipc_space_set_modified(space: *mut c_void, low: u32, high: u32);
    fn xnu_ipc_entry_random_roll(space: *mut c_void) -> u32;
    fn xnu_ipc_entry_check_claim(object: *mut c_void);
    fn xnu_ipc_entry_check_dealloc(object: *mut c_void);
    fn xnu_ipc_space_check_limit(space: *mut c_void);
    fn xnu_ipc_entry_trace(space: *mut c_void, name: u32, bits: u32);
    fn xnu_ipc_entry_grow(space: *mut c_void, target: u32) -> i32;
    fn xnu_ipc_entry_invariant_failure(reason: u32) -> !;
}

struct NativeSpace(*mut c_void);

impl Space for NativeSpace {
    type Object = *mut c_void;
    fn null_object() -> Self::Object {
        ptr::null_mut()
    }
    fn lock(&mut self) {
        // SAFETY: NativeSpace is private and constructed only by unsafe exports
        // whose callers guarantee live space/objects and valid nonaliasing outputs;
        // the Space algorithm preserves the required native lock protocol and
        // validated indices, and callbacks retain ownership of native storage.
        unsafe { xnu_ipc_space_lock(self.0) }
    }
    fn unlock(&mut self) {
        // SAFETY: NativeSpace is private and constructed only by unsafe exports
        // whose callers guarantee live space/objects and valid nonaliasing outputs;
        // the Space algorithm preserves the required native lock protocol and
        // validated indices, and callbacks retain ownership of native storage.
        unsafe { xnu_ipc_space_unlock(self.0) }
    }
    fn active(&self) -> bool {
        // SAFETY: NativeSpace is private and constructed only by unsafe exports
        // whose callers guarantee live space/objects and valid nonaliasing outputs;
        // the Space algorithm preserves the required native lock protocol and
        // validated indices, and callbacks retain ownership of native storage.
        unsafe { xnu_ipc_space_active(self.0) }
    }
    fn state(&self) -> State {
        let mut state = State {
            count: 0,
            free: 0,
            hashed: 0,
            low_mod: 0,
            high_mod: 0,
        };
        // SAFETY: NativeSpace is private and constructed only by unsafe exports
        // whose callers guarantee live space/objects and valid nonaliasing outputs;
        // the Space algorithm preserves the required native lock protocol and
        // validated indices, and callbacks retain ownership of native storage.
        unsafe { xnu_ipc_space_state(self.0, &mut state) };
        state
    }
    fn maximum_count(&self) -> u32 {
        // SAFETY: this native query takes no pointers, uses its declared C ABI
        // and returns only a scalar; the kernel hook has no caller memory contract.
        unsafe { xnu_ipc_entry_maximum_count() }
    }
    fn entry(&self, index: u32) -> Option<Entry<Self::Object>> {
        let mut snapshot = Snapshot {
            object: ptr::null_mut(),
            bits: 0,
            request: 0,
        };
        // SAFETY: NativeSpace is private and constructed only by unsafe exports
        // whose callers guarantee live space/objects and valid nonaliasing outputs;
        // the Space algorithm preserves the required native lock protocol and
        // validated indices, and callbacks retain ownership of native storage.
        if unsafe { xnu_ipc_entry_read(self.0, index, &mut snapshot) } {
            Some(Entry {
                object: snapshot.object,
                bits: snapshot.bits,
                request: snapshot.request,
            })
        } else {
            None
        }
    }
    fn set_bits(&mut self, index: u32, bits: u32) {
        // SAFETY: NativeSpace is private and constructed only by unsafe exports
        // whose callers guarantee live space/objects and valid nonaliasing outputs;
        // the Space algorithm preserves the required native lock protocol and
        // validated indices, and callbacks retain ownership of native storage.
        unsafe { xnu_ipc_entry_set_bits(self.0, index, bits) }
    }
    fn set_request(&mut self, index: u32, request: u32) {
        // SAFETY: NativeSpace is private and constructed only by unsafe exports
        // whose callers guarantee live space/objects and valid nonaliasing outputs;
        // the Space algorithm preserves the required native lock protocol and
        // validated indices, and callbacks retain ownership of native storage.
        unsafe { xnu_ipc_entry_set_request(self.0, index, request) }
    }
    fn set_object(&mut self, index: u32, object: Self::Object) {
        // SAFETY: NativeSpace is private and constructed only by unsafe exports
        // whose callers guarantee live space/objects and valid nonaliasing outputs;
        // the Space algorithm preserves the required native lock protocol and
        // validated indices, and callbacks retain ownership of native storage.
        unsafe { xnu_ipc_entry_set_object(self.0, index, object) }
    }
    fn set_free(&mut self, free: u32) {
        // SAFETY: NativeSpace is private and constructed only by unsafe exports
        // whose callers guarantee live space/objects and valid nonaliasing outputs;
        // the Space algorithm preserves the required native lock protocol and
        // validated indices, and callbacks retain ownership of native storage.
        unsafe { xnu_ipc_space_set_free(self.0, free) }
    }
    fn set_modified_bounds(&mut self, low: u32, high: u32) {
        // SAFETY: NativeSpace is private and constructed only by unsafe exports
        // whose callers guarantee live space/objects and valid nonaliasing outputs;
        // the Space algorithm preserves the required native lock protocol and
        // validated indices, and callbacks retain ownership of native storage.
        unsafe { xnu_ipc_space_set_modified(self.0, low, high) }
    }
    fn random_roll_bits(&mut self) -> u32 {
        // SAFETY: NativeSpace is private and constructed only by unsafe exports
        // whose callers guarantee live space/objects and valid nonaliasing outputs;
        // the Space algorithm preserves the required native lock protocol and
        // validated indices, and callbacks retain ownership of native storage.
        unsafe { xnu_ipc_entry_random_roll(self.0) }
    }
    fn check_object_claim_lock(&mut self, object: Self::Object) {
        // SAFETY: NativeSpace is private and constructed only by unsafe exports
        // whose callers guarantee live space/objects and valid nonaliasing outputs;
        // the Space algorithm preserves the required native lock protocol and
        // validated indices, and callbacks retain ownership of native storage.
        unsafe { xnu_ipc_entry_check_claim(object) }
    }
    fn check_object_dealloc_lock(&mut self, object: Self::Object) {
        // SAFETY: NativeSpace is private and constructed only by unsafe exports
        // whose callers guarantee live space/objects and valid nonaliasing outputs;
        // the Space algorithm preserves the required native lock protocol and
        // validated indices, and callbacks retain ownership of native storage.
        unsafe { xnu_ipc_entry_check_dealloc(object) }
    }
    fn check_limit_exceeded(&mut self) {
        // SAFETY: NativeSpace is private and constructed only by unsafe exports
        // whose callers guarantee live space/objects and valid nonaliasing outputs;
        // the Space algorithm preserves the required native lock protocol and
        // validated indices, and callbacks retain ownership of native storage.
        unsafe { xnu_ipc_space_check_limit(self.0) }
    }
    fn trace_modified(&mut self, name: u32, bits: u32) {
        // SAFETY: NativeSpace is private and constructed only by unsafe exports
        // whose callers guarantee live space/objects and valid nonaliasing outputs;
        // the Space algorithm preserves the required native lock protocol and
        // validated indices, and callbacks retain ownership of native storage.
        unsafe { xnu_ipc_entry_trace(self.0, name, bits) }
    }
    fn grow(&mut self, target: u32) -> i32 {
        // SAFETY: NativeSpace is private and constructed only by unsafe exports
        // whose callers guarantee live space/objects and valid nonaliasing outputs;
        // the Space algorithm preserves the required native lock protocol and
        // validated indices, and callbacks retain ownership of native storage.
        unsafe { xnu_ipc_entry_grow(self.0, target) }
    }
    fn invariant_failure(&self, reason: Invariant) -> ! {
        // SAFETY: reason is a defined Failure discriminator; the native callback
        // has the declared nonreturning C ABI and does not unwind into Rust.
        unsafe { xnu_ipc_entry_invariant_failure(reason as u32) }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn xnu_rs_ipc_entry_name_mask(name: u32) -> u32 {
    name_mask(name)
}

/// # Safety
/// Caller provides a live active space read/write-locked throughout.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xnu_rs_ipc_entry_lookup(space: *mut c_void, name: u32) -> u32 {
    lookup(&NativeSpace(space), name).unwrap_or(0)
}

/// # Safety
/// Caller provides an active write-locked space throughout.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xnu_rs_ipc_entries_hold(space: *mut c_void, needed: u32) -> i32 {
    hold(&mut NativeSpace(space), needed)
}

/// # Safety
/// Active write-locked space with a held free entry; object is null, locked or
/// uninitialized. Both outputs are valid, nonaliasing writable `uint32_t`s.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xnu_rs_ipc_entry_claim(
    space: *mut c_void,
    object: *mut c_void,
    name: *mut u32,
    index: *mut u32,
) -> i32 {
    let claimed = claim(&mut NativeSpace(space), object);
    // SAFETY: NativeSpace is private and constructed only by unsafe exports
    // whose callers guarantee live space/objects and valid nonaliasing outputs;
    // the Space algorithm preserves the required native lock protocol and
    // validated indices, and callbacks retain ownership of native storage.
    unsafe {
        name.write(claimed.name);
        index.write(claimed.index);
    }
    KERN_SUCCESS
}

/// # Safety
/// Live space, initially unlocked; live appropriately locked/uninitialized
/// object or null; nonaliasing writable output pointers. Success retains lock.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xnu_rs_ipc_entry_alloc(
    space: *mut c_void,
    object: *mut c_void,
    name: *mut u32,
    index: *mut u32,
) -> i32 {
    match allocate(&mut NativeSpace(space), object) {
        Ok(claimed) => {
            // SAFETY: NativeSpace is private and constructed only by unsafe exports
            // whose callers guarantee live space/objects and valid nonaliasing outputs;
            // the Space algorithm preserves the required native lock protocol and
            // validated indices, and callbacks retain ownership of native storage.
            unsafe {
                name.write(claimed.name);
                index.write(claimed.index);
            }
            KERN_SUCCESS
        }
        Err(error) => error,
    }
}

/// # Safety
/// Live initially unlocked space, valid non-null/non-dead name, writable index.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xnu_rs_ipc_entry_alloc_name(
    space: *mut c_void,
    name: u32,
    index: *mut u32,
) -> i32 {
    match allocate_name(&mut NativeSpace(space), name) {
        Ok(found) => {
            // SAFETY: NativeSpace is private and constructed only by unsafe exports
            // whose callers guarantee live space/objects and valid nonaliasing outputs;
            // the Space algorithm preserves the required native lock protocol and
            // validated indices, and callbacks retain ownership of native storage.
            unsafe { index.write(found) };
            KERN_SUCCESS
        }
        Err(error) => error,
    }
}

/// # Safety
/// Active write-locked space, matching entry/name/object, cleared request and
/// reverse mapping, object's native lock held. The C wrapper checks entry ptr.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xnu_rs_ipc_entry_dealloc(
    space: *mut c_void,
    object: *mut c_void,
    name: u32,
) {
    deallocate(&mut NativeSpace(space), object, name);
}

/// # Safety
/// Exclusive space access under original modified() contract, matching entry.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xnu_rs_ipc_entry_modified(space: *mut c_void, name: u32) {
    modified(&mut NativeSpace(space), name);
}

#[cfg(all(test, feature = "c-oracle"))]
mod layout_tests {
    use super::*;
    use core::mem::{align_of, offset_of, size_of};
    unsafe extern "C" {
        fn xnu20_bridge_layout(field: u32) -> usize;
    }
    #[test]
    fn bridge_records_match_native_c_not_kernel_structs() {
        let rust = [
            size_of::<Snapshot>(),
            align_of::<Snapshot>(),
            offset_of!(Snapshot, object),
            offset_of!(Snapshot, bits),
            offset_of!(Snapshot, request),
            size_of::<State>(),
            align_of::<State>(),
            offset_of!(State, count),
            offset_of!(State, free),
            offset_of!(State, hashed),
            offset_of!(State, low_mod),
            offset_of!(State, high_mod),
        ];
        for (field, layout) in rust.into_iter().enumerate() {
            assert_eq!(layout, unsafe { xnu20_bridge_layout(field as u32) });
        }
    }
}
