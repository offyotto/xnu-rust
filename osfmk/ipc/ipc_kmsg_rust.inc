/*
 * Included only under CONFIG_XNU_RUST_IPC_KMSG_QUEUE in ipc_kmsg.c.
 * Original ipc_kmsg.c / circle_queue.h licenses apply. Only queue/QoS
 * mechanics move; all message checks, rights, signatures and locks stay native.
 */
#include <ipc/ipc_kmsg_rust.h>
#if !KERNEL_PRIVATE
#error "Rust IPC kmsg queue adapter requires native kernel linkage traps and cleanup"
#endif

_Static_assert(sizeof(struct queue_entry) == 2 * sizeof(void *), "Rust link size");
_Static_assert(_Alignof(struct queue_entry) == _Alignof(void *), "Rust link alignment");
_Static_assert(offsetof(struct queue_entry, next) == 0, "Rust next offset");
_Static_assert(offsetof(struct queue_entry, prev) == sizeof(void *), "Rust prev offset");
_Static_assert(sizeof(mach_msg_qos_t) == sizeof(uint8_t), "Rust message QoS ABI");

bool
ipc_kmsg_enqueue_rust(ipc_kmsg_queue_t queue, ipc_kmsg_t kmsg)
{
	int32_t result = xnu_rs_ipc_circle_enqueue(&queue->head, &kmsg->ikm_link);
	if (result < 0) {
		queue_entry_t bad = queue->head ? queue->head->prev : &kmsg->ikm_link;
		__queue_element_linkage_invalid(bad);
	}
	return result != 0;
}
void
ipc_kmsg_rmqueue_rust(ipc_kmsg_queue_t queue, ipc_kmsg_t kmsg)
{
	if (xnu_rs_ipc_circle_dequeue(&queue->head, &kmsg->ikm_link) < 0) {
		__queue_element_linkage_invalid(&kmsg->ikm_link);
	}
}
bool
ipc_kmsg_queue_concat_rust(ipc_kmsg_queue_t destination, ipc_kmsg_queue_t source)
{
	int32_t result = xnu_rs_ipc_circle_concat(&destination->head, &source->head);
	if (result < 0) {
		/* Preserve the source's invalid-link trap diagnostic address. */
		queue_entry_t bad = source->head;
		if (bad && bad->prev && bad->prev->next == bad) {
			bad = destination->head;
		}
		__queue_element_linkage_invalid(bad);
	}
	return result != 0;
}
bool
xnu_ipc_kmsg_enqueue_native(void *queue, void *message)
{
	return ipc_kmsg_enqueue((ipc_kmsg_queue_t)queue, (ipc_kmsg_t)message);
}
void *xnu_ipc_kmsg_first_native(void *queue) { return ipc_kmsg_queue_first((ipc_kmsg_queue_t)queue); }
void *
xnu_ipc_kmsg_previous_native(void *message)
{
	return ipc_kmsg_queue_element(((ipc_kmsg_t)message)->ikm_link.prev);
}
uint8_t xnu_ipc_kmsg_qos_native(void *message) { return ((ipc_kmsg_t)message)->ikm_qos_override; }
void xnu_ipc_kmsg_set_qos_native(void *message, uint8_t qos) { ((ipc_kmsg_t)message)->ikm_qos_override = qos; }
bool
ipc_kmsg_enqueue_qos(ipc_kmsg_queue_t queue, ipc_kmsg_t kmsg)
{
	return xnu_rs_ipc_kmsg_enqueue_qos(queue, kmsg);
}
bool
ipc_kmsg_override_qos(ipc_kmsg_queue_t queue, ipc_kmsg_t kmsg, mach_msg_qos_t qos)
{
	return xnu_rs_ipc_kmsg_override_qos(queue, kmsg, qos);
}
