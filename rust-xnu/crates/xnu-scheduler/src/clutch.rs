//! The actual three-link transaction inside sched_clutch_thread_insert/remove.
//! Bucket hierarchy, urgency, thread/group counts, promotion decision, edge
//! routing, clocks and thread_clear_runq remain at their original C sites.
//! This uses the existing pairing heaps; it is not a replacement clutch policy.
use crate::run_queue::TAILQ;
use xnu_libkern::queue::{linkage, QueueEntry, QueueError};
use xnu_priority_queue::{Modifier, SchedulerEntry, SchedulerMax, StableEntry, StableMax};

/// Insert the three distinct embedded linkages in the exact source order.
///
/// # Safety
/// All pointers identify distinct, live, correctly aligned initialized heap
/// heads/entries and circular sentinel queue storage, with exclusive access
/// under the owning clutch pset lock. Entries are detached and remain pinned
/// until removed. Priorities must be 0..=127 and pointer tagging must match C.
/// Failure in the last linkage is fatal in the kernel, not a rollback API.
#[allow(clippy::too_many_arguments)]
pub unsafe fn insert(
    runq: *mut StableMax,
    run_entry: *mut StableEntry,
    priq: *mut SchedulerMax,
    pri_entry: *mut SchedulerEntry,
    timeshare: *mut QueueEntry,
    time_entry: *mut QueueEntry,
    timestamp: u64,
    sched_pri: u8,
    effective_pri: u8,
    options: u32,
) -> Result<(), QueueError> {
    // SAFETY: the unsafe caller holds the native clutch/pset lock and
    // keeps all heap and timeshare entries live, pinned and exclusively linked;
    // insert/remove contracts supply detached/member nodes respectively, and
    // typed queue adapters preserve the embedded link representation.
    unsafe {
        (*run_entry).stamp = timestamp;
        (*run_entry).set_priority(
            sched_pri,
            if options & TAILQ != 0 {
                Modifier::None
            } else {
                Modifier::Preempted
            },
        );
        (*runq).insert(run_entry);
        (*pri_entry).set_priority(effective_pri, Modifier::None);
        (*priq).insert(pri_entry);
        linkage::enqueue_tail(timeshare, time_entry)
    }
}

/// Unlink runq, timeshare then priority, before C releases runq ownership.
///
/// # Safety
/// Same ownership/pinning/configuration requirements as insert. All three
/// entries must currently belong to the corresponding queues. No concurrent
/// C unlocked peeks are allowed while Rust holds an exclusive heap reference.
pub unsafe fn remove(
    runq: *mut StableMax,
    run_entry: *mut StableEntry,
    priq: *mut SchedulerMax,
    pri_entry: *mut SchedulerEntry,
    time_entry: *mut QueueEntry,
) -> Result<(), QueueError> {
    // SAFETY: the unsafe caller holds the native clutch/pset lock and
    // keeps all heap and timeshare entries live, pinned and exclusively linked;
    // insert/remove contracts supply detached/member nodes respectively, and
    // typed queue adapters preserve the embedded link representation.
    unsafe {
        (*runq).remove(run_entry);
        linkage::remove(time_entry)?;
        (*priq).remove(pri_entry);
        Ok(())
    }
}
