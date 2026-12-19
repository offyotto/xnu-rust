// Copyright (c) 2009 Apple Inc. All rights reserved. See ../NOTICE.
#![no_std]
//! VM map topology algorithms with caller-owned nodes and synchronization.
//!
//! The native adapter retains packed predecessor encoding, all VM layouts,
//! alignment assertions, diagnostics, policy guards and locks in C. These
//! algorithms do not create mappings, grant protection or manage page tables.

#[cfg(feature = "ffi")]
pub mod ffi;

/// Opaque access to caller-owned map entries and a map/copy header.
///
/// Handles identify live, stable entries (including the header sentinel). The
/// implementation preserves the original read/write semantics. Operations are
/// serialized by the owner; traversal requires the original finite ring.
pub trait Store {
    type Entry: Copy + Eq;
    type Header: Copy;
    fn next(&mut self, entry: Self::Entry) -> Self::Entry;
    fn prev(&mut self, entry: Self::Entry) -> Self::Entry;
    fn start(&mut self, entry: Self::Entry) -> u64;
    fn end(&mut self, entry: Self::Entry) -> u64;
    fn set_next(&mut self, entry: Self::Entry, next: Self::Entry);
    fn set_prev(&mut self, entry: Self::Entry, prev: Self::Entry);
    fn set_header_next(&mut self, header: Self::Header, next: Self::Entry);
    fn set_header_prev(&mut self, header: Self::Header, prev: Self::Entry);
    fn adjust_count(&mut self, header: Self::Header, delta: i32);
    fn set_count(&mut self, header: Self::Header, count: i32);
}

/// Initialize just the ring; like upstream, does not initialize nentries.
pub fn init<S: Store>(store: &mut S, header: S::Header, sentinel: S::Entry) {
    store.set_header_next(header, sentinel);
    store.set_header_prev(header, sentinel);
}

/// Insert after an existing entry. Native caller checks both alignments first.
/// The increment and four link writes occur in the original source order.
pub fn link<S: Store>(store: &mut S, header: S::Header, after: S::Entry, entry: S::Entry) {
    store.adjust_count(header, 1);
    store.set_prev(entry, after);
    let next = store.next(after);
    store.set_next(entry, next);
    let prev = store.prev(entry);
    store.set_next(prev, entry);
    let next = store.next(entry);
    store.set_prev(next, entry);
}

/// Remove an entry without clearing its links, as required by copy/reset users.
pub fn unlink<S: Store>(store: &mut S, header: S::Header, entry: S::Entry) {
    store.adjust_count(header, -1);
    let next = store.next(entry);
    let prev = store.prev(entry);
    store.set_prev(next, prev);
    let prev = store.prev(entry);
    let next = store.next(entry);
    store.set_next(prev, next);
}

/// Detach a copy ring. Existing entries' links are deliberately untouched.
pub fn copy_reset<S: Store>(store: &mut S, header: S::Header, sentinel: S::Entry) {
    store.set_count(header, 0);
    init(store, header, sentinel);
}

/// Entry preceding the first page-granularity hole, starting at `entry`.
///
/// This includes the upstream same-page case and tests the sentinel only after
/// advancing, so a completely full or empty map retains its original behavior.
pub fn first_free<S: Store>(
    store: &mut S,
    sentinel: S::Entry,
    mut entry: S::Entry,
    page_mask: u64,
) -> S::Entry {
    let mut next = store.next(entry);
    loop {
        let adjacent = store.start(next) & !page_mask == store.end(entry) & !page_mask;
        if !adjacent
            && !(store.start(next) & !page_mask == store.start(entry) & !page_mask
                && next != sentinel)
        {
            break;
        }
        entry = next;
        next = store.next(entry);
        if entry == sentinel {
            break;
        }
    }
    entry
}

/// Opaque access to an already-formed native RB tree. Mutation stays upstream.
pub trait Tree {
    type Node: Copy;
    type Entry: Copy;
    fn entry(&mut self, node: Self::Node) -> Self::Entry;
    fn start(&mut self, entry: Self::Entry) -> u64;
    fn end(&mut self, entry: Self::Entry) -> u64;
    fn left(&mut self, node: Self::Node) -> Option<Self::Node>;
    fn right(&mut self, node: Self::Node) -> Option<Self::Node>;
}

/// Hit and containing entry, or miss and predecessor/header sentinel.
pub fn lookup<T: Tree>(
    tree: &mut T,
    mut node: Option<T::Node>,
    sentinel: T::Entry,
    address: u64,
) -> (bool, T::Entry) {
    let mut prev = sentinel;
    while let Some(current) = node {
        let entry = tree.entry(current);
        if address >= tree.start(entry) {
            if address < tree.end(entry) {
                return (true, entry);
            }
            node = tree.right(current);
            prev = entry;
        } else {
            node = tree.left(current);
        }
    }
    (false, prev)
}
