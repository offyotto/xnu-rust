#define os_atomic_inc(p, order) __atomic_fetch_add((p), 1, __ATOMIC_RELAXED)
#define os_atomic_add(p, value, order) __atomic_fetch_add((p), (value), __ATOMIC_RELAXED)
#define os_atomic_sub(p, value, order) __atomic_fetch_sub((p), (value), __ATOMIC_RELAXED)
