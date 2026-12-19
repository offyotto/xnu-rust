/*
 * Native boundary for the Rust IPC namespace-entry implementation.
 * Included only by ipc_entry.c with CONFIG_XNU_RUST_IPC_ENTRY=1.
 * Original ipc_entry.c licenses apply; see APPLE_LICENSE and the crate LICENSES.
 *
 * No kernel structure offsets/PAC stripping/lock emulation are used in Rust.
 * Compile/link validation against the Apple SDK and arm64e is still required
 * before enabling this gate in a shipping kernel. Default remains pinned C.
 */
#include <ipc/ipc_entry_rust.h>

_Static_assert(sizeof(mach_port_name_t) == sizeof(uint32_t), "Mach name ABI");
_Static_assert(sizeof(ipc_entry_bits_t) == sizeof(uint32_t), "IPC entry bits ABI");
_Static_assert(sizeof(ipc_table_elems_t) == sizeof(uint32_t), "IPC table count ABI");
_Static_assert(sizeof(kern_return_t) == sizeof(int32_t), "Mach error ABI");
_Static_assert(KERN_SUCCESS == 0 && KERN_NO_SPACE == 3 && KERN_FAILURE == 5 &&
    KERN_RESOURCE_SHORTAGE == 6 && KERN_INVALID_TASK == 16 && KERN_INVALID_VALUE == 18,
    "Rust Mach error constants must match the native ABI");

void xnu_ipc_space_lock(void *p) { is_write_lock((ipc_space_t)p); }
void xnu_ipc_space_unlock(void *p) { is_write_unlock((ipc_space_t)p); }
bool xnu_ipc_space_active(void *p) { return is_active((ipc_space_t)p); }
uint32_t xnu_ipc_entry_maximum_count(void) { return ipc_entry_table_count_max(); }
void
xnu_ipc_space_state(void *p, struct xnu_ipc_space_state *out)
{
	ipc_space_t space = p;
	out->count = ipc_entry_table_count(is_active_table(space));
	out->free = space->is_table_free;
	out->hashed = space->is_table_hashed;
	out->low_mod = space->is_low_mod;
	out->high_mod = space->is_high_mod;
}
bool
xnu_ipc_entry_read(void *p, uint32_t index, struct xnu_ipc_entry_snapshot *out)
{
	ipc_entry_t entry = ipc_entry_table_get(is_active_table((ipc_space_t)p), index);
	if (!entry) { return false; }
	/* Entry zero overlays ie_self, signed with a DIFFERENT discriminator.
	 * It is only the freelist head, never an object capability. Do not load
	 * that union member as ie_object even when Rust will ignore the value. */
	out->object = index ? entry->ie_object : IPC_OBJECT_NULL;
	out->bits = entry->ie_bits;
	out->request = entry->ie_request;
	return true;
}
void
xnu_ipc_entry_set_bits(void *p, uint32_t index, uint32_t bits)
{
	ipc_entry_t entry = ipc_entry_table_get(is_active_table((ipc_space_t)p), index);
	assert(entry);
	entry->ie_bits = bits;
}
void
xnu_ipc_entry_set_request(void *p, uint32_t index, uint32_t request)
{
	ipc_entry_t entry = ipc_entry_table_get(is_active_table((ipc_space_t)p), index);
	assert(entry);
	entry->ie_request = request;
}
void
xnu_ipc_entry_set_object(void *p, uint32_t index, void *object)
{
	ipc_entry_t entry = ipc_entry_table_get(is_active_table((ipc_space_t)p), index);
	assert(entry);
	/* Assignment through the native declaration preserves its PAC qualifier. */
	entry->ie_object = (ipc_object_t)object;
}
void xnu_ipc_space_set_free(void *p, uint32_t value) { ((ipc_space_t)p)->is_table_free = value; }
void
xnu_ipc_space_set_modified(void *p, uint32_t low, uint32_t high)
{
	ipc_space_t space = p;
	space->is_low_mod = low;
	space->is_high_mod = high;
}
uint32_t
xnu_ipc_entry_random_roll(void *p)
{
	ipc_space_t space = p;
	return random_bool_gen_bits(&space->is_prng, space->is_entropy,
	           IS_ENTROPY_CNT, IE_BITS_ROLL_BITS);
}
void
xnu_ipc_entry_check_claim(void *object)
{
	if (object && waitq_valid(io_waitq((ipc_object_t)object))) {
		assert(waitq_held(io_waitq((ipc_object_t)object)));
	}
}
void
xnu_ipc_entry_check_dealloc(void *object)
{
	if (object) { io_lock_held((ipc_object_t)object); }
}
void
xnu_ipc_space_check_limit(void *p)
{
#if CONFIG_PROC_RESOURCE_LIMITS
	ipc_space_check_limit_exceeded((ipc_space_t)p);
#else
	(void)p;
#endif
}
void
xnu_ipc_entry_trace(void *p, uint32_t name, uint32_t bits)
{
	ipc_space_t space = p;
	KERNEL_DEBUG_CONSTANT(
		MACHDBG_CODE(DBG_MACH_IPC, MACH_IPC_PORT_ENTRY_MODIFY) | DBG_FUNC_NONE,
		space->is_task ? task_pid(space->is_task) : 0, name, bits, 0, 0);
	/* Some release configurations compile out the trace arguments entirely. */
	(void)space; (void)name; (void)bits;
}
int32_t
xnu_ipc_entry_grow(void *p, uint32_t target)
{
	return ipc_entry_grow_table((ipc_space_t)p, target);
}
void
xnu_ipc_entry_invariant_failure(uint32_t reason)
{
	panic("Rust ipc_entry invariant %u", reason);
}

mach_port_name_t ipc_entry_name_mask(mach_port_name_t name) { return xnu_rs_ipc_entry_name_mask(name); }
ipc_entry_t
ipc_entry_lookup(ipc_space_t space, mach_port_name_t name)
{
	uint32_t index = xnu_rs_ipc_entry_lookup(space, name);
	return index ? ipc_entry_table_get(is_active_table(space), index) : IE_NULL;
}
kern_return_t
ipc_entries_hold(ipc_space_t space, uint32_t needed)
{
	return xnu_rs_ipc_entries_hold(space, needed);
}
kern_return_t
ipc_entry_claim(ipc_space_t space, ipc_object_t object,
    mach_port_name_t *namep, ipc_entry_t *entryp)
{
	uint32_t index;
	kern_return_t result = xnu_rs_ipc_entry_claim(space, object, namep, &index);
	if (result == KERN_SUCCESS) { *entryp = ipc_entry_table_get(is_active_table(space), index); }
	return result;
}
kern_return_t
ipc_entry_alloc(ipc_space_t space, ipc_object_t object,
    mach_port_name_t *namep, ipc_entry_t *entryp)
{
	uint32_t index;
	kern_return_t result = xnu_rs_ipc_entry_alloc(space, object, namep, &index);
	if (result == KERN_SUCCESS) { *entryp = ipc_entry_table_get(is_active_table(space), index); }
	return result;
}
kern_return_t
ipc_entry_alloc_name(ipc_space_t space, mach_port_name_t name, ipc_entry_t *entryp)
{
	uint32_t index;
	kern_return_t result = xnu_rs_ipc_entry_alloc_name(space, name, &index);
	if (result == KERN_SUCCESS) { *entryp = ipc_entry_table_get(is_active_table(space), index); }
	return result;
}
void
ipc_entry_dealloc(ipc_space_t space, ipc_object_t object, mach_port_name_t name, ipc_entry_t entry)
{
	assert(entry == ipc_entry_table_get(is_active_table(space), MACH_PORT_INDEX(name)));
	(void)entry;
	xnu_rs_ipc_entry_dealloc(space, object, name);
}
void
ipc_entry_modified(ipc_space_t space, mach_port_name_t name, __assert_only ipc_entry_t entry)
{
	assert(entry == ipc_entry_table_get(is_active_table(space), MACH_PORT_INDEX(name)));
	(void)entry;
	xnu_rs_ipc_entry_modified(space, name);
}
