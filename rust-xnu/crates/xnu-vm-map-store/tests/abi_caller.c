/* Freestanding C/C++ caller of all six Rust exports. Not an XNU layout model. */
#include <vm/vm_map_store_rust.h>
struct node { struct node *next, *prev, *left, *right; uint64_t start, end; int32_t count; };
static void *next(void *p) { return ((struct node *)p)->next; }
static void *prev(void *p) { return ((struct node *)p)->prev; }
static uint64_t start(void *p) { return ((struct node *)p)->start; }
static uint64_t end(void *p) { return ((struct node *)p)->end; }
static void set_next(void *p, void *n) { ((struct node *)p)->next = (struct node *)n; }
static void set_prev(void *p, void *n) { ((struct node *)p)->prev = (struct node *)n; }
static void delta(void *p, int32_t n) { ((struct node *)p)->count += n; }
static void count(void *p, int32_t n) { ((struct node *)p)->count = n; }
static void *entry(void *p) { return p; }
static void *left(void *p) { return ((struct node *)p)->left; }
static void *right(void *p) { return ((struct node *)p)->right; }
static const struct xnu_rust_vm_map_store_hooks store = {
    next, prev, start, end, set_next, set_prev, set_next, set_prev, delta, count
};
static const struct xnu_rust_vm_map_tree_hooks tree = { entry, start, end, left, right };
#ifdef __cplusplus
extern "C"
#endif
uint32_t xnu25_abi_caller(uint64_t shift) {
    struct node h, a, b;
    uint64_t page = UINT64_C(1) << shift;
    uint32_t errors = 0;
    h.count = 41; h.start = 0; h.end = 3 * page;
    a.start = 0; a.end = page;
    b.start = 2 * page; b.end = 3 * page;
    xnu_rust_vm_map_init(&store, &h, &h);
    if (h.next != &h || h.prev != &h || h.count != 41) errors |= 1;
    h.count = 0;
    xnu_rust_vm_map_link(&store, &h, &h, &a);
    xnu_rust_vm_map_link(&store, &h, &a, &b);
    if (h.count != 2 || h.next != &a || h.prev != &b || a.next != &b || b.prev != &a) errors |= 2;
    if (xnu_rust_vm_map_first_free(&store, &h, &h, page - 1) != &a) errors |= 4;
    a.left = NULL; a.right = &b; b.left = NULL; b.right = NULL;
    void *out = NULL;
    if (xnu_rust_vm_map_lookup(&tree, &a, &h, page, &out) != 0 || out != &a) errors |= 8;
    if (xnu_rust_vm_map_lookup(&tree, &a, &h, 2 * page, &out) != 1 || out != &b) errors |= 16;
    if (xnu_rust_vm_map_lookup(&tree, NULL, &h, 0, &out) != 0 || out != &h) errors |= 32;
    xnu_rust_vm_map_unlink(&store, &h, &a);
    if (h.count != 1 || h.next != &b || b.prev != &h || a.next != &b || a.prev != &h) errors |= 64;
    xnu_rust_vm_map_copy_reset(&store, &h, &h);
    if (h.count != 0 || h.next != &h || h.prev != &h || b.next != &h || b.prev != &h) errors |= 128;
    return errors;
}
