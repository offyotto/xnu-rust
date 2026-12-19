#ifndef SCHEDULER_TEST_PRELUDE
#define SCHEDULER_TEST_PRELUDE
/* Host platform contracts, NOT scheduler implementations. The generated headers
 * are read verbatim (apart from includes) from the pinned source commit. */
#include <assert.h>
#include <stdint.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdlib.h>
#include <stdio.h>
#include <string.h>
#include <stdatomic.h>
#define KERNEL_PRIVATE 1
#define CONFIG_SCHED_TIMESHARE_CORE 1
#define __header_indexable
#define __single
#define __unused __attribute__((unused))
#define __improbable(x) (x)
#define __compiler_barrier() __asm__ volatile("" ::: "memory")
#define MACRO_BEGIN do {
#define MACRO_END } while (0)
#define __container_of(p,t,f) ((t *)((char *)(p) - offsetof(t,f)))
void ml_fatal_trap_invalid_list_linkage(unsigned long) __attribute__((noreturn));
void panic(const char *, ...) __attribute__((noreturn));
#include "queue.h"
#include "circle_queue.h"
#include "bits.h"
#include "shapes.h"
#define timer_t xnu_timer_t
#if CONFIG_RUST_SCHEDULER
#include "timer-current.h"
#else
#include "timer.h"
#endif
typedef struct run_queue *run_queue_t;
typedef int boolean_t;
typedef uint32_t sched_options_t;
#define TRUE 1
#define FALSE 0
#define SCHED_HEADQ 2
#define SCHED_TAILQ 1
#define THREAD_NULL NULL
struct thread {
    uint64_t thread_magic;
    char layout_not_native[72];
    queue_chain_t runq_links;
    uint64_t another_unrelated_field;
    int16_t sched_pri;
    int id;
    int runq;
    bool mutate_on_clear;
};
typedef struct thread *thread_t;
void host_validate(thread_t);
#define assert_thread_magic(t) host_validate(t)
void thread_clear_runq(thread_t);
void thread_assert_runq_nonnull(thread_t);
int priority_is_urgent(int);
#define SCHED(name) name
extern bool sched_stats_active;
uint64_t mach_absolute_time(void);
void sched_stats_handle_runq_change(struct runq_stats *, int);
#define SCHED_STATS_RUNQ_CHANGE(stats, old) do { if (sched_stats_active) sched_stats_handle_runq_change(stats, old); } while(0)
void run_queue_init(run_queue_t);
boolean_t run_queue_enqueue(run_queue_t, thread_t, sched_options_t);
thread_t run_queue_dequeue(run_queue_t, sched_options_t);
void run_queue_remove(run_queue_t, thread_t);
thread_t run_queue_peek(run_queue_t);
#endif
