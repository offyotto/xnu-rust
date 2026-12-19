/* Original ipc_notify.c licenses apply. Included only when native Rust gate
 * selected. Kernel layout/locks/MIG and kobject callbacks stay native. */
#include <ipc/ipc_notify_rust.h>
_Static_assert(sizeof(mach_port_name_t) == 4 && sizeof(mach_port_mscount_t) == 4 &&
    sizeof(boolean_t) == 4, "Rust notification scalar ABI");
bool xnu_ipc_notify_active(void *port) { return ip_active((ipc_port_t)port); }
void xnu_ipc_notify_release_sonce(void *port) { ipc_port_release_sonce((ipc_port_t)port); }
void xnu_ipc_notify_mach_dead_name(void *port, uint32_t name) { (void)mach_notify_dead_name((ipc_port_t)port, name); }
void xnu_ipc_notify_mach_send_possible(void *port, uint32_t name) { (void)mach_notify_send_possible((ipc_port_t)port, name); }
void xnu_ipc_notify_mach_port_deleted(void *port, uint32_t name) { (void)mach_notify_port_deleted((ipc_port_t)port, name); }
void xnu_ipc_notify_mach_no_senders(void *port, uint32_t count) { (void)mach_notify_no_senders((ipc_port_t)port, count); }
void xnu_ipc_notify_mach_port_destroyed(void *port, void *right) { (void)mach_notify_port_destroyed((ipc_port_t)port, (ipc_port_t)right); }
uint32_t xnu_ipc_notify_type(void *port) { return ip_type((ipc_port_t)port); }
void xnu_ipc_notify_lock_held(void *port) { ip_mq_lock_held((ipc_port_t)port); (void)port; }
bool xnu_ipc_notify_is_kobject(uint32_t type) { return io_is_kobject_type((ipc_object_type_t)type); }
bool xnu_ipc_notify_policy(uint32_t type) { return ipc_policy((ipc_object_type_t)type)->pol_notif_no_senders; }
void xnu_ipc_notify_require_policy(uint32_t type) { ipc_release_assert(ipc_policy((ipc_object_type_t)type)->pol_notif_no_senders); }
void xnu_ipc_notify_reference(void *port) { ip_reference((ipc_port_t)port); }
void *xnu_ipc_notify_get_request(void *port) { return ((ipc_port_t)port)->ip_nsrequest; }
void xnu_ipc_notify_clear_request(void *port) { ((ipc_port_t)port)->ip_nsrequest = IP_NULL; }
uint32_t xnu_ipc_notify_count(void *port) { return ((ipc_port_t)port)->ip_mscount; }
void xnu_ipc_notify_kobject_no_senders(void *port, uint32_t count) { ipc_policy((ipc_port_t)port)->pol_kobject_no_senders((ipc_port_t)port, count); }
void xnu_ipc_notify_release(void *port) { ip_release((ipc_port_t)port); }
void xnu_ipc_notify_clear_reply(void *port) { ((ipc_port_t)port)->ip_reply_context = 0; }
void xnu_ipc_notify_release_sonce_unlock(void *port) { ipc_port_release_sonce_and_unlock((ipc_port_t)port); }
bool xnu_ipc_notify_kernel_space(void *port) { return ip_in_space((ipc_port_t)port, ipc_space_kernel); }
bool xnu_ipc_notify_kernel_full(void *port) { return ip_full_kernel((ipc_port_t)port); }
void xnu_ipc_notify_kobject_sonce_unlock(void *port) { ipc_kobject_notify_send_once_and_unlock((ipc_port_t)port); }
void xnu_ipc_notify_unlock(void *port) { ip_mq_unlock((ipc_port_t)port); }
void xnu_ipc_notify_mach_send_once(void *port) { (void)mach_notify_send_once((ipc_port_t)port); }

void ipc_notify_dead_name(ipc_port_t port, mach_port_name_t name) { xnu_rs_ipc_notify_message(port, name, 0); }
void ipc_notify_send_possible(ipc_port_t port, mach_port_name_t name) { xnu_rs_ipc_notify_message(port, name, 1); }
void ipc_notify_port_deleted(ipc_port_t port, mach_port_name_t name) { xnu_rs_ipc_notify_message(port, name, 2); }
void ipc_notify_port_destroyed(ipc_port_t port, ipc_port_t right) { xnu_rs_ipc_notify_port_destroyed(port, right); }
ipc_notify_nsenders_t
ipc_notify_no_senders_prepare(ipc_port_t port)
{
    ipc_notify_nsenders_t request = { };
    void *notify;
    int32_t kind;
    xnu_rs_ipc_notify_prepare(port, &notify, &request.ns_mscount, &kind);
    request.ns_notify = (ipc_port_t)notify;
    request.ns_is_kobject = kind;
    return request;
}
void ipc_notify_no_senders_mqueue(ipc_port_t port, mach_port_mscount_t count) { xnu_rs_ipc_notify_message(port, count, 3); }
void ipc_notify_no_senders_kobject(ipc_port_t port, mach_port_mscount_t count) { xnu_rs_ipc_notify_kobject(port, count); }
void ipc_notify_send_once_and_unlock(ipc_port_t port) { xnu_rs_ipc_notify_send_once_unlock(port); }
