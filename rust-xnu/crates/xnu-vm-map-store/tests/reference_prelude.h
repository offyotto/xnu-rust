/* Native fixture, NOT a definition of XNU's private structure ABI. */
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include <string.h>
#include <setjmp.h>
#include <stdlib.h>
#include <vm/vm_map_store_rust.h>
#define __unused __attribute__((unused))
#define TRUE true
#define FALSE false
#define VM_MAP_ENTRY_NULL NULL
#define NODES 16
#define WORDS 8192
typedef uint64_t vm_map_offset_t;
struct vm_map_entry;
typedef struct vm_map_entry *vm_map_entry_t;
struct vm_map_links {
    uint32_t prev; /* intentionally an encoded index, never a raw pointer */
    vm_map_entry_t next;
    uint64_t start, end;
};
struct vm_map_store { struct vm_map_store *left, *right; };
struct rb_head { struct vm_map_store *rbh_root; };
struct vm_map_entry { struct vm_map_links links; struct vm_map_store store; };
struct vm_map_header {
    struct vm_map_links links;
    int nentries;
    struct rb_head rb_head_store;
    uint64_t page_mask;
};
struct _vm_map { struct vm_map_header hdr; vm_map_entry_t first_free; bool holelistenabled, disable_vmentry_reuse; };
typedef struct _vm_map *vm_map_t;
struct vm_map_copy { struct vm_map_header cpy_hdr; };
typedef struct vm_map_copy *vm_map_copy_t;
#define vme_next links.next
#define vme_start links.start
#define vme_end links.end
#define CAST_TO_VM_MAP_ENTRY(p) ((vm_map_entry_t)(p))
#define vm_map_to_entry(p) CAST_TO_VM_MAP_ENTRY(&(p)->hdr)
#define vm_map_copy_to_entry(p) CAST_TO_VM_MAP_ENTRY(&(p)->cpy_hdr)
#define vm_map_copy_first_entry(p) ((p)->cpy_hdr.links.next)
#define VM_MAP_PAGE_MASK(p) ((p)->hdr.page_mask)
#define VM_MAP_HDR_PAGE_MASK(p) ((p)->page_mask)
#define VM_MAP_PAGE_ALIGNED(v, m) (((v) & (m)) == 0)
#define vm_map_trunc_page(v, m) ((v) & ~(m))
#define VME_FOR_STORE(p) ((vm_map_entry_t)((char *)(p) - offsetof(struct vm_map_entry, store)))
#define RB_ROOT(p) ((p)->rbh_root)
#define RB_LEFT(p, field) ((p)->left)
#define RB_RIGHT(p, field) ((p)->right)
struct result { uint32_t used, diagnostics, assertion, reserved; uint64_t words[WORDS]; };
static _Thread_local struct result *output;
static _Thread_local vm_map_entry_t handles[NODES + 2];
static _Thread_local struct vm_map_header *current_header;
static _Thread_local jmp_buf escape;
static uint64_t ident(vm_map_entry_t entry) {
    if (!entry) return 0;
    for (uint64_t i = 0; i < NODES + 2; i++) if (handles[i] == entry) return i + 1;
    abort();
}
static void record(uint64_t value) {
    if (output->used == WORDS) abort();
    output->words[output->used++] = value;
}
static vm_map_entry_t unpack(uint32_t id) {
    if (id > NODES + 2) abort();
    return id ? handles[id - 1] : NULL;
}
static void set_previous(struct vm_map_links *links, vm_map_entry_t prev, uint64_t kind) {
    links->prev = (uint32_t)ident(prev);
    /* Observe count and neighboring next stores at each packed-field write. */
    record(kind); record(ident((vm_map_entry_t)links)); record(ident(prev));
    record((uint64_t)current_header->nentries); record(ident(links->next));
    record(prev ? ident(prev->vme_next) : 0);
}
#define VME_PREV(e) unpack((e)->links.prev)
#define VMH_PREV(h) unpack((h)->links.prev)
#define VME_PREV_SET(e,p) set_previous(&(e)->links, (p), 1)
#define VMH_PREV_SET(h,p) set_previous(&(h)->links, (p), 2)
static void fail_assertion(void) { output->assertion++; longjmp(escape, 1); }
#if TEST_ASSERTIONS
#define assert(x) do { if (!(x)) fail_assertion(); } while (0)
#else
#define assert(x) ((void)0)
#endif
static int fixture_printf(const char *fmt, ...) { (void)fmt; output->diagnostics++; return 0; }
#define printf fixture_printf
#define first_free_is_valid(map) first_free_is_valid_ll(map)
