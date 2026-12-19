/*
 * Copyright (c) 2000-2016 Apple Inc. All rights reserved.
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
/*
 * @OSF_FREE_COPYRIGHT@
 */
/*
 * Mach Operating System
 * Copyright (c) 1991,1990,1989,1988,1987 Carnegie Mellon University
 * All Rights Reserved.
 *
 * Permission to use, copy, modify and distribute this software and its
 * documentation is hereby granted, provided that both the copyright
 * notice and this permission notice appear in all copies of the
 * software, derivative works or modified versions, and any portions
 * thereof, and that both notices appear in supporting documentation.
 *
 * CARNEGIE MELLON ALLOWS FREE USE OF THIS SOFTWARE IN ITS "AS IS"
 * CONDITION.  CARNEGIE MELLON DISCLAIMS ANY LIABILITY OF ANY KIND FOR
 * ANY DAMAGES WHATSOEVER RESULTING FROM THE USE OF THIS SOFTWARE.
 *
 * Carnegie Mellon requests users of this software to return to
 *
 *  Software Distribution Coordinator  or  Software.Distribution@CS.CMU.EDU
 *  School of Computer Science
 *  Carnegie Mellon University
 *  Pittsburgh PA 15213-3890
 *
 * any improvements or extensions that they make and grant Carnegie Mellon
 * the rights to redistribute these changes.
 */
/*
 */
/*
 *	File:	sched_prim.c
 *	Author:	Avadis Tevanian, Jr.
 *	Date:	1986
 *
 *	Scheduling primitives
 *
 */

/* XNU_RUST_SCHEDULER_WAIT_ADAPTER_BEGIN */
#if defined(CONFIG_RUST_SCHEDULER) && CONFIG_RUST_SCHEDULER
#include <kern/rust_sched_wait.h>
/* Compile against native declarations, never assume struct thread offsets. */
_Static_assert((uint64_t)TH_WAIT == 1, "Rust wait constant TH_WAIT");
_Static_assert((uint64_t)TH_RUN == 4, "Rust wait constant TH_RUN");
_Static_assert((uint64_t)TH_UNINT == 8, "Rust wait constant TH_UNINT");
_Static_assert((uint64_t)TH_TERMINATE == 16, "Rust wait constant TH_TERMINATE");
_Static_assert((uint64_t)TH_WAIT_REPORT == 64, "Rust wait constant TH_WAIT_REPORT");
_Static_assert((uint64_t)TH_WAKING == 256, "Rust wait constant TH_WAKING");
_Static_assert((uint64_t)TH_OPT_INTMASK == 3, "Rust wait constant TH_OPT_INTMASK");
_Static_assert((uint64_t)TH_SFLAG_ABORT == 16, "Rust wait constant TH_SFLAG_ABORT");
_Static_assert((uint64_t)TH_SFLAG_ABORTSAFELY == 32, "Rust wait constant TH_SFLAG_ABORTSAFELY");
_Static_assert((uint64_t)TH_SFLAG_ABORTED_MASK == 48, "Rust wait constant TH_SFLAG_ABORTED_MASK");
_Static_assert((uint64_t)THREAD_UNINT == 0, "Rust wait constant THREAD_UNINT");
_Static_assert((uint64_t)THREAD_ABORTSAFE == 2, "Rust wait constant THREAD_ABORTSAFE");
_Static_assert((uint64_t)THREAD_WAITING == UINT64_MAX, "Rust wait constant THREAD_WAITING");
_Static_assert((uint64_t)THREAD_INTERRUPTED == 2, "Rust wait constant THREAD_INTERRUPTED");
_Static_assert((uint64_t)THREAD_WAIT_NOREPORT_KERNEL == 2147483648, "Rust wait constant THREAD_WAIT_NOREPORT_KERNEL");
_Static_assert((uint64_t)THREAD_WAIT_NOREPORT_USER == 1073741824, "Rust wait constant THREAD_WAIT_NOREPORT_USER");
_Static_assert((uint64_t)TH_MODE_FIXED == 2, "Rust wait constant TH_MODE_FIXED");
_Static_assert((uint64_t)TH_MODE_REALTIME == 1, "Rust wait constant TH_MODE_REALTIME");
_Static_assert((uint64_t)THREAD_TAG_CALLOUT == 2, "Rust wait constant THREAD_TAG_CALLOUT");
_Static_assert((uint64_t)THREAD_HANDOFF_SETRUN_NEEDED == 1, "Rust wait constant THREAD_HANDOFF_SETRUN_NEEDED");
_Static_assert((uint64_t)AST_NONE == 0, "Rust wait constant AST_NONE");
_Static_assert((uint64_t)kThreadWaitNone == 0, "Rust wait constant kThreadWaitNone");
_Static_assert(sizeof(thread_handoff_option_t) == 4, "Rust handoff option ABI");
_Static_assert(sizeof(wait_result_t) == 4 && sizeof(wait_interrupt_t) == 4, "Rust wait int ABI");
thread_t xnu_sched_wait_current_thread(void) { return current_thread(); }
processor_t xnu_sched_wait_current_processor(void) { return current_processor(); }
uint64_t
xnu_sched_wait_read(thread_t thread, uint32_t field)
{
	switch (field) {
	case XSW_F_STATE: return thread->state;
	case XSW_F_FLAGS: return thread->sched_flags;
	case XSW_F_OPTIONS: return thread->options;
	case XSW_F_WAIT_RESULT: return thread->wait_result;
	case XSW_F_TIMER_ARMED: return thread->wait_timer_armed;
	case XSW_F_TIMER_ACTIVE: return thread->wait_timer_active;
	case XSW_F_MODE: return thread->sched_mode;
	case XSW_F_CONSTRAINT: return thread->realtime.constraint;
	case XSW_F_DEADLINE: return thread->realtime.deadline;
	case XSW_F_RUNNABLE_TIME: return thread->last_made_runnable_time;
	case XSW_F_BASEPRI_TIME: return thread->last_basepri_change_time;
	case XSW_F_QUANTUM: return thread->quantum_remaining;
	case XSW_F_COMPUTATION: return thread->computation_metered;
	case XSW_F_REASON: return thread->reason;
	case XSW_F_BLOCK_HINT: return thread->block_hint;
	case XSW_F_PENDING_HINT: return thread->pending_block_hint;
	case XSW_F_SAFE_POINT: return thread->at_safe_point;
	case XSW_F_FROM_INTERRUPT: return thread->callout_woken_from_icontext;
	case XSW_F_FROM_IDLE: return thread->callout_woken_from_platform_idle;
	case XSW_F_WOKE_THREAD: return thread->callout_woke_thread;
	case XSW_F_TIMER_BIN1: return thread->thread_timer_wakeups_bin_1;
	case XSW_F_TIMER_BIN2: return thread->thread_timer_wakeups_bin_2;
	case XSW_F_CALLOUT_INTERRUPT: return thread->thread_callout_interrupt_wakeups;
	case XSW_F_CALLOUT_IDLE: return thread->thread_callout_platform_idle_wakeups;
	case XSW_F_RT_COMPUTATION: return thread->realtime.computation;
	default: panic("invalid Rust scheduler wait read %u", field);
	}
}
void
xnu_sched_wait_write(thread_t thread, uint32_t field, uint64_t value)
{
	switch (field) {
	case XSW_F_STATE: thread->state = (__typeof__(thread->state))value; return;
	case XSW_F_FLAGS: thread->sched_flags = (__typeof__(thread->sched_flags))value; return;
	case XSW_F_OPTIONS: thread->options = (__typeof__(thread->options))value; return;
	case XSW_F_WAIT_RESULT: thread->wait_result = (__typeof__(thread->wait_result))value; return;
	case XSW_F_TIMER_ARMED: thread->wait_timer_armed = (__typeof__(thread->wait_timer_armed))value; return;
	case XSW_F_TIMER_ACTIVE: thread->wait_timer_active = (__typeof__(thread->wait_timer_active))value; return;
	case XSW_F_MODE: thread->sched_mode = (__typeof__(thread->sched_mode))value; return;
	case XSW_F_CONSTRAINT: thread->realtime.constraint = (__typeof__(thread->realtime.constraint))value; return;
	case XSW_F_DEADLINE: thread->realtime.deadline = (__typeof__(thread->realtime.deadline))value; return;
	case XSW_F_RUNNABLE_TIME: thread->last_made_runnable_time = (__typeof__(thread->last_made_runnable_time))value; return;
	case XSW_F_BASEPRI_TIME: thread->last_basepri_change_time = (__typeof__(thread->last_basepri_change_time))value; return;
	case XSW_F_QUANTUM: thread->quantum_remaining = (__typeof__(thread->quantum_remaining))value; return;
	case XSW_F_COMPUTATION: thread->computation_metered = (__typeof__(thread->computation_metered))value; return;
	case XSW_F_REASON: thread->reason = (__typeof__(thread->reason))value; return;
	case XSW_F_BLOCK_HINT: thread->block_hint = (__typeof__(thread->block_hint))value; return;
	case XSW_F_PENDING_HINT: thread->pending_block_hint = (__typeof__(thread->pending_block_hint))value; return;
	case XSW_F_SAFE_POINT: thread->at_safe_point = (__typeof__(thread->at_safe_point))value; return;
	case XSW_F_FROM_INTERRUPT: thread->callout_woken_from_icontext = value != 0; return;
	case XSW_F_FROM_IDLE: thread->callout_woken_from_platform_idle = value != 0; return;
	case XSW_F_WOKE_THREAD: thread->callout_woke_thread = value != 0; return;
	case XSW_F_TIMER_BIN1: thread->thread_timer_wakeups_bin_1 = (__typeof__(thread->thread_timer_wakeups_bin_1))value; return;
	case XSW_F_TIMER_BIN2: thread->thread_timer_wakeups_bin_2 = (__typeof__(thread->thread_timer_wakeups_bin_2))value; return;
	case XSW_F_CALLOUT_INTERRUPT: thread->thread_callout_interrupt_wakeups = (__typeof__(thread->thread_callout_interrupt_wakeups))value; return;
	case XSW_F_CALLOUT_IDLE: thread->thread_callout_platform_idle_wakeups = (__typeof__(thread->thread_callout_platform_idle_wakeups))value; return;
	case XSW_F_RT_COMPUTATION: thread->realtime.computation = (uint32_t)value; return;
	default: panic("invalid Rust scheduler wait write %u", field);
	}
}
/* These calls keep their native lock/atomic/configuration semantics. Each is a
 * single leaf primitive, opaque-field assertion, or trace integration. No Rust
 * reference exists across a callback; clear_wait_internal may drop the lock. */
uint64_t
xnu_sched_wait_op(thread_t thread, void *context, uint32_t operation, uint64_t value)
{
	thread_t self = context;
	processor_t processor = context;
	switch (operation) {
	case XSW_O_CANCEL_TIMER: return timer_call_cancel(thread->wait_timer);
	case XSW_O_POWER_STATE: {
		boolean_t aticontext, pidle;
		ml_get_power_state(&aticontext, &pidle);
		return (uint32_t)aticontext | ((uint64_t)(uint32_t)pidle << 32);
	}
	case XSW_O_APPROX_TIME: return mach_approximate_time();
	case XSW_O_CHECK_TIME: check_monotonic_time(value); return 0;
	case XSW_O_START_TIMER: timer_start(&thread->runnable_timer, value); return 0;
	case XSW_O_SCHED_UNBLOCK: (*thread->sched_call)(SCHED_CALL_UNBLOCK, thread); return 0;
	case XSW_O_RUN_COUNT_INCR: return SCHED(run_count_incr)(thread);
	case XSW_O_RUN_COUNT_READ: return os_atomic_load(&sched_run_buckets[TH_BUCKET_RUN], relaxed);
	case XSW_O_SHOULD_PROPAGATE:
#if CONFIG_SCHED_AUTO_JOIN
		return work_interval_should_propagate(self, thread);
#else
		return 0;
#endif
	case XSW_O_PROPAGATE:
#if CONFIG_SCHED_AUTO_JOIN
		work_interval_auto_join_propagate(self, thread);
#endif
		return 0;
	case XSW_O_ABS_TIME: return mach_absolute_time();
	case XSW_O_RT_TRACE:
		KTRC(MACHDBG_CODE(DBG_MACH_SCHED, MACH_SET_RT_DEADLINE) | DBG_FUNC_NONE,
		    (uintptr_t)thread_tid(thread), thread->realtime.deadline, thread->realtime.computation, 0);
		return 0;
	case XSW_O_TAG: return thread_get_tag_internal(thread);
	case XSW_O_IWAKE_TRACE: DTRACE_SCHED2(iwakeup, struct thread *, thread, struct proc *, current_proc()); return 0;
	case XSW_O_TIMER_TTD: return current_processor()->timer_call_ttd;
	case XSW_O_BIN1: return timer_deadline_tracking_bin_1;
	case XSW_O_BIN2: return timer_deadline_tracking_bin_2;
	case XSW_O_LEDGER_INTERRUPT: ledger_credit_thread(thread, thread->t_ledger, task_ledgers.interrupt_wakeups, 1); return 0;
	case XSW_O_LEDGER_IDLE: ledger_credit_thread(thread, thread->t_ledger, task_ledgers.platform_idle_wakeups, 1); return 0;
	case XSW_O_KPERF:
#if KPERF
		kperf_make_runnable(thread, (boolean_t)(uint32_t)value);
#endif
		return 0;
	case XSW_O_RUN_TRACE:
		KERNEL_DEBUG_CONSTANT_IST(KDEBUG_TRACE,
		    MACHDBG_CODE(DBG_MACH_SCHED, MACH_MAKE_RUNNABLE) | DBG_FUNC_NONE,
		    (uintptr_t)thread_tid(thread), thread->sched_pri, thread->wait_result,
		    sched_run_buckets[TH_BUCKET_RUN], 0);
		return 0;
	case XSW_O_WAKE_TRACE: DTRACE_SCHED2(wakeup, struct thread *, thread, struct proc *, current_proc()); return 0;
	case XSW_O_ALLOW_HANDOFF: return allow_direct_handoff;
	case XSW_O_GO_ASSERT:
		assert_thread_magic(thread);
		assert(thread->at_safe_point == FALSE);
		assert(thread->wait_event == NO_EVENT64);
		assert(waitq_is_null(thread->waitq));
		assert(!(thread->state & (TH_TERMINATE | TH_TERMINATE2)));
		assert(thread->state & TH_WAIT);
		if (thread->started) { assert(thread->state & TH_WAKING); }
		thread_lock_assert(thread, LCK_ASSERT_OWNED);
		assert(ml_get_interrupts_enabled() == false);
		return 0;
	case XSW_O_BACKTRACE:
#if SCHED_TRACE_THREAD_WAKEUPS
		backtrace(&thread->thread_wakeup_bt[0],
		    (sizeof(thread->thread_wakeup_bt) / sizeof(uintptr_t)), NULL, NULL);
#endif
		return 0;
	case XSW_O_REFERENCE: thread_reference(thread); return 0;
	case XSW_O_PUBLISH_HANDOFF:
		assert(self->handoff_thread == NULL);
		self->handoff_thread = thread;
		thread->chosen_processor = current_processor();
		return 0;
	case XSW_O_SETRUN: thread_setrun(thread, SCHED_PREEMPT | SCHED_TAILQ); return 0;
	case XSW_O_WAIT_ASSERT:
		if (thread->state & TH_IDLE) { panic("Invalid attempt to wait while running the idle thread"); }
		assert(!(thread->state & (TH_WAIT | TH_WAKING | TH_IDLE | TH_UNINT | TH_TERMINATE2 | TH_WAIT_REPORT)));
		return 0;
	case XSW_O_SLEEP_TRACE: DTRACE_SCHED(sleep); return 0;
	case XSW_O_IS_KERNEL: return is_kerneltask(get_threadtask(thread));
	case XSW_O_HAS_SCHED_CALL: return thread->sched_call != NULL;
	case XSW_O_HINT_ASSERT: assert(!thread->block_hint); return 0;
	case XSW_O_TIMER_ASSERT:
		assert_thread_magic(thread);
		assert(ml_get_interrupts_enabled() == FALSE);
		return 0;
	case XSW_O_LOCK: thread_lock(thread); return 0;
	case XSW_O_UNLOCK: thread_unlock(thread); return 0;
	case XSW_O_CLEAR_TIMED_OUT: clear_wait_internal(thread, THREAD_TIMED_OUT); return 0;
	case XSW_O_BOUND_OK: return thread->bound_processor == PROCESSOR_NULL || thread->bound_processor == processor;
	case XSW_O_SMT_OK:
#if CONFIG_SCHED_SMT
		return !thread_no_smt(thread);
#else
		return 1;
#endif
	case XSW_O_PROCESSOR_NON_RT: return processor->current_pri < BASEPRI_RTQUEUES;
	case XSW_O_THREAD_NON_RT: return thread->sched_pri < BASEPRI_RTQUEUES;
	case XSW_O_CLUSTER_OK:
#if __AMP__
		return thread->th_bound_cluster_id == THREAD_BOUND_CLUSTER_NONE || processor->processor_set->pset_id == thread->th_bound_cluster_id;
#else
		return 1;
#endif
	case XSW_O_REMOVE_RUNQ: return thread_run_queue_remove(thread);
	case XSW_O_NOT_IDLE_ASSERT: assert((thread->state & TH_IDLE) == 0); return 0;
	case XSW_O_INITIAL_QUANTUM: return SCHED(initial_quantum_size)(thread);
	case XSW_O_MAX_RT_QUANTUM: return max_unsafe_rt_computation;
	case XSW_O_MAX_FIXED_QUANTUM: return max_unsafe_fixed_computation;
	case XSW_O_CPULIMIT_ENABLED: return cpulimit_affects_quantum;
	case XSW_O_CPULIMIT_REMAINING: return thread_cpulimit_remaining(value);
	case XSW_O_QUANTUM_ASSERT:
		assert3u(value, <, UINT32_MAX);
		assert3u(value, >, 0);
		return 0;
	default: panic("invalid Rust scheduler wait operation %u", operation);
	}
}
#endif /* CONFIG_RUST_SCHEDULER */
/* XNU_RUST_SCHEDULER_WAIT_ADAPTER_END */
