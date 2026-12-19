/* Private candidate ABI. No C++ class layout, vtable or public KPI changes.
 * APSL-2.0; see ../NOTICE and repository APPLE_LICENSE. */
#ifndef XNU_IOKIT_RUNTIME_H
#define XNU_IOKIT_RUNTIME_H

/* Authenticated callback ABI has not been verified with Rust. Do not let
 * accidental flag activation silently remove that platform defense. */
#if defined(__arm64e__)
#error "Rust IOKit candidate: arm64e callback ABI verification gate is open"
#elif defined(__has_feature)
#if __has_feature(ptrauth_calls)
#error "Rust IOKit candidate: authenticated callback ABI verification gate is open"
#endif
#endif
#include <stdint.h>
#ifdef __cplusplus
extern "C" {
#endif

/* count points at the live, naturally aligned OSObject retainCount. All
 * concurrent accesses must be atomic. No function owns/extends its lifetime.
 * collection and debug are boolean flags; no function pointer or tag is
 * reinterpreted by Rust. */
enum {
    XNU_IOKIT_RETAIN_FREED = 0,
    XNU_IOKIT_RETAIN_OK = 1,
    XNU_IOKIT_RETAIN_PEGGED = 2,
    XNU_IOKIT_RELEASE_NONE = 0,
    XNU_IOKIT_RELEASE_FREE = 1,
    XNU_IOKIT_RELEASE_PEGGED = 2,
    XNU_IOKIT_RELEASE_CORRUPT = 3
};
uint32_t xnu_iokit_object_count(const uint32_t *count);
uint32_t xnu_iokit_object_try_retain(uint32_t *count, uint32_t collection, uint32_t debug);
uint32_t xnu_iokit_object_release(uint32_t *count, uint32_t collection, int32_t when, uint32_t debug);

/* Callbacks must not unwind and must obey their upstream C++ ownership and
 * locking contracts. These structs are private, not exported driver ABI.
 * lookup borrows; copy_property returns an owned reference; equal borrows.
 * Rust never dereferences an opaque object or fabricates C++ layout. */
typedef struct xnu_iokit_property_ops {
    const void *(*lookup)(void *context);
    void *(*copy_property)(void *context);
    uint32_t (*equal)(const void *value, const void *property);
    void (*release)(void *object);
} xnu_iokit_property_ops;
uint32_t xnu_iokit_compare_property(void *context, const xnu_iokit_property_ops *ops);

/* create_iterator returns an owned iterator or NULL; next_string borrows an
 * OSString or returns NULL for either end or a non-string (original contract).
 * compare invokes the public virtual IOService::compareProperty overload.
 * keys is consumed only when matching_present != 0 AND keys != NULL. */
typedef struct xnu_iokit_properties_ops {
    void *(*create_iterator)(void *context);
    const void *(*next_string)(void *iterator);
    uint32_t (*compare)(void *context, const void *key);
    void (*release)(void *object);
} xnu_iokit_properties_ops;
uint32_t xnu_iokit_compare_properties(uint32_t matching_present, void *keys,
    void *context, const xnu_iokit_properties_ops *ops);
#ifdef __cplusplus
}
#endif
#endif
