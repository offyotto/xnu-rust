// Copyright (c) 2013-2023 Apple Inc. All rights reserved. See ../NOTICE.
//! Explicit, opt-in opaque C ABI; no private kernel struct is reinterpreted.
use crate::{Address, Pager, Triage};
use core::ffi::c_void;

/// Matches osfmk/vm/vm_compressor_pager_rust.h. Function pointers must be valid
/// for the current target ABI, including authenticated-pointer environments.
#[repr(C)]
pub struct Hooks {
    pub lookup: unsafe extern "C" fn(*mut c_void, i32, u64) -> *mut c_void,
    pub slot_count: unsafe extern "C" fn(*mut c_void) -> u32,
    pub occupied: unsafe extern "C" fn(*mut c_void) -> u32,
    pub compressed: unsafe extern "C" fn(*mut c_void) -> u32,
    pub read: unsafe extern "C" fn(u32, *mut c_void, u32) -> i32,
    pub write: unsafe extern "C" fn(u32, *mut c_void, *mut *mut c_void, *mut i8, u32) -> i32,
    pub free: unsafe extern "C" fn(*mut c_void, u32) -> i32,
    pub triage: unsafe extern "C" fn(u32, i32),
    pub assert_dont_block: unsafe extern "C" fn(u32),
}
// Cross-target layout checks supplement the compiled C header checks. These
// do not certify arm64e function-pointer authentication or a final kernel link.
const _: () = {
    use core::mem::{offset_of, size_of};
    assert!(size_of::<Hooks>() == 9 * size_of::<usize>());
    assert!(offset_of!(Hooks, lookup) == 0);
    assert!(offset_of!(Hooks, slot_count) == size_of::<usize>());
    assert!(offset_of!(Hooks, occupied) == 2 * size_of::<usize>());
    assert!(offset_of!(Hooks, compressed) == 3 * size_of::<usize>());
    assert!(offset_of!(Hooks, read) == 4 * size_of::<usize>());
    assert!(offset_of!(Hooks, write) == 5 * size_of::<usize>());
    assert!(offset_of!(Hooks, free) == 6 * size_of::<usize>());
    assert!(offset_of!(Hooks, triage) == 7 * size_of::<usize>());
    assert!(offset_of!(Hooks, assert_dont_block) == size_of::<[usize; 8]>());
};
struct Kernel<'a> {
    hooks: &'a Hooks,
    pager: *mut c_void,
    current_head: *mut *mut c_void,
    scratch: *mut i8,
}
impl Pager for Kernel<'_> {
    type Slot = *mut c_void;
    fn lookup(&mut self, allocate: bool, offset: u64) -> Option<Self::Slot> {
        // SAFETY: only constructed by the exported ABI with its stated lifetime
        // and serialization contract. C owns slot allocation/layout/locking.
        let slot = unsafe { (self.hooks.lookup)(self.pager, i32::from(allocate), offset) };
        (!slot.is_null()).then_some(slot)
    }
    fn slot_count(&mut self) -> u32 {
        // SAFETY: pager belongs to the C caller and is valid for this operation.
        unsafe { (self.hooks.slot_count)(self.pager) }
    }
    fn occupied(&mut self, slot: Self::Slot) -> bool {
        // SAFETY: handle came from this operation's C lookup; no Rust dereference.
        unsafe { (self.hooks.occupied)(slot) != 0 }
    }
    fn compressed(&mut self, slot: Self::Slot) -> bool {
        // SAFETY: the unsafe export caller supplies live immutable hooks and
        // pager/slot/context handles with the original serialization and ownership;
        // native callbacks preserve this contract and cannot unwind into Rust.
        unsafe { (self.hooks.compressed)(slot) != 0 }
    }
    fn read(&mut self, page: u32, slot: Self::Slot, flags: u32) -> i32 {
        // SAFETY: original C backend retains page/slot/segment ownership.
        unsafe { (self.hooks.read)(page, slot, flags) }
    }
    fn write(&mut self, page: u32, slot: Self::Slot, flags: u32) -> i32 {
        // SAFETY: the unsafe export caller supplies live immutable hooks and
        // pager/slot/context handles with the original serialization and ownership;
        // native callbacks preserve this contract and cannot unwind into Rust.
        unsafe { (self.hooks.write)(page, slot, self.current_head, self.scratch, flags) }
    }
    fn free(&mut self, slot: Self::Slot, flags: u32) -> i32 {
        // SAFETY: the unsafe export caller supplies live immutable hooks and
        // pager/slot/context handles with the original serialization and ownership;
        // native callbacks preserve this contract and cannot unwind into Rust.
        unsafe { (self.hooks.free)(slot, flags) }
    }
    fn triage(&mut self, event: Triage, result: i32) {
        // SAFETY: fixed event values; C performs the native diagnostic call.
        unsafe { (self.hooks.triage)(event as u32, result) }
    }
    fn assert_dont_block(&mut self, flags: u32) {
        // SAFETY: leaf C assertion preserves kernel build-configuration behavior.
        unsafe { (self.hooks.assert_dont_block)(flags) }
    }
}

/// Presence query after original C alignment/length/overflow validation.
///
/// # Safety
/// `hooks` is a live immutable Hooks object whose function pointers satisfy its
/// declared ABI. `pager` is a live compressor pager owned by the current VM
/// operation; its slot handles remain valid and access is serialized according
/// to the original object/segment protocol. `offset/page_size == page_index`
/// was checked by C. Callbacks may not unwind into Rust or retain call-local
/// pointers. Rust does not acquire or relax any kernel lock.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xnu_rust_vm_pager_query(
    hooks: *const Hooks,
    pager: *mut c_void,
    offset: u64,
    page_index: u32,
) -> i32 {
    // SAFETY: the caller supplies the stable immutable dispatch table.
    let mut kernel = Kernel {
        // SAFETY: the unsafe export caller guarantees hooks points to a live
        // immutable aligned callback table with the declared C ABI for the call;
        // only that table is borrowed, not native object storage, and callbacks
        // cannot invalidate it or unwind into Rust.
        hooks: unsafe { &*hooks },
        pager,
        current_head: core::ptr::null_mut(),
        scratch: core::ptr::null_mut(),
    };
    crate::query(&mut kernel, Address { offset, page_index })
}

/// Kernel get adapter, preserving output updates and backend event ordering.
///
/// # Safety
/// All query-contract requirements apply. `fault` and `delta` are distinct,
/// aligned, exclusively writable i32 objects for the entire call, not exposed
/// through callbacks or aliased with pager/slots. `page` and flags obey the
/// original vm_compressor_pager_get contract. Neither output is retained.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xnu_rust_vm_pager_get(
    hooks: *const Hooks,
    pager: *mut c_void,
    offset: u64,
    page_index: u32,
    page: u32,
    flags: u32,
    fault: *mut i32,
    delta: *mut i32,
) -> i32 {
    // SAFETY: immutable table and distinct output objects per caller contract.
    let mut kernel = Kernel {
        // SAFETY: the unsafe export caller guarantees hooks points to a live
        // immutable aligned callback table with the declared C ABI for the call;
        // only that table is borrowed, not native object storage, and callbacks
        // cannot invalidate it or unwind into Rust.
        hooks: unsafe { &*hooks },
        pager,
        current_head: core::ptr::null_mut(),
        scratch: core::ptr::null_mut(),
    };
    // SAFETY: these mutable borrows are scoped to this call and callbacks do
    // not access either output (including through aliases).
    unsafe {
        crate::get(
            &mut kernel,
            Address { offset, page_index },
            page,
            flags,
            &mut *fault,
            &mut *delta,
        )
    }
}

/// Kernel put adapter. `missing_slot` is 1 only for the old out-of-range panic.
///
/// # Safety
/// Query-contract requirements apply. `delta` and `missing_slot` are distinct,
/// aligned, exclusively writable i32 objects not accessible to callbacks. The
/// C write callback exclusively owns the live current_head and scratch regions,
/// with their original compression allocation sizes, lifetimes and alignment.
/// These regions do not overlap any output or Hooks object. The physical page
/// and flags satisfy the original pageout/compressor ownership requirements.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xnu_rust_vm_pager_put(
    hooks: *const Hooks,
    pager: *mut c_void,
    offset: u64,
    page_index: u32,
    page: u32,
    flags: u32,
    current_head: *mut *mut c_void,
    scratch: *mut i8,
    delta: *mut i32,
    missing_slot: *mut i32,
) -> i32 {
    // SAFETY: C supplies immutable table and original valid compression context.
    let mut kernel = Kernel {
        // SAFETY: the unsafe export caller guarantees hooks points to a live
        // immutable aligned callback table with the declared C ABI for the call;
        // only that table is borrowed, not native object storage, and callbacks
        // cannot invalidate it or unwind into Rust.
        hooks: unsafe { &*hooks },
        pager,
        current_head,
        scratch,
    };
    // SAFETY: exclusive distinct output pointers guaranteed by the caller.
    unsafe {
        *missing_slot = 0;
        match crate::put(
            &mut kernel,
            Address { offset, page_index },
            page,
            flags,
            &mut *delta,
        ) {
            Ok(result) => result,
            Err(_) => {
                *missing_slot = 1;
                crate::KERN_FAILURE
            }
        }
    }
}

#[cfg(all(target_arch = "aarch64", target_vendor = "apple"))]
compile_error!("Apple AArch64 native callback storage is unverified; use C-owned call shims, not Rust function-pointer loads");
