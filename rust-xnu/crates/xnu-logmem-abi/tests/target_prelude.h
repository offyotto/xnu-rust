/* Cross-codegen declaration shims, NOT an Apple SDK or native lock ABI proof. */
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
typedef long ssize_t;
typedef struct { uintptr_t opaque[2]; } lck_spin_t;
#define LCK_GRP_DECLARE(name, text) uintptr_t name
#define LCK_ATTR_NULL 0
extern void lck_spin_init(lck_spin_t *, uintptr_t *, unsigned);
extern void lck_spin_lock(lck_spin_t *);
extern void lck_spin_unlock(lck_spin_t *);
extern void bzero(void *, size_t);
extern void panic(const char *, ...) __attribute__((noreturn));
#define assert(c) ((c) ? (void)0 : panic("logmem assertion"))
#define MAX(a,b) ((a)>(b)?(a):(b))
extern uintptr_t page_mask;
#define round_page(n) (((n)+page_mask)&~page_mask)
#define os_atomic_inc(p, order) __atomic_fetch_add((p), 1, __ATOMIC_RELAXED)
#define os_atomic_add(p, value, order) __atomic_fetch_add((p), (value), __ATOMIC_RELAXED)
#define os_atomic_sub(p, value, order) __atomic_fetch_sub((p), (value), __ATOMIC_RELAXED)
