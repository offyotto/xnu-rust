/* Copyright (c) 2013-2023 Apple Inc. All rights reserved.
 * See APPLE_LICENSE for the Apple Public Source License Version 2.0.
 * Explicit experimental ABI, private to vm_compressor_pager.c. */
#ifndef _VM_COMPRESSOR_PAGER_RUST_H_
#define _VM_COMPRESSOR_PAGER_RUST_H_

#include <stdint.h>

/* No private VM struct layout crosses this boundary. Slots and pagers remain
 * opaque C-owned handles. Callers retain all original lifetime/locking duties.
 * All output pointers are distinct and cannot be reached through callbacks.
 * No callback may unwind across Rust. Target function-pointer ABI (especially
 * arm64e), panic policy and final kernel linkage must be separately verified. */
struct xnu_rust_vm_pager_hooks {
	void *(*lookup)(void *, int32_t, uint64_t);
	uint32_t (*slot_count)(void *);
	uint32_t (*occupied)(void *);
	uint32_t (*compressed)(void *);
	int32_t (*read)(uint32_t, void *, uint32_t);
	int32_t (*write)(uint32_t, void *, void **, char *, uint32_t);
	int32_t (*free)(void *, uint32_t);
	void (*triage)(uint32_t, int32_t);
	void (*assert_dont_block)(uint32_t);
};

int32_t xnu_rust_vm_pager_query(const struct xnu_rust_vm_pager_hooks *, void *,
    uint64_t, uint32_t);
int32_t xnu_rust_vm_pager_get(const struct xnu_rust_vm_pager_hooks *, void *,
    uint64_t, uint32_t, uint32_t, uint32_t, int32_t *, int32_t *);
int32_t xnu_rust_vm_pager_put(const struct xnu_rust_vm_pager_hooks *, void *,
    uint64_t, uint32_t, uint32_t, uint32_t, void **, char *, int32_t *, int32_t *);
#endif
