/* Host-only declarations/allocator/atomic spellings for pinned upstream code.
 * No replacement ring algorithms. The original bodies follow unmodified. */
#include <assert.h>
#include <stdbool.h>
#include <stdint.h>
#include <stddef.h>
#include <stdlib.h>
#include <string.h>
#define __unused __attribute__((unused))
#define OS_ALWAYS_INLINE __attribute__((always_inline)) inline
#define MIN(a,b) ((a) < (b) ? (a) : (b))
#define assert3p(a,op,b) assert((a) op (b))
#define assert3u(a,op,b) assert((a) op (b))
#define Z_WAITOK 1
#define Z_ZERO 2
#define VM_KERN_MEMORY_DIAG 0
#define kalloc_data_tag(n,flags,tag) calloc(1, (n))
#define panic(...) abort()
#define relaxed __ATOMIC_RELAXED
#define acquire __ATOMIC_ACQUIRE
#define release __ATOMIC_RELEASE
#define os_atomic_thread_fence(o) __atomic_thread_fence(o)
#define os_atomic_load(p,o) ({ __typeof__(*(p)) v_; __atomic_load((p), &v_, (o)); v_; })
#define os_atomic_store(p,v,o) __atomic_store_n((p), (v), (o))
#define os_atomic_rmw_loop(p,old,new,order,body) do { \
    for (;;) { body; if (__atomic_compare_exchange_n((p), &(old), (new), false, (order), __ATOMIC_RELAXED)) break; } \
} while (0)
#define os_atomic_rmw_loop_give_up(action) action

#define mpsc_ring_init upstream_ring_init
#define mpsc_ring_write upstream_ring_write
#define mpsc_ring_read_start upstream_ring_read_start
#define mpsc_ring_cursor_advance upstream_ring_cursor_advance
#define mpsc_ring_cursor_commit upstream_ring_cursor_commit
#define mpsc_ring_read_finish upstream_ring_read_finish
#define mpsc_ring_read_cancel upstream_ring_read_cancel
