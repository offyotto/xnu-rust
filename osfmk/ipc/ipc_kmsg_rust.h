/* Private Rust kmsg queue boundary; see APPLE_LICENSE and crate LICENSES. */
#ifndef _IPC_IPC_KMSG_RUST_H_
#define _IPC_IPC_KMSG_RUST_H_
#include <stdint.h>
#include <stdbool.h>
struct queue_entry;
extern int32_t xnu_rs_ipc_circle_enqueue(struct queue_entry **, struct queue_entry *);
extern int32_t xnu_rs_ipc_circle_dequeue(struct queue_entry **, struct queue_entry *);
extern int32_t xnu_rs_ipc_circle_concat(struct queue_entry **, struct queue_entry **);
extern bool xnu_rs_ipc_kmsg_enqueue_qos(void *, void *);
extern bool xnu_rs_ipc_kmsg_override_qos(void *, void *, uint8_t);
extern bool xnu_ipc_kmsg_enqueue_native(void *, void *);
extern void *xnu_ipc_kmsg_first_native(void *);
extern void *xnu_ipc_kmsg_previous_native(void *);
extern uint8_t xnu_ipc_kmsg_qos_native(void *);
extern void xnu_ipc_kmsg_set_qos_native(void *, uint8_t);
extern bool ipc_kmsg_queue_concat_rust(ipc_kmsg_queue_t, ipc_kmsg_queue_t);
#endif
