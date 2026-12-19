// Copyright (c) 2018 Apple Inc. All rights reserved.
// Derived from osfmk/kern/priority_queue.h and libkern/c++/priority_queue.cpp.
// Licensed under the Apple Public Source License 2.0; see LICENSE.
//! Optional LP64 C ABI boundary for the pinned XNU declarations.
//!
//! Emits all 48 Clang `overloadable` entry points with their exact Itanium
//! symbol spellings. The original C header supplies initialization, peeking,
//! priority access and enclosing-object macros without changes. Generic
//! comparators and destroy callbacks use the Block_layout prefix documented
//! in `libkern/libkern/Block_private.h`; they are borrowed, never copied.
//!
//! # Integration requirements
//!
//! Do not link these definitions alongside `priority_queue.cpp`. Callers must
//! honor the original XNU lifetime and serialization contracts, pass live
//! blocks, and not unwind or re-enter through callbacks. Match the crate's
//! `kernel-tagging` feature to the C kernel configuration. This boundary has
//! been exercised by a host Clang C++ caller using the original header; Apple
//! kernel linking and ARM64e authenticated block invocations are unverified.

#[cfg(not(target_pointer_width = "64"))]
compile_error!("The C ABI symbol spellings in this module require LP64");

use crate::*;
use core::ffi::c_void;

// Only the invoke field is read. Prefix layout matches Block_layout, not the
// optional descriptor or captures following it. Both may remain opaque.
#[repr(C)]
struct CompareBlock {
    isa: *const c_void,
    flags: i32,
    reserved: i32,
    invoke: unsafe extern "C" fn(*const CompareBlock, *mut GenericEntry, *mut GenericEntry) -> i32,
    descriptor: *const c_void,
}
#[repr(C)]
struct DestroyBlock {
    isa: *const c_void,
    flags: i32,
    reserved: i32,
    invoke: unsafe extern "C" fn(*const DestroyBlock, *mut c_void),
    descriptor: *const c_void,
}
#[repr(transparent)]
struct BlockComparator(*const CompareBlock);
impl Comparator<GenericEntry> for BlockComparator {
    unsafe fn compare(&self, a: *mut GenericEntry, b: *mut GenericEntry) -> i32 {
        assert!(!self.0.is_null(), "null priority queue comparator block");
        // SAFETY: the C boundary requires a live immutable Block_layout prefix
        // with ABI-compatible invoke and live compared entries; the native caller
        // keeps the block/captures alive and forbids unwinding or heap reentry.
        unsafe { ((*self.0).invoke)(self.0, a, b) }
    }
}

macro_rules! export_heap {
    ($module:ident, $entry:ty, $comparator:ty, $min:expr, $qname:literal, $ename:literal) => {
        mod $module {
            use super::*;
            type Heap = Queue<$entry, $comparator, $min>;

            #[unsafe(export_name = concat!("_Z21priority_queue_insert", $qname, $ename))]
            pub unsafe extern "C" fn insert(q: *mut c_void, e: *mut $entry) -> bool {
                // SAFETY: the C boundary caller guarantees q has the selected Heap ABI
                // and is exclusively accessible, with live pinned member entries; destroy
                // callbacks/blocks obey the declared ABI, lifetime and non-reentry contract.
                // The temporary Heap borrow ends with this call.
                unsafe { (&mut *q.cast::<Heap>()).insert(e) }
            }
            #[unsafe(export_name = concat!("_Z21priority_queue_remove", $qname, $ename))]
            pub unsafe extern "C" fn remove(q: *mut c_void, e: *mut $entry) -> bool {
                // SAFETY: the C boundary caller guarantees q has the selected Heap ABI
                // and is exclusively accessible, with live pinned member entries; destroy
                // callbacks/blocks obey the declared ABI, lifetime and non-reentry contract.
                // The temporary Heap borrow ends with this call.
                unsafe { (&mut *q.cast::<Heap>()).remove(e) }
            }
            #[unsafe(export_name = concat!("_Z27_priority_queue_remove_root", $qname))]
            pub unsafe extern "C" fn pop(q: *mut c_void) -> *mut $entry {
                // SAFETY: the C boundary caller guarantees q has the selected Heap ABI
                // and is exclusively accessible, with live pinned member entries; destroy
                // callbacks/blocks obey the declared ABI, lifetime and non-reentry contract.
                // The temporary Heap borrow ends with this call.
                unsafe { (&mut *q.cast::<Heap>()).pop().map_or(ptr::null_mut(), |p| p.as_ptr()) }
            }
            #[unsafe(export_name = concat!("_Z30priority_queue_entry_increased", $qname, $ename))]
            pub unsafe extern "C" fn increased(q: *mut c_void, e: *mut $entry) -> bool {
                // SAFETY: the C boundary caller guarantees q has the selected Heap ABI
                // and is exclusively accessible, with live pinned member entries; destroy
                // callbacks/blocks obey the declared ABI, lifetime and non-reentry contract.
                // The temporary Heap borrow ends with this call.
                unsafe { (&mut *q.cast::<Heap>()).entry_increased(e) }
            }
            #[unsafe(export_name = concat!("_Z30priority_queue_entry_decreased", $qname, $ename))]
            pub unsafe extern "C" fn decreased(q: *mut c_void, e: *mut $entry) -> bool {
                // SAFETY: the C boundary caller guarantees q has the selected Heap ABI
                // and is exclusively accessible, with live pinned member entries; destroy
                // callbacks/blocks obey the declared ABI, lifetime and non-reentry contract.
                // The temporary Heap borrow ends with this call.
                unsafe { (&mut *q.cast::<Heap>()).entry_decreased(e) }
            }
            #[unsafe(export_name = concat!("_Z23_priority_queue_destroy", $qname, "mU13block_pointerFvPvE"))]
            pub unsafe extern "C" fn destroy(q: *mut c_void, offset: usize, callback: *const DestroyBlock) {
                // C assert: follows MACH_ASSERT, not the Rust optimization profile.
                #[cfg(xnu_mach_assert)]
                assert!(!callback.is_null(), "null priority queue destruction block");
                // SAFETY: the C boundary caller guarantees q has the selected Heap ABI
                // and is exclusively accessible, with live pinned member entries; destroy
                // callbacks/blocks obey the declared ABI, lifetime and non-reentry contract.
                // The temporary Heap borrow ends with this call.
                unsafe {
                    (&mut *q.cast::<Heap>()).destroy(|entry| {
                        ((*callback).invoke)(callback, entry.cast::<u8>().sub(offset).cast());
                    });
                }
            }
        }
    };
}

export_heap!(
    generic_min,
    GenericEntry,
    BlockComparator,
    true,
    "P18priority_queue_min",
    "P20priority_queue_entry"
);
export_heap!(
    generic_max,
    GenericEntry,
    BlockComparator,
    false,
    "P18priority_queue_max",
    "P20priority_queue_entry"
);
export_heap!(
    deadline_min,
    DeadlineEntry,
    DeadlineOrder,
    true,
    "P27priority_queue_deadline_min",
    "P29priority_queue_entry_deadline"
);
export_heap!(
    deadline_max,
    DeadlineEntry,
    DeadlineOrder,
    false,
    "P27priority_queue_deadline_max",
    "P29priority_queue_entry_deadline"
);
export_heap!(
    scheduler_min,
    SchedulerEntry,
    SchedulerOrder,
    true,
    "P24priority_queue_sched_min",
    "P26priority_queue_entry_sched"
);
export_heap!(
    scheduler_max,
    SchedulerEntry,
    SchedulerOrder,
    false,
    "P24priority_queue_sched_max",
    "P26priority_queue_entry_sched"
);
export_heap!(
    stable_min,
    StableEntry,
    StableOrder,
    true,
    "P31priority_queue_sched_stable_min",
    "P27priority_queue_entry_stable"
);
export_heap!(
    stable_max,
    StableEntry,
    StableOrder,
    false,
    "P31priority_queue_sched_stable_max",
    "P27priority_queue_entry_stable"
);

/// Keep the ABI object reachable when testing it from a separately linked C++
/// object. This is not necessary in a kernel archive linked as a whole.
#[inline(never)]
pub fn link_anchor() -> usize {
    generic_min::insert as *const () as usize
        ^ generic_max::insert as *const () as usize
        ^ deadline_min::insert as *const () as usize
        ^ deadline_max::insert as *const () as usize
        ^ scheduler_min::insert as *const () as usize
        ^ scheduler_max::insert as *const () as usize
        ^ stable_min::insert as *const () as usize
        ^ stable_max::insert as *const () as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_prefix_and_queue_layouts() {
        assert_eq!(core::mem::offset_of!(CompareBlock, invoke), 16);
        assert_eq!(core::mem::offset_of!(DestroyBlock, invoke), 16);
        assert_eq!(
            core::mem::size_of::<Queue<GenericEntry, BlockComparator, true>>(),
            16
        );
        assert_eq!(
            core::mem::size_of::<Queue<GenericEntry, BlockComparator, false>>(),
            16
        );
    }
}

#[cfg(all(target_arch = "aarch64", target_vendor = "apple"))]
compile_error!("Apple AArch64 native callback storage is unverified; use C-owned call shims, not Rust function-pointer loads");
