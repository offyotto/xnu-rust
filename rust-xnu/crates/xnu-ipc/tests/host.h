/* Host contract model only. Entry algorithms are extracted from pinned XNU.
 * This does not emulate PAC, SMR, a real waitq, or XNU allocation scheduling. */
#include <assert.h>
#include <stdint.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdlib.h>
#include <string.h>
#include <stdarg.h>
#define __assert_only
#define __improbable(x) (x)
#ifndef CONFIG_PROC_RESOURCE_LIMITS
#define CONFIG_PROC_RESOURCE_LIMITS 1
#endif
#define MACH_PORT_TYPE_NONE 0
#define IE_NULL NULL
#define IPC_OBJECT_NULL NULL
#define IS_ENTROPY_CNT 1
#define ITS_SIZE_NONE UINT32_MAX
#define os_add_overflow(a,b,out) __builtin_add_overflow(a,b,out)
#define HOST_CAPACITY 128

typedef uint32_t mach_port_name_t;
typedef uint32_t mach_port_index_t;
typedef uint32_t mach_port_gen_t;
typedef uint32_t ipc_entry_bits_t;
typedef uint32_t ipc_table_elems_t;
typedef int32_t kern_return_t;
typedef void *ipc_object_t;
struct ipc_entry {
	ipc_object_t ie_object;
	uint32_t ie_bits;
	uint32_t ie_request;
	uint32_t ie_dist;
	uint32_t ie_index;
};
#define ie_next ie_request
typedef struct ipc_entry *ipc_entry_t;
struct table { struct ipc_entry entries[HOST_CAPACITY]; uint32_t count; };
typedef struct table *ipc_entry_table_t;
struct prng { uint32_t state; uint32_t calls; };
struct space {
	struct table table;
	uint32_t is_table_hashed, is_table_free, is_low_mod, is_high_mod;
	uint32_t is_entropy[1];
	struct prng is_prng;
	uint32_t is_task;
	uint32_t active, locked, locks, unlocks, limits, grows, grow_mode;
	uint32_t traces, last_name, last_bits, last_pid;
	uint64_t trace_digest;
};
typedef struct space *ipc_space_t;
static inline ipc_entry_table_t is_active_table(ipc_space_t s) { assert(s->active); return &s->table; }
static inline uint32_t ipc_entry_table_count(ipc_entry_table_t t) { return t->count; }
static inline ipc_entry_t ipc_entry_table_base(ipc_entry_table_t t) { return t->entries; }
static inline ipc_entry_t ipc_entry_table_get(ipc_entry_table_t t, uint32_t i) { return i < t->count ? &t->entries[i] : NULL; }
static inline bool ipc_entry_table_contains(ipc_entry_table_t t, uint32_t i) { return i < t->count; }
static inline bool is_active(ipc_space_t s) { assert(s->locked); return s->active; }
static inline void is_write_lock(ipc_space_t s) { assert(!s->locked); s->locked=1; s->locks++; }
static inline void is_write_unlock(ipc_space_t s) { assert(s->locked); s->locked=0; s->unlocks++; }
static inline uint32_t ipc_entry_table_count_max(void) { return HOST_CAPACITY; }
static inline uint32_t random_bool_gen_bits(struct prng *p, uint32_t *e, uint32_t n, uint32_t bits) {
	(void)e; assert(n==1 && bits==2); p->state ^= p->state<<13; p->state ^= p->state>>17; p->state ^= p->state<<5; p->calls++; return p->state&3;
}
static inline void *io_waitq(void *o) { return o; }
static inline bool waitq_valid(void *q) { return q != NULL; }
static inline bool waitq_held(void *q) { return q != NULL; }
static inline void io_lock_held(void *o) { assert(o != NULL); }
static inline void ipc_space_check_limit_exceeded(ipc_space_t s) { s->limits++; }
static inline uint32_t task_pid(uint32_t task) { return task + 100; }
static inline void test_trace(ipc_space_t s, uint32_t pid, uint32_t name, uint32_t bits) {
	s->traces++; s->last_pid=pid; s->last_name=name; s->last_bits=bits;
	s->trace_digest=(s->trace_digest*UINT64_C(6364136223846793005)) ^ ((uint64_t)name<<32 | bits) ^ pid;
}
#define KERNEL_DEBUG_CONSTANT(code,pid,name,bits,a,b) test_trace(space,pid,name,bits)
static inline __attribute__((noreturn)) void panic(const char *format, ...) { (void)format; abort(); }
static inline kern_return_t ipc_entry_grow_table(ipc_space_t s, uint32_t target) {
	assert(s->active && s->locked); s->grows++; s->trace_digest=s->trace_digest*17+target;
	if (s->grow_mode==1) { is_write_unlock(s); return KERN_RESOURCE_SHORTAGE; }
	if (s->grow_mode==2) { s->active=0; return KERN_SUCCESS; }
	if (s->grow_mode==4) { is_write_unlock(s); return KERN_NO_SPACE; }
	if (s->grow_mode==5) { s->grow_mode=0; return KERN_SUCCESS; }
	uint32_t old=s->table.count;
	uint32_t count = old*2;
	if (target!=ITS_SIZE_NONE && target>count) { count=target; }
	if (count>HOST_CAPACITY) { count=HOST_CAPACITY; }
	if (count==old) { is_write_unlock(s); return KERN_NO_SPACE; }
	is_write_unlock(s);
	uint32_t end=0;
	while(s->table.entries[end].ie_next) { end=s->table.entries[end].ie_next; assert(end<old); }
	s->table.entries[end].ie_next=old;
	for(uint32_t i=old;i<count;i++) {
		s->table.entries[i].ie_object=NULL; s->table.entries[i].ie_bits=IE_BITS_GEN_MASK;
		s->table.entries[i].ie_next = i+1<count ? i+1 : 0;
	}
	s->table.count=count; s->is_table_free+=count-old; s->is_low_mod=count; s->is_high_mod=0;
	is_write_lock(s); return KERN_SUCCESS;
}
void ipc_entry_modified(ipc_space_t, mach_port_name_t, ipc_entry_t);
