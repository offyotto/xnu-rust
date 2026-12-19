/* Host layout is deliberately not struct ipc_kmsg. Native field/offset
 * callbacks must insulate Rust from these different metadata offsets. */
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include <stdlib.h>
#include <assert.h>
#include <string.h>
#define __BEGIN_DECLS
#define __END_DECLS
#define KERNEL_PRIVATE 1
#define MACRO_BEGIN do {
#define MACRO_END } while (0)
#define __container_of(ptr,type,field) ((type *)((char *)(ptr)-offsetof(type,field)))
#ifndef __clang__
#define __builtin_assume(condition) do { if (!(condition)) __builtin_unreachable(); } while(0)
#endif
#define __queue_element_linkage_invalid(entry) do { (void)(entry); abort(); } while(0)
struct queue_entry { struct queue_entry *next,*prev; };
typedef struct queue_entry *queue_entry_t;
typedef struct queue_entry queue_chain_t;
typedef uint8_t mach_msg_qos_t;
struct ipc_kmsg {
	uint64_t leading_padding[3];
	queue_chain_t ikm_link;
	uint64_t payload_guard[2];
	mach_msg_qos_t ikm_qos_override;
	uint32_t id;
};
typedef struct ipc_kmsg *ipc_kmsg_t;
