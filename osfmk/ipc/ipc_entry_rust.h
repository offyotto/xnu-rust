/*
 * Opt-in Rust IPC namespace adapter. Original ipc_entry.c licenses apply;
 * see APPLE_LICENSE and rust-xnu/crates/xnu-ipc/LICENSES.
 * Kernel structures remain opaque to Rust. These are private bridge records,
 * not user ABI, struct ipc_entry, or struct ipc_space layout declarations.
 */
#ifndef _IPC_IPC_ENTRY_RUST_H_
#define _IPC_IPC_ENTRY_RUST_H_
#include <stdint.h>
#include <stdbool.h>

struct xnu_ipc_entry_snapshot {
	void *object;
	uint32_t bits;
	uint32_t request;
};
struct xnu_ipc_space_state {
	uint32_t count;
	uint32_t free;
	uint32_t hashed;
	uint32_t low_mod;
	uint32_t high_mod;
};

extern uint32_t xnu_rs_ipc_entry_name_mask(uint32_t);
extern uint32_t xnu_rs_ipc_entry_lookup(void *, uint32_t);
extern int32_t xnu_rs_ipc_entries_hold(void *, uint32_t);
extern int32_t xnu_rs_ipc_entry_claim(void *, void *, uint32_t *, uint32_t *);
extern int32_t xnu_rs_ipc_entry_alloc(void *, void *, uint32_t *, uint32_t *);
extern int32_t xnu_rs_ipc_entry_alloc_name(void *, uint32_t, uint32_t *);
extern void xnu_rs_ipc_entry_dealloc(void *, void *, uint32_t);
extern void xnu_rs_ipc_entry_modified(void *, uint32_t);

/* Native side of the bridge, implemented in ipc_entry_rust.inc. */
extern void xnu_ipc_space_lock(void *);
extern void xnu_ipc_space_unlock(void *);
extern bool xnu_ipc_space_active(void *);
extern void xnu_ipc_space_state(void *, struct xnu_ipc_space_state *);
extern uint32_t xnu_ipc_entry_maximum_count(void);
extern bool xnu_ipc_entry_read(void *, uint32_t, struct xnu_ipc_entry_snapshot *);
extern void xnu_ipc_entry_set_bits(void *, uint32_t, uint32_t);
extern void xnu_ipc_entry_set_request(void *, uint32_t, uint32_t);
extern void xnu_ipc_entry_set_object(void *, uint32_t, void *);
extern void xnu_ipc_space_set_free(void *, uint32_t);
extern void xnu_ipc_space_set_modified(void *, uint32_t, uint32_t);
extern uint32_t xnu_ipc_entry_random_roll(void *);
extern void xnu_ipc_entry_check_claim(void *);
extern void xnu_ipc_entry_check_dealloc(void *);
extern void xnu_ipc_space_check_limit(void *);
extern void xnu_ipc_entry_trace(void *, uint32_t, uint32_t);
extern int32_t xnu_ipc_entry_grow(void *, uint32_t);
extern void xnu_ipc_entry_invariant_failure(uint32_t) __attribute__((noreturn));
#endif
