
static void record_lock(lck_spin_t *lock, bool before) {
    logmem_t *lm = (void *)lock; /* first field of actual original header */
    uint32_t *fields[] = { &lm->lm_cnt_allocations, &lm->lm_cnt_failed_size,
        &lm->lm_cnt_failed_full, &lm->lm_cnt_failed_lmoff, &lm->lm_cnt_free };
    for (unsigned i = 0; i < 5; i++) {
        (before ? lock->before : lock->after)[i] = __atomic_load_n(fields[i], __ATOMIC_RELAXED);
    }
}
void *FN(_create)(size_t cap, size_t min, size_t max, size_t page) {
    assert(min <= max && max < cap && cap < 20);
    test_page_size = page;
    logmem_t *lm = malloc(sizeof(*lm));
    if (!lm) return NULL;
    memset(lm, 0x87, sizeof(*lm));
    size_t count = logmem_required_size(cap, min) + 47;
    void *mem = malloc(count);
    if (!mem) { free(lm); return NULL; }
    memset(mem, 0x93, count);
    logmem_init(lm, mem, count, cap, min, max);
    for (size_t i = 0; i < count; i++) assert(((uint8_t *)mem)[i] == 0);
    return lm;
}
void *FN(_disabled)(void) { return calloc(1, sizeof(logmem_t)); }
void FN(_destroy)(void *context) {
    logmem_t *lm = context;
    free(lm->lm_mem);
    free(lm);
}
size_t FN(_allocate)(void *context, size_t *amount, unsigned locked) {
    logmem_t *lm = context;
    void *address = locked ? logmem_alloc_locked(lm, amount) : logmem_alloc(lm, amount);
    return address ? (uintptr_t)address - (uintptr_t)lm->lm_mem : SIZE_MAX;
}
void FN(_release)(void *context, size_t offset, size_t amount, unsigned locked) {
    logmem_t *lm = context;
    if (locked) logmem_free_locked(lm, lm->lm_mem + offset, amount);
    else logmem_free(lm, lm->lm_mem + offset, amount);
}
uint32_t FN(_stat)(void *context, unsigned which) {
    logmem_t *lm = context;
    uint32_t *fields[] = { &lm->lm_cnt_allocations, &lm->lm_cnt_failed_size,
        &lm->lm_cnt_failed_full, &lm->lm_cnt_failed_lmoff, &lm->lm_cnt_free };
    assert(which < 5);
    return __atomic_load_n(fields[which], __ATOMIC_RELAXED);
}
void FN(_set_stat)(void *context, unsigned which, uint32_t value) {
    logmem_t *lm = context;
    uint32_t *fields[] = { &lm->lm_cnt_allocations, &lm->lm_cnt_failed_size,
        &lm->lm_cnt_failed_full, &lm->lm_cnt_failed_lmoff, &lm->lm_cnt_free };
    assert(which < 5);
    __atomic_store_n(fields[which], value, __ATOMIC_RELAXED);
}
uint8_t FN(_map_byte)(void *context, size_t offset) { return ((logmem_t *)context)->lm_mem_map[offset]; }
uint32_t FN(_lock_info)(void *context, unsigned which) {
    lck_spin_t *lock = &((logmem_t *)context)->lm_lock;
    if (which == 0) return lock->acquisitions;
    if (which == 1) return lock->releases;
    if (which < 7) return lock->before[which-2];
    assert(which < 12);
    return lock->after[which-7];
}
uint8_t *FN(_memory)(void *context) { return ((logmem_t *)context)->lm_mem; }
size_t FN(_geometry)(void *context, unsigned which) {
    logmem_t *lm = context;
    switch(which) {
    case 0: return logmem_ready(lm);
    case 1: return logmem_empty(lm);
    case 2: return logmem_max_size(lm);
    case 3: return lm->lm_mem_size;
    case 4: return (uintptr_t)lm->lm_mem_map - (uintptr_t)lm->lm_mem;
    default: abort();
    }
}
size_t FN(_abi)(unsigned which) {
    switch(which) {
    case 0: return sizeof(struct xnu_logmem_view);
    case 1: return _Alignof(struct xnu_logmem_view);
    case 2: return offsetof(struct xnu_logmem_view, memory);
    case 3: return offsetof(struct xnu_logmem_view, bitmap);
    case 4: return offsetof(struct xnu_logmem_view, capacity_order);
    case 5: return offsetof(struct xnu_logmem_view, minimum_order);
    case 6: return offsetof(struct xnu_logmem_view, maximum_order);
    case 7: return offsetof(struct xnu_logmem_view, counters);
    default: abort();
    }
}
