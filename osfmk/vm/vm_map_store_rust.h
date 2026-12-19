/* Copyright (c) 2009 Apple Inc. All rights reserved. See APPLE_LICENSE.
 * Private experimental VM-map ABI. Native C owns every VM object and lock. */
#ifndef _VM_VM_MAP_STORE_RUST_H_
#define _VM_VM_MAP_STORE_RUST_H_

#include <stdint.h>
#include <stddef.h>

#ifndef XNU_USE_RUST_VM_MAP_STORE
#define XNU_USE_RUST_VM_MAP_STORE 0
#endif

/* Never silently opt an unverified pointer-authentication or protected kernel
 * configuration into the candidate. This is not permission to disable those
 * protections. Validate each native configuration before adding support. */
#if XNU_USE_RUST_VM_MAP_STORE && (defined(__arm64e__) || \
    (defined(XNU_MONITOR) && XNU_MONITOR) || (defined(CONFIG_SPTM) && CONFIG_SPTM))
#error "Rust VM map-store protected configuration integration is not verified"
#endif

#ifdef __cplusplus
extern "C" {
#endif

/* Tables are immutable and live throughout the call. Entry/header handles
 * retain C provenance; Rust does not dereference them or infer private layout.
 * The map owner holds its existing lock or unpublished exclusive ownership.
 * Callbacks may not unwind across Rust, retain call-local pointers or reenter
 * the operation. set_prev/header_prev retain native packed-pointer accessors. */
struct xnu_rust_vm_map_store_hooks {
	void *(*next)(void *);
	void *(*prev)(void *);
	uint64_t (*start)(void *);
	uint64_t (*end)(void *);
	void (*set_next)(void *, void *);
	void (*set_prev)(void *, void *);
	void (*set_header_next)(void *, void *);
	void (*set_header_prev)(void *, void *);
	void (*adjust_count)(void *, int32_t);
	void (*set_count)(void *, int32_t);
};

struct xnu_rust_vm_map_tree_hooks {
	void *(*entry)(void *);
	uint64_t (*start)(void *);
	uint64_t (*end)(void *);
	void *(*left)(void *);
	void *(*right)(void *);
};

void xnu_rust_vm_map_init(const struct xnu_rust_vm_map_store_hooks *, void *, void *);
void xnu_rust_vm_map_link(const struct xnu_rust_vm_map_store_hooks *, void *, void *, void *);
void xnu_rust_vm_map_unlink(const struct xnu_rust_vm_map_store_hooks *, void *, void *);
void xnu_rust_vm_map_copy_reset(const struct xnu_rust_vm_map_store_hooks *, void *, void *);
void *xnu_rust_vm_map_first_free(const struct xnu_rust_vm_map_store_hooks *, void *, void *, uint64_t);
/* output is a distinct writable pointer local, inaccessible via callbacks. */
uint32_t xnu_rust_vm_map_lookup(const struct xnu_rust_vm_map_tree_hooks *, void *, void *, uint64_t, void **);

#ifdef __cplusplus
}
#define XNU_VM_MAP_STATIC_ASSERT static_assert
#else
#define XNU_VM_MAP_STATIC_ASSERT _Static_assert
#endif

#if XNU_USE_RUST_VM_MAP_STORE
XNU_VM_MAP_STATIC_ASSERT(sizeof(void *) == 8, "VM map Rust candidate requires 64-bit ABI");
XNU_VM_MAP_STATIC_ASSERT(sizeof(struct xnu_rust_vm_map_store_hooks) == 80, "map hooks size");
XNU_VM_MAP_STATIC_ASSERT(offsetof(struct xnu_rust_vm_map_store_hooks, set_count) == 72, "map hooks offsets");
XNU_VM_MAP_STATIC_ASSERT(sizeof(struct xnu_rust_vm_map_tree_hooks) == 40, "tree hooks size");
XNU_VM_MAP_STATIC_ASSERT(offsetof(struct xnu_rust_vm_map_tree_hooks, right) == 32, "tree hooks offsets");
#endif
#undef XNU_VM_MAP_STATIC_ASSERT
#endif
