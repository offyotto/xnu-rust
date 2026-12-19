/* Host-only adapter. The actual original allocator source follows unchanged.
 * Kernel locks are stubbed ONLY for sequential functional oracle testing. */
#include <stdlib.h>
#include <string.h>
#include <strings.h>
#include <stdint.h>
#include <sys/types.h>
static _Thread_local size_t oracle_page_size = 4096;
#define round_page(n) (((n) + oracle_page_size - 1) & ~(oracle_page_size - 1))
#ifndef MAX
#define MAX(a, b) ((a) > (b) ? (a) : (b))
#endif
#include "libkern/os/log_mem.c"

void *oracle_create(unsigned int cap, unsigned int min, unsigned int max, size_t page) {
    /* Differential corpus uses the logging configuration's separate max roots. */
    assert(min <= max && max < cap && cap < 20);
    oracle_page_size = page;
    logmem_t *lm = calloc(1, sizeof(*lm));
    if (!lm) return NULL;
    size_t size = logmem_required_size(cap, min);
    void *memory = malloc(size);
    if (!memory) { free(lm); return NULL; }
    logmem_init(lm, memory, size, cap, min, max);
    return lm;
}
void *oracle_disabled(void) { return calloc(1, sizeof(logmem_t)); }
void oracle_destroy(void *ctx) {
    logmem_t *lm = ctx;
    free(lm->lm_mem);
    free(lm);
}
size_t oracle_required(unsigned int cap, unsigned int min, size_t page) {
    oracle_page_size = page;
    return logmem_required_size(cap, min);
}
size_t oracle_allocate(void *ctx, size_t requested, size_t *rounded, int locked) {
    logmem_t *lm = ctx;
    *rounded = requested;
    void *p = locked ? logmem_alloc_locked(lm, rounded) : logmem_alloc(lm, rounded);
    return p ? ((uintptr_t)p - (uintptr_t)lm->lm_mem) : SIZE_MAX;
}
void oracle_release(void *ctx, size_t offset, size_t amount, int locked) {
    logmem_t *lm = ctx;
    void *p = lm->lm_mem + offset;
    if (locked) logmem_free_locked(lm, p, amount);
    else logmem_free(lm, p, amount);
}
uint32_t oracle_stat(void *ctx, unsigned int n) {
    logmem_t *lm = ctx;
    switch (n) {
    case 0: return lm->lm_cnt_allocations;
    case 1: return lm->lm_cnt_failed_size;
    case 2: return lm->lm_cnt_failed_full;
    case 3: return lm->lm_cnt_failed_lmoff;
    case 4: return lm->lm_cnt_free;
    default: abort();
    }
}
uint8_t oracle_map_byte(void *ctx, size_t n) { return ((logmem_t *)ctx)->lm_mem_map[n]; }
int oracle_is_ready(void *ctx) { return logmem_ready(ctx); }
int oracle_is_empty(void *ctx) { return logmem_empty(ctx); }
size_t oracle_maximum(void *ctx) { return logmem_max_size(ctx); }
