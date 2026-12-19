// Copyright (c) 2018 Apple Inc. All rights reserved.
// Rust translation of osfmk/kern/mpsc_queue.{h,c}; see APPLE_LICENSE at the
// repository root for the Apple Public Source License 2.0 terms.

//! Daemon scheduling state and drain engine.
//!
//! State transitions and batching are implemented here; platform effects are
//! explicit actions. A kernel integration must map `Wake` to nested enqueue,
//! `thread_wakeup_thread` or `thread_call_enter`, install the wait hooks before
//! parking a dedicated thread, and acknowledge cancellation before releasing
//! the backing storage. Thread allocation, priorities, wait queues and final
//! `thread_call_cancel_wait/free` belong to that platform integration, not to
//! a host-side stand-in hidden inside this crate.

use core::pin::Pin;
use core::ptr::NonNull;
use core::sync::atomic::{AtomicU32, Ordering};

use crate::{AlreadyInitialized, Chain, Queue};

pub const DRAINING: u32 = 0x0001;
pub const WAKEUP: u32 = 0x0002;
pub const CANCELED: u32 = 0x0004;
pub const INACTIVE: u32 = 0x0008;

/// XNU's daemon queue kinds (the invalid/unknown value is not constructible).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u16)]
pub enum Kind {
    Nested = 1,
    Thread = 2,
    CriticalThread = 3,
    ThreadCall = 4,
}

impl Kind {
    pub const fn dedicated_thread(self) -> bool {
        matches!(self, Self::Thread | Self::CriticalThread)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WakeAction {
    None,
    Wake,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CancelAction {
    /// An idle nested queue has no outstanding scheduled worker to await.
    CompleteImmediately,
    /// Wake the backend and wait for a `Canceled` drain result.
    WakeAndWait,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DrainResult {
    /// The backend may now park; the dedicated thread's wait is installed.
    Idle,
    /// Notify the cancellation waiter; do not touch queue storage after that
    /// waiter is allowed to free it. A dedicated thread must terminate.
    Canceled,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StateError {
    EnqueueAfterCancellation,
    CanceledTwice,
    CancelWhileInactive,
    DrainWhileInactive,
    ConcurrentDrain,
    DrainWithoutWakeup,
    FinishWithoutDrain,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DrainStep {
    Again,
    Idle,
    Canceled,
}

/// Atomic state with the exact XNU bit values. Invalid transitions return
/// errors rather than corrupting state or invoking the kernel panic routine.
#[derive(Debug)]
#[repr(transparent)]
pub struct State(AtomicU32);

impl State {
    pub const fn new(inactive: bool) -> Self {
        Self(AtomicU32::new(if inactive { INACTIVE } else { 0 }))
    }

    /// Diagnostic snapshot, not proof that a canceling worker has exited.
    pub fn snapshot(&self) -> u32 {
        self.0.load(Ordering::Acquire)
    }

    /// Called only when the queue changed from empty to nonempty.
    /// The release publishes the tail change to the drain's acquire.
    pub fn on_empty_to_nonempty(&self) -> Result<WakeAction, StateError> {
        let mut old = self.0.load(Ordering::Acquire);
        loop {
            if old & CANCELED != 0 {
                return Err(StateError::EnqueueAfterCancellation);
            }
            match self.0.compare_exchange_weak(
                old,
                old | WAKEUP,
                Ordering::AcqRel,
                Ordering::Acquire,
            ) {
                Ok(_) => {
                    return Ok(if old & (DRAINING | WAKEUP | INACTIVE) == 0 {
                        WakeAction::Wake
                    } else {
                        WakeAction::None
                    })
                }
                Err(observed) => old = observed,
            }
        }
    }

    /// Activate a previously inactive queue. Repeated activation is harmless,
    /// matching the upstream bit-clear operation.
    pub fn activate(&self) -> WakeAction {
        let old = self.0.fetch_and(!INACTIVE, Ordering::AcqRel);
        if old & (WAKEUP | INACTIVE) == WAKEUP | INACTIVE {
            WakeAction::Wake
        } else {
            WakeAction::None
        }
    }

    /// Enter or re-enter the single consumer's drain loop.
    /// This includes the cancellation-only wakeup correction in upstream.
    pub fn begin_drain(&self) -> Result<(), StateError> {
        let mut old = self.0.load(Ordering::Acquire);
        loop {
            if old & INACTIVE != 0 {
                return Err(StateError::DrainWhileInactive);
            }
            if old & DRAINING != 0 {
                return Err(StateError::ConcurrentDrain);
            }
            if old & (WAKEUP | CANCELED) == 0 {
                return Err(StateError::DrainWithoutWakeup);
            }
            let new = (old | DRAINING) & !WAKEUP;
            match self
                .0
                .compare_exchange_weak(old, new, Ordering::AcqRel, Ordering::Acquire)
            {
                Ok(_) => return Ok(()),
                Err(observed) => old = observed,
            }
        }
    }

    /// Clear DRAINING only after the backend has installed any needed wait.
    /// A wake arriving during the drain requires another pass even if that
    /// work appeared to have already been consumed.
    pub fn finish_drain(&self) -> Result<DrainStep, StateError> {
        let old = self.0.fetch_and(!DRAINING, Ordering::AcqRel);
        if old & DRAINING == 0 {
            return Err(StateError::FinishWithoutDrain);
        }
        let new = old & !DRAINING;
        Ok(if new & WAKEUP != 0 {
            DrainStep::Again
        } else if new & CANCELED != 0 {
            DrainStep::Canceled
        } else {
            DrainStep::Idle
        })
    }

    /// Initiate one cancellation, after producers have been stopped/joined.
    /// The backend must install its cancellation wait *before* this operation
    /// to avoid missing a concurrent drain completion.
    pub fn request_cancel(&self, kind: Kind) -> Result<CancelAction, StateError> {
        let mut old = self.0.load(Ordering::Acquire);
        loop {
            if old & CANCELED != 0 {
                return Err(StateError::CanceledTwice);
            }
            if old & INACTIVE != 0 {
                return Err(StateError::CancelWhileInactive);
            }
            match self.0.compare_exchange_weak(
                old,
                old | CANCELED,
                Ordering::AcqRel,
                Ordering::Acquire,
            ) {
                Ok(_) => {
                    return Ok(if kind == Kind::Nested && old == 0 {
                        CancelAction::CompleteImmediately
                    } else {
                        CancelAction::WakeAndWait
                    })
                }
                Err(observed) => old = observed,
            }
        }
    }
}

/// The batch-end marker is represented without manufacturing an invalid
/// pointer. Item linkages are poisoned before the callback, as in XNU.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Event {
    Item(NonNull<Chain>),
    BatchEnd,
}

/// Hooks executed by the serialized consumer. They may enqueue additional
/// work (including a just-returned node), but must not recursively drain this
/// queue. Implementations must not panic or unwind through an active drain.
///
/// For a dedicated thread, `prepare_wait` must perform the equivalent of
/// `assert_wait`; `clear_wait` must undo it. Thread-call and nested backends do
/// not use these two hooks. A canceled dedicated thread's final clear/exit is
/// performed by its caller after `drain` returns `Canceled`.
pub trait DrainHooks {
    fn invoke(&mut self, event: Event);
    fn prepare_wait(&mut self);
    fn clear_wait(&mut self);
}

/// Complete portable enqueue/drain/activation/cancel state engine.
///
/// This is intentionally not a claim of the C daemon structure's ABI. Its
/// scheduler handles, invoke context and embedded nested linkage are supplied
/// by the eventual kernel wrapper, which owns backend lifecycle and wakeups.
#[derive(Debug)]
pub struct DaemonQueue {
    queue: Queue,
    state: State,
    kind: Kind,
    batch_notifications: bool,
}

impl DaemonQueue {
    pub const fn new(kind: Kind, inactive: bool, batch_notifications: bool) -> Self {
        Self {
            queue: Queue::new(),
            state: State::new(inactive),
            kind,
            batch_notifications,
        }
    }

    pub fn initialize(self: Pin<&mut Self>) -> Result<(), AlreadyInitialized> {
        // SAFETY: queue is structurally pinned with its parent and never moved.
        unsafe { self.map_unchecked_mut(|this| &mut this.queue) }.initialize()
    }

    fn queue(self: Pin<&Self>) -> Pin<&Queue> {
        // SAFETY: queue is structurally pinned with its parent and never moved.
        unsafe { self.map_unchecked(|this| &this.queue) }
    }

    pub const fn kind(&self) -> Kind {
        self.kind
    }
    pub fn state(&self) -> u32 {
        self.state.snapshot()
    }
    pub fn is_empty(&self) -> bool {
        self.queue.is_empty()
    }
    pub fn activate(&self) -> WakeAction {
        self.state.activate()
    }

    /// Append and decide whether the backend must be woken.
    ///
    /// # Safety
    /// `Queue::append`'s ownership, pinning, lifetime and preemption requirements
    /// apply. No enqueue may race with or follow cancellation. The caller must
    /// carry out a returned `Wake` (with preemption disabled if required by the
    /// kernel backend) before leaving the producer's protected interval.
    pub unsafe fn enqueue(
        self: Pin<&Self>,
        node: NonNull<Chain>,
    ) -> Result<WakeAction, StateError> {
        if self.state.snapshot() & CANCELED != 0 {
            return Err(StateError::EnqueueAfterCancellation);
        }
        // SAFETY: the unsafe entry caller keeps the initialized queue pinned
        // and every pending node live; producers own detached nodes and consumers
        // are serialized, with atomic link publication governing reclamation.
        if unsafe { self.queue().append(node) } {
            self.state.on_empty_to_nonempty()
        } else {
            Ok(WakeAction::None)
        }
    }

    pub fn request_cancel(&self) -> Result<CancelAction, StateError> {
        self.state.request_cancel(self.kind)
    }

    /// Drain all available work, suppressing redundant wakeups and emitting
    /// one batch notification for each nonempty drain pass.
    ///
    /// # Safety
    /// Exactly one consumer may call this method; all node owners satisfy the
    /// intrusive queue contract. The caller owns the backend lifecycle and
    /// must honor its returned cancellation action before storage is freed.
    /// `DrainHooks` must obey the documented wait and non-unwinding contracts.
    /// Dedicated-thread criticality is managed by the backend around this call.
    pub unsafe fn drain(
        self: Pin<&Self>,
        hooks: &mut impl DrainHooks,
    ) -> Result<DrainResult, StateError> {
        loop {
            self.state.begin_drain()?;
            let mut did_work = false;
            // SAFETY: drain's contract serializes the sole consumer.
            while let Some(mut batch) = unsafe { self.queue().dequeue_batch() } {
                did_work = true;
                for node in &mut batch {
                    // SAFETY: pop saved the successor; node is consumer-owned.
                    unsafe { node.as_ref().poison() };
                    hooks.invoke(Event::Item(node));
                }
            }
            if did_work && self.batch_notifications {
                hooks.invoke(Event::BatchEnd);
            }
            if self.kind.dedicated_thread() {
                hooks.prepare_wait();
            }
            match self.state.finish_drain()? {
                DrainStep::Again => {
                    if self.kind.dedicated_thread() {
                        hooks.clear_wait();
                    }
                }
                DrainStep::Idle => return Ok(DrainResult::Idle),
                DrainStep::Canceled => return Ok(DrainResult::Canceled),
            }
        }
    }
}
