#ifndef XNU_LOGMEM_HOST_LOCKS_H
#define XNU_LOGMEM_HOST_LOCKS_H
typedef unsigned int lck_spin_t;
#define LCK_GRP_DECLARE(name, text) int name
#define LCK_ATTR_NULL 0
static inline void lck_spin_init(lck_spin_t *lock, int *group, int attr) {
    (void)group; (void)attr; *lock = 0;
}
/* Oracle sequences are single threaded; platform locking is NOT verified. */
static inline void lck_spin_lock(lck_spin_t *lock) { (void)lock; }
static inline void lck_spin_unlock(lck_spin_t *lock) { (void)lock; }
#endif
