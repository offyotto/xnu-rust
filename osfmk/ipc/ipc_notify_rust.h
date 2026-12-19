/* Private bridge; original ipc_notify.{c,h} licenses apply. */
#ifndef _IPC_IPC_NOTIFY_RUST_H_
#define _IPC_IPC_NOTIFY_RUST_H_
#include <stdint.h>
#include <stdbool.h>
extern void xnu_rs_ipc_notify_message(void *, uint32_t, uint32_t);
extern void xnu_rs_ipc_notify_port_destroyed(void *, void *);
extern void xnu_rs_ipc_notify_prepare(void *, void **, uint32_t *, int32_t *);
extern void xnu_rs_ipc_notify_kobject(void *, uint32_t);
extern void xnu_rs_ipc_notify_emit(void *, uint32_t, int32_t);
extern void xnu_rs_ipc_notify_send_once_unlock(void *);
extern bool xnu_ipc_notify_active(void * port);
extern void xnu_ipc_notify_release_sonce(void * port);
extern void xnu_ipc_notify_mach_dead_name(void * port, uint32_t name);
extern void xnu_ipc_notify_mach_send_possible(void * port, uint32_t name);
extern void xnu_ipc_notify_mach_port_deleted(void * port, uint32_t name);
extern void xnu_ipc_notify_mach_no_senders(void * port, uint32_t count);
extern void xnu_ipc_notify_mach_port_destroyed(void * port, void * right);
extern uint32_t xnu_ipc_notify_type(void * port);
extern void xnu_ipc_notify_lock_held(void * port);
extern bool xnu_ipc_notify_is_kobject(uint32_t kind);
extern bool xnu_ipc_notify_policy(uint32_t kind);
extern void xnu_ipc_notify_require_policy(uint32_t kind);
extern void xnu_ipc_notify_reference(void * port);
extern void * xnu_ipc_notify_get_request(void * port);
extern void xnu_ipc_notify_clear_request(void * port);
extern uint32_t xnu_ipc_notify_count(void * port);
extern void xnu_ipc_notify_kobject_no_senders(void * port, uint32_t count);
extern void xnu_ipc_notify_release(void * port);
extern void xnu_ipc_notify_clear_reply(void * port);
extern void xnu_ipc_notify_release_sonce_unlock(void * port);
extern bool xnu_ipc_notify_kernel_space(void * port);
extern bool xnu_ipc_notify_kernel_full(void * port);
extern void xnu_ipc_notify_kobject_sonce_unlock(void * port);
extern void xnu_ipc_notify_unlock(void * port);
extern void xnu_ipc_notify_mach_send_once(void * port);
#endif
