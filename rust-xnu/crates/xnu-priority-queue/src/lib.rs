/*
 * Copyright (c) 2018 Apple Inc. All rights reserved.
 *
 * @APPLE_OSREFERENCE_LICENSE_HEADER_START@
 *
 * This file contains Original Code and/or Modifications of Original Code
 * as defined in and that are subject to the Apple Public Source License
 * Version 2.0 (the 'License'). You may not use this file except in
 * compliance with the License. The rights granted to you under the License
 * may not be used to create, or enable the creation or redistribution of,
 * unlawful or unlicensed copies of an Apple operating system, or to
 * circumvent, violate, or enable the circumvention or violation of, any
 * terms of an Apple operating system software license agreement.
 *
 * Please obtain a copy of the License at
 * http://www.opensource.apple.com/apsl/ and read it before using this file.
 *
 * The Original Code and all software distributed under the License are
 * distributed on an 'AS IS' basis, WITHOUT WARRANTY OF ANY KIND, EITHER
 * EXPRESS OR IMPLIED, AND APPLE HEREBY DISCLAIMS ALL SUCH WARRANTIES,
 * INCLUDING WITHOUT LIMITATION, ANY WARRANTIES OF MERCHANTABILITY,
 * FITNESS FOR A PARTICULAR PURPOSE, QUIET ENJOYMENT OR NON-INFRINGEMENT.
 * Please see the License for the specific language governing rights and
 * limitations under the License.
 *
 * @APPLE_OSREFERENCE_LICENSE_HEADER_END@
 */

//! Allocation-free intrusive pairing heaps ported from XNU's priority queues.
//!
//! All eight combinations (generic, deadline, scheduler, stable scheduler;
//! min and max) use the original two-pass pairing algorithm. Entries retain
//! the original link layout, including packed child pointers on LP64.
//!
//! # Ownership and synchronization
//!
//! This is the raw kernel-facing interface, not an owning collection. A caller
//! must keep each linked entry at a fixed, live address, in exactly one heap per
//! linkage, and serialize access to its links and ordering data. Removing or
//! destroying an entry permits its owner to move or free it. The queue has no
//! allocator, destructor, lock, interrupt masking, or implicit reclamation.
//! Mutating methods are `unsafe` because these requirements cannot be checked
//! from an intrusive pointer. Safe methods never dereference stored pointers.
//!
//! Rust callers should embed an entry and use `core::mem::offset_of!` with
//! [`container_of`] to recover the containing allocation. Custom comparators
//! must return a positive result when the *second* entry sorts higher, exactly
//! as in XNU, and must not unwind, re-enter, mutate, or free linked entries.
//!
//! # Compatibility limits
//!
//! `kernel-tagging` implements XNU's 44-bit address + 4-bit MTE tag encoding;
//! the ordinary LP64 encoding uses 48 significant address bits. These are
//! kernel virtual-address contracts, not arbitrary userspace addresses. A
//! nonrepresentable pointer is rejected before insertion instead of silently
//! truncating it. Big-endian bitfield ABIs are not supported. C block callbacks
//! and Clang's overloaded C symbol names are supported by the optional `c-abi`
//! feature on LP64. Its host C++ caller integration is tested; Apple kernel
//! linking, ARM64e pointer authentication and boot remain unverified.

#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]
#![warn(missing_docs)]

use core::{marker::PhantomData, ptr};

#[cfg(feature = "c-abi")]
pub mod c_abi;

#[cfg(target_endian = "big")]
compile_error!("XNU priority queue bitfield compatibility requires little endian");
#[cfg(all(feature = "kernel-tagging", not(target_pointer_width = "64")))]
compile_error!("kernel-tagging requires 64-bit pointers");

#[cfg(target_pointer_width = "64")]
const KEY_MASK: usize = 0xffff;
const DESTROYED: usize = usize::MAX;

#[cfg(all(target_pointer_width = "64", not(feature = "kernel-tagging")))]
const CHILD_SHIFT: u32 = 16;
#[cfg(all(target_pointer_width = "64", feature = "kernel-tagging"))]
const CHILD_SHIFT: u32 = 20;

/// Packed pointer encoding used by the C bitfield ABI.
///
/// The helpers operate on addresses, not allocated objects, so encoding tests
/// do not need actual high kernel-address allocations.
pub mod encoding {
    /// Store a child address while preserving the 16-bit scheduler key.
    pub const fn pack(old_word: usize, address: usize) -> usize {
        #[cfg(target_pointer_width = "64")]
        {
            let word = (address << super::CHILD_SHIFT) | (old_word & super::KEY_MASK);
            #[cfg(feature = "kernel-tagging")]
            let word = word | (((address >> 56) & 0xf) << 16);
            word
        }
        #[cfg(not(target_pointer_width = "64"))]
        {
            let _ = old_word;
            address
        }
    }

    /// Recover a sign-extended address, restoring the tag when enabled.
    pub const fn unpack(word: usize) -> usize {
        #[cfg(target_pointer_width = "64")]
        {
            let address = ((word as isize) >> super::CHILD_SHIFT) as usize;
            #[cfg(feature = "kernel-tagging")]
            let address = (address & !(0xfusize << 56)) | (((word >> 16) & 0xf) << 56);
            address
        }
        #[cfg(not(target_pointer_width = "64"))]
        {
            word
        }
    }

    /// Whether encoding this address will retain all significant bits.
    pub const fn is_representable(address: usize) -> bool {
        unpack(pack(0, address)) == address
    }
}

#[repr(C)]
struct Links<E> {
    next: *mut E,
    prev: *mut E,
    child_and_key: usize,
}

impl<E> Links<E> {
    const fn new() -> Self {
        Self {
            next: ptr::null_mut(),
            prev: ptr::null_mut(),
            child_and_key: 0,
        }
    }
}

mod private {
    pub trait Sealed {}
}

/// An entry format supported by the intrusive heap (sealed).
pub trait Entry: private::Sealed + Sized {
    #[doc(hidden)]
    fn links_address(entry: *mut Self) -> *mut ();
}

macro_rules! entry_impl {
    ($name:ident) => {
        impl private::Sealed for $name {}
        impl Entry for $name {
            fn links_address(entry: *mut Self) -> *mut () {
                // Every supported repr(C) entry starts with its Links field.
                entry.cast()
            }
        }
        impl Default for $name {
            fn default() -> Self {
                Self::new()
            }
        }
    };
}

/// Generic entry, ordered by a caller-provided comparator.
#[repr(C)]
pub struct GenericEntry {
    links: Links<Self>,
}
impl GenericEntry {
    /// An unlinked entry with zeroed linkage.
    pub const fn new() -> Self {
        Self {
            links: Links::new(),
        }
    }
}
entry_impl!(GenericEntry);

/// Deadline entry, ordered by its unsigned 64-bit deadline.
#[repr(C)]
pub struct DeadlineEntry {
    links: Links<Self>,
    /// Absolute deadline. After modifying a linked entry, notify its queue.
    pub deadline: u64,
}
impl DeadlineEntry {
    /// An unlinked entry with deadline zero.
    pub const fn new() -> Self {
        Self {
            links: Links::new(),
            deadline: 0,
        }
    }
}
entry_impl!(DeadlineEntry);

/// Scheduler entry; the 16-bit priority and modifier share the child word on LP64.
#[repr(C)]
pub struct SchedulerEntry {
    links: Links<Self>,
    #[cfg(not(target_pointer_width = "64"))]
    key: u16,
}
impl SchedulerEntry {
    /// An unlinked entry with priority zero and no modifier.
    pub const fn new() -> Self {
        Self {
            links: Links::new(),
            #[cfg(not(target_pointer_width = "64"))]
            key: 0,
        }
    }
}
entry_impl!(SchedulerEntry);

/// Stable scheduler entry; timestamp breaks ties at equal encoded priorities.
#[repr(C)]
pub struct StableEntry {
    links: Links<Self>,
    #[cfg(not(target_pointer_width = "64"))]
    key: u16,
    /// Scheduler timestamp. Newer preempted entries and older ordinary entries
    /// sort higher. Notify the queue after changing a linked entry's timestamp.
    pub stamp: u64,
}
impl StableEntry {
    /// An unlinked entry with zero priority, no modifier, and timestamp zero.
    pub const fn new() -> Self {
        Self {
            links: Links::new(),
            #[cfg(not(target_pointer_width = "64"))]
            key: 0,
            stamp: 0,
        }
    }
}
entry_impl!(StableEntry);

/// Scheduler sorting modifier, corresponding to XNU's low key byte.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Modifier {
    /// Ordinary entry: older timestamps sort higher.
    None = 0,
    /// Preempted entry: sorts above ordinary entries, newer timestamps first.
    Preempted = 1,
}

macro_rules! scheduler_methods {
    ($name:ident) => {
        impl $name {
            /// Set `(priority << 8) | modifier`, preserving the child pointer.
            ///
            /// LP64 XNU stores the key in a *signed* 16-bit C bitfield. Values
            /// 128..=255 therefore compare as negative; this method preserves
            /// that source behavior rather than silently treating them unsigned.
            pub fn set_priority(&mut self, priority: u8, modifier: Modifier) {
                self.set_raw_key(((priority as u16) << 8) | modifier as u16);
            }

            /// Set all key bits, including scheduler-specific modifier values.
            pub fn set_raw_key(&mut self, key: u16) {
                #[cfg(target_pointer_width = "64")]
                {
                    self.links.child_and_key =
                        (self.links.child_and_key & !KEY_MASK) | key as usize;
                }
                #[cfg(not(target_pointer_width = "64"))]
                {
                    self.key = key;
                }
            }

            /// Raw 16-bit key bits, without sign extension.
            pub fn raw_key(&self) -> u16 {
                #[cfg(target_pointer_width = "64")]
                {
                    self.links.child_and_key as u16
                }
                #[cfg(not(target_pointer_width = "64"))]
                {
                    self.key
                }
            }

            /// Key interpreted exactly as the platform's C declaration.
            pub fn comparison_key(&self) -> i32 {
                #[cfg(target_pointer_width = "64")]
                {
                    self.raw_key() as i16 as i32
                }
                #[cfg(not(target_pointer_width = "64"))]
                {
                    self.raw_key() as i32
                }
            }

            /// `priority_queue_entry_sched_pri` result, including its LP64
            /// sign-extension behavior for priorities outside the usual range.
            pub fn priority(&self) -> u16 {
                (self.comparison_key() >> 8) as u16
            }

            /// Low modifier byte, including modifier values not named by the enum.
            pub fn modifier(&self) -> u8 {
                self.raw_key() as u8
            }
        }
    };
}
scheduler_methods!(SchedulerEntry);
scheduler_methods!(StableEntry);

/// Comparator with XNU's sign convention: positive means `b` sorts higher.
pub trait Comparator<E: Entry> {
    /// Compare two valid live entries without mutation or unwinding.
    ///
    /// # Safety
    /// Both pointers must be non-null, aligned and readable for the comparator's
    /// duration. An enclosing-object comparator additionally requires pointers
    /// to the entry fields of the documented enclosing object type.
    unsafe fn compare(&self, a: *mut E, b: *mut E) -> i32;
}

/// Noncapturing generic comparator callback. Enclosing data may be accessed with
/// [`container_of`]; a C blocks shim is not provided by this crate.
pub type CompareFn = unsafe fn(*mut GenericEntry, *mut GenericEntry) -> i32;
impl Comparator<GenericEntry> for CompareFn {
    unsafe fn compare(&self, a: *mut GenericEntry, b: *mut GenericEntry) -> i32 {
        // SAFETY: Comparator callers supply live initialized aligned entries
        // and exclude conflicting writes while comparing; the comparator contract
        // forbids freeing nodes, link mutation or reentry through the callback.
        unsafe { self(a, b) }
    }
}

/// Built-in unsigned-deadline comparator.
#[derive(Copy, Clone, Default)]
pub struct DeadlineOrder;
impl Comparator<DeadlineEntry> for DeadlineOrder {
    unsafe fn compare(&self, a: *mut DeadlineEntry, b: *mut DeadlineEntry) -> i32 {
        // Deliberately returns -1 (not 0) on equality, as the source macro does.
        // SAFETY: Comparator callers supply live initialized aligned entries
        // and exclude conflicting writes while comparing; the comparator contract
        // forbids freeing nodes, link mutation or reentry through the callback.
        if unsafe { (*a).deadline < (*b).deadline } {
            1
        } else {
            -1
        }
    }
}

/// Built-in scheduler comparator.
#[derive(Copy, Clone, Default)]
pub struct SchedulerOrder;
impl Comparator<SchedulerEntry> for SchedulerOrder {
    unsafe fn compare(&self, a: *mut SchedulerEntry, b: *mut SchedulerEntry) -> i32 {
        // SAFETY: Comparator callers supply live initialized aligned entries
        // and exclude conflicting writes while comparing; the comparator contract
        // forbids freeing nodes, link mutation or reentry through the callback.
        unsafe { (*b).comparison_key() - (*a).comparison_key() }
    }
}

/// Built-in scheduler/preemption/timestamp comparator.
#[derive(Copy, Clone, Default)]
pub struct StableOrder;
impl Comparator<StableEntry> for StableOrder {
    unsafe fn compare(&self, a: *mut StableEntry, b: *mut StableEntry) -> i32 {
        // SAFETY: Comparator callers supply live initialized aligned entries
        // and exclude conflicting writes while comparing; the comparator contract
        // forbids freeing nodes, link mutation or reentry through the callback.
        let (a, b) = unsafe { (&*a, &*b) };
        let different_keys = b.comparison_key() - a.comparison_key();
        if different_keys != 0 {
            return different_keys;
        }
        if a.stamp == b.stamp {
            return 0;
        }
        if a.modifier() & Modifier::Preempted as u8 != 0 {
            if a.stamp < b.stamp {
                1
            } else {
                -1
            }
        } else if a.stamp > b.stamp {
            1
        } else {
            -1
        }
    }
}

/// Generic min-heap with a function-pointer comparator.
pub type GenericMin = Queue<GenericEntry, CompareFn, true>;
/// Generic max-heap with a function-pointer comparator.
pub type GenericMax = Queue<GenericEntry, CompareFn, false>;
/// Unsigned-deadline min-heap.
pub type DeadlineMin = Queue<DeadlineEntry, DeadlineOrder, true>;
/// Unsigned-deadline max-heap.
pub type DeadlineMax = Queue<DeadlineEntry, DeadlineOrder, false>;
/// Scheduler min-heap.
pub type SchedulerMin = Queue<SchedulerEntry, SchedulerOrder, true>;
/// Scheduler max-heap.
pub type SchedulerMax = Queue<SchedulerEntry, SchedulerOrder, false>;
/// Stable scheduler min-heap.
pub type StableMin = Queue<StableEntry, StableOrder, true>;
/// Stable scheduler max-heap.
pub type StableMax = Queue<StableEntry, StableOrder, false>;

/// An intrusive pairing heap. `MIN=true` chooses the minimum as root.
///
/// A built-in comparator is zero-sized, so these queues have the original
/// single-pointer layout. Queue addresses need not be stable; entry addresses do.
/// No implicit cleanup occurs on drop. Use [`Queue::destroy`] to visit entries.
#[repr(C)]
pub struct Queue<E: Entry, C: Comparator<E>, const MIN: bool> {
    root: *mut E,
    comparator: C,
    // No Send/Sync promise: serialization and ownership belong to the caller.
    _entry: PhantomData<*mut E>,
}

impl<E: Entry, C: Comparator<E>, const MIN: bool> Queue<E, C, MIN> {
    /// Create an empty queue with the given comparator.
    pub const fn new(comparator: C) -> Self {
        Self {
            root: ptr::null_mut(),
            comparator,
            _entry: PhantomData,
        }
    }

    /// Whether the queue is a min-heap.
    pub const fn is_min_heap(&self) -> bool {
        MIN
    }

    /// Whether the queue is empty; panics for a destroyed, uninitialized queue.
    pub fn is_empty(&self) -> bool {
        self.assert_live();
        self.root.is_null()
    }

    /// Return the root entry without dereferencing it.
    pub fn peek(&self) -> Option<ptr::NonNull<E>> {
        self.assert_live();
        ptr::NonNull::new(self.root)
    }

    /// Whether [`Queue::destroy`] has invalidated this queue.
    pub fn is_destroyed(&self) -> bool {
        self.root.addr() == DESTROYED
    }

    /// Reinitialize an empty or destroyed queue. A nonempty live queue is not
    /// silently abandoned; drain or destroy it first.
    pub fn reinitialize(&mut self) {
        assert!(
            self.is_destroyed() || self.root.is_null(),
            "reinitializing a nonempty heap"
        );
        self.root = ptr::null_mut();
    }

    fn assert_live(&self) {
        assert!(!self.is_destroyed(), "destroyed priority queue");
    }

    /// Insert an entry; return whether it became the root. Link fields are reset
    /// but its key, deadline and timestamp are preserved.
    ///
    /// # Safety
    /// `entry` must be non-null, aligned, live, exclusively writable and currently
    /// unlinked. Keep it pinned and live until removal or destruction. The heap
    /// and all its entries must be serialized against other access. The
    /// comparator's enclosing-type requirements must also hold.
    pub unsafe fn insert(&mut self, entry: *mut E) -> bool {
        self.assert_live();
        assert!(!entry.is_null(), "null priority queue entry");
        assert!(
            encoding::is_representable(entry.expose_provenance()),
            "entry address does not fit XNU child encoding"
        );
        // SAFETY: the public unsafe queue contract supplies live pinned aligned
        // members and exclusive link mutation; Entry identifies the actual embedded
        // links and comparator callbacks preserve membership/lifetimes. Private
        // helpers are reached only with the corresponding nonnull member/subtree
        // established by their caller and preserve packed child provenance.
        unsafe {
            Self::list_clear(entry);
            Self::set_child(entry, ptr::null_mut());
            self.insert_subtree(entry)
        }
    }

    /// Remove and return the root, or `None` for an empty heap.
    ///
    /// # Safety
    /// All linked entries must satisfy the lifetime, pinning, comparator and
    /// synchronization requirements of [`Queue::insert`].
    pub unsafe fn pop(&mut self) -> Option<ptr::NonNull<E>> {
        self.assert_live();
        let root = ptr::NonNull::new(self.root)?;
        // SAFETY: the public unsafe queue contract supplies live pinned aligned
        // members and exclusive link mutation; Entry identifies the actual embedded
        // links and comparator callbacks preserve membership/lifetimes. Private
        // helpers are reached only with the corresponding nonnull member/subtree
        // established by their caller and preserve packed child provenance.
        unsafe {
            self.remove_root(root.as_ptr());
        }
        Some(root)
    }

    /// Remove an arbitrary entry; return whether it was the root.
    ///
    /// # Safety
    /// `entry` must be a live member of this queue, and the same pinning,
    /// serialization and comparator contracts as [`Queue::insert`] apply.
    pub unsafe fn remove(&mut self, entry: *mut E) -> bool {
        self.assert_live();
        assert!(!entry.is_null());
        // SAFETY: the public unsafe queue contract supplies live pinned aligned
        // members and exclusive link mutation; Entry identifies the actual embedded
        // links and comparator callbacks preserve membership/lifetimes. Private
        // helpers are reached only with the corresponding nonnull member/subtree
        // established by their caller and preserve packed child provenance.
        unsafe {
            if entry == self.root {
                self.remove_root(entry);
                true
            } else {
                self.remove_non_root(entry);
                false
            }
        }
    }

    /// Notify the queue that an entry's natural priority increased; return
    /// whether the root or its key changed. Set its ordering data first.
    ///
    /// # Safety
    /// `entry` is a member of this queue and its priority has only increased.
    /// All other membership, pinning and serialization contracts apply.
    pub unsafe fn entry_increased(&mut self, entry: *mut E) -> bool {
        self.assert_live();
        assert!(!entry.is_null());
        // SAFETY: the public unsafe queue contract supplies live pinned aligned
        // members and exclusive link mutation; Entry identifies the actual embedded
        // links and comparator callbacks preserve membership/lifetimes. Private
        // helpers are reached only with the corresponding nonnull member/subtree
        // established by their caller and preserve packed child provenance.
        unsafe {
            if MIN {
                self.sift_down(entry)
            } else {
                self.sift_up(entry)
            }
        }
    }

    /// Notify the queue that an entry's natural priority decreased; return
    /// whether the root or its key changed. Set its ordering data first.
    ///
    /// # Safety
    /// `entry` is a member of this queue and its priority has only decreased.
    /// All other membership, pinning and serialization contracts apply.
    pub unsafe fn entry_decreased(&mut self, entry: *mut E) -> bool {
        self.assert_live();
        assert!(!entry.is_null());
        // SAFETY: the public unsafe queue contract supplies live pinned aligned
        // members and exclusive link mutation; Entry identifies the actual embedded
        // links and comparator callbacks preserve membership/lifetimes. Private
        // helpers are reached only with the corresponding nonnull member/subtree
        // established by their caller and preserve packed child provenance.
        unsafe {
            if MIN {
                self.sift_up(entry)
            } else {
                self.sift_down(entry)
            }
        }
    }

    /// Visit each entry once in the source's breadth-first destruction order,
    /// without comparisons or allocation. The callback may free that entry.
    /// The queue is poisoned and must be reinitialized before reuse.
    ///
    /// If a callback panics, the queue remains poisoned and the unvisited entries
    /// remain the caller's responsibility. Links are not reusable until reset.
    ///
    /// # Safety
    /// All entries must satisfy the usual lifetime and serialization contracts.
    /// The callback may free only the entry passed to it, must not invalidate
    /// other entries, and must not re-enter this queue.
    pub unsafe fn destroy(&mut self, mut callback: impl FnMut(*mut E)) {
        self.assert_live();
        let mut head = self.root;
        let mut tail = head;
        // Poison before callbacks: an unwind cannot leave dangling live roots.
        self.root = ptr::with_exposed_provenance_mut(DESTROYED);
        // SAFETY: the caller keeps every not-yet-visited node live and pinned
        // and grants exclusive heap access. Successor links are saved before the
        // callback may free its node, and the callback cannot invalidate other nodes
        // or reenter the heap.
        unsafe {
            while !head.is_null() {
                let child = Self::child(head);
                if !child.is_null() {
                    (*Self::links(tail)).next = child;
                    while !(*Self::links(tail)).next.is_null() {
                        tail = (*Self::links(tail)).next;
                    }
                }
                let entry = head;
                head = (*Self::links(head)).next;
                callback(entry);
            }
        }
    }

    fn links(entry: *mut E) -> *mut Links<E> {
        E::links_address(entry).cast()
    }

    unsafe fn child(entry: *mut E) -> *mut E {
        // SAFETY: the caller supplies a live aligned entry and serialized
        // access; sealed Entry::links_address identifies its link field. insert checks
        // pointer representability and exposes provenance before packed child
        // addresses are stored and reconstructed by the matching encoding.
        ptr::with_exposed_provenance_mut(encoding::unpack(unsafe {
            (*Self::links(entry)).child_and_key
        }))
    }

    unsafe fn set_child(entry: *mut E, child: *mut E) {
        let links = Self::links(entry);
        // SAFETY: the caller supplies a live aligned entry and serialized
        // access; sealed Entry::links_address identifies its link field. insert checks
        // pointer representability and exposes provenance before packed child
        // addresses are stored and reconstructed by the matching encoding.
        unsafe {
            (*links).child_and_key =
                encoding::pack((*links).child_and_key, child.expose_provenance());
        }
    }

    unsafe fn list_clear(entry: *mut E) {
        // SAFETY: the public unsafe queue contract supplies live pinned aligned
        // members and exclusive link mutation; Entry identifies the actual embedded
        // links and comparator callbacks preserve membership/lifetimes. Private
        // helpers are reached only with the corresponding nonnull member/subtree
        // established by their caller and preserve packed child provenance.
        unsafe {
            (*Self::links(entry)).next = ptr::null_mut();
            (*Self::links(entry)).prev = ptr::null_mut();
        }
    }

    unsafe fn merge_pair(&self, a: *mut E, b: *mut E) -> *mut E {
        if a.is_null() {
            return b;
        }
        if b.is_null() || a == b {
            return a;
        }
        // SAFETY: the public unsafe queue contract supplies live pinned aligned
        // members and exclusive link mutation; Entry identifies the actual embedded
        // links and comparator callbacks preserve membership/lifetimes. Private
        // helpers are reached only with the corresponding nonnull member/subtree
        // established by their caller and preserve packed child provenance.
        unsafe {
            let cmp = self.comparator.compare(a, b);
            let (parent, child) = if if MIN { cmp < 0 } else { cmp > 0 } {
                (b, a)
            } else {
                (a, b)
            };
            let old_child = Self::child(parent);
            (*Self::links(child)).next = old_child;
            (*Self::links(child)).prev = parent;
            if !old_child.is_null() {
                (*Self::links(old_child)).prev = child;
            }
            Self::set_child(parent, child);
            Self::list_clear(parent);
            parent
        }
    }

    #[inline(never)]
    unsafe fn meld_pairs(&self, mut entry: *mut E) -> *mut E {
        let mut pairs = ptr::null_mut();
        // SAFETY: the public unsafe queue contract supplies live pinned aligned
        // members and exclusive link mutation; Entry identifies the actual embedded
        // links and comparator callbacks preserve membership/lifetimes. Private
        // helpers are reached only with the corresponding nonnull member/subtree
        // established by their caller and preserve packed child provenance.
        unsafe {
            // Pair left to right and build a reverse list using prev links.
            loop {
                let a = entry;
                let b = (*Self::links(a)).next;
                if b.is_null() {
                    (*Self::links(a)).prev = pairs;
                    pairs = a;
                    break;
                }
                entry = (*Self::links(b)).next;
                let pair = self.merge_pair(a, b);
                (*Self::links(pair)).prev = pairs;
                pairs = pair;
                if entry.is_null() {
                    break;
                }
            }
            // Fold the pairs right to left.
            let mut result = ptr::null_mut();
            loop {
                let next = (*Self::links(pairs)).prev;
                result = self.merge_pair(result, pairs);
                pairs = next;
                if pairs.is_null() {
                    break;
                }
            }
            result
        }
    }

    unsafe fn list_remove(entry: *mut E) {
        // SAFETY: the public unsafe queue contract supplies live pinned aligned
        // members and exclusive link mutation; Entry identifies the actual embedded
        // links and comparator callbacks preserve membership/lifetimes. Private
        // helpers are reached only with the corresponding nonnull member/subtree
        // established by their caller and preserve packed child provenance.
        unsafe {
            let previous = (*Self::links(entry)).prev;
            let next = (*Self::links(entry)).next;
            // C assert: follows MACH_ASSERT, not the Rust optimization profile.
            #[cfg(xnu_mach_assert)]
            assert!(!previous.is_null(), "unlinked entry passed to heap removal");
            if Self::child(previous) == entry {
                Self::set_child(previous, next);
            } else {
                (*Self::links(previous)).next = next;
            }
            if !next.is_null() {
                (*Self::links(next)).prev = previous;
            }
            Self::list_clear(entry);
        }
    }

    unsafe fn insert_subtree(&mut self, entry: *mut E) -> bool {
        // SAFETY: the public unsafe queue contract supplies live pinned aligned
        // members and exclusive link mutation; Entry identifies the actual embedded
        // links and comparator callbacks preserve membership/lifetimes. Private
        // helpers are reached only with the corresponding nonnull member/subtree
        // established by their caller and preserve packed child provenance.
        self.root = unsafe { self.merge_pair(self.root, entry) };
        self.root == entry
    }

    unsafe fn remove_root(&mut self, root: *mut E) {
        // SAFETY: the public unsafe queue contract supplies live pinned aligned
        // members and exclusive link mutation; Entry identifies the actual embedded
        // links and comparator callbacks preserve membership/lifetimes. Private
        // helpers are reached only with the corresponding nonnull member/subtree
        // established by their caller and preserve packed child provenance.
        unsafe {
            let child = Self::child(root);
            if !child.is_null() {
                self.root = self.meld_pairs(child);
                Self::set_child(root, ptr::null_mut());
            } else {
                self.root = ptr::null_mut();
            }
        }
    }

    unsafe fn remove_non_root(&mut self, entry: *mut E) {
        // SAFETY: the public unsafe queue contract supplies live pinned aligned
        // members and exclusive link mutation; Entry identifies the actual embedded
        // links and comparator callbacks preserve membership/lifetimes. Private
        // helpers are reached only with the corresponding nonnull member/subtree
        // established by their caller and preserve packed child provenance.
        unsafe {
            Self::list_remove(entry);
            let child = Self::child(entry);
            if !child.is_null() {
                let child = self.meld_pairs(child);
                self.root = self.merge_pair(self.root, child);
                Self::set_child(entry, ptr::null_mut());
            }
        }
    }

    unsafe fn sift_up(&mut self, entry: *mut E) -> bool {
        if entry == self.root {
            return true;
        }
        // SAFETY: the public unsafe queue contract supplies live pinned aligned
        // members and exclusive link mutation; Entry identifies the actual embedded
        // links and comparator callbacks preserve membership/lifetimes. Private
        // helpers are reached only with the corresponding nonnull member/subtree
        // established by their caller and preserve packed child provenance.
        unsafe {
            Self::list_remove(entry);
            self.insert_subtree(entry)
        }
    }

    unsafe fn sift_down(&mut self, entry: *mut E) -> bool {
        let was_root = self.root == entry;
        // SAFETY: the public unsafe queue contract supplies live pinned aligned
        // members and exclusive link mutation; Entry identifies the actual embedded
        // links and comparator callbacks preserve membership/lifetimes. Private
        // helpers are reached only with the corresponding nonnull member/subtree
        // established by their caller and preserve packed child provenance.
        unsafe {
            if !was_root {
                self.remove_non_root(entry);
                self.insert_subtree(entry);
            } else if !Self::child(entry).is_null() {
                self.remove_root(entry);
                self.insert_subtree(entry);
            }
            // For a singleton, never transiently set root to null. This retains
            // the original source's invariant, but does not grant data-race safety.
        }
        was_root
    }
}

impl<E: Entry, C: Comparator<E> + Default, const MIN: bool> Default for Queue<E, C, MIN> {
    fn default() -> Self {
        Self::new(C::default())
    }
}

/// Recover an enclosing object from an embedded entry, preserving null.
///
/// # Safety
/// A non-null `entry` must point to the field at byte `offset` in a live `T`.
/// `offset` is normally `core::mem::offset_of!(T, entry_field)`.
pub unsafe fn container_of<T, E>(entry: *mut E, offset: usize) -> *mut T {
    if entry.is_null() {
        ptr::null_mut()
    } else {
        // SAFETY: the caller guarantees entry is the designated embedded field
        // at offset in a live containing allocation; subtracting offset remains
        // within that allocation and does not dereference a reconstructed pointer.
        unsafe { entry.cast::<u8>().sub(offset).cast() }
    }
}

#[cfg(test)]
mod encoding_tests {
    use super::*;

    #[test]
    fn layouts_match_lp64_source() {
        #[cfg(target_pointer_width = "64")]
        {
            assert_eq!(core::mem::size_of::<GenericEntry>(), 24);
            assert_eq!(core::mem::size_of::<SchedulerEntry>(), 24);
            assert_eq!(core::mem::size_of::<DeadlineEntry>(), 32);
            assert_eq!(core::mem::size_of::<StableEntry>(), 32);
            assert_eq!(core::mem::offset_of!(DeadlineEntry, deadline), 24);
            assert_eq!(core::mem::offset_of!(StableEntry, stamp), 24);
            assert_eq!(core::mem::size_of::<SchedulerMin>(), 8);
            assert_eq!(core::mem::size_of::<GenericMin>(), 16);
        }
    }

    #[test]
    fn address_and_key_round_trip() {
        #[cfg(all(target_pointer_width = "64", not(feature = "kernel-tagging")))]
        let addresses = [
            0,
            1,
            0x0000_7fff_ffff_ffff,
            0xffff_8000_0000_0000,
            0xffff_ffff_ffff_ffff,
        ];
        #[cfg(all(target_pointer_width = "64", feature = "kernel-tagging"))]
        let addresses = [
            0,
            1,
            0x0000_07ff_ffff_ffff,
            0xf0ff_f800_0000_0000,
            0xfaff_ffff_ffff_ffff,
        ];
        #[cfg(not(target_pointer_width = "64"))]
        let addresses = [0, 1, 0x7fff_ffff, 0x8000_0000, 0xffff_ffff];
        for address in addresses {
            assert!(encoding::is_representable(address));
            for key in [0, 1, 0x7fff, 0x8000, 0xffff] {
                let word = encoding::pack(key, address);
                assert_eq!(encoding::unpack(word), address);
                #[cfg(target_pointer_width = "64")]
                assert_eq!(word & KEY_MASK, key);
            }
        }
    }

    #[cfg(all(target_pointer_width = "64", feature = "kernel-tagging"))]
    #[test]
    fn all_pointer_tags_round_trip() {
        for base in [
            0usize,
            0x0000_07ff_ffff_ffff,
            0xffff_f800_0000_0000,
            usize::MAX,
        ] {
            for tag in 0..16 {
                let address = (base & !(0xfusize << 56)) | (tag << 56);
                assert!(encoding::is_representable(address));
                assert_eq!(encoding::unpack(encoding::pack(0xabcd, address)), address);
            }
        }
    }

    #[test]
    fn key_update_preserves_packed_child() {
        let mut entry = SchedulerEntry::new();
        let address = 0x1234;
        entry.links.child_and_key = encoding::pack(0, address);
        entry.set_priority(87, Modifier::Preempted);
        assert_eq!(entry.priority(), 87);
        assert_eq!(entry.modifier(), 1);
        assert_eq!(encoding::unpack(entry.links.child_and_key), address);
        entry.set_raw_key(0x8001);
        #[cfg(target_pointer_width = "64")]
        assert_eq!(entry.comparison_key(), -32767);
        #[cfg(not(target_pointer_width = "64"))]
        assert_eq!(entry.comparison_key(), 32769);
    }

    #[test]
    fn rejects_noncanonical_address() {
        #[cfg(target_pointer_width = "64")]
        assert!(!encoding::is_representable(0x0000_8000_0000_0000));
    }
}
