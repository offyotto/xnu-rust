#ifndef XNU_BLIST_HOST_MALLOC
#define XNU_BLIST_HOST_MALLOC
#define Z_ZERO 0
#define Z_WAITOK 0
/* calloc makes otherwise-indeterminate spare metadata deterministic. The
 * original algorithm and its reachable/validity semantics are unchanged. */
static void *oracle_backing_alloc(size_t n) {
    void *p = calloc(1, n);
    if (!p) abort();
    return p;
}
#define kalloc_type(type, flags) ((type *)oracle_backing_alloc(sizeof(type)))
#define kalloc_data(size, flags) oracle_backing_alloc(size)
#define kfree_data(pointer, size) free(pointer)
#define kfree_type(type, pointer) free(pointer)
#endif
