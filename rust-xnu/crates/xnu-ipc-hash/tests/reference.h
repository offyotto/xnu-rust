/* Host-only layout/allocator shims. Algorithm comes from pinned ipc_hash.c. */
#include <assert.h>
#include <stddef.h>
#include <stdint.h>
#define __assert_only
#define FALSE 0
#define TRUE 1
#define MACH_PORT_NULL 0
#define IPC_OBJECT_NULL 0
#define IE_NULL 0
#define ipc_hash_lookup xnu15_reference_ipc_hash_lookup
#define ipc_hash_insert xnu15_reference_ipc_hash_insert
#define ipc_hash_delete xnu15_reference_ipc_hash_delete
#define ipc_hash_table_lookup xnu15_reference_ipc_hash_table_lookup
#define ipc_hash_table_insert xnu15_reference_ipc_hash_table_insert
#define ipc_hash_table_delete xnu15_reference_ipc_hash_table_delete
typedef int boolean_t;
typedef void *ipc_object_t;
typedef uint32_t mach_port_name_t;
typedef uint32_t mach_port_index_t;
typedef uint32_t ipc_entry_num_t;
struct ipc_entry {
    ipc_object_t ie_object;
    uint32_t ie_bits;
    uint32_t ie_request;
    uint32_t ie_dist;
    uint32_t ie_index;
};
typedef struct ipc_entry *ipc_entry_t;
struct table { ipc_entry_t base; uint32_t count; };
typedef struct table *ipc_entry_table_t;
struct space { struct table table; uint32_t is_table_hashed; };
typedef struct space *ipc_space_t;
static ipc_entry_t ipc_entry_table_base(ipc_entry_table_t table) { return table->base; }
static uint32_t ipc_entry_table_count(ipc_entry_table_t table) { return table->count; }
static ipc_entry_table_t is_active_table(ipc_space_t space) { return &space->table; }
boolean_t ipc_hash_table_lookup(ipc_entry_table_t, ipc_object_t, mach_port_name_t *, ipc_entry_t *);
void ipc_hash_table_insert(ipc_entry_table_t, ipc_object_t, mach_port_index_t, ipc_entry_t);
void ipc_hash_table_delete(ipc_entry_table_t, ipc_object_t, mach_port_index_t, ipc_entry_t);
