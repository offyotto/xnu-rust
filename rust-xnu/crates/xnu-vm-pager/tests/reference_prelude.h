#include <stdbool.h>
#include <stdint.h>
#include <stddef.h>
#include <string.h>
#include <stdlib.h>
#include <setjmp.h>
#define __unused __attribute__((unused))
#define PAGE_MASK (PAGE_SIZE - 1)
#define TRUE 1
#define FALSE 0
#define KDBG_TRIAGE_SUBSYS_VM 0
#define KDBG_TRIAGE_RESERVED 0
#define KDBG_TRIAGE_VM_COMPRESSOR_GET_OUT_OF_RANGE 1
#define KDBG_TRIAGE_VM_COMPRESSOR_GET_NO_PAGE 2
#define KDBG_TRIAGE_VM_COMPRESSOR_DECOMPRESS_FAILED 3
#define KDBG_TRIAGE_EVENTID(sub, reserved, event) (event)
typedef int kern_return_t;
typedef uint32_t ppnum_t;
typedef uint32_t vm_compressor_options_t;
typedef uint64_t memory_object_offset_t;
typedef uint64_t memory_object_cluster_size_t;
typedef int vm_prot_t;
typedef void *memory_object_fault_info_t;
typedef int compressor_slot_t;
struct pager { uint32_t cpgr_num_slots; int slot; };
typedef struct pager *compressor_pager_t;
typedef struct pager *memory_object_t;
struct scenario {
    uint64_t offset, length;
    uint32_t operation, slots, null_lookup;
    int32_t slot, read_result, write_result, free_result;
    uint32_t clear_on_read, flags, page;
};
struct snapshot {
    int32_t result, fault, delta, slot, panic, assertion;
    uint32_t events;
    uint64_t queries, gets, puts, trace[64];
};
static struct scenario input;
static struct snapshot output;
static jmp_buf escape;
static void **expected_head;
static char *expected_scratch;
static struct { uint64_t data_requests, get, put; } compressor_pager_stats;
static void record(uint32_t kind, uint64_t a, uint64_t b) {
    if (output.events + 3 > 64) abort();
    output.trace[output.events++] = kind;
    output.trace[output.events++] = a;
    output.trace[output.events++] = b;
}
static void record_panic(const char *format, ...) {
    if (strstr(format, "alignment")) output.panic = 1;
    else if (strstr(format, "overflow")) output.panic = 2;
    else if (strstr(format, "out of range")) output.panic = 3;
    else if (strstr(format, "data_request")) output.panic = 4;
    else output.panic = 5;
    record(90, output.panic, 0);
    /* All tested panics occur before Rust entry or after it has returned. */
    longjmp(escape, 1);
}
#define panic(...) record_panic(__VA_ARGS__)
static void record_assert(bool value) {
    if (TEST_ASSERTIONS && !value) {
        output.assertion++;
        record(91, 0, 0);
    }
}
/* A failing assertion is observed as an event, not a process abort. This lets
 * us compare the exact need-block predicate without unwinding across Rust. */
#define assert(condition) record_assert(condition)
static bool os_convert_overflow(uint64_t value, uint32_t *out) {
    *out = (uint32_t)value; return value > UINT32_MAX;
}
#define compressor_pager_lookup(mem, out) do { record(1,0,0); (out) = (mem); } while (0)
static void compressor_pager_slot_lookup(compressor_pager_t pager, int allocate,
    memory_object_offset_t offset, compressor_slot_t **slot) {
    record(2, allocate, offset);
    *slot = input.null_lookup || offset / PAGE_SIZE >= pager->cpgr_num_slots ? NULL : &pager->slot;
}
static bool vm_compressor_is_slot_compressed(int *slot) {
    record(3, (uint32_t)*slot, 0); return *slot != 2;
}
static int vm_compressor_get(ppnum_t page, int *slot, vm_compressor_options_t flags) {
    record(4, page, flags);
    if (input.clear_on_read) *slot = 0;
    return input.read_result;
}
static int vm_compressor_put(ppnum_t page, int *slot, void **head, char *scratch,
    vm_compressor_options_t flags) {
    if (head != expected_head || scratch != expected_scratch) abort();
    record(5, page, flags);
    if (input.write_result == KERN_SUCCESS) *slot = 7;
    return input.write_result;
}
static int vm_compressor_free(int *slot, vm_compressor_options_t flags) {
    record(6, (uint32_t)*slot, flags);
    if (input.free_result == 0) *slot = 0;
    return input.free_result;
}
static unsigned current_thread(void) { return 42; }
static unsigned thread_tid(unsigned thread) { return thread; }
static void ktriage_record(unsigned thread, unsigned event, uintptr_t argument) {
    (void)thread; record(7, event, argument);
}
