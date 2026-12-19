/* Explicit host declarations only. No allocator algorithm is modeled here. */
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include <strings.h>
#include <sys/types.h>
#include <assert.h>
#define MAX(a,b) ((a) > (b) ? (a) : (b))
static _Thread_local size_t test_page_size = 4096;
#define round_page(n) (((n) + test_page_size - 1) & ~(test_page_size - 1))
#define os_atomic_inc(p, order) __atomic_fetch_add((p), 1, __ATOMIC_RELAXED)
#define os_atomic_add(p, value, order) __atomic_fetch_add((p), (value), __ATOMIC_RELAXED)
#define os_atomic_sub(p, value, order) __atomic_fetch_sub((p), (value), __ATOMIC_RELAXED)
typedef struct {
    uint32_t word, acquisitions, releases;
    uint32_t before[5], after[5];
} lck_spin_t;
static void record_lock(lck_spin_t *, bool);
#define LCK_GRP_DECLARE(name, text) int name
#define LCK_ATTR_NULL 0
static inline void lck_spin_init(lck_spin_t *lock, int *group, int attr) {
    (void)group; (void)attr; memset(lock, 0, sizeof(*lock));
}
/* Host synchronization double. Native kernel lock/preemption implementation is
 * not tested by this host gate. AcqRel ordering protects the actual bitmap. */
static inline void lck_spin_lock(lck_spin_t *lock) {
    while (__atomic_exchange_n(&lock->word, 1, __ATOMIC_ACQUIRE)) {}
    lock->acquisitions++;
    record_lock(lock, true);
}
static inline void lck_spin_unlock(lck_spin_t *lock) {
    record_lock(lock, false);
    lock->releases++;
    __atomic_store_n(&lock->word, 0, __ATOMIC_RELEASE);
}
#define JOIN2(a,b) a##b
#define JOIN(a,b) JOIN2(a,b)
#define FN(name) JOIN(PREFIX,name)
