// Copyright (c) 2018 Apple Inc. All rights reserved.
// Rust translation, under the APSL-2.0 terms in the repository APPLE_LICENSE.

//! Opt-in ABI entry points for the core queue primitives.
//!
//! `mpsc_queue_dequeue_batch`, `mpsc_queue_batch_next` and
//! `mpsc_queue_restore_batch` retain the public C symbol names. Do not link
//! these definitions alongside the original C definitions. The `xnu_`-prefixed
//! initializer and append functions provide equivalents of header-only APIs.
//!
//! These exports do not implement the daemon C ABI or automatically change
//! the Apple build. Host C interoperability is tested with `c-abi` together
//! with `upstream-reference`; Apple ABI/kernel linking remains unverified.

use core::pin::Pin;
use core::ptr::{self, NonNull};

use crate::{wait_for_next, Batch, Chain, Queue};

/// Layout of `os_atomic_dependency_t` from `libkern/os/atomic_private.h`.
/// Rust does not rely on dependency ordering; acquire operations replace it.
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct DependencyToken {
    pub opaque_zero: core::ffi::c_ulong,
}

/// Initialize a core queue at its permanent address.
///
/// # Safety
/// `queue` is aligned, writable storage of at least `size_of::<Queue>()` bytes.
/// It is not concurrently accessed and does not contain live queued nodes.
/// It must stay pinned and alive until all producers/consumers have finished.
#[no_mangle]
pub unsafe extern "C" fn xnu_mpsc_queue_init(queue: *mut Queue) {
    // SAFETY: caller supplies exclusive, valid writable storage.
    unsafe { queue.write(Queue::new()) };
    // SAFETY: the C caller promises a stable address for the queue's lifetime.
    unsafe { Pin::new_unchecked(&mut *queue) }
        .initialize()
        .expect("newly initialized queue");
}

/// Append one node using the C header's return contract.
///
/// # Safety
/// `queue` is initialized and pinned. `node` is non-null, valid, exclusively
/// owned and remains alive/pinned until consumed. The producer observes all
/// requirements of `Queue::append`, including preemption control.
#[no_mangle]
pub unsafe extern "C" fn xnu_mpsc_queue_append(queue: *const Queue, node: *mut Chain) -> bool {
    // SAFETY: the unsafe entry caller keeps the initialized queue pinned
    // and every pending node live; producers own detached nodes and consumers
    // are serialized, with atomic link publication governing reclamation.
    unsafe { Pin::new_unchecked(&*queue).append(NonNull::new_unchecked(node)) }
}

/// Append a fully-formed list using the C header's return contract.
///
/// # Safety
/// The `Queue::append_list` contract applies; neither endpoint may be null.
#[no_mangle]
pub unsafe extern "C" fn xnu_mpsc_queue_append_list(
    queue: *const Queue,
    first: *mut Chain,
    last: *mut Chain,
) -> bool {
    // SAFETY: the unsafe entry caller keeps the initialized queue pinned
    // and every pending node live; producers own detached nodes and consumers
    // are serialized, with atomic link publication governing reclamation.
    unsafe {
        Pin::new_unchecked(&*queue)
            .append_list(NonNull::new_unchecked(first), NonNull::new_unchecked(last))
    }
}

/// Detach a batch, returning its first node and writing its last node.
///
/// # Safety
/// The `Queue::dequeue_batch` contract applies, and `tail_out` is non-null,
/// aligned, writable pointer storage not aliased by any queue linkage.
#[no_mangle]
pub unsafe extern "C" fn mpsc_queue_dequeue_batch(
    queue: *const Queue,
    tail_out: *mut *mut Chain,
    _dependency: DependencyToken,
) -> *mut Chain {
    // SAFETY: caller owns the serialized consumer context and valid queue.
    let batch = unsafe { Pin::new_unchecked(&*queue).dequeue_batch() };
    if let Some(batch) = batch {
        // SAFETY: tail_out is valid writable pointer storage per the contract.
        unsafe { tail_out.write(batch.last.as_ptr()) };
        batch.first.expect("nonempty batch").as_ptr()
    } else {
        // SAFETY: the unsafe entry caller keeps the initialized queue pinned
        // and every pending node live; producers own detached nodes and consumers
        // are serialized, with atomic link publication governing reclamation.
        unsafe { tail_out.write(ptr::null_mut()) };
        ptr::null_mut()
    }
}

/// Find a detached batch's successor, waiting for a pending publication.
/// Null current or the batch tail returns null without dereferencing it.
///
/// # Safety
/// For a non-null, non-tail `current`, it belongs to a valid detached batch
/// ending at `tail`. All not-yet-returned nodes stay alive and address-stable.
/// The consumer must save this successor before freeing/re-enqueueing current.
#[no_mangle]
pub unsafe extern "C" fn mpsc_queue_batch_next(
    current: *mut Chain,
    tail: *mut Chain,
) -> *mut Chain {
    if current.is_null() || current == tail {
        return ptr::null_mut();
    }
    // SAFETY: current is a live batch node; its atomic linkage may be published
    // concurrently by the producer, but cannot be destroyed yet.
    wait_for_next(unsafe { &(*current).next }, &mut core::hint::spin_loop).as_ptr()
}

/// Restore a nonempty, fully-formed detached batch at the queue's front.
///
/// # Safety
/// The `Queue::restore` contract applies. Both endpoints must be non-null,
/// and only the consumer owns the batch. The queue is initialized and pinned.
#[no_mangle]
pub unsafe extern "C" fn mpsc_queue_restore_batch(
    queue: *const Queue,
    first: *mut Chain,
    last: *mut Chain,
) {
    // SAFETY: caller promises non-null batch endpoints and serialized ownership.
    unsafe {
        Pin::new_unchecked(&*queue).restore(Batch {
            first: Some(NonNull::new_unchecked(first)),
            last: NonNull::new_unchecked(last),
        });
    }
}
