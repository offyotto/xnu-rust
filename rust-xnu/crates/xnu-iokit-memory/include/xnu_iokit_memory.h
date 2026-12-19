/* Private candidate ABI; no driver KPI or C++ layout changes. APSL-2.0. */
#ifndef XNU_IOKIT_MEMORY_H
#define XNU_IOKIT_MEMORY_H
#ifndef XNU_RUST_IOKIT_MEMORY
#define XNU_RUST_IOKIT_MEMORY 0
#endif
#if XNU_RUST_IOKIT_MEMORY
#if !defined(__LP64__) || !__LP64__
#error "IOKit memory Rust candidate requires 64-bit ABI"
#endif
#if defined(__arm64e__) || (defined(XNU_MONITOR) && XNU_MONITOR) || (defined(CONFIG_SPTM) && CONFIG_SPTM)
#error "IOKit memory Rust protected integration is not verified"
#endif
#if defined(__has_feature)
#if __has_feature(ptrauth_calls)
#error "IOKit memory Rust authenticated integration is not verified"
#endif
#endif
#include <stdint.h>
#ifdef __cplusplus
extern "C" {
#endif
/* All callbacks obey native lifetime/serialization rules and must not unwind.
 * Context and descriptor handles remain opaque. Native methods own and retain
 * objects; Rust does not fabricate a C++ layout or a physical/DMA address.
 * Optional output pointers are writable, naturally aligned uint64_t storage;
 * outputs may alias one another as allowed by the original native entry. */
typedef struct xnu_iokit_multi_ops {
    int32_t (*prepare)(void *, uint32_t, uint32_t);
    int32_t (*complete)(void *, uint32_t, uint32_t);
    uint64_t (*length)(void *, uint32_t);
    uint64_t (*segment)(void *, uint32_t, uint64_t, uint64_t *, uint32_t);
    int32_t (*purgeable)(void *, uint32_t, uint32_t, uint32_t *);
    int32_t (*ownership)(void *, uint32_t, void *, int32_t, uint32_t);
    int32_t (*page_counts)(void *, uint32_t, uint64_t *, uint64_t *, uint64_t *);
    uint64_t (*preparation_id)(void *, uint32_t);
} xnu_iokit_multi_ops;
int32_t xnu_iokit_multi_prepare(void *, uint32_t, uint32_t, const xnu_iokit_multi_ops *);
int32_t xnu_iokit_multi_complete(void *, uint32_t, uint32_t, const xnu_iokit_multi_ops *);
uint64_t xnu_iokit_multi_segment(void *, uint32_t, uint64_t, uint64_t *, uint32_t, const xnu_iokit_multi_ops *);
int32_t xnu_iokit_multi_purgeable(void *, uint32_t, uint32_t, uint32_t *, const xnu_iokit_multi_ops *);
int32_t xnu_iokit_multi_ownership(void *, uint32_t, void *, int32_t, uint32_t, const xnu_iokit_multi_ops *);
int32_t xnu_iokit_multi_page_counts(void *, uint32_t, uint64_t *, uint64_t *, uint64_t *, const xnu_iokit_multi_ops *);
/* 0 = unprepared; 1 = unsupported; 2 = all children ready. Base ID allocation
 * and publication stay native, after this child traversal. */
uint64_t xnu_iokit_multi_preparation(void *, uint32_t, const xnu_iokit_multi_ops *);
typedef uint64_t (*xnu_iokit_segment_fn)(void *, uint64_t, uint64_t *, uint32_t);
uint64_t xnu_iokit_sub_segment(void *, uint64_t, uint64_t, uint64_t, uint64_t *, uint32_t, xnu_iokit_segment_fn);

typedef struct xnu_iokit_dma_set_ops {
    const void *(*memory)(void *);
    uint32_t (*active)(void *);
    int32_t (*complete)(void *);
    int32_t (*clear)(void *);
    int32_t (*install)(void *, const void *);
    int32_t (*prepare)(void *);
} xnu_iokit_dma_set_ops;
int32_t xnu_iokit_dma_set(void *, const void *, uint32_t, const xnu_iokit_dma_set_ops *);
typedef struct xnu_iokit_dma_clear_ops {
    uint32_t (*active)(void *);
    uint32_t (*has_memory)(void *);
    int32_t (*complete)(void *);
    void (*release_memory)(void *);
} xnu_iokit_dma_clear_ops;
int32_t xnu_iokit_dma_clear(void *, uint32_t, const xnu_iokit_dma_clear_ops *);
typedef struct xnu_iokit_dma_complete_ops {
    uint32_t (*active)(void *);
    uint32_t (*decrement)(void *);
    void (*capture_copy)(void *);
    uint32_t (*noncoherent)(void *);
    void (*flush)(void *);
    uint32_t (*cursor)(void *);
    int32_t (*walk)(void *, uint32_t);
    uint32_t (*mapped)(void *);
    int32_t (*unmap)(void *);
    void (*finish)(void *);
} xnu_iokit_dma_complete_ops;
int32_t xnu_iokit_dma_complete(void *, uint32_t, uint32_t, const xnu_iokit_dma_complete_ops *);
#ifdef __cplusplus
}
#endif
#endif /* candidate enabled */
#endif
