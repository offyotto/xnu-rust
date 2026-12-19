/* Rust ABI adapters for pinned XNU kernel sort/search entry points.
 * The original implementation definitions must not also be linked. */
#ifndef XNU_RUST_SORT_H
#define XNU_RUST_SORT_H
#include <stddef.h>
#ifdef __cplusplus
extern "C" {
#endif
/* Comparators must not mutate records, retain pointers or unwind. */
typedef int (*xnu_sort_compare_fn)(const void *, const void *);
void qsort(void *, size_t, size_t, xnu_sort_compare_fn);
void kx_qsort(void *, size_t, size_t, xnu_sort_compare_fn);
/* Include this header in kernel contexts, not alongside host stdlib.h, whose
 * historical bsearch return type is non-const. */
const void *bsearch(const void *, const void *, size_t, size_t, xnu_sort_compare_fn);
#ifdef __cplusplus
}
#endif
#endif
