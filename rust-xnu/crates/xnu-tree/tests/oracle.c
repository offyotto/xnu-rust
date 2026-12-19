/* Host-only oracle. Algorithms are instantiated directly from pinned tree.h.
 * Only Apple's bounds annotation spellings are adapted to the host compiler.
 */
#include <stdint.h>
#include <stddef.h>
#include <stdlib.h>
#define __single
#define __unsafe_forge_single(type, value) ((type)(value))
#define RB_AUGMENT(node) augment(node)
#include "libkern/libkern/tree.h"

struct node {
    uint64_t key;
    uint64_t id;
    RB_ENTRY(node) rb;
    SPLAY_ENTRY(node) sp;
    uint64_t augmented;
};
RB_HEAD(rb_head, node);
SPLAY_HEAD(sp_head, node);
static _Thread_local uint64_t trace[8192];
static _Thread_local size_t trace_size;
static void record(uint64_t event) {
    if (trace_size == sizeof(trace)/sizeof(trace[0])) abort();
    trace[trace_size++] = event;
}
static int compare(struct node *key, struct node *node) {
    record(UINT64_C(0x1000000000000000) | (key->id << 32) | node->id);
    return key->key < node->key ? -1 : key->key > node->key;
}
static void augment(struct node *node) {
    record(UINT64_C(0x2000000000000000) | node->id);
    node->augmented = 1 + (node->rb.rbe_left ? node->rb.rbe_left->augmented : 0)
                       + (node->rb.rbe_right ? node->rb.rbe_right->augmented : 0);
}
RB_PROTOTYPE_PREV(rb_head, node, rb, compare)
RB_GENERATE_PREV(rb_head, node, rb, compare)
SPLAY_PROTOTYPE(sp_head, node, sp, compare)
SPLAY_GENERATE(sp_head, node, sp, compare)

size_t tree_oracle_trace(uint64_t *out, size_t capacity) {
    size_t count = trace_size;
    if (capacity < count) abort();
    for (size_t i = 0; i < count; ++i) out[i] = trace[i];
    trace_size = 0;
    return count;
}
size_t tree_oracle_layout(size_t index) {
    const size_t layout[] = {
        sizeof(struct node), _Alignof(struct node), offsetof(struct node, rb),
        offsetof(struct node, sp), offsetof(struct node, augmented),
        sizeof(((struct node *)0)->rb), sizeof(((struct node *)0)->sp),
        sizeof(struct rb_head), sizeof(struct sp_head)
    };
    return index < sizeof(layout)/sizeof(layout[0]) ? layout[index] : SIZE_MAX;
}
struct node *tree_oracle_rb_insert(struct rb_head *head, struct node *node) { return RB_INSERT(rb_head, head, node); }
struct node *tree_oracle_rb_remove(struct rb_head *head, struct node *node) { return RB_REMOVE(rb_head, head, node); }
struct node *tree_oracle_rb_find(struct rb_head *head, struct node *node) { return RB_FIND(rb_head, head, node); }
struct node *tree_oracle_rb_nfind(struct rb_head *head, struct node *node) { return RB_NFIND(rb_head, head, node); }
struct node *tree_oracle_rb_next(struct node *node) { return rb_head_RB_NEXT(node); }
struct node *tree_oracle_rb_prev(struct node *node) { return rb_head_RB_PREV(node); }
struct node *tree_oracle_rb_minmax(struct rb_head *head, int max) { return rb_head_RB_MINMAX(head, max ? 1 : -1); }
struct node *tree_oracle_sp_insert(struct sp_head *head, struct node *node) { return SPLAY_INSERT(sp_head, head, node); }
struct node *tree_oracle_sp_remove(struct sp_head *head, struct node *node) { return SPLAY_REMOVE(sp_head, head, node); }
struct node *tree_oracle_sp_find(struct sp_head *head, struct node *node) { return SPLAY_FIND(sp_head, head, node); }
struct node *tree_oracle_sp_search(struct sp_head *head, struct node *node) { return SPLAY_SEARCH(sp_head, head, node); }
struct node *tree_oracle_sp_next(struct sp_head *head, struct node *node) { return SPLAY_NEXT(sp_head, head, node); }
struct node *tree_oracle_sp_minmax(struct sp_head *head, int max) { return max ? SPLAY_MAX(sp_head, head) : SPLAY_MIN(sp_head, head); }
void tree_oracle_sp_splay(struct sp_head *head, struct node *node) { sp_head_SPLAY(head, node); }

void tree_oracle_rb_set(struct node *node, struct node *parent) { RB_SET(rb_head, node, parent, rb); }
struct node *tree_oracle_rb_parent(struct node *node) { return rb_head_RB_GETPARENT(node); }
int tree_oracle_rb_color(struct node *node) { return rb_head_RB_GETCOLOR(node); }
struct node *tree_oracle_rb_setparent(struct node *node, struct node *parent) { return rb_head_RB_SETPARENT(node, parent); }
void tree_oracle_rb_setcolor(struct node *node, int color) { rb_head_RB_SETCOLOR(node, color); }
void tree_oracle_rb_insert_color(struct rb_head *head, struct node *node) { rb_head_RB_INSERT_COLOR(head, node); }
void tree_oracle_rb_remove_color(struct rb_head *head, struct node *parent, struct node *node) { rb_head_RB_REMOVE_COLOR(head, parent, node); }
void tree_oracle_rb_rotate(struct rb_head *head, struct node *node, int right) {
    struct node *tmp;
    if (right) { RB_ROTATE_RIGHT(rb_head, head, node, tmp, rb); }
    else { RB_ROTATE_LEFT(rb_head, head, node, tmp, rb); }
}
void tree_oracle_sp_rotate(struct sp_head *head, int right) {
    struct node *tmp = right ? SPLAY_LEFT(head->sph_root, sp) : SPLAY_RIGHT(head->sph_root, sp);
    if (right) { SPLAY_ROTATE_RIGHT(head, tmp, sp); }
    else { SPLAY_ROTATE_LEFT(head, tmp, sp); }
}
