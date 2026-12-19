/* Host-only functional oracle. Algorithms are included from pinned upstream,
 * not translated into a second implementation. Shims cover compiler spelling
 * and Apple bounds annotations only; no kernel functionality is stubbed. */
#include <stdint.h>
#include <stdatomic.h>
#define __single
#define __header_indexable
#define __builtin_clzg(x, z) ((x) == 0 ? (z) : __builtin_clzll(x))
#define __builtin_ctzg(x, z) ((x) == 0 ? (z) : __builtin_ctzll(x))
static inline uint64_t oracle_ror(uint64_t value, unsigned int count) {
    count &= 63;
    return (value >> count) | (value << ((64 - count) & 63));
}
static inline uint64_t oracle_rol(uint64_t value, unsigned int count) {
    count &= 63;
    return (value << count) | (value >> ((64 - count) & 63));
}
#define __builtin_rotateright64(x, n) oracle_ror((x), (n))
#define __builtin_rotateleft64(x, n) oracle_rol((x), (n))
#define __c11_atomic_fetch_or(p, v, o) atomic_fetch_or_explicit((p), (v), (o))
#define __c11_atomic_fetch_and(p, v, o) atomic_fetch_and_explicit((p), (v), (o))
#include "osfmk/kern/bits.h"
#define XNU_KERNEL_PRIVATE 1
#include "bsd/sys/bitstring.h"

uint64_t oracle_scalar(unsigned int op, uint64_t value, int n, unsigned int m) {
    switch (op) {
    case 0: return mask(n);
    case 1: return extract(value, n, m);
    case 2: return bits(value, n, m);
    case 3: return bit_ror64(value, n);
    case 4: return bit_rol64(value, n);
    case 5: return bit_first(value);
    case 6: return bit_next(value, n);
    case 7: return lsb_first(value);
    case 8: return lsb_next(value, n);
    case 9: return bit_count(value);
    case 10: return bit_floor(value);
    case 11: return bit_ceiling(value);
    case 12: return bit_log2(value);
    default: __builtin_trap();
    }
}

int oracle_scalar_mut(unsigned int op, uint64_t *value, unsigned int n) {
    switch (op) {
    case 0: bit_set(*value, n); return 0;
    case 1: bit_clear(*value, n); return 0;
    case 2: return bit_set_if_clear(*value, n);
    case 3: return bit_clear_if_set(*value, n);
    case 4: bit_assign(*value, n, 1); return 0;
    case 5: bit_assign(*value, n, 0); return 0;
    default: __builtin_trap();
    }
}

int oracle_atomic(unsigned int op, uint64_t *value, unsigned int n) {
    _Atomic uint64_t word = *value;
    bool previous = op == 0 ? atomic_bit_set(&word, n, memory_order_relaxed)
                            : atomic_bit_clear(&word, n, memory_order_relaxed);
    *value = atomic_load_explicit(&word, memory_order_relaxed);
    return previous;
}

int64_t oracle_bitmap(unsigned int op, uint64_t *out, uint64_t *a,
    const uint64_t *b, unsigned int nbits, unsigned int n) {
    switch (op) {
    case 0: bitmap_zero(out, nbits); return 0;
    case 1: bitmap_full(out, nbits); return 0;
    case 2: return bitmap_is_empty(a, nbits);
    case 3: return bitmap_is_full(a, nbits);
    case 4: bitmap_set(out, n); return 0;
    case 5: bitmap_clear(out, n); return 0;
    case 6: return bitmap_test(a, n);
    case 7: return bitmap_first(a, nbits);
    case 8: bitmap_not(out, a, nbits); return 0;
    case 9: bitmap_and(out, a, b, nbits); return 0;
    case 10: bitmap_and_not(out, a, b, nbits); return 0;
    case 11: bitmap_or(out, a, b, nbits); return 0;
    case 12: return bitmap_equal(a, b, nbits);
    case 13: return bitmap_and_not_mask_first(a, b, nbits);
    case 14: return bitmap_lsb_first(a, nbits);
    case 15: return bitmap_next(a, n);
    case 16: return bitmap_lsb_next(a, nbits, n);
    default: __builtin_trap();
    }
}

int oracle_bitstring(unsigned int op, uint8_t *map, int nbits, int start, int stop) {
    int found;
    switch (op) {
    case 0: return bitstr_test(map, start) != 0;
    case 1: bitstr_set(map, start); return 0;
    case 2: bitstr_clear(map, start); return 0;
    case 3: bitstr_nset(map, start, stop); return 0;
    case 4: bitstr_nclear(map, start, stop); return 0;
    case 5: bitstr_ffs(map, nbits, &found); return found;
    case 6: bitstr_ffc(map, nbits, &found); return found;
    case 7: bitstr_set_atomic(map, start); return 0;
    case 8: bitstr_clear_atomic(map, start); return 0;
    default: __builtin_trap();
    }
}
