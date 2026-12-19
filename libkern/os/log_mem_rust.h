/* Private candidate ABI. SPDX-License-Identifier: APSL-2.0. */
#ifndef XNU_LOG_MEM_RUST_H
#define XNU_LOG_MEM_RUST_H
#include <stddef.h>
#include <stdint.h>
#if __SIZEOF_POINTER__ != 8
#error "Rust logmem candidate requires the verified LP64 interface"
#endif
#if defined(__arm64e__) || (defined(XNU_RUST_PROTECTED_ABI) && XNU_RUST_PROTECTED_ABI) || (defined(CONFIG_SPTM) && CONFIG_SPTM) || (defined(XNU_MONITOR) && XNU_MONITOR)
#error "Rust logmem authenticated/protected target validation is still open"
#endif
#if defined(__has_feature)
#if __has_feature(ptrauth_calls)
#error "Rust logmem authenticated-call ABI validation is still open"
#endif
#endif
/* This is an ephemeral view, NOT a replacement for logmem_t or its lock layout.
 * Fields are immutable while allocated payloads or allocator operations exist.
 * Counter storage is naturally uint32-aligned and accessed atomically by Rust.
 * Only metadata is exclusively borrowed, and only while the native lock or
 * the caller's external serialization is held. Rust never borrows payloads. */
struct xnu_logmem_view {
	uint8_t *memory;
	uint8_t *bitmap;
	size_t capacity_order;
	size_t minimum_order;
	size_t maximum_order;
	uint32_t *counters[5]; /* allocation, invalid size, full, disabled, free */
};
#ifdef __cplusplus
extern "C" {
#endif
void *xnu_logmem_allocate(void *, const struct xnu_logmem_view *, size_t *, uint32_t);
uint32_t xnu_logmem_release(void *, const struct xnu_logmem_view *, void *, size_t, uint32_t);
/* Real native spinlock operations; implementations live in log_mem.c. */
void xnu_logmem_native_lock(void *);
void xnu_logmem_native_unlock(void *);
#ifdef __cplusplus
}
#endif
#endif
