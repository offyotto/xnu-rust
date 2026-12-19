/* Explicit host substitutes for kernel objects and leaf primitives. The state
 * machines are extracted verbatim from the pinned and current production C.
 * Foreign layout is intentionally NOT native. No SDK or whole-TU claim. */
#ifndef WAIT_PRELUDE_H
#define WAIT_PRELUDE_H
#include <assert.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#define __unused __attribute__((unused))
#define __improbable(x) (x)
#define MIN(a,b) ((a)<(b)?(a):(b))
#define assert3u(a,op,b) assert((uint64_t)(a) op (uint64_t)(b))
#define TRUE 1
#define FALSE 0
#define THREAD_NULL NULL
#define PROCESSOR_NULL NULL
#define NO_EVENT64 0
#define LCK_ASSERT_OWNED 1
#define THREAD_BOUND_CLUSTER_NONE -1
#define SCHED_PREEMPT 4
#define SCHED_TAILQ 1
#define SCHED_CALL_UNBLOCK 2
#define TH_BUCKET_RUN 0
#define KDEBUG_TRACE 0
#define DBG_FUNC_NONE 0
#define DBG_MACH_SCHED 0
#define MACH_SET_RT_DEADLINE 1
#define MACH_MAKE_RUNNABLE 2
#define MACHDBG_CODE(a,b) (b)
#define THREAD_TIMED_OUT 1
#define BASEPRI_RTQUEUES 97
#define TH_IDLE 0x80
#define TH_TERMINATE2 0x20
#include "wait_constants.h"
typedef int boolean_t;
typedef int wait_result_t;
typedef int wait_interrupt_t;
typedef uint32_t thread_handoff_option_t;
struct processor_set { int pset_id; };
struct processor {
    uint64_t padding[5];
    int current_pri;
    uint64_t timer_call_ttd;
    struct processor_set *processor_set;
};
typedef struct processor *processor_t;
struct wait_timer { uint64_t stamp, accumulated; };
struct thread {
    uint64_t deliberately_different_layout[9];
    uint64_t tid;
    int state;
    uint16_t options;
    int wait_result;
    uint32_t sched_flags;
    int sched_mode;
    int16_t sched_pri;
    uint16_t wait_timer_active;
    bool wait_timer_armed;
    void *wait_timer;
    struct { uint32_t constraint, computation; uint64_t deadline; } realtime;
    uint64_t last_made_runnable_time, last_basepri_change_time;
    struct wait_timer runnable_timer;
    uint32_t quantum_remaining;
    uint64_t computation_metered;
    uint32_t reason;
    uint8_t block_hint, pending_block_hint;
    uint32_t thread_callout_interrupt_wakeups, thread_callout_platform_idle_wakeups;
    uint32_t thread_timer_wakeups_bin_1, thread_timer_wakeups_bin_2;
    unsigned callout_woken_from_icontext:1, callout_woken_from_platform_idle:1, callout_woke_thread:1;
    bool at_safe_point;
    uint64_t wait_event;
    void *waitq;
    bool started;
    void (*sched_call)(int, struct thread *);
    int t_ledger;
    struct thread *handoff_thread;
    struct processor *chosen_processor, *bound_processor;
    int th_bound_cluster_id;
    uint64_t thread_wakeup_bt[4];
    int lock, references, enqueues, tag, kernel, no_smt;
};
typedef struct thread *thread_t;
struct wait_event { uint64_t kind, a, b; struct thread threads[2]; uint32_t run_count; };
struct wait_world {
    struct thread threads[2];
    struct processor processors[2];
    struct processor_set psets[2];
    uint32_t run_count;
    int current, power, cancel, propagate, removal, clear_rearm, allow_handoff;
    uint64_t now, ttd_bin1, ttd_bin2, max_rt, max_fixed, cpu_remaining;
    uint32_t initial_quantum;
    int cpulimit;
};
extern struct wait_world wait_world;
struct wait_ledger_ids { int interrupt_wakeups, platform_idle_wakeups; };
extern struct wait_ledger_ids wait_ledgers;
#define sched_run_buckets (&wait_world.run_count)
#define timer_deadline_tracking_bin_1 wait_world.ttd_bin1
#define timer_deadline_tracking_bin_2 wait_world.ttd_bin2
#define allow_direct_handoff wait_world.allow_handoff
#define task_ledgers wait_ledgers
#define max_unsafe_rt_computation wait_world.max_rt
#define max_unsafe_fixed_computation wait_world.max_fixed
#define cpulimit_affects_quantum wait_world.cpulimit
#define thread_cpulimit_remaining wait_cpu_remaining
#define current_thread wait_current_thread
#define current_processor wait_current_processor
#define assert_thread_magic wait_assert_magic
#define ml_get_interrupts_enabled wait_interrupts
#define thread_lock wait_lock
#define thread_unlock wait_unlock
#define thread_lock_assert wait_lock_assert
#define timer_call_cancel wait_cancel
#define ml_get_power_state wait_power
#define mach_approximate_time wait_approx_time
#define mach_absolute_time wait_abs_time
#define check_monotonic_time wait_check_time
#define timer_start wait_timer_start
#define SCHED(name) wait_##name
#define os_atomic_load(p,o) wait_load(p)
#define work_interval_should_propagate wait_should_propagate
#define work_interval_auto_join_propagate wait_propagate
#define thread_get_tag_internal wait_tag
#define thread_tid wait_tid
#define current_proc() NULL
#define ledger_credit_thread wait_ledger
#define kperf_make_runnable wait_kperf
#define thread_reference wait_reference
#define thread_setrun wait_setrun
#define waitq_is_null(q) ((q)==NULL)
#define get_threadtask(t) (t)
#define is_kerneltask(t) wait_is_kernel(t)
#define thread_no_smt wait_no_smt
#define thread_run_queue_remove wait_remove
#define clear_wait_internal wait_clear
#define backtrace wait_backtrace
#define panic wait_panic
#define DTRACE_SCHED(name) wait_trace_##name(NULL)
#define DTRACE_SCHED2(name,ty,t,pty,p) wait_trace_##name(t)
#define KTRC(code,a,b,c,d) wait_trace_rt(a,b,c)
#define KERNEL_DEBUG_CONSTANT_IST(level,code,a,b,c,d,e) wait_trace_run(a,b,c,d)
thread_t wait_current_thread(void);
processor_t wait_current_processor(void);
void wait_assert_magic(thread_t);
bool wait_interrupts(void);
void wait_lock(thread_t);
void wait_unlock(thread_t);
void wait_lock_assert(thread_t, int);
bool wait_cancel(void *);
void wait_power(boolean_t *, boolean_t *);
uint64_t wait_approx_time(void);
uint64_t wait_abs_time(void);
void wait_check_time(uint64_t);
void wait_timer_start(struct wait_timer *, uint64_t);
uint32_t wait_run_count_incr(thread_t);
uint32_t wait_initial_quantum_size(thread_t);
uint64_t wait_cpu_remaining(uint64_t);
uint32_t wait_load(uint32_t *);
bool wait_should_propagate(thread_t, thread_t);
void wait_propagate(thread_t, thread_t);
int wait_tag(thread_t);
uint64_t wait_tid(thread_t);
void wait_ledger(thread_t,int,int,int);
void wait_kperf(thread_t, boolean_t);
void wait_reference(thread_t);
void wait_setrun(thread_t,uint32_t);
int wait_is_kernel(thread_t);
int wait_no_smt(thread_t);
bool wait_remove(thread_t);
void wait_clear(thread_t,int);
void wait_backtrace(uint64_t *,size_t,void *,void *);
void wait_panic(const char *,...) __attribute__((noreturn));
void wait_trace_sleep(thread_t);
void wait_trace_iwakeup(thread_t);
void wait_trace_wakeup(thread_t);
void wait_trace_rt(uint64_t,uint64_t,uint64_t);
void wait_trace_run(uint64_t,int,int,uint32_t);
#endif
