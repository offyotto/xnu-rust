/* Host-only portability shim. The build appends unchanged algorithm functions
 * extracted from the repository's pinned mpsc_queue.h and mpsc_queue.c.
 * This is not linked into default Rust builds or used as production code. */
#include <stdatomic.h>
#include <stdbool.h>
#include <stdint.h>
#include <stddef.h>

typedef struct mpsc_queue_chain {
    struct mpsc_queue_chain *_Atomic mpqc_next;
} *mpsc_queue_chain_t;
typedef struct mpsc_queue_head {
    struct mpsc_queue_chain mpqh_head;
    struct mpsc_queue_chain *_Atomic mpqh_tail;
} *mpsc_queue_head_t;
typedef struct { unsigned long __opaque_zero; } os_atomic_dependency_t;

/* Keep the reference symbols distinct when testing Rust ABI replacements. */
#define mpsc_queue_restore_batch reference_internal_restore_batch
#define mpsc_queue_dequeue_batch reference_internal_dequeue_batch
#define mpsc_queue_batch_next reference_internal_batch_next

#define os_atomic_init(p, v) atomic_init((p), (v))
#define os_atomic_store(p, v, order) atomic_store_explicit((p), (v), memory_order_##order)
#define os_atomic_load(p, order) atomic_load_explicit((p), memory_order_##order)
#define os_atomic_xchg(p, v, order) atomic_exchange_explicit((p), (v), memory_order_##order)
#define os_atomic_cmpxchg(p, old, value, order) ({ \
    __typeof__(old) expected = (old); \
    atomic_compare_exchange_strong_explicit((p), &expected, (value), memory_order_##order, memory_order_relaxed); \
})
#define os_atomic_inject_dependency(p, d) ((void)(d), (p))
#define __improbable(x) (x)
#define __single

static mpsc_queue_chain_t
hw_wait_while_equals_long(struct mpsc_queue_chain *_Atomic *ptr, void *null_value)
{
    (void)null_value;
    mpsc_queue_chain_t next;
    do { next = atomic_load_explicit(ptr, memory_order_acquire); } while (next == NULL);
    return next;
}
