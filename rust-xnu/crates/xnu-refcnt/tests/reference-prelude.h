/* Host-only adapters; algorithms are the pinned original C source/headers. */
#include <stdatomic.h>
#include <stddef.h>
#include <stdint.h>
#include <stdbool.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <assert.h>
#define KERNEL 1
#define XNU_KERNEL_PRIVATE 1
#define OS_REFCNT_DEBUG 1
#define __BEGIN_DECLS
#define __END_DECLS
#define __improbable(x) (x)
#define __unused __attribute__((unused))
#define __abortlike __attribute__((noreturn))
#define __result_use_check
#define OS_WARN_RESULT
#define __deprecated_msg(x)
#define __options_closed_decl(name, type, ...) typedef type name; enum __VA_ARGS__
#define __enum_closed_decl(name, type, ...) typedef type name; enum __VA_ARGS__
#define panic(...) do { fprintf(stderr, __VA_ARGS__); abort(); } while (0)
#define __zpercpu
#define os_atomic_load(p, o) atomic_load_explicit((p), memory_order_##o)
#define os_atomic_load_wide(p, o) os_atomic_load(p, o)
#define os_atomic_init(p, v) atomic_init(p, v)
#define os_atomic_add_orig(p, n, o) atomic_fetch_add_explicit((p), (n), memory_order_##o)
#define os_atomic_sub_orig(p, n, o) atomic_fetch_sub_explicit((p), (n), memory_order_##o)
#define os_atomic_add(p, n, o) ({ uint64_t _v=atomic_fetch_add_explicit((p), (n), memory_order_##o); _v+(n); })
#define os_atomic_sub(p, n, o) ({ uint64_t _v=atomic_fetch_sub_explicit((p), (n), memory_order_##o); _v-(n); })
#define os_atomic_xchg(p, n, o) atomic_exchange_explicit((p), (n), memory_order_##o)
#define os_atomic_andnot(p, n, o) ({ uint64_t _v=atomic_fetch_and_explicit((p), ~(n), memory_order_##o); _v & ~(n); })
#define os_atomic_thread_fence(o) atomic_thread_fence(memory_order_##o)
#define os_atomic_rmw_loop(p, ov, nv, m, ...) ({ \
    int _result = 0; ov = atomic_load_explicit(p, memory_order_relaxed); \
    do { __VA_ARGS__; _result = atomic_compare_exchange_weak_explicit( \
        p, &ov, nv, memory_order_##m, memory_order_relaxed); \
    } while (!_result); _result; })
#define os_atomic_rmw_loop_give_up(...) ({ __VA_ARGS__; break; })
#define os_sub_overflow(a, b, p) __builtin_sub_overflow(a, b, p)
static unsigned host_cpu_count = 1, host_cpu;
#define percpu_u64_zone 0
#define Z_WAITOK 1
#define Z_NOFAIL 2
#define zalloc_percpu(zone, flags) calloc(host_cpu_count, sizeof(_Atomic uint64_t))
#define zfree_percpu(zone, p) free(p)
#define zpercpu_foreach_cpu(cpu) for (unsigned cpu=0; cpu<host_cpu_count; ++cpu)
#define zpercpu_get_cpu(p, cpu) ((p) + (cpu))
#define zpercpu_get(p) ((p) + host_cpu)
#define zpercpu_count() ((int)host_cpu_count)
#define cpu_number() ((int)host_cpu)

typedef void *btlog_t;
#define BTLOG_HASH 1
#define BTREF_GET_NOWAIT 1
static const char *host_boot_arg;
struct event { uint64_t kind, identity, operation; };
static struct event host_events[20000];
static unsigned host_event_count;
static void event(uint64_t kind, uint64_t identity, uint64_t op) {
    assert(host_event_count < 20000);
    host_events[host_event_count++] = (struct event){kind, identity, op};
}
static bool PE_parse_boot_argn(const char *name, char *out, size_t n) {
    (void)name; if (!host_boot_arg) return false;
    snprintf(out,n,"%s",host_boot_arg); return true;
}
static btlog_t btlog_create(int type, size_t n, int flags) {
    (void)type; (void)n; (void)flags; event(0, 0, 0); return (void *)(uintptr_t)1;
}
static uintptr_t btref_get(void *frame, int flags) { (void)frame; (void)flags; return 0; }
static void btlog_record(btlog_t l, void *id, uint8_t op, uintptr_t bt) {
    (void)l; (void)bt; event(1, (uintptr_t)id, op);
}
static void btlog_erase(btlog_t l, void *id) { (void)l; event(2,(uintptr_t)id,0); }
static void btlog_destroy(btlog_t l) { (void)l; event(3,0,0); }
#define THREAD_UNINT 0
#define THREAD_AWAKENED 0
#define THREAD_CONTINUE_NULL NULL
static void thread_wakeup(void *event_id) { (void)event_id; event(7,0,0); }
static void assert_wait(void *event_id, int mode) { (void)event_id; (void)mode; event(4,0,0); }
static void *current_thread(void) { return NULL; }
static void clear_wait(void *thread, int result) { (void)thread; (void)result; event(5,0,0); }
static void thread_block(void *continuation) { (void)continuation; abort(); /* requires real kernel scheduler */ }
