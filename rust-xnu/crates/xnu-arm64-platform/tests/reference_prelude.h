#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include <setjmp.h>
#include <stdarg.h>
#include <string.h>
#include "arm64/rust_platform.h"
#define TRUE 1
#define FALSE 0
#define __unused __attribute__((unused))
#define __improbable(x) __builtin_expect(!!(x), 0)
typedef int32_t vm_prot_t;
typedef uint64_t pmap_paddr_t;
typedef uint64_t vm_map_address_t;
typedef uint64_t vm_address_t;
typedef uint64_t vm_offset_t;
typedef uint64_t vm_size_t;
typedef uint64_t pt_entry_t;
typedef uint64_t tt_entry_t;
typedef struct xnu_arm64_ptov_entry ptov_table_entry;
#define PTOV_TABLE_SIZE 8
static ptov_table_entry ptov_table[PTOV_TABLE_SIZE];
static uint64_t gPhysBase, gVirtBase, gPhysSize, real_phys_size;
static uint64_t oracle_page_size;
#define PAGE_SIZE oracle_page_size
#define PAGE_MASK (PAGE_SIZE - 1)
static struct {
    struct { uint64_t data_ex_cnt, instr_ex_cnt; } cpu_stat;
} oracle_cpu;
#define getCpuDatap() (&oracle_cpu)
static jmp_buf panic_target;
static __attribute__((noreturn)) void panic(const char *message, ...) {
    (void)message;
    longjmp(panic_target, 1);
}
/* Only the geometry fields read by selected functions exist in the host
 * scaffold. Actual pmap/pt_attr layout never crosses the Rust ABI. */
struct page_table_level_info {
    const uint64_t size, offmask, shift, index_mask, valid_mask, type_mask, type_block;
};
typedef struct {
    const struct page_table_level_info *pta_level_info;
    uint64_t pta_va_valid_mask;
} pt_attr_t;
struct map_context { uint64_t phys_base, virt_base, phys_size, real_size, page_size; };
