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

//! XNU's intrusive, allocation-free multi-producer/single-consumer queues.
//!
//! This is a Rust implementation of `osfmk/kern/mpsc_queue.{h,c}` at the
//! pinned upstream revision. It uses the same tail exchange / predecessor
//! publication / detached-batch algorithm. Producers can run concurrently;
//! consumer operations must be serialized by the caller.
//!
//! # Integration obligations
//!
//! Queues are initialized at a pinned address. Enqueued nodes are intrusive:
//! they must stay alive at a stable address until returned by [`Batch::pop`].
//! Node ownership and platform preemption control are deliberately explicit
//! unsafe boundaries. No allocation, scheduler, TLS, or standard library is
//! required. The daemon state engine is separate from kernel-thread creation.
//!
//! Unlike the C implementation's hardware dependency tokens, Rust uses acquire
//! loads, acquire-release producer exchanges and release link publication. The sequentially consistent tail
//! exchange is preserved, including visibility when objects hop queues.
#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]
#![deny(missing_debug_implementations)]

use core::marker::PhantomPinned;
use core::pin::Pin;
use core::ptr::{self, NonNull};
use core::sync::atomic::{AtomicPtr, Ordering};

pub mod daemon;
#[cfg(feature = "c-abi")]
pub mod ffi;

/// Intrusive linkage, with the layout of XNU's `struct mpsc_queue_chain`.
#[derive(Debug)]
#[repr(C)]
pub struct Chain {
    next: AtomicPtr<Chain>,
}

impl Chain {
    /// Link for a node not currently enqueued.
    pub const fn new() -> Self {
        Self {
            next: AtomicPtr::new(ptr::null_mut()),
        }
    }

    /// Link with the upstream diagnostic not-queued marker.
    pub const fn poisoned() -> Self {
        Self {
            next: AtomicPtr::new(usize::MAX as *mut Chain),
        }
    }

    /// Form a private batch before enqueueing it.
    ///
    /// # Safety
    /// This link must be exclusively owned, not enqueued, or being accessed by
    /// any consumer/producer. `next`, if non-null, must remain valid until the
    /// batch is consumed. The list passed to append must be acyclic.
    pub unsafe fn set_next(&self, next: Option<NonNull<Self>>) {
        self.next.store(
            next.map_or(ptr::null_mut(), NonNull::as_ptr),
            Ordering::Relaxed,
        );
    }

    /// Set XNU's diagnostic marker after a consumer has saved the successor.
    ///
    /// # Safety
    /// The node must have been detached and returned by `Batch::pop`, or must
    /// otherwise be exclusively owned and not reachable by any queue.
    pub unsafe fn poison(&self) {
        self.next.store(usize::MAX as *mut Self, Ordering::Relaxed);
    }

    /// Diagnostic only; this is not a concurrent queue membership test.
    pub fn is_poisoned(&self) -> bool {
        self.next.load(Ordering::Relaxed) == usize::MAX as *mut Self
    }
}

impl Default for Chain {
    fn default() -> Self {
        Self::new()
    }
}

/// The queue has already been initialized at its pinned address.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AlreadyInitialized;

/// Intrusive queue head, with XNU's two-pointer `mpsc_queue_head` layout.
///
/// `new` creates an uninitialized head; call `initialize` after pinning it.
/// The queue does not own or drop any node. Dropping a non-empty queue does not
/// free its nodes, and the caller must first stop all producers and consumers.
#[derive(Debug)]
#[repr(C)]
pub struct Queue {
    head: Chain,
    tail: AtomicPtr<Chain>,
    _pin: PhantomPinned,
}

impl Default for Queue {
    fn default() -> Self {
        Self::new()
    }
}

impl Queue {
    pub const fn new() -> Self {
        Self {
            head: Chain::new(),
            tail: AtomicPtr::new(ptr::null_mut()),
            _pin: PhantomPinned,
        }
    }

    /// Initialize once, at the address where the queue will remain.
    pub fn initialize(self: Pin<&mut Self>) -> Result<(), AlreadyInitialized> {
        if self.tail.load(Ordering::Relaxed).is_null() {
            self.tail.store(self.sentinel(), Ordering::Relaxed);
            Ok(())
        } else {
            Err(AlreadyInitialized)
        }
    }

    fn sentinel(&self) -> *mut Chain {
        ptr::addr_of!(self.head).cast_mut()
    }

    pub fn is_initialized(&self) -> bool {
        !self.tail.load(Ordering::Relaxed).is_null()
    }

    /// Momentary observation only, not a synchronization or ownership test.
    /// An uninitialized queue is considered empty.
    pub fn is_empty(&self) -> bool {
        let tail = self.tail.load(Ordering::Relaxed);
        tail.is_null() || tail == self.sentinel()
    }

    /// Exchange the tail, deferring predecessor publication until completion.
    ///
    /// The returned token automatically publishes on drop, but forgetting it
    /// will permanently block a consumer. Kernel producers must ensure they
    /// cannot be indefinitely preempted between this call and completion.
    ///
    /// # Safety
    /// The queue is initialized and stays alive and pinned through all queue
    /// activity. `first..=last` is an exclusively owned, valid acyclic linked
    /// list; every node remains alive and address-stable until popped. No node
    /// is already in this or any other queue. A single producer owns this
    /// append. For a one-node append `first == last`.
    pub unsafe fn begin_append(
        self: Pin<&Self>,
        first: NonNull<Chain>,
        last: NonNull<Chain>,
    ) -> PendingAppend<'_> {
        assert!(self.is_initialized(), "MPSC queue not initialized");
        // SAFETY: the caller owns the last node and has promised its validity.
        unsafe { last.as_ref() }
            .next
            .store(ptr::null_mut(), Ordering::Relaxed);
        let previous = self.tail.swap(last.as_ptr(), Ordering::AcqRel);
        PendingAppend {
            queue: self.get_ref(),
            previous: NonNull::new(previous).expect("initialized tail"),
            first,
            complete: false,
        }
    }

    /// Append one node; returns whether this append observed an empty queue.
    ///
    /// # Safety
    /// All requirements of [`Queue::begin_append`] apply to `node`.
    pub unsafe fn append(self: Pin<&Self>, node: NonNull<Chain>) -> bool {
        // SAFETY: the unsafe entry caller keeps the initialized queue pinned
        // and every pending node live; producers own detached nodes and consumers
        // are serialized, with atomic link publication governing reclamation.
        unsafe { self.begin_append(node, node) }.complete()
    }

    /// Append an already-linked list. No allocation or list traversal occurs.
    ///
    /// # Safety
    /// All requirements of [`Queue::begin_append`] apply.
    pub unsafe fn append_list(
        self: Pin<&Self>,
        first: NonNull<Chain>,
        last: NonNull<Chain>,
    ) -> bool {
        // SAFETY: the unsafe entry caller keeps the initialized queue pinned
        // and every pending node live; producers own detached nodes and consumers
        // are serialized, with atomic link publication governing reclamation.
        unsafe { self.begin_append(first, last) }.complete()
    }

    /// Atomically detach the current batch, or return `None` if empty.
    ///
    /// # Safety
    /// The queue is initialized, alive and pinned; this and all other consumer
    /// operations (`dequeue_batch`, `restore`) are serialized. Producers and
    /// node owners uphold `begin_append`'s lifetime/ownership contract.
    pub unsafe fn dequeue_batch(self: Pin<&Self>) -> Option<Batch> {
        // SAFETY: the unsafe entry caller keeps the initialized queue pinned
        // and every pending node live; producers own detached nodes and consumers
        // are serialized, with atomic link publication governing reclamation.
        unsafe { self.dequeue_batch_with_wait(core::hint::spin_loop) }
    }

    /// Detach a batch, using a caller-supplied wait hint while a producer is
    /// between the tail exchange and predecessor publication.
    ///
    /// The callback can issue an architecture-specific wait/yield. It is only
    /// a hint: the atomic link is always reloaded. It must not consume from this
    /// queue recursively or retain references to internal linkage.
    ///
    /// # Safety
    /// All requirements of [`Queue::dequeue_batch`] apply.
    pub unsafe fn dequeue_batch_with_wait(
        self: Pin<&Self>,
        mut wait: impl FnMut(),
    ) -> Option<Batch> {
        assert!(self.is_initialized(), "MPSC queue not initialized");
        if self.tail.load(Ordering::Acquire) == self.sentinel() {
            return None;
        }
        let first = wait_for_next(&self.head.next, &mut wait);
        self.head.next.store(ptr::null_mut(), Ordering::Relaxed);
        // Release prevents a subsequent producer's head publication from being
        // overwritten. SeqCst preserves XNU's cross-queue transitive visibility.
        let last = self.tail.swap(self.sentinel(), Ordering::SeqCst);
        Some(Batch {
            first: Some(first),
            last: NonNull::new(last).expect("nonempty tail"),
        })
    }

    /// Restore the unconsumed portion of a detached batch at the queue's front.
    ///
    /// # Safety
    /// Consumer operations are serialized. The nodes remaining in `batch` are
    /// still exclusively owned by it, and all have valid linkages and storage.
    /// The initialized queue stays pinned and alive. No returned/popped nodes
    /// are restored. The batch may originate from another queue.
    pub unsafe fn restore(self: Pin<&Self>, batch: Batch) {
        // SAFETY: the unsafe entry caller keeps the initialized queue pinned
        // and every pending node live; producers own detached nodes and consumers
        // are serialized, with atomic link publication governing reclamation.
        unsafe { self.restore_with_wait(batch, core::hint::spin_loop) }
    }

    /// `restore` with a caller-supplied wait hint, as for dequeue.
    ///
    /// # Safety
    /// All requirements of [`Queue::restore`] apply.
    pub unsafe fn restore_with_wait(self: Pin<&Self>, batch: Batch, mut wait: impl FnMut()) {
        assert!(self.is_initialized(), "MPSC queue not initialized");
        let Some(first) = batch.first else { return };
        let mut head = self.head.next.load(Ordering::Acquire);
        // SAFETY: the caller owns the detached tail, which remains valid.
        let last_link = unsafe { &batch.last.as_ref().next };
        last_link.store(head, Ordering::Release);
        if head.is_null()
            && self
                .tail
                .compare_exchange(
                    self.sentinel(),
                    batch.last.as_ptr(),
                    Ordering::Release,
                    Ordering::Relaxed,
                )
                .is_err()
        {
            head = wait_for_next(&self.head.next, &mut wait).as_ptr();
            last_link.store(head, Ordering::Release);
        }
        self.head.next.store(first.as_ptr(), Ordering::Release);
    }
}

fn wait_for_next(link: &AtomicPtr<Chain>, wait: &mut impl FnMut()) -> NonNull<Chain> {
    loop {
        if let Some(next) = NonNull::new(link.load(Ordering::Acquire)) {
            return next;
        }
        wait();
    }
}

/// The first half of an append. Drop completes publication, preventing an
/// ordinary early return or unwinding from leaving a permanent queue gap.
/// It intentionally is neither `Send` nor `Sync`.
#[derive(Debug)]
#[must_use = "dropping the token completes the append; do not forget it"]
pub struct PendingAppend<'a> {
    queue: &'a Queue,
    previous: NonNull<Chain>,
    first: NonNull<Chain>,
    complete: bool,
}

impl PendingAppend<'_> {
    pub fn was_empty(&self) -> bool {
        self.previous.as_ptr() == self.queue.sentinel()
    }

    pub fn complete(mut self) -> bool {
        let was_empty = self.was_empty();
        self.publish();
        was_empty
    }

    fn publish(&mut self) {
        if !self.complete {
            // SAFETY: begin_append requires previous-node lifetime through this
            // publication. The consumer cannot free it before observing next.
            unsafe { self.previous.as_ref() }
                .next
                .store(self.first.as_ptr(), Ordering::Release);
            self.complete = true;
        }
    }
}

impl Drop for PendingAppend<'_> {
    fn drop(&mut self) {
        self.publish();
    }
}

/// A detached batch, possibly with an as-yet unpublished producer link inside.
/// This object does not own allocations. Consume it with `pop` or restore it.
/// Dropping it leaves the unconsumed nodes to the caller's ownership policy.
#[derive(Debug)]
#[must_use = "consume or restore the detached nodes"]
pub struct Batch {
    first: Option<NonNull<Chain>>,
    last: NonNull<Chain>,
}

impl Batch {
    pub fn is_empty(&self) -> bool {
        self.first.is_none()
    }
    pub fn first(&self) -> Option<NonNull<Chain>> {
        self.first
    }
    pub fn tail(&self) -> Option<NonNull<Chain>> {
        self.first.map(|_| self.last)
    }

    /// Save the successor before returning a node, so the caller may safely
    /// free or re-enqueue that node after this method returns.
    pub fn pop(&mut self) -> Option<NonNull<Chain>> {
        self.pop_with_wait(core::hint::spin_loop)
    }

    pub fn pop_with_wait(&mut self, mut wait: impl FnMut()) -> Option<NonNull<Chain>> {
        let current = self.first?;
        self.first = if current == self.last {
            None
        } else {
            // SAFETY: Batch can only be constructed by an unsafe dequeue whose
            // caller guarantees the lifetime of all batch nodes until popped.
            Some(wait_for_next(unsafe { &current.as_ref().next }, &mut wait))
        };
        Some(current)
    }
}

impl Iterator for Batch {
    type Item = NonNull<Chain>;
    fn next(&mut self) -> Option<Self::Item> {
        self.pop()
    }
}
