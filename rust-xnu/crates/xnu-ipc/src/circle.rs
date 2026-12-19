// Copyright (c) 2019 Apple Inc. All rights reserved.
// Derived from osfmk/kern/circle_queue.h; see LICENSES and APPLE_LICENSE.

//! The three circular-list mutations used by IPC kernel message queues.
//!
//! Reuses `xnu_libkern::queue`'s two-pointer linkage and validated operations.
//! A circle head is ONE pointer to its first element, not a two-pointer sentinel.
//! No allocation, ownership transfer, lock, atomic publication or thread safety
//! is supplied. Removed links use the source's kernel-private null cleanup.
//!
//! The entire queue and every reachable link must be live, stationary and
//! exclusively accessible, including C aliases. Membership is a caller contract;
//! live-link checks do not validate arbitrary addresses or prove membership.

use core::ptr;
use xnu_libkern::queue::linkage;

const _: () = {
    assert!(core::mem::size_of::<QueueEntry>() == 2 * core::mem::size_of::<usize>());
    assert!(core::mem::align_of::<QueueEntry>() == core::mem::align_of::<usize>());
    assert!(core::mem::offset_of!(QueueEntry, next) == 0);
    assert!(core::mem::offset_of!(QueueEntry, prev) == core::mem::size_of::<usize>());
};
pub use xnu_libkern::queue::{QueueEntry, QueueError};

/// Append a detached link; return whether an empty queue became nonempty.
///
/// # Safety
/// `head` points to the real one-pointer head, and `entry` is live, aligned,
/// detached and not already reachable from any list. The entire queue is
/// exclusively accessible and satisfies the module's validity contract.
pub unsafe fn enqueue_tail(
    head: *mut *mut QueueEntry,
    entry: *mut QueueEntry,
) -> Result<bool, QueueError> {
    if head.is_null() || entry.is_null() {
        return Err(QueueError::NullLink);
    }
    // SAFETY: the unsafe caller guarantees live aligned stationary ring
    // heads/nodes with serialized access and exclusive link membership;
    // the two-pointer QueueEntry ABI is compile-time checked, and null/empty
    // cases are handled before traversal; consistency tests cannot validate
    // dangling addresses.
    unsafe {
        let first = *head;
        if first.is_null() {
            // Preserve the C right-associative empty-ring publication order.
            (*entry).prev = entry;
            (*entry).next = entry;
            *head = entry;
            return Ok(true);
        }
        let tail = (*first).prev;
        if tail.is_null() {
            return Err(QueueError::NullLink);
        }
        if (*tail).next != first {
            return Err(QueueError::InconsistentLink);
        }
        // With tail->next == first and first->prev == tail, this is exactly
        // the existing linkage insertion primitive, not a sentinel queue.
        linkage::insert_after(entry, tail)?;
        Ok(false)
    }
}

/// Remove a member, advancing or clearing the one-pointer head if necessary.
///
/// # Safety
/// The queue is nonempty and `entry` is a member, not a detached or foreign
/// link. The entire queue/head/link satisfies the module's validity contract.
pub unsafe fn dequeue(
    head: *mut *mut QueueEntry,
    entry: *mut QueueEntry,
) -> Result<(), QueueError> {
    if head.is_null() || entry.is_null() {
        return Err(QueueError::NullLink);
    }
    // SAFETY: the unsafe caller guarantees live aligned stationary ring
    // heads/nodes with serialized access and exclusive link membership;
    // the two-pointer QueueEntry ABI is compile-time checked, and null/empty
    // cases are handled before traversal; consistency tests cannot validate
    // dangling addresses.
    unsafe {
        linkage::validate(entry)?;
        let next = (*entry).next;
        let previous = (*entry).prev;
        if entry == next {
            if *head != entry {
                return Err(QueueError::InconsistentLink);
            }
            *head = ptr::null_mut();
        } else {
            // circle_queue.h changes neighboring links before publishing the
            // new head. A sentinel-queue removal cannot express that order.
            (*previous).next = next;
            (*next).prev = previous;
            if *head == entry {
                *head = next;
            }
        }
        // Native __DEQUEUE_ELT_CLEANUP is right-associative, prev then next.
        (*entry).prev = ptr::null_mut();
        (*entry).next = ptr::null_mut();
        Ok(())
    }
}

/// Append the whole source ring to destination; empty the source head.
/// Return whether the destination became nonempty.
///
/// # Safety
/// Both head locations and their lists satisfy the module's contract, with
/// exclusive access. Distinct heads must have disjoint lists; self-concatenation
/// preserves XNU's defined behavior (unchanged ring; true iff nonempty).
pub unsafe fn concat_tail(
    destination: *mut *mut QueueEntry,
    source: *mut *mut QueueEntry,
) -> Result<bool, QueueError> {
    if destination.is_null() || source.is_null() {
        return Err(QueueError::NullLink);
    }
    // SAFETY: the unsafe caller guarantees live aligned stationary ring
    // heads/nodes with serialized access and exclusive link membership;
    // the two-pointer QueueEntry ABI is compile-time checked, and null/empty
    // cases are handled before traversal; consistency tests cannot validate
    // dangling addresses.
    unsafe {
        let first = *source;
        if first.is_null() {
            return Ok(false);
        }
        let tail = (*first).prev;
        if tail.is_null() {
            return Err(QueueError::NullLink);
        }
        if (*tail).next != first {
            return Err(QueueError::InconsistentLink);
        }
        if destination == source {
            // XNU clears source before reading destination. For identical
            // head locations it therefore restores the ring and returns true.
            *source = ptr::null_mut();
            *destination = first;
            return Ok(true);
        }
        let dest_first = *destination;
        if dest_first.is_null() {
            *source = ptr::null_mut();
            *destination = first;
            return Ok(true);
        }
        let dest_tail = (*dest_first).prev;
        if dest_tail.is_null() {
            return Err(QueueError::NullLink);
        }
        if (*dest_tail).next != dest_first {
            return Err(QueueError::InconsistentLink);
        }
        // Validate both rings before mutation. The original can clear source
        // before trapping a corrupt destination; valid behavior is identical.
        *source = ptr::null_mut();
        (*dest_tail).next = first;
        (*first).prev = dest_tail;
        (*dest_first).prev = tail;
        (*tail).next = dest_first;
        Ok(false)
    }
}
