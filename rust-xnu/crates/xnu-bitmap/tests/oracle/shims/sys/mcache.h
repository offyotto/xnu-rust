/* Host-only portability shim for the actual upstream bitstring header. */
#ifndef XNU_BITMAP_ORACLE_MCACHE_H
#define XNU_BITMAP_ORACLE_MCACHE_H
#include <stdint.h>
#define os_atomic_or(p, v, order) __atomic_fetch_or((p), (v), __ATOMIC_RELAXED)
#define os_atomic_andnot(p, v, order) __atomic_fetch_and((p), ~(v), __ATOMIC_RELAXED)
#endif
