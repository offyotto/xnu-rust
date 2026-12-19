/* Original ipc_right.c licenses apply. Native layout, PAC/SMR and lock boundary.
 * Included only by ipc_right.c with CONFIG_XNU_RUST_IPC_RIGHT=1.
 * This gate is a candidate, not an Apple SDK/KDK link or boot verification. */
#include <ipc/ipc_right_rust.h>
#if !defined(XNU_KERNEL_PRIVATE) || !XNU_KERNEL_PRIVATE
#error "Rust IPC rights require native XNU_KERNEL_PRIVATE semantics"
#endif
_Static_assert(sizeof(ipc_entry_bits_t) == 4 && sizeof(mach_port_name_t) == 4 &&
    sizeof(mach_port_type_t) == 4 && sizeof(mach_port_urefs_t) == 4 &&
    sizeof(kern_return_t) == 4 && sizeof(ipc_copyin_op_t) == 2,
    "Rust rights scalar ABI");
_Static_assert(KERN_SUCCESS == 0 && KERN_INVALID_NAME == 15 &&
    KERN_INVALID_TASK == 16 && KERN_INVALID_RIGHT == 17 && KERN_INVALID_CAPABILITY == 20,
    "Rust rights Mach errors");
_Static_assert(MACH_PORT_TYPE_SEND == 0x10000 && MACH_PORT_TYPE_RECEIVE == 0x20000 &&
    MACH_PORT_TYPE_SEND_ONCE == 0x40000 && MACH_PORT_TYPE_PORT_SET == 0x80000 &&
    MACH_PORT_TYPE_DEAD_NAME == 0x100000 && IE_BITS_TYPE_MASK == 0x1f0000 &&
    IE_BITS_PINNED_SEND == 0x400000 && IE_BITS_GEN_MASK == 0xfc000000 &&
    IE_BITS_ROLL_MASK == 0x03000000 && IE_BITS_UREFS_MASK == 0xffff &&
    MACH_PORT_UREFS_MAX == 0xffff && IE_REQ_NONE == 0 && IPC_COPYIN_REASON_NONE == 0 &&
    IPC_COPYIN_KMSG_DESTINATION == 1, "Rust rights constants");

void xnu_ipc_right_smr_enter(void) { smr_ipc_enter(); }
void xnu_ipc_right_smr_leave(void) { smr_ipc_leave(); }
void *xnu_ipc_right_table(void *space) { return smr_entered_load(&((ipc_space_t)space)->is_table); }
void *
xnu_ipc_right_table_entry(void *table, uint32_t index, bool checked)
{
	return checked ? ipc_entry_table_get((ipc_entry_table_t)table, index) :
	       ipc_entry_table_get_nocheck((ipc_entry_table_t)table, index);
}
void *xnu_ipc_right_volatile_object(void *entry) { return ((ipc_entry_t)entry)->ie_volatile_object; }
void xnu_ipc_right_before_lock(void) { os_atomic_barrier_before_lock_acquire(); }
bool xnu_ipc_right_object_lock(void *obj) { return io_lock_allow_invalid((ipc_object_t)obj); }
void xnu_ipc_right_object_unlock(void *obj) { io_unlock((ipc_object_t)obj); }
void xnu_ipc_right_space_lock(void *space) { is_write_lock((ipc_space_t)space); }
void xnu_ipc_right_space_unlock(void *space) { is_write_unlock((ipc_space_t)space); }
bool xnu_ipc_right_space_active(void *space) { return is_active((ipc_space_t)space); }
void *xnu_ipc_right_lookup(void *space, uint32_t name) { return ipc_entry_lookup((ipc_space_t)space, name); }
uint32_t xnu_ipc_right_entry_bits(void *entry) { return ((ipc_entry_t)entry)->ie_bits; }
uint32_t xnu_ipc_right_entry_request(void *entry) { return ((ipc_entry_t)entry)->ie_request; }
void *xnu_ipc_right_entry_object(void *entry) { return ((ipc_entry_t)entry)->ie_object; }
void *xnu_ipc_right_entry_port(void *entry) { return ((ipc_entry_t)entry)->ie_port; }
void *xnu_ipc_right_entry_pset(void *entry) { return ((ipc_entry_t)entry)->ie_pset; }
void *xnu_ipc_right_port_object(void *port) { return ip_to_object((ipc_port_t)port); }
void *xnu_ipc_right_pset_object(void *pset) { return ips_to_object((ipc_pset_t)pset); }
void xnu_ipc_right_set_bits(void *entry, uint32_t bits) { ((ipc_entry_t)entry)->ie_bits = bits; }
void xnu_ipc_right_set_request(void *entry, uint32_t request) { ((ipc_entry_t)entry)->ie_request = request; }
void xnu_ipc_right_clear_object(void *entry) { ((ipc_entry_t)entry)->ie_object = IPC_OBJECT_NULL; }
void xnu_ipc_right_port_lock(void *port) { ip_mq_lock((ipc_port_t)port); }
void xnu_ipc_right_port_unlock(void *port) { ip_mq_unlock((ipc_port_t)port); }
bool xnu_ipc_right_port_active(void *port) { return ip_active((ipc_port_t)port); }
bool xnu_ipc_right_port_valid(void *port) { return IP_VALID((ipc_port_t)port); }
void xnu_ipc_right_port_held(void *port) { ip_mq_lock_held((ipc_port_t)port); (void)port; }
void xnu_ipc_right_require_active(void *port) { require_ip_active((ipc_port_t)port); }
bool xnu_ipc_right_in_space(void *port, void *space) { return ip_in_space((ipc_port_t)port, (ipc_space_t)space); }
uint32_t xnu_ipc_right_receiver_name(void *port) { return ip_get_receiver_name((ipc_port_t)port); }
bool
xnu_ipc_right_hash_lookup(void *space, void *port, uint32_t *name, void **entry)
{
	ipc_entry_t found;
	bool result = ipc_hash_lookup((ipc_space_t)space, ip_to_object((ipc_port_t)port), name, &found);
	if (result) { *entry = found; }
	return result;
}
void
xnu_ipc_right_hash_delete(void *space, void *port, uint32_t name, void *entry)
{
	ipc_hash_delete((ipc_space_t)space, ip_to_object((ipc_port_t)port), name, (ipc_entry_t)entry);
}
void *xnu_ipc_right_cancel(void *port, uint32_t name, uint32_t request) { return ipc_port_request_cancel((ipc_port_t)port, name, request); }
uint32_t xnu_ipc_right_request_type(void *port, uint32_t name, uint32_t request) { return ipc_port_request_type((ipc_port_t)port, name, request); }
uint32_t xnu_ipc_right_send_dec(void *port) { return ip_srights_dec((ipc_port_t)port); }
void xnu_ipc_right_sonce_dec(void *port) { ip_sorights_dec((ipc_port_t)port); }
void xnu_ipc_right_modified(void *space, uint32_t name, void *entry) { ipc_entry_modified((ipc_space_t)space, name, (ipc_entry_t)entry); }
void
xnu_ipc_right_dealloc(void *space, void *port, uint32_t name, void *entry)
{
	ipc_entry_dealloc((ipc_space_t)space, (ipc_object_t)port, name, (ipc_entry_t)entry);
}
void xnu_ipc_right_pset_lock(void *pset) { ips_mq_lock((ipc_pset_t)pset); }
bool xnu_ipc_right_pset_active(void *pset) { return ips_active((ipc_pset_t)pset); }
void xnu_ipc_right_pset_destroy(void *space, void *pset) { ipc_pset_destroy((ipc_space_t)space, (ipc_pset_t)pset); }
void xnu_ipc_right_port_destroy(void *port) { ipc_port_destroy((ipc_port_t)port); }
void xnu_ipc_right_sonce_notify_unlock(void *port) { ipc_notify_send_once_and_unlock((ipc_port_t)port); }
void xnu_ipc_right_release(void *port) { ip_release((ipc_port_t)port); }
void
xnu_ipc_right_no_senders_prepare(void *port, struct xnu_ipc_right_nsenders *out)
{
	ipc_notify_nsenders_t request = ipc_notify_no_senders_prepare((ipc_port_t)port);
	out->port = request.ns_notify;
	out->mscount = request.ns_mscount;
	out->is_kobject = request.ns_is_kobject;
}
void
xnu_ipc_right_no_senders_emit(const struct xnu_ipc_right_nsenders *request)
{
	ipc_notify_nsenders_t native = {
		.ns_notify = request->port, .ns_mscount = request->mscount,
		.ns_is_kobject = request->is_kobject
	};
	ipc_notify_no_senders_emit(native);
}
void xnu_ipc_right_deleted(void *request, uint32_t name) { ipc_notify_port_deleted((ipc_port_t)request, name); }
bool xnu_ipc_right_guarded(void *port) { return ((ipc_port_t)port)->ip_guarded; }
uint64_t xnu_ipc_right_context(void *port) { return ((ipc_port_t)port)->ip_context; }
void xnu_ipc_right_invalid_name(uint32_t name) { mach_port_guard_exception(name, 0, kGUARD_EXC_INVALID_NAME); }
void xnu_ipc_right_guard_destroy(uint32_t name, uint64_t context) { mach_port_guard_exception(name, context, kGUARD_EXC_DESTROY); }
void xnu_ipc_right_guard_pinned(void *space, uint32_t name) { mach_port_guard_exception_pinned((ipc_space_t)space, name, MPG_FLAGS_MOD_REFS_PINNED_DESTROY); }
void
xnu_ipc_right_unreachable(uint32_t operation)
{
	if (operation == 1) { ipc_unreachable("ipc_right_terminate: strange type"); }
	ipc_unreachable("ipc_right_destroy: strange type");
}
