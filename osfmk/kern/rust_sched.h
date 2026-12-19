/*
 * Copyright (c) 2024 Apple Inc. All rights reserved.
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

/* Opt-in migration boundary. Not enabled by any shipped build configuration. */
#ifndef _KERN_RUST_SCHED_H_
#define _KERN_RUST_SCHED_H_
#if defined(CONFIG_RUST_SCHEDULER) && CONFIG_RUST_SCHEDULER
#if !defined(CONFIG_SCHED_TIMESHARE_CORE)
#error "Rust scheduler bridge currently requires CONFIG_SCHED_TIMESHARE_CORE"
#endif
#if !__LP64__
#error "Rust scheduler bridge is LP64-only; keep the original 32-bit C path"
#endif

struct run_queue;
struct runq_stats;
struct thread;
struct timer;
struct queue_entry;
struct priority_queue_sched_stable_max;
struct priority_queue_entry_stable;
struct priority_queue_sched_max;
struct priority_queue_entry_sched;

extern void xnu_sched_runq_init(struct run_queue *);
extern int xnu_sched_runq_enqueue(struct run_queue *, struct thread *, uint32_t);
extern struct thread *xnu_sched_runq_dequeue(struct run_queue *, uint32_t);
extern void xnu_sched_runq_remove(struct run_queue *, struct thread *);
extern struct thread *xnu_sched_runq_peek(const struct run_queue *);
extern void xnu_sched_stats_update(struct runq_stats *, uint64_t, int);
extern void xnu_sched_timer_init(struct timer *);
extern void xnu_sched_timer_start(struct timer *, uint64_t);
extern void xnu_sched_timer_stop(struct timer *, uint64_t);
extern void xnu_sched_timer_update(struct timer *, uint64_t);

/* Versioned names force a link failure for mismatched packed-pointer ABI. */
#if CONFIG_KERNEL_TAGGING
#define xnu_sched_clutch_links_insert xnu_sched_clutch_insert_tagged
#define xnu_sched_clutch_links_remove xnu_sched_clutch_remove_tagged
#else
#define xnu_sched_clutch_links_insert xnu_sched_clutch_insert_untagged
#define xnu_sched_clutch_links_remove xnu_sched_clutch_remove_untagged
#endif
extern void xnu_sched_clutch_links_insert(
    struct priority_queue_sched_stable_max *, struct priority_queue_entry_stable *,
    struct priority_queue_sched_max *, struct priority_queue_entry_sched *,
    struct queue_entry *, struct queue_entry *, uint64_t, uint8_t, uint8_t, uint32_t);
extern void xnu_sched_clutch_links_remove(
    struct priority_queue_sched_stable_max *, struct priority_queue_entry_stable *,
    struct priority_queue_sched_max *, struct priority_queue_entry_sched *,
    struct queue_entry *);

/* Native C declarations, not guessed offsets into opaque struct thread. */
extern int xnu_sched_thread_priority(struct thread *);
extern struct queue_entry *xnu_sched_thread_links(struct thread *);
extern struct thread *xnu_sched_thread_from_links(struct queue_entry *);
extern void xnu_sched_thread_validate(struct thread *);
extern int xnu_sched_priority_urgent(int);
extern void xnu_sched_stats_change(struct runq_stats *, int);
extern void xnu_sched_fail(uint32_t, struct queue_entry *) __attribute__((noreturn));

#endif /* CONFIG_RUST_SCHEDULER */
#endif
