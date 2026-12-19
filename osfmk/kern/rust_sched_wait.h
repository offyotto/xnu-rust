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

/* Private native adapter. Thread/processor layout, pointer provenance and locks
 * stay in C; Rust owns the complete wait/wake/handoff control flow. */
#ifndef _KERN_RUST_SCHED_WAIT_H_
#define _KERN_RUST_SCHED_WAIT_H_
#if defined(CONFIG_RUST_SCHEDULER) && CONFIG_RUST_SCHEDULER
struct thread;
struct processor;
enum xnu_sched_wait_field {
	XSW_F_STATE = 0,
	XSW_F_FLAGS = 1,
	XSW_F_OPTIONS = 2,
	XSW_F_WAIT_RESULT = 3,
	XSW_F_TIMER_ARMED = 4,
	XSW_F_TIMER_ACTIVE = 5,
	XSW_F_MODE = 6,
	XSW_F_CONSTRAINT = 7,
	XSW_F_DEADLINE = 8,
	XSW_F_RUNNABLE_TIME = 9,
	XSW_F_BASEPRI_TIME = 10,
	XSW_F_QUANTUM = 11,
	XSW_F_COMPUTATION = 12,
	XSW_F_REASON = 13,
	XSW_F_BLOCK_HINT = 14,
	XSW_F_PENDING_HINT = 15,
	XSW_F_SAFE_POINT = 16,
	XSW_F_FROM_INTERRUPT = 17,
	XSW_F_FROM_IDLE = 18,
	XSW_F_WOKE_THREAD = 19,
	XSW_F_TIMER_BIN1 = 20,
	XSW_F_TIMER_BIN2 = 21,
	XSW_F_CALLOUT_INTERRUPT = 22,
	XSW_F_CALLOUT_IDLE = 23,
	XSW_F_RT_COMPUTATION = 24,
};
enum xnu_sched_wait_operation {
	XSW_O_CANCEL_TIMER = 0,
	XSW_O_POWER_STATE = 1,
	XSW_O_APPROX_TIME = 2,
	XSW_O_CHECK_TIME = 3,
	XSW_O_START_TIMER = 4,
	XSW_O_SCHED_UNBLOCK = 5,
	XSW_O_RUN_COUNT_INCR = 6,
	XSW_O_RUN_COUNT_READ = 7,
	XSW_O_SHOULD_PROPAGATE = 8,
	XSW_O_PROPAGATE = 9,
	XSW_O_ABS_TIME = 10,
	XSW_O_RT_TRACE = 11,
	XSW_O_TAG = 12,
	XSW_O_IWAKE_TRACE = 13,
	XSW_O_TIMER_TTD = 14,
	XSW_O_BIN1 = 15,
	XSW_O_BIN2 = 16,
	XSW_O_LEDGER_INTERRUPT = 17,
	XSW_O_LEDGER_IDLE = 18,
	XSW_O_KPERF = 19,
	XSW_O_RUN_TRACE = 20,
	XSW_O_WAKE_TRACE = 21,
	XSW_O_ALLOW_HANDOFF = 22,
	XSW_O_GO_ASSERT = 23,
	XSW_O_BACKTRACE = 24,
	XSW_O_REFERENCE = 25,
	XSW_O_PUBLISH_HANDOFF = 26,
	XSW_O_SETRUN = 27,
	XSW_O_WAIT_ASSERT = 28,
	XSW_O_SLEEP_TRACE = 29,
	XSW_O_IS_KERNEL = 30,
	XSW_O_HAS_SCHED_CALL = 31,
	XSW_O_HINT_ASSERT = 32,
	XSW_O_TIMER_ASSERT = 33,
	XSW_O_LOCK = 34,
	XSW_O_UNLOCK = 35,
	XSW_O_CLEAR_TIMED_OUT = 36,
	XSW_O_BOUND_OK = 37,
	XSW_O_SMT_OK = 38,
	XSW_O_PROCESSOR_NON_RT = 39,
	XSW_O_THREAD_NON_RT = 40,
	XSW_O_CLUSTER_OK = 41,
	XSW_O_REMOVE_RUNQ = 42,
	XSW_O_NOT_IDLE_ASSERT = 43,
	XSW_O_INITIAL_QUANTUM = 44,
	XSW_O_MAX_RT_QUANTUM = 45,
	XSW_O_MAX_FIXED_QUANTUM = 46,
	XSW_O_CPULIMIT_ENABLED = 47,
	XSW_O_CPULIMIT_REMAINING = 48,
	XSW_O_QUANTUM_ASSERT = 49,

};
extern struct thread *xnu_sched_wait_current_thread(void);
extern struct processor *xnu_sched_wait_current_processor(void);
extern uint64_t xnu_sched_wait_read(struct thread *, uint32_t);
extern void xnu_sched_wait_write(struct thread *, uint32_t, uint64_t);
extern uint64_t xnu_sched_wait_op(struct thread *, void *, uint32_t, uint64_t);
extern void xnu_sched_wait_quantum_init(struct thread *, uint64_t);
extern void xnu_sched_wait_timer_expire(struct thread *);
extern int xnu_sched_wait_unblock(struct thread *, int);
extern int xnu_sched_wait_allowed_handoff(struct thread *);
extern void xnu_sched_wait_go(struct thread *, int, int);
extern int xnu_sched_wait_mark(struct thread *, int);
extern int xnu_sched_wait_interrupt_level(int);
extern struct thread *xnu_sched_wait_remove_handoff(struct thread *);
extern struct thread *xnu_sched_wait_prepare_handoff(struct thread *, uint32_t);
#endif
#endif
