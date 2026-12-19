//! Ordinary 96-level XNU run queue, not the real-time queue or clutch policy.
//!
//! Caller holds the owning runqueue/pset lock at splsched, plus the thread lock
//! when enqueuing/removing a specific thread. The selected-thread dequeue path
//! does not hold the thread lock. After clear_runq it must not inspect thread
//! scheduling fields: another CPU may now change them under the thread lock.
//! All foreign objects are accessed through raw pointers, with no aggregate
//! Rust reference surviving a callback. No Send/Sync promise is made.

use crate::accounting::RunQueueStats;
use core::{ffi::c_void, ptr};
use xnu_bitmap::bitmap;
use xnu_libkern::queue::{self, linkage, QueueEntry, QueueError};

pub const NRQS: usize = 96;
pub const NOPRI: i32 = -1;
pub const TAILQ: u32 = 1;
pub const HEADQ: u32 = 2;
pub type Thread = c_void;

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct CircleHead {
    pub head: *mut QueueEntry,
}
#[repr(C)]
pub struct RunQueue {
    pub highq: i32,
    pub bitmap: [u64; 2],
    pub count: i32,
    pub urgency: i32,
    pub queues: [CircleHead; NRQS],
    pub stats: RunQueueStats,
}
impl Default for RunQueue {
    fn default() -> Self {
        Self {
            highq: NOPRI,
            bitmap: [0; 2],
            count: 0,
            urgency: 0,
            queues: [CircleHead {
                head: ptr::null_mut(),
            }; NRQS],
            stats: RunQueueStats::default(),
        }
    }
}

/// Live-address structural failure; this is not arbitrary-pointer validation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    Priority,
    Empty,
    Count,
    Link {
        error: QueueError,
        entry: *mut QueueEntry,
    },
}

/// Original kernel operations deliberately retained behind the migration.
///
/// # Safety
/// Thread/link mappings must identify the same live, aligned, stationary
/// allocation. Hooks may not unwind, reenter this queue or free linked storage.
/// They must implement the original thread locking protocol. `clear_runq` may
/// make scheduling fields concurrently mutable; no thread fields may be read
/// after it unless an independent thread lock is held. `stats_change` may
/// access only the supplied stats and clock, not the rest of the queue.
pub unsafe trait Hooks {
    /// # Safety
    /// Thread is valid and its scheduling fields are locked.
    unsafe fn priority(thread: *mut Thread) -> i32;
    /// # Safety
    /// Thread is a valid stationary allocation; its linkage is locked.
    unsafe fn links(thread: *mut Thread) -> *mut QueueEntry;
    /// # Safety
    /// Link is the runq linkage of a live thread, not an unrelated queue node.
    unsafe fn thread(link: *mut QueueEntry) -> *mut Thread;
    /// # Safety
    /// Thread is live; implement the existing magic assertion.
    unsafe fn validate(thread: *mut Thread);
    /// # Safety
    /// Thread is live and the runqueue/pset lock is held.
    unsafe fn assert_runq_nonnull(thread: *mut Thread);
    /// # Safety
    /// Thread has been unlinked under its runqueue lock, and remains alive.
    unsafe fn clear_runq(thread: *mut Thread);
    fn urgent(priority: i32) -> bool;
    /// # Safety
    /// Stats are valid and locked. The callback must finish synchronously.
    unsafe fn stats_change(stats: *mut RunQueueStats, old_count: i32);
}

fn priority_index(pri: i32) -> Result<usize, Error> {
    if !(0..NRQS as i32).contains(&pri) {
        Err(Error::Priority)
    } else {
        Ok(pri as usize)
    }
}

/// Initialize the queue, deliberately leaving its statistics untouched.
///
/// # Safety
/// rq is valid writable storage. No live membership may be abandoned and all
/// concurrent readers/writers are excluded. Padding need not be initialized.
pub unsafe fn initialize(rq: *mut RunQueue) {
    // SAFETY: the caller grants live aligned stationary exclusive RunQueue
    // storage; initialization installs only pointers to its own embedded heads.
    unsafe {
        (*rq).highq = NOPRI;
        (*rq).bitmap = [0; 2];
        (*rq).urgency = 0;
        (*rq).count = 0;
        for index in 0..NRQS {
            (*rq).queues[index].head = ptr::null_mut();
        }
    }
}

unsafe fn circle_insert(
    head: *mut CircleHead,
    entry: *mut QueueEntry,
    tail: bool,
) -> Result<bool, Error> {
    // SAFETY: the unsafe caller grants live aligned stationary runqueue/
    // thread/link storage under the native queue lock. Hooks identify genuine
    // embedded links and preserve ownership; the algorithm validates priority
    // indices and checks optional/sentinel links before following them.
    unsafe {
        let first = (*head).head;
        if first.is_null() {
            queue::initialize(entry);
            (*head).head = entry;
            Ok(true)
        } else {
            // Existing queue work: this operation inserts immediately BEFORE
            // the supplied circular first node; no artificial sentinel needed.
            linkage::enqueue_tail(first, entry).map_err(|error| Error::Link {
                error,
                entry: (*first).prev,
            })?;
            if !tail {
                (*head).head = entry;
            }
            Ok(false)
        }
    }
}
unsafe fn circle_remove(head: *mut CircleHead, entry: *mut QueueEntry) -> Result<(), Error> {
    // SAFETY: the unsafe caller grants live aligned stationary runqueue/
    // thread/link storage under the native queue lock. Hooks identify genuine
    // embedded links and preserve ownership; the algorithm validates priority
    // indices and checks optional/sentinel links before following them.
    unsafe {
        let next = (*entry).next;
        if next == entry && (*head).head != entry {
            return Err(Error::Link {
                error: QueueError::HeadIsElement,
                entry,
            });
        }
        // Reuses reciprocal-link checks and private-kernel null cleanup.
        linkage::remove(entry).map_err(|error| Error::Link { error, entry })?;
        if next == entry {
            (*head).head = ptr::null_mut();
        } else if (*head).head == entry {
            (*head).head = next;
        }
        Ok(())
    }
}
unsafe fn stats<H: Hooks>(rq: *mut RunQueue) {
    // SAFETY: the unsafe caller grants live aligned stationary runqueue/
    // thread/link storage under the native queue lock. Hooks identify genuine
    // embedded links and preserve ownership; the algorithm validates priority
    // indices and checks optional/sentinel links before following them.
    unsafe {
        H::stats_change(&raw mut (*rq).stats, (*rq).count);
    }
}
unsafe fn became_empty(rq: *mut RunQueue, priority: usize) {
    // SAFETY: the unsafe caller grants live aligned stationary runqueue/
    // thread/link storage under the native queue lock. Hooks identify genuine
    // embedded links and preserve ownership; the algorithm validates priority
    // indices and checks optional/sentinel links before following them.
    unsafe {
        if (*rq).queues[priority].head.is_null() {
            // Valid priority means these checked bitmap calls cannot fail.
            let _ = bitmap::bitmap_clear(&mut (*rq).bitmap, priority);
            (*rq).highq = bitmap::bitmap_first(&(*rq).bitmap, NRQS)
                .unwrap_or(None)
                .map_or(NOPRI, |p| p as i32);
        }
    }
}

/// Insert a detached thread; return whether the highest priority increased.
///
/// # Safety
/// Entire queue and the thread are locked per module contract. Thread has no
/// live membership through this union linkage; nodes are pinned until removal.
pub unsafe fn enqueue<H: Hooks>(
    rq: *mut RunQueue,
    thread: *mut Thread,
    options: u32,
) -> Result<bool, Error> {
    // SAFETY: the unsafe caller grants live aligned stationary runqueue/
    // thread/link storage under the native queue lock. Hooks identify genuine
    // embedded links and preserve ownership; the algorithm validates priority
    // indices and checks optional/sentinel links before following them.
    unsafe {
        let pri = H::priority(thread);
        let index = priority_index(pri)?;
        H::validate(thread);
        if (*rq).count < 0 || (*rq).count == i32::MAX {
            return Err(Error::Count);
        }
        let link = H::links(thread);
        let empty = circle_insert(&raw mut (*rq).queues[index], link, options & TAILQ != 0)?;
        let mut result = false;
        if empty {
            let _ = bitmap::bitmap_set(&mut (*rq).bitmap, index);
            if pri > (*rq).highq {
                (*rq).highq = pri;
                result = true;
            }
        }
        if H::urgent(pri) {
            (*rq).urgency += 1;
        }
        stats::<H>(rq);
        (*rq).count += 1;
        Ok(result)
    }
}

/// Remove head/tail of highest priority. NONE means tail, not head.
///
/// # Safety
/// rq is a nonempty valid queue locked at splsched. Thread lock is NOT required
/// and therefore no thread scheduling fields are read after clear_runq.
pub unsafe fn dequeue<H: Hooks>(rq: *mut RunQueue, options: u32) -> Result<*mut Thread, Error> {
    // SAFETY: the unsafe caller grants live aligned stationary runqueue/
    // thread/link storage under the native queue lock. Hooks identify genuine
    // embedded links and preserve ownership; the algorithm validates priority
    // indices and checks optional/sentinel links before following them.
    unsafe {
        if (*rq).count <= 0 {
            return Err(Error::Empty);
        }
        let pri = (*rq).highq;
        let index = priority_index(pri)?;
        let head = &raw mut (*rq).queues[index];
        let mut entry = (*head).head;
        if entry.is_null() {
            return Err(Error::Empty);
        }
        if options & HEADQ == 0 {
            entry = (*entry).prev;
        }
        if entry.is_null() {
            return Err(Error::Link {
                error: QueueError::NullLink,
                entry,
            });
        }
        circle_remove(head, entry)?;
        let thread = H::thread(entry);
        H::validate(thread);
        H::clear_runq(thread);
        stats::<H>(rq);
        (*rq).count -= 1;
        // Crucial: do not use thread->sched_pri now. The pset lock protects
        // rq->highq, while clear_runq has released scheduling-field ownership.
        if H::urgent(pri) {
            (*rq).urgency -= 1;
            if (*rq).urgency < 0 {
                return Err(Error::Count);
            }
        }
        became_empty(rq, index);
        Ok(thread)
    }
}

/// Remove a known member; clears runq only AFTER all scheduling-field use.
///
/// # Safety
/// Thread belongs to this queue at its current priority. Caller holds both
/// its thread lock and the appropriate runqueue lock per existing XNU protocol.
pub unsafe fn remove<H: Hooks>(rq: *mut RunQueue, thread: *mut Thread) -> Result<(), Error> {
    // SAFETY: the unsafe caller grants live aligned stationary runqueue/
    // thread/link storage under the native queue lock. Hooks identify genuine
    // embedded links and preserve ownership; the algorithm validates priority
    // indices and checks optional/sentinel links before following them.
    unsafe {
        let pri = H::priority(thread);
        let index = priority_index(pri)?;
        H::assert_runq_nonnull(thread);
        H::validate(thread);
        if (*rq).count <= 0 {
            return Err(Error::Empty);
        }
        circle_remove(&raw mut (*rq).queues[index], H::links(thread))?;
        stats::<H>(rq);
        (*rq).count -= 1;
        if H::urgent(pri) {
            (*rq).urgency -= 1;
            if (*rq).urgency < 0 {
                return Err(Error::Count);
            }
        }
        became_empty(rq, index);
        H::clear_runq(thread);
        Ok(())
    }
}

/// Non-owning peek; always head of highest priority, or null when empty.
///
/// # Safety
/// Queue and all threads remain live and locked. Returned pointer grants no
/// lifetime beyond the caller's existing ownership and lock protocol.
pub unsafe fn peek<H: Hooks>(rq: *const RunQueue) -> Result<*mut Thread, Error> {
    // SAFETY: the unsafe caller grants live aligned stationary runqueue/
    // thread/link storage under the native queue lock. Hooks identify genuine
    // embedded links and preserve ownership; the algorithm validates priority
    // indices and checks optional/sentinel links before following them.
    unsafe {
        if (*rq).count <= 0 {
            return Ok(ptr::null_mut());
        }
        let index = priority_index((*rq).highq)?;
        let entry = (*rq).queues[index].head;
        if entry.is_null() {
            return Err(Error::Empty);
        }
        let thread = H::thread(entry);
        H::validate(thread);
        Ok(thread)
    }
}
