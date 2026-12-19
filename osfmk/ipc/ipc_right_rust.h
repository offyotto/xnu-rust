/* Original ipc_right.c licenses apply. See APPLE_LICENSE and xnu-ipc/LICENSES.
 * Private native/Rust contract. No native object or entry layout is exported. */
#ifndef _IPC_IPC_RIGHT_RUST_H_
#define _IPC_IPC_RIGHT_RUST_H_
#include <stdint.h>
#include <stdbool.h>
struct xnu_ipc_right_nsenders {
	void *port;
	uint32_t mscount;
	int32_t is_kobject;
};
extern int32_t xnu_rs_ipc_right_lookup_read(void *, uint32_t, uint32_t *, void **);
extern int32_t xnu_rs_ipc_right_lookup_write(void *, uint32_t, void **);
extern int32_t xnu_rs_ipc_right_lookup_two_write(void *, uint32_t, void **, uint32_t, void **);
extern bool xnu_rs_ipc_right_reverse(void *, void *, uint32_t *, void **);
extern void *xnu_rs_ipc_right_request_cancel(void *, uint32_t, void *);
extern bool xnu_rs_ipc_right_inuse(void *);
extern bool xnu_rs_ipc_right_check(void *, void *, uint32_t, void *, uint16_t);
extern void xnu_rs_ipc_right_terminate(void *, uint32_t, void *);
extern int32_t xnu_rs_ipc_right_destroy(void *, uint32_t, void *);
extern int32_t xnu_rs_ipc_right_info(void *, uint32_t, void *, uint32_t *, uint32_t *);
extern void xnu_ipc_right_smr_enter(void);
extern void xnu_ipc_right_smr_leave(void);
extern void * xnu_ipc_right_table(void * space);
extern void * xnu_ipc_right_table_entry(void * table, uint32_t index, bool checked);
extern void * xnu_ipc_right_volatile_object(void * entry);
extern void xnu_ipc_right_before_lock(void);
extern bool xnu_ipc_right_object_lock(void * object);
extern void xnu_ipc_right_object_unlock(void * object);
extern void xnu_ipc_right_space_lock(void * space);
extern void xnu_ipc_right_space_unlock(void * space);
extern bool xnu_ipc_right_space_active(void * space);
extern void * xnu_ipc_right_lookup(void * space, uint32_t name);
extern uint32_t xnu_ipc_right_entry_bits(void * entry);
extern uint32_t xnu_ipc_right_entry_request(void * entry);
extern void * xnu_ipc_right_entry_object(void * entry);
extern void xnu_ipc_right_set_bits(void * entry, uint32_t bits);
extern void xnu_ipc_right_set_request(void * entry, uint32_t request);
extern void xnu_ipc_right_clear_object(void * entry);
extern void xnu_ipc_right_port_lock(void * port);
extern void xnu_ipc_right_port_unlock(void * port);
extern bool xnu_ipc_right_port_active(void * port);
extern bool xnu_ipc_right_port_valid(void * port);
extern void xnu_ipc_right_port_held(void * port);
extern void xnu_ipc_right_require_active(void * port);
extern bool xnu_ipc_right_in_space(void * port, void * space);
extern uint32_t xnu_ipc_right_receiver_name(void * port);
extern bool xnu_ipc_right_hash_lookup(void * space, void * port, uint32_t * name, void ** entry);
extern void xnu_ipc_right_hash_delete(void * space, void * port, uint32_t name, void * entry);
extern void * xnu_ipc_right_cancel(void * port, uint32_t name, uint32_t request);
extern uint32_t xnu_ipc_right_request_type(void * port, uint32_t name, uint32_t request);
extern uint32_t xnu_ipc_right_send_dec(void * port);
extern void xnu_ipc_right_sonce_dec(void * port);
extern void xnu_ipc_right_modified(void * space, uint32_t name, void * entry);
extern void xnu_ipc_right_dealloc(void * space, void * port, uint32_t name, void * entry);
extern void xnu_ipc_right_pset_lock(void * pset);
extern bool xnu_ipc_right_pset_active(void * pset);
extern void xnu_ipc_right_pset_destroy(void * space, void * pset);
extern void xnu_ipc_right_port_destroy(void * port);
extern void xnu_ipc_right_sonce_notify_unlock(void * port);
extern void xnu_ipc_right_release(void * port);
extern void xnu_ipc_right_no_senders_prepare(void * port, struct xnu_ipc_right_nsenders * request);
extern void xnu_ipc_right_no_senders_emit(const struct xnu_ipc_right_nsenders * request);
extern void xnu_ipc_right_deleted(void * request, uint32_t name);
extern bool xnu_ipc_right_guarded(void * port);
extern uint64_t xnu_ipc_right_context(void * port);
extern void xnu_ipc_right_invalid_name(uint32_t name);
extern void xnu_ipc_right_guard_destroy(uint32_t name, uint64_t context);
extern void xnu_ipc_right_guard_pinned(void * space, uint32_t name);
extern void xnu_ipc_right_unreachable(uint32_t operation) __attribute__((noreturn));
extern void *xnu_ipc_right_entry_port(void *);
extern void *xnu_ipc_right_entry_pset(void *);
extern void *xnu_ipc_right_port_object(void *);
extern void *xnu_ipc_right_pset_object(void *);
#endif
