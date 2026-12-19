//! Foreign entry points used only by CONFIG_RUST_SCHEDULER source gates.
//! All arguments and exclusive-access requirements are the original kernel
//! contracts; callers must exclude unsynchronized foreign access. C owns the
//! thread layout, validation, runq publication protocol, statistics clock and
//! corruption trap. No callback may unwind or reenter a queue.
use crate::{
    accounting::{RunQueueStats, Timer},
    clutch,
    run_queue::{self, Error, Hooks, RunQueue, Thread},
};
use xnu_libkern::queue::QueueEntry;
use xnu_priority_queue::{SchedulerEntry, SchedulerMax, StableEntry, StableMax};

// Matched by target C static assertions at the actual source gates. These
// intentionally fail compile instead of silently accepting a new ABI layout.
const _: () = {
    use core::mem::{align_of, offset_of, size_of};
    assert!(size_of::<RunQueue>() == 816 && align_of::<RunQueue>() == 8);
    assert!(offset_of!(RunQueue, bitmap) == 8);
    assert!(offset_of!(RunQueue, count) == 24 && offset_of!(RunQueue, urgency) == 28);
    assert!(offset_of!(RunQueue, queues) == 32 && offset_of!(RunQueue, stats) == 800);
    assert!(size_of::<Timer>() == 16 && offset_of!(Timer, all_bits) == 8);
    assert!(size_of::<RunQueueStats>() == 16 && align_of::<RunQueueStats>() == 8);
    assert!(size_of::<QueueEntry>() == 16 && offset_of!(QueueEntry, prev) == 8);
    assert!(size_of::<StableMax>() == 8 && size_of::<SchedulerMax>() == 8);
    assert!(size_of::<StableEntry>() == 32 && size_of::<SchedulerEntry>() == 24);
};

extern "C" {
    fn xnu_sched_thread_priority(thread: *mut Thread) -> i32;
    fn xnu_sched_thread_links(thread: *mut Thread) -> *mut QueueEntry;
    fn xnu_sched_thread_from_links(entry: *mut QueueEntry) -> *mut Thread;
    fn xnu_sched_thread_validate(thread: *mut Thread);
    fn thread_assert_runq_nonnull(thread: *mut Thread);
    fn thread_clear_runq(thread: *mut Thread);
    fn xnu_sched_priority_urgent(priority: i32) -> i32;
    fn xnu_sched_stats_change(stats: *mut RunQueueStats, old_count: i32);
    fn xnu_sched_fail(code: u32, entry: *mut QueueEntry) -> !;
}
struct Kernel;
// SAFETY: the C adapters implement the Hooks contract using original XNU APIs.
unsafe impl Hooks for Kernel {
    unsafe fn priority(t: *mut Thread) -> i32 {
        // SAFETY: the unsafe native caller supplies live stationary runqueue/
        // thread/link storage with the original pset/runqueue lock held; native
        // Hooks preserve layout, ownership and non-reentry, and these temporary
        // accesses do not outlive the boundary call.
        unsafe { xnu_sched_thread_priority(t) }
    }
    unsafe fn links(t: *mut Thread) -> *mut QueueEntry {
        // SAFETY: the unsafe native caller supplies live stationary runqueue/
        // thread/link storage with the original pset/runqueue lock held; native
        // Hooks preserve layout, ownership and non-reentry, and these temporary
        // accesses do not outlive the boundary call.
        unsafe { xnu_sched_thread_links(t) }
    }
    unsafe fn thread(e: *mut QueueEntry) -> *mut Thread {
        // SAFETY: the unsafe native caller supplies live stationary runqueue/
        // thread/link storage with the original pset/runqueue lock held; native
        // Hooks preserve layout, ownership and non-reentry, and these temporary
        // accesses do not outlive the boundary call.
        unsafe { xnu_sched_thread_from_links(e) }
    }
    unsafe fn validate(t: *mut Thread) {
        // SAFETY: the unsafe native caller supplies live stationary runqueue/
        // thread/link storage with the original pset/runqueue lock held; native
        // Hooks preserve layout, ownership and non-reentry, and these temporary
        // accesses do not outlive the boundary call.
        unsafe {
            xnu_sched_thread_validate(t);
        }
    }
    unsafe fn assert_runq_nonnull(t: *mut Thread) {
        // SAFETY: the unsafe native caller supplies live stationary runqueue/
        // thread/link storage with the original pset/runqueue lock held; native
        // Hooks preserve layout, ownership and non-reentry, and these temporary
        // accesses do not outlive the boundary call.
        unsafe {
            thread_assert_runq_nonnull(t);
        }
    }
    unsafe fn clear_runq(t: *mut Thread) {
        // SAFETY: the unsafe native caller supplies live stationary runqueue/
        // thread/link storage with the original pset/runqueue lock held; native
        // Hooks preserve layout, ownership and non-reentry, and these temporary
        // accesses do not outlive the boundary call.
        unsafe {
            thread_clear_runq(t);
        }
    }
    fn urgent(p: i32) -> bool {
        // SAFETY: the native urgency callback takes only a scalar priority and
        // has the declared C ABI; no foreign memory is borrowed by this query.
        unsafe { xnu_sched_priority_urgent(p) != 0 }
    }
    unsafe fn stats_change(s: *mut RunQueueStats, n: i32) {
        // SAFETY: the unsafe native caller supplies live stationary runqueue/
        // thread/link storage with the original pset/runqueue lock held; native
        // Hooks preserve layout, ownership and non-reentry, and these temporary
        // accesses do not outlive the boundary call.
        unsafe {
            xnu_sched_stats_change(s, n);
        }
    }
}
fn fatal<T>(result: Result<T, Error>) -> T {
    match result {
        Ok(value) => value,
        Err(error) => {
            let (code, entry) = match error {
                Error::Link { entry, .. } => (1, entry),
                Error::Priority => (2, core::ptr::null_mut()),
                Error::Empty => (3, core::ptr::null_mut()),
                Error::Count => (4, core::ptr::null_mut()),
            };
            // SAFETY: the error code is a defined native failure kind and entry is
            // a diagnostic raw pointer; the nonreturning C trap accepts null for
            // non-link failures and does not unwind into Rust.
            unsafe { xnu_sched_fail(code, entry) }
        }
    }
}

/// # Safety
/// Same contract as run_queue::initialize; C layout must match rust_sched.h.
#[no_mangle]
pub unsafe extern "C" fn xnu_sched_runq_init(rq: *mut RunQueue) {
    // SAFETY: the unsafe native caller supplies live stationary runqueue/
    // thread/link storage with the original pset/runqueue lock held; native
    // Hooks preserve layout, ownership and non-reentry, and these temporary
    // accesses do not outlive the boundary call.
    unsafe {
        run_queue::initialize(rq);
    }
}
/// # Safety
/// Same contract as `run_queue::enqueue::<Kernel>` and the original C caller.
#[no_mangle]
pub unsafe extern "C" fn xnu_sched_runq_enqueue(
    rq: *mut RunQueue,
    thread: *mut Thread,
    options: u32,
) -> i32 {
    // SAFETY: the unsafe native caller supplies live stationary runqueue/
    // thread/link storage with the original pset/runqueue lock held; native
    // Hooks preserve layout, ownership and non-reentry, and these temporary
    // accesses do not outlive the boundary call.
    unsafe { i32::from(fatal(run_queue::enqueue::<Kernel>(rq, thread, options))) }
}
/// # Safety
/// Same contract as `run_queue::dequeue::<Kernel>` and the original C caller.
#[no_mangle]
pub unsafe extern "C" fn xnu_sched_runq_dequeue(rq: *mut RunQueue, options: u32) -> *mut Thread {
    // SAFETY: the unsafe native caller supplies live stationary runqueue/
    // thread/link storage with the original pset/runqueue lock held; native
    // Hooks preserve layout, ownership and non-reentry, and these temporary
    // accesses do not outlive the boundary call.
    unsafe { fatal(run_queue::dequeue::<Kernel>(rq, options)) }
}
/// # Safety
/// Same contract as `run_queue::remove::<Kernel>` and the original C caller.
#[no_mangle]
pub unsafe extern "C" fn xnu_sched_runq_remove(rq: *mut RunQueue, thread: *mut Thread) {
    // SAFETY: the unsafe native caller supplies live stationary runqueue/
    // thread/link storage with the original pset/runqueue lock held; native
    // Hooks preserve layout, ownership and non-reentry, and these temporary
    // accesses do not outlive the boundary call.
    unsafe {
        fatal(run_queue::remove::<Kernel>(rq, thread));
    }
}
/// # Safety
/// Same contract as `run_queue::peek::<Kernel>` and the original C caller.
#[no_mangle]
pub unsafe extern "C" fn xnu_sched_runq_peek(rq: *const RunQueue) -> *mut Thread {
    // SAFETY: the unsafe native caller supplies live stationary runqueue/
    // thread/link storage with the original pset/runqueue lock held; native
    // Hooks preserve layout, ownership and non-reentry, and these temporary
    // accesses do not outlive the boundary call.
    unsafe { fatal(run_queue::peek::<Kernel>(rq)) }
}
/// # Safety
/// timer is live, aligned, exclusively writable original LP64 storage, not
/// yet published to any reader. Initialization is not a concurrent operation.
#[no_mangle]
pub unsafe extern "C" fn xnu_sched_timer_init(timer: *mut Timer) {
    // SAFETY: the native caller supplies live aligned initialized Timer
    // storage (exclusive unpublished storage for init). Published fields have
    // one serialized writer and compatible same-width atomic readers; the
    // temporary atomic view is bounded to this FFI call.
    unsafe {
        timer.write(Timer::new());
    }
}

// A runnable timer has one serialized scheduler writer but concurrent
// timer_grab/resource-copy readers. Atomic field views, NOT &mut Timer, retain
// that contract. timer.h selects matching C relaxed accesses under the gate.
unsafe fn timer_timestamp<'a>(timer: *mut Timer) -> &'a core::sync::atomic::AtomicU64 {
    // This helper's lifetime is kept private and used only during each FFI
    // call; the caller must keep the original allocation alive for that call.
    // SAFETY: the native caller supplies live aligned initialized Timer
    // storage (exclusive unpublished storage for init). Published fields have
    // one serialized writer and compatible same-width atomic readers; the
    // temporary atomic view is bounded to this FFI call.
    unsafe { core::sync::atomic::AtomicU64::from_ptr(&raw mut (*timer).tstamp) }
}
unsafe fn timer_accumulator<'a>(timer: *mut Timer) -> &'a core::sync::atomic::AtomicU64 {
    // SAFETY: the native caller supplies live aligned initialized Timer
    // storage (exclusive unpublished storage for init). Published fields have
    // one serialized writer and compatible same-width atomic readers; the
    // temporary atomic view is bounded to this FFI call.
    unsafe { core::sync::atomic::AtomicU64::from_ptr(&raw mut (*timer).all_bits) }
}
/// # Safety
/// timer is aligned initialized LP64 storage with exactly one serialized
/// scheduler writer. All concurrent readers use the gate's atomic protocol.
#[no_mangle]
pub unsafe extern "C" fn xnu_sched_timer_start(timer: *mut Timer, timestamp: u64) {
    // SAFETY: the native caller supplies live aligned initialized Timer
    // storage (exclusive unpublished storage for init). Published fields have
    // one serialized writer and compatible same-width atomic readers; the
    // temporary atomic view is bounded to this FFI call.
    unsafe {
        timer_timestamp(timer).store(timestamp, core::sync::atomic::Ordering::Relaxed);
    }
}
/// # Safety
/// Same single-writer / atomic-reader contract as xnu_sched_timer_start.
#[no_mangle]
pub unsafe extern "C" fn xnu_sched_timer_stop(timer: *mut Timer, timestamp: u64) {
    use core::sync::atomic::Ordering::Relaxed;
    // SAFETY: the native caller supplies live aligned initialized Timer
    // storage (exclusive unpublished storage for init). Published fields have
    // one serialized writer and compatible same-width atomic readers; the
    // temporary atomic view is bounded to this FFI call.
    unsafe {
        let last = timer_timestamp(timer).load(Relaxed);
        let accumulator = timer_accumulator(timer);
        let old = accumulator.load(Relaxed);
        accumulator.store(old.wrapping_add(timestamp.wrapping_sub(last)), Relaxed);
    }
}
/// # Safety
/// Same single-writer / atomic-reader contract as xnu_sched_timer_start.
#[no_mangle]
pub unsafe extern "C" fn xnu_sched_timer_update(timer: *mut Timer, timestamp: u64) {
    // SAFETY: the native caller supplies live aligned initialized Timer
    // storage (exclusive unpublished storage for init). Published fields have
    // one serialized writer and compatible same-width atomic readers; the
    // temporary atomic view is bounded to this FFI call.
    unsafe {
        xnu_sched_timer_stop(timer, timestamp);
        xnu_sched_timer_start(timer, timestamp);
    }
}
/// # Safety
/// stats are live aligned initialized storage under the runqueue/pset lock.
#[no_mangle]
pub unsafe extern "C" fn xnu_sched_stats_update(
    stats: *mut RunQueueStats,
    timestamp: u64,
    old_count: i32,
) {
    // SAFETY: the native caller holds the runqueue/pset lock and guarantees
    // live aligned initialized stats, making this mutation exclusive.
    unsafe {
        (*stats).change(timestamp, old_count);
    }
}

/// Distinct symbol names make a C/Rust CONFIG_KERNEL_TAGGING mismatch fail link.
/// # Safety
/// Same contract as clutch::insert, with priorities restricted to 0..=127.
#[cfg_attr(
    feature = "kernel-tagging",
    export_name = "xnu_sched_clutch_insert_tagged"
)]
#[cfg_attr(
    not(feature = "kernel-tagging"),
    export_name = "xnu_sched_clutch_insert_untagged"
)]
#[allow(clippy::too_many_arguments)]
pub unsafe extern "C" fn clutch_insert(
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
) {
    // SAFETY: the unsafe native caller supplies live stationary runqueue/
    // thread/link storage with the original pset/runqueue lock held; native
    // Hooks preserve layout, ownership and non-reentry, and these temporary
    // accesses do not outlive the boundary call.
    unsafe {
        fatal(
            clutch::insert(
                runq,
                run_entry,
                priq,
                pri_entry,
                timeshare,
                time_entry,
                timestamp,
                sched_pri,
                effective_pri,
                options,
            )
            .map_err(|error| Error::Link {
                error,
                entry: timeshare,
            }),
        );
    }
}
/// # Safety
/// Same contract as clutch::remove.
#[cfg_attr(
    feature = "kernel-tagging",
    export_name = "xnu_sched_clutch_remove_tagged"
)]
#[cfg_attr(
    not(feature = "kernel-tagging"),
    export_name = "xnu_sched_clutch_remove_untagged"
)]
pub unsafe extern "C" fn clutch_remove(
    runq: *mut StableMax,
    run_entry: *mut StableEntry,
    priq: *mut SchedulerMax,
    pri_entry: *mut SchedulerEntry,
    time_entry: *mut QueueEntry,
) {
    // SAFETY: the unsafe native caller supplies live stationary runqueue/
    // thread/link storage with the original pset/runqueue lock held; native
    // Hooks preserve layout, ownership and non-reentry, and these temporary
    // accesses do not outlive the boundary call.
    unsafe {
        fatal(
            clutch::remove(runq, run_entry, priq, pri_entry, time_entry).map_err(|error| {
                Error::Link {
                    error,
                    entry: time_entry,
                }
            }),
        );
    }
}
