// Copyright (c) 2009 Apple Inc. All rights reserved. See ../NOTICE.
//! Private native ABI. Kernel objects cross this boundary only as opaque handles.
use core::ffi::c_void;

#[repr(C)]
pub struct StoreHooks {
    pub next: unsafe extern "C" fn(*mut c_void) -> *mut c_void,
    pub prev: unsafe extern "C" fn(*mut c_void) -> *mut c_void,
    pub start: unsafe extern "C" fn(*mut c_void) -> u64,
    pub end: unsafe extern "C" fn(*mut c_void) -> u64,
    pub set_next: unsafe extern "C" fn(*mut c_void, *mut c_void),
    pub set_prev: unsafe extern "C" fn(*mut c_void, *mut c_void),
    pub set_header_next: unsafe extern "C" fn(*mut c_void, *mut c_void),
    pub set_header_prev: unsafe extern "C" fn(*mut c_void, *mut c_void),
    pub adjust_count: unsafe extern "C" fn(*mut c_void, i32),
    pub set_count: unsafe extern "C" fn(*mut c_void, i32),
}

#[repr(C)]
pub struct TreeHooks {
    pub entry: unsafe extern "C" fn(*mut c_void) -> *mut c_void,
    pub start: unsafe extern "C" fn(*mut c_void) -> u64,
    pub end: unsafe extern "C" fn(*mut c_void) -> u64,
    pub left: unsafe extern "C" fn(*mut c_void) -> *mut c_void,
    pub right: unsafe extern "C" fn(*mut c_void) -> *mut c_void,
}

const _: () = {
    use core::mem::{align_of, offset_of, size_of};
    assert!(size_of::<usize>() == 8);
    assert!(size_of::<StoreHooks>() == 80 && align_of::<StoreHooks>() == 8);
    assert!(offset_of!(StoreHooks, next) == 0);
    assert!(offset_of!(StoreHooks, prev) == 8);
    assert!(offset_of!(StoreHooks, start) == 16);
    assert!(offset_of!(StoreHooks, end) == 24);
    assert!(offset_of!(StoreHooks, set_next) == 32);
    assert!(offset_of!(StoreHooks, set_prev) == 40);
    assert!(offset_of!(StoreHooks, set_header_next) == 48);
    assert!(offset_of!(StoreHooks, set_header_prev) == 56);
    assert!(offset_of!(StoreHooks, adjust_count) == 64);
    assert!(offset_of!(StoreHooks, set_count) == 72);
    assert!(size_of::<TreeHooks>() == 40 && align_of::<TreeHooks>() == 8);
    assert!(offset_of!(TreeHooks, entry) == 0);
    assert!(offset_of!(TreeHooks, start) == 8);
    assert!(offset_of!(TreeHooks, end) == 16);
    assert!(offset_of!(TreeHooks, left) == 24);
    assert!(offset_of!(TreeHooks, right) == 32);
};

struct NativeStore<'a>(&'a StoreHooks);
impl crate::Store for NativeStore<'_> {
    type Entry = *mut c_void;
    type Header = *mut c_void;
    fn next(&mut self, entry: Self::Entry) -> Self::Entry {
        // SAFETY: the enclosing ABI call guarantees native handle validity,
        // lifetime and serialization. The callback owns the field access.
        unsafe { (self.0.next)(entry) }
    }
    fn prev(&mut self, entry: Self::Entry) -> Self::Entry {
        // SAFETY: the unsafe export caller supplies a live immutable hook table
        // and live map/header/entry handles under the native map ownership/lock;
        // C callbacks preserve those lifetimes and do not unwind or retain outputs.
        unsafe { (self.0.prev)(entry) }
    }
    fn start(&mut self, entry: Self::Entry) -> u64 {
        // SAFETY: handles never escape the serialized native operation.
        unsafe { (self.0.start)(entry) }
    }
    fn end(&mut self, entry: Self::Entry) -> u64 {
        // SAFETY: native entry is live under the original map ownership.
        unsafe { (self.0.end)(entry) }
    }
    fn set_next(&mut self, entry: Self::Entry, next: Self::Entry) {
        // SAFETY: the caller supplies exclusive map mutation ownership.
        unsafe { (self.0.set_next)(entry, next) }
    }
    fn set_prev(&mut self, entry: Self::Entry, prev: Self::Entry) {
        // SAFETY: the unsafe export caller supplies a live immutable hook table
        // and live map/header/entry handles under the native map ownership/lock;
        // C callbacks preserve those lifetimes and do not unwind or retain outputs.
        unsafe { (self.0.set_prev)(entry, prev) }
    }
    fn set_header_next(&mut self, header: Self::Header, next: Self::Entry) {
        // SAFETY: header and sentinel are live C objects, not Rust references.
        unsafe { (self.0.set_header_next)(header, next) }
    }
    fn set_header_prev(&mut self, header: Self::Header, prev: Self::Entry) {
        // SAFETY: the unsafe export caller supplies a live immutable hook table
        // and live map/header/entry handles under the native map ownership/lock;
        // C callbacks preserve those lifetimes and do not unwind or retain outputs.
        unsafe { (self.0.set_header_prev)(header, prev) }
    }
    fn adjust_count(&mut self, header: Self::Header, delta: i32) {
        // SAFETY: header count obeys original non-overflowing map invariants.
        unsafe { (self.0.adjust_count)(header, delta) }
    }
    fn set_count(&mut self, header: Self::Header, count: i32) {
        // SAFETY: unpublished/locked copy header remains owned by this caller.
        unsafe { (self.0.set_count)(header, count) }
    }
}

struct NativeTree<'a>(&'a TreeHooks);
impl crate::Tree for NativeTree<'_> {
    type Node = *mut c_void;
    type Entry = *mut c_void;
    fn entry(&mut self, node: Self::Node) -> Self::Entry {
        // SAFETY: C derives the containing entry from its own private layout.
        unsafe { (self.0.entry)(node) }
    }
    fn start(&mut self, entry: Self::Entry) -> u64 {
        // SAFETY: map lock/read ownership pins the tree and returned entries.
        unsafe { (self.0.start)(entry) }
    }
    fn end(&mut self, entry: Self::Entry) -> u64 {
        // SAFETY: the unsafe export caller supplies a live immutable hook table
        // and live map/header/entry handles under the native map ownership/lock;
        // C callbacks preserve those lifetimes and do not unwind or retain outputs.
        unsafe { (self.0.end)(entry) }
    }
    fn left(&mut self, node: Self::Node) -> Option<Self::Node> {
        // SAFETY: native callback performs RB field access with native layout.
        let next = unsafe { (self.0.left)(node) };
        (!next.is_null()).then_some(next)
    }
    fn right(&mut self, node: Self::Node) -> Option<Self::Node> {
        // SAFETY: the unsafe export caller supplies a live immutable hook table
        // and live map/header/entry handles under the native map ownership/lock;
        // C callbacks preserve those lifetimes and do not unwind or retain outputs.
        let next = unsafe { (self.0.right)(node) };
        (!next.is_null()).then_some(next)
    }
}

/// Initialize the header's sentinel links; does not modify its count.
///
/// # Safety
/// `hooks` points to a live immutable native dispatch table with this ABI.
/// Header and sentinel are valid C handles for the same exclusively-owned
/// map header. All callbacks obey vm_map_store_rust.h, never unwind or reenter,
/// and retain native pointer encoding. No kernel storage aliases the table.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xnu_rust_vm_map_init(
    hooks: *const StoreHooks,
    header: *mut c_void,
    sentinel: *mut c_void,
) {
    // SAFETY: the ABI caller guarantees immutable table validity.
    crate::init(&mut NativeStore(unsafe { &*hooks }), header, sentinel);
}

/// Insert the native entry, preserving count and link-store order.
///
/// # Safety
/// The init contract applies. Original map ownership/lock, insertion position,
/// count range and entry lifetime invariants must hold. Both alignment checks
/// and all parent policy checks must run before this call. Entry is not linked.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xnu_rust_vm_map_link(
    hooks: *const StoreHooks,
    header: *mut c_void,
    after: *mut c_void,
    entry: *mut c_void,
) {
    // SAFETY: dispatch table is immutable for the operation's lifetime.
    crate::link(&mut NativeStore(unsafe { &*hooks }), header, after, entry);
}

/// Unlink without poisoning/clearing the removed entry's links.
///
/// # Safety
/// The init contract applies. Entry belongs to the locked/exclusively-owned
/// nonempty header, its neighbors remain live, and permanent-entry checks were
/// performed by the original parent. Count decrement must be valid.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xnu_rust_vm_map_unlink(
    hooks: *const StoreHooks,
    header: *mut c_void,
    entry: *mut c_void,
) {
    // SAFETY: dispatch table is immutable for the operation's lifetime.
    crate::unlink(&mut NativeStore(unsafe { &*hooks }), header, entry);
}

/// Reset a copy header's count/ring, leaving former entries available to RB reset.
///
/// # Safety
/// The init contract applies, with an exclusively-owned copy header/sentinel.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xnu_rust_vm_map_copy_reset(
    hooks: *const StoreHooks,
    header: *mut c_void,
    sentinel: *mut c_void,
) {
    // SAFETY: table and copy handles retain their original native ownership.
    crate::copy_reset(&mut NativeStore(unsafe { &*hooks }), header, sentinel);
}

/// Traverse the original page-granularity first-free rule.
///
/// # Safety
/// The init table contract applies. `entry` and `sentinel` belong to the same
/// finite stable ring, with original map ownership preventing mutation/free.
/// Page mask is the native map's mask. Disabled reuse/hole policies must return
/// in C before calling this function with a potentially NULL entry.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xnu_rust_vm_map_first_free(
    hooks: *const StoreHooks,
    sentinel: *mut c_void,
    entry: *mut c_void,
    page_mask: u64,
) -> *mut c_void {
    // SAFETY: immutable table and live finite ring are caller obligations.
    crate::first_free(
        // SAFETY: the unsafe export caller guarantees hooks points to a live
        // immutable aligned callback table with the declared C ABI for the call;
        // only that table is borrowed, not native object storage, and callbacks
        // cannot invalidate it or unwind into Rust.
        &mut NativeStore(unsafe { &*hooks }),
        sentinel,
        entry,
        page_mask,
    )
}

/// Read-only lookup returning an enclosing entry or predecessor/sentinel.
///
/// # Safety
/// `hooks` is a live immutable TreeHooks table with the declared native ABI;
/// callbacks never unwind or reenter. `root` is NULL or a live finite native
/// RB tree with stable map ownership/locking and valid nonoverlapping ranges.
/// Sentinel belongs to this map. `output` is a distinct aligned writable local
/// pointer, not reachable via tree/hooks/callbacks. No pointer is retained.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xnu_rust_vm_map_lookup(
    hooks: *const TreeHooks,
    root: *mut c_void,
    sentinel: *mut c_void,
    address: u64,
    output: *mut *mut c_void,
) -> u32 {
    // SAFETY: caller guarantees table and tree lifetime for the lookup.
    let (found, entry) = crate::lookup(
        // SAFETY: the unsafe export caller guarantees hooks points to a live
        // immutable aligned callback table with the declared C ABI for the call;
        // only that table is borrowed, not native object storage, and callbacks
        // cannot invalidate it or unwind into Rust.
        &mut NativeTree(unsafe { &*hooks }),
        (!root.is_null()).then_some(root),
        sentinel,
        address,
    );
    // SAFETY: write-only local output does not alias any callback-accessed data.
    unsafe { output.write(entry) };
    u32::from(found)
}

#[cfg(all(target_arch = "aarch64", target_vendor = "apple"))]
compile_error!("Apple AArch64 native callback storage is unverified; use C-owned call shims, not Rust function-pointer loads");
