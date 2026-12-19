//! Original thread wait/wake and handoff transactions through opaque C objects.
//!
//! No thread layout, native lock, waitq, scheduler-policy or CPU context is
//! reimplemented here. C callbacks operate on raw foreign handles and retain
//! their original side effects. In particular clear_wait_internal may release
//! and reacquire the thread lock; this module creates no foreign references.
//! All exports require the original caller's lifetime, splsched and lock
//! contract. Configuration-sensitive primitives remain in the native adapter.
use crate::run_queue::Thread;
use core::ffi::c_void;
use core::ptr::null_mut;
#[path = "wait_constants.rs"]
mod constants;
use constants::*;

extern "C" {
    fn xnu_sched_wait_current_thread() -> *mut Thread;
    fn xnu_sched_wait_current_processor() -> *mut c_void;
    fn xnu_sched_wait_read(thread: *mut Thread, field: u32) -> u64;
    fn xnu_sched_wait_write(thread: *mut Thread, field: u32, value: u64);
    fn xnu_sched_wait_op(thread: *mut Thread, context: *mut c_void, op: u32, value: u64) -> u64;
}
// A copyable raw handle, NOT an exclusive or shared borrow of foreign memory.
#[derive(Clone, Copy)]
struct T(*mut Thread);
impl T {
    unsafe fn read(self, f: u32) -> u64 {
        // SAFETY: the unsafe boundary caller supplies live thread/context
        // handles, splsched and the documented thread-lock state. Native callbacks
        // retain layout and lock authority (including lock-drop operations); only
        // opaque handles are retained across them, and no callback may unwind.
        unsafe { xnu_sched_wait_read(self.0, f) }
    }
    unsafe fn write(self, f: u32, v: u64) {
        // SAFETY: the unsafe boundary caller supplies live thread/context
        // handles, splsched and the documented thread-lock state. Native callbacks
        // retain layout and lock authority (including lock-drop operations); only
        // opaque handles are retained across them, and no callback may unwind.
        unsafe { xnu_sched_wait_write(self.0, f, v) }
    }
    unsafe fn op(self, op: u32, v: u64) -> u64 {
        // SAFETY: the unsafe boundary caller supplies live thread/context
        // handles, splsched and the documented thread-lock state. Native callbacks
        // retain layout and lock authority (including lock-drop operations); only
        // opaque handles are retained across them, and no callback may unwind.
        unsafe { xnu_sched_wait_op(self.0, null_mut(), op, v) }
    }
    unsafe fn context(self, op: u32, context: *mut c_void) -> u64 {
        // SAFETY: the unsafe boundary caller supplies live thread/context
        // handles, splsched and the documented thread-lock state. Native callbacks
        // retain layout and lock authority (including lock-drop operations); only
        // opaque handles are retained across them, and no callback may unwind.
        unsafe { xnu_sched_wait_op(self.0, context, op, 0) }
    }
    unsafe fn increment(self, f: u32) {
        // C's native field assignment narrows the result to uint16/uint32.
        // SAFETY: the unsafe boundary caller supplies live thread/context
        // handles, splsched and the documented thread-lock state. Native callbacks
        // retain layout and lock authority (including lock-drop operations); only
        // opaque handles are retained across them, and no callback may unwind.
        unsafe { self.write(f, self.read(f).wrapping_add(1)) }
    }
    unsafe fn decrement(self, f: u32) {
        // SAFETY: the unsafe boundary caller supplies live thread/context
        // handles, splsched and the documented thread-lock state. Native callbacks
        // retain layout and lock authority (including lock-drop operations); only
        // opaque handles are retained across them, and no callback may unwind.
        unsafe { self.write(f, self.read(f).wrapping_sub(1)) }
    }
}

/// # Safety
/// Live thread and interrupt-disabled timer callback; the callback acquires the
/// original thread lock and preserves clear_wait_internal's lock-drop protocol.
#[no_mangle]
pub unsafe extern "C" fn xnu_sched_wait_timer_expire(thread: *mut Thread) {
    // SAFETY: the unsafe boundary caller supplies live thread/context
    // handles, splsched and the documented thread-lock state. Native callbacks
    // retain layout and lock authority (including lock-drop operations); only
    // opaque handles are retained across them, and no callback may unwind.
    unsafe {
        let t = T(thread);
        t.op(O_TIMER_ASSERT, 0);
        t.op(O_LOCK, 0);
        if t.read(F_TIMER_ARMED) != 0 {
            t.write(F_TIMER_ARMED, 0);
            t.op(O_CLEAR_TIMED_OUT, 0);
        }
        t.decrement(F_TIMER_ACTIVE);
        t.op(O_UNLOCK, 0);
    }
}

/// # Safety
/// Same live-thread, thread-lock and splsched contract as thread_unblock. The
/// current thread and native scheduler/ledger callbacks must remain valid.
#[no_mangle]
pub unsafe extern "C" fn xnu_sched_wait_unblock(thread: *mut Thread, wresult: i32) -> i32 {
    // SAFETY: the unsafe boundary caller supplies live thread/context
    // handles, splsched and the documented thread-lock state. Native callbacks
    // retain layout and lock authority (including lock-drop operations); only
    // opaque handles are retained across them, and no callback may unwind.
    unsafe {
        let t = T(thread);
        let current = T(xnu_sched_wait_current_thread());
        t.write(F_WAIT_RESULT, wresult as u32 as u64);
        if t.read(F_TIMER_ARMED) != 0 {
            if t.op(O_CANCEL_TIMER, 0) != 0 {
                t.decrement(F_TIMER_ACTIVE);
            }
            t.write(F_TIMER_ARMED, 0);
        }
        let power = t.op(O_POWER_STATE, 0);
        let interrupt_value = power as u32;
        let interrupt = interrupt_value != 0;
        let idle = power >> 32 != 0;
        let old = t.read(F_STATE);
        t.write(
            F_STATE,
            (old | TH_RUN) & !(TH_WAIT | TH_UNINT | TH_WAIT_REPORT | TH_WAKING),
        );
        let ready = old & TH_RUN == 0;
        if ready {
            let now = t.op(O_APPROX_TIME, 0);
            t.op(O_CHECK_TIME, now);
            // Preserve the right-to-left chained assignment in the source.
            t.write(F_BASEPRI_TIME, now);
            t.write(F_RUNNABLE_TIME, now);
            t.op(O_START_TIMER, now);
            if old & TH_WAIT_REPORT != 0 {
                t.op(O_SCHED_UNBLOCK, 0);
            }
            t.op(O_RUN_COUNT_INCR, 0);
            if !interrupt && t.context(O_SHOULD_PROPAGATE, current.0.cast()) != 0 {
                t.context(O_PROPAGATE, current.0.cast());
            }
        } else {
            t.op(O_NOT_IDLE_ASSERT, 0);
            t.op(O_RUN_COUNT_READ, 0);
        }
        if t.read(F_MODE) == TH_MODE_REALTIME {
            let now = t.op(O_ABS_TIME, 0);
            t.write(F_DEADLINE, t.read(F_CONSTRAINT).wrapping_add(now));
            t.op(O_RT_TRACE, 0);
        }
        t.write(F_QUANTUM, 0);
        t.write(F_COMPUTATION, 0);
        t.write(F_REASON, AST_NONE);
        t.write(F_BLOCK_HINT, KTHREADWAITNONE);

        if interrupt && t.op(O_TAG, 0) & THREAD_TAG_CALLOUT == 0 {
            t.op(O_IWAKE_TRACE, 0);
            let ttd = t.op(O_TIMER_TTD, 0);
            if ttd != 0 {
                if ttd <= t.op(O_BIN1, 0) {
                    t.increment(F_TIMER_BIN1);
                } else if ttd <= t.op(O_BIN2, 0) {
                    t.increment(F_TIMER_BIN2);
                }
            }
            t.op(O_LEDGER_INTERRUPT, 0);
            if idle {
                t.op(O_LEDGER_IDLE, 0);
            }
        } else if current.op(O_TAG, 0) & THREAD_TAG_CALLOUT != 0
            && current.read(F_FROM_INTERRUPT) != 0
        {
            t.op(O_LEDGER_INTERRUPT, 0);
            t.increment(F_CALLOUT_INTERRUPT);
            if current.read(F_FROM_IDLE) != 0 {
                t.op(O_LEDGER_IDLE, 0);
                t.increment(F_CALLOUT_IDLE);
            }
            current.write(F_WOKE_THREAD, 1);
        }
        if t.op(O_TAG, 0) & THREAD_TAG_CALLOUT != 0 {
            t.write(F_FROM_INTERRUPT, u64::from(interrupt));
            t.write(F_FROM_IDLE, u64::from(idle));
            t.write(F_WOKE_THREAD, 0);
        }
        if ready {
            t.op(O_KPERF, u64::from(interrupt_value));
        }
        t.op(O_RUN_TRACE, 0);
        t.op(O_WAKE_TRACE, 0);
        i32::from(ready)
    }
}

/// # Safety
/// Same thread-lock/current-thread stability contract as thread_allowed_for_handoff.
#[no_mangle]
pub unsafe extern "C" fn xnu_sched_wait_allowed_handoff(thread: *mut Thread) -> i32 {
    // SAFETY: the unsafe boundary caller supplies live thread/context
    // handles, splsched and the documented thread-lock state. Native callbacks
    // retain layout and lock authority (including lock-drop operations); only
    // opaque handles are retained across them, and no callback may unwind.
    unsafe {
        let self_thread = T(xnu_sched_wait_current_thread());
        let t = T(thread);
        i32::from(
            t.op(O_ALLOW_HANDOFF, 0) != 0
                && t.read(F_MODE) == TH_MODE_REALTIME
                && self_thread.read(F_MODE) == TH_MODE_REALTIME,
        )
    }
}

/// # Safety
/// Original thread_go contract: thread locked at splsched, waitq already
/// removed, safe point cleared, TH_WAIT/TH_WAKING valid; IPC locks may be held.
#[no_mangle]
pub unsafe extern "C" fn xnu_sched_wait_go(thread: *mut Thread, result: i32, try_handoff: i32) {
    // SAFETY: the unsafe boundary caller supplies live thread/context
    // handles, splsched and the documented thread-lock state. Native callbacks
    // retain layout and lock authority (including lock-drop operations); only
    // opaque handles are retained across them, and no callback may unwind.
    unsafe {
        let self_thread = xnu_sched_wait_current_thread();
        let t = T(thread);
        t.op(O_GO_ASSERT, 0);
        if xnu_sched_wait_unblock(thread, result) != 0 {
            t.op(O_BACKTRACE, 0);
            if try_handoff != 0 && xnu_sched_wait_allowed_handoff(thread) != 0 {
                t.op(O_REFERENCE, 0);
                t.context(O_PUBLISH_HANDOFF, self_thread.cast());
            } else {
                t.op(O_SETRUN, 0);
            }
        }
    }
}

/// # Safety
/// Same thread-lock and splsched contract as thread_mark_wait_locked. Original
/// assertion and fatal idle-thread checks are executed in the native adapter.
#[no_mangle]
pub unsafe extern "C" fn xnu_sched_wait_mark(thread: *mut Thread, original: i32) -> i32 {
    // SAFETY: the unsafe boundary caller supplies live thread/context
    // handles, splsched and the documented thread-lock state. Native callbacks
    // retain layout and lock authority (including lock-drop operations); only
    // opaque handles are retained across them, and no callback may unwind.
    unsafe {
        let t = T(thread);
        t.op(O_WAIT_ASSERT, 0);
        let interruptible =
            (original as u32 as u64 & TH_OPT_INTMASK).min(t.read(F_OPTIONS) & TH_OPT_INTMASK);
        let safe = interruptible == THREAD_ABORTSAFE;
        if interruptible == THREAD_UNINT
            || t.read(F_FLAGS) & TH_SFLAG_ABORT == 0
            || (!safe && t.read(F_FLAGS) & TH_SFLAG_ABORTSAFELY != 0)
        {
            if t.read(F_STATE) & TH_TERMINATE == 0 {
                t.op(O_SLEEP_TRACE, 0);
            }
            let mut bits = TH_WAIT;
            if interruptible == 0 {
                bits |= TH_UNINT;
            }
            if t.op(O_HAS_SCHED_CALL, 0) != 0 {
                let mask = if t.op(O_IS_KERNEL, 0) != 0 {
                    THREAD_WAIT_NOREPORT_KERNEL
                } else {
                    THREAD_WAIT_NOREPORT_USER
                };
                if original as u32 as u64 & mask == 0 {
                    bits |= TH_WAIT_REPORT;
                }
            }
            t.write(F_STATE, t.read(F_STATE) | bits);
            t.write(F_SAFE_POINT, u64::from(safe));
            t.op(O_HINT_ASSERT, 0);
            t.write(F_BLOCK_HINT, t.read(F_PENDING_HINT));
            t.write(F_PENDING_HINT, KTHREADWAITNONE);
            t.write(F_WAIT_RESULT, THREAD_WAITING);
            THREAD_WAITING as i32
        } else {
            if t.read(F_FLAGS) & TH_SFLAG_ABORTSAFELY != 0 {
                t.write(F_FLAGS, t.read(F_FLAGS) & !TH_SFLAG_ABORTED_MASK);
            }
            t.write(F_PENDING_HINT, KTHREADWAITNONE);
            t.write(F_WAIT_RESULT, THREAD_INTERRUPTED);
            THREAD_INTERRUPTED as i32
        }
    }
}

/// # Safety
/// Called under the current thread's original interrupt-mask ownership rules.
#[no_mangle]
pub unsafe extern "C" fn xnu_sched_wait_interrupt_level(level: i32) -> i32 {
    // SAFETY: the unsafe boundary caller supplies live thread/context
    // handles, splsched and the documented thread-lock state. Native callbacks
    // retain layout and lock authority (including lock-drop operations); only
    // opaque handles are retained across them, and no callback may unwind.
    unsafe {
        let t = T(xnu_sched_wait_current_thread());
        let options = t.read(F_OPTIONS);
        t.write(
            F_OPTIONS,
            (options & !TH_OPT_INTMASK) | (level as u32 as u64 & TH_OPT_INTMASK),
        );
        (options & TH_OPT_INTMASK) as i32
    }
}

unsafe fn eligible(t: T, p: *mut c_void, non_rt: bool) -> bool {
    // SAFETY: the unsafe boundary caller supplies live thread/context
    // handles, splsched and the documented thread-lock state. Native callbacks
    // retain layout and lock authority (including lock-drop operations); only
    // opaque handles are retained across them, and no callback may unwind.
    unsafe {
        t.context(O_BOUND_OK, p) != 0
            && t.op(O_SMT_OK, 0) != 0
            && (!non_rt || (t.context(O_PROCESSOR_NON_RT, p) != 0 && t.op(O_THREAD_NON_RT, 0) != 0))
            && t.context(O_CLUSTER_OK, p) != 0
    }
}

/// # Safety
/// Live thread at splsched. Locks the thread, invokes native runqueue-removal
/// policy and unlocks, preserving the latter's pset/publication semantics.
#[no_mangle]
pub unsafe extern "C" fn xnu_sched_wait_remove_handoff(thread: *mut Thread) -> *mut Thread {
    // SAFETY: the unsafe boundary caller supplies live thread/context
    // handles, splsched and the documented thread-lock state. Native callbacks
    // retain layout and lock authority (including lock-drop operations); only
    // opaque handles are retained across them, and no callback may unwind.
    unsafe {
        let t = T(thread);
        t.op(O_LOCK, 0);
        let p = xnu_sched_wait_current_processor();
        let result = if eligible(t, p, true) && t.op(O_REMOVE_RUNQ, 0) != 0 {
            thread
        } else {
            null_mut()
        };
        t.op(O_UNLOCK, 0);
        result
    }
}

/// # Safety
/// Original thread_prepare_for_handoff live-thread and splsched contract. The
/// SETRUN_NEEDED flag signifies the already-unblocked but unqueued thread.
#[no_mangle]
pub unsafe extern "C" fn xnu_sched_wait_prepare_handoff(
    thread: *mut Thread,
    option: u32,
) -> *mut Thread {
    // SAFETY: the unsafe boundary caller supplies live thread/context
    // handles, splsched and the documented thread-lock state. Native callbacks
    // retain layout and lock authority (including lock-drop operations); only
    // opaque handles are retained across them, and no callback may unwind.
    unsafe {
        if option as u64 & THREAD_HANDOFF_SETRUN_NEEDED == 0 {
            return xnu_sched_wait_remove_handoff(thread);
        }
        let t = T(thread);
        let p = xnu_sched_wait_current_processor();
        t.op(O_LOCK, 0);
        let result = if eligible(t, p, false) {
            thread
        } else {
            t.op(O_SETRUN, 0);
            null_mut()
        };
        t.op(O_UNLOCK, 0);
        result
    }
}

/// # Safety
/// Same native thread/current CPU ownership as thread_quantum_init. Preserve
/// policy-specific initial_quantum_size and ledger/cpulimit callbacks; no
/// scheduler mode (including default/none) is silently mapped to another one.
#[no_mangle]
pub unsafe extern "C" fn xnu_sched_wait_quantum_init(thread: *mut Thread, now: u64) {
    // SAFETY: the unsafe boundary caller supplies live thread/context
    // handles, splsched and the documented thread-lock state. Native callbacks
    // retain layout and lock authority (including lock-drop operations); only
    // opaque handles are retained across them, and no callback may unwind.
    unsafe {
        let t = T(thread);
        let mut quantum = match t.read(F_MODE) {
            TH_MODE_REALTIME => t.read(F_RT_COMPUTATION).min(t.op(O_MAX_RT_QUANTUM, 0)),
            TH_MODE_FIXED => t.op(O_INITIAL_QUANTUM, 0).min(t.op(O_MAX_FIXED_QUANTUM, 0)),
            _ => t.op(O_INITIAL_QUANTUM, 0),
        };
        if t.op(O_CPULIMIT_ENABLED, 0) != 0 {
            let remaining = t.op(O_CPULIMIT_REMAINING, now);
            // Zero is left to the original ledger sleep path, not converted
            // into a zero quantum or a new scheduler error.
            if remaining > 0 {
                quantum = quantum.min(remaining);
            }
        }
        t.op(O_QUANTUM_ASSERT, quantum);
        t.write(F_QUANTUM, quantum);
    }
}
