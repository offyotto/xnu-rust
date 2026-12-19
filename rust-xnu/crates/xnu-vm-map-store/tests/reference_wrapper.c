/* A native caller invokes the actual extracted production functions. */
static uint64_t random_word(uint64_t *state) {
    *state ^= *state << 13; *state ^= *state >> 7; *state ^= *state << 17;
    return *state;
}
static struct vm_map_store *tree(vm_map_entry_t *list, unsigned lo, unsigned hi) {
    if (lo == hi) return NULL;
    unsigned mid = lo + (hi - lo) / 2;
    struct vm_map_store *node = &list[mid]->store;
    node->left = tree(list, lo, mid);
    node->right = tree(list, mid + 1, hi);
    return node;
}
static void rebuild(vm_map_t map) {
    vm_map_entry_t list[NODES], e = map->hdr.links.next;
    unsigned count = 0;
    while (e != vm_map_to_entry(map)) { if (count == NODES) abort(); list[count++] = e; e = e->vme_next; }
    map->hdr.rb_head_store.rbh_root = tree(list, 0, count);
}
static void snapshot(vm_map_t map, struct vm_map_entry *entries) {
    record((uint64_t)map->hdr.nentries);
    record(ident(map->hdr.links.next)); record(ident(VMH_PREV(&map->hdr)));
    record(ident(map->first_free));
    for (unsigned i = 0; i < NODES; i++) {
        record(ident(entries[i].vme_next)); record(ident(VME_PREV(&entries[i])));
    }
}
static void query(vm_map_t map, uint64_t address) {
    vm_map_entry_t entry = (vm_map_entry_t)(uintptr_t)1;
    bool found = vm_map_store_lookup_entry_rb(map, address, &entry);
    record(found); record(ident(entry));
}
void REF_run(uint64_t seed, uint32_t shift, uint32_t flags, uint32_t mode, struct result *result) {
    struct _vm_map map = {0};
    struct vm_map_entry entries[NODES] = {0};
    struct vm_map_copy copy = {0};
    bool live[NODES] = {0};
    memset(result, 0, sizeof(*result));
    output = result; current_header = &map.hdr;
    handles[0] = vm_map_to_entry(&map);
    for (unsigned i = 0; i < NODES; i++) handles[i + 1] = &entries[i];
    handles[NODES + 1] = vm_map_copy_to_entry(&copy);
    map.hdr.page_mask = (UINT64_C(1) << shift) - 1;
    uint64_t page = map.hdr.page_mask + 1;
    map.hdr.links.start = mode == 4 ? UINT64_MAX - 128 * page + 1 : 0;
    map.hdr.links.end = map.hdr.links.start + 120 * page;
    map.first_free = vm_map_to_entry(&map);
    map.holelistenabled = (flags & 1) != 0;
    map.disable_vmentry_reuse = (flags & 2) != 0;
    if (setjmp(escape)) return; /* All asserts execute in C, outside Rust frames. */
    vm_map_store_init_ll(&map.hdr);
    uint64_t cursor = map.hdr.links.start;
    for (unsigned i = 0; i < NODES; i++) {
        entries[i].vme_start = cursor + ((seed >> i) & 1) * page;
        entries[i].vme_end = entries[i].vme_start + (1 + ((seed >> (i + 8)) & 1)) * page;
        cursor = entries[i].vme_end;
    }
    if (mode == 1 || mode == 2) {
        /* Alignment failures in assertion builds, original behavior without. */
        if (mode == 1) entries[0].vme_start++;
        else entries[0].vme_end++;
        vm_map_store_entry_link_ll(&map.hdr, vm_map_to_entry(&map), &entries[0]);
        snapshot(&map, entries);
        return;
    }
    if (mode == 3) {
        /* Full ring, partial-page adjacency, sentinel wrap and wrong hint. */
        vm_map_entry_t after = vm_map_to_entry(&map);
        for (unsigned i = 0; i < NODES; i++) {
            entries[i].vme_start = i * page;
            entries[i].vme_end = (i + 1) * page;
            vm_map_store_entry_link_ll(&map.hdr, after, &entries[i]); after = &entries[i];
        }
        map.hdr.links.end = NODES * page;
        if (seed & 1) { entries[3].vme_end -= page / 2; entries[4].vme_start -= page / 4; }
        if (seed & 2) { entries[0].vme_start += page / 4; entries[0].vme_end = page / 2; }
        if (seed & 4) entries[NODES - 1].vme_end -= page;
        record(first_free_is_valid_ll(&map));
        update_first_free_ll(&map, flags ? NULL : vm_map_to_entry(&map));
        snapshot(&map, entries);
        record(first_free_is_valid_ll(&map));
        return;
    }
    for (unsigned op = 0; op < 100; op++) {
        unsigned i = (unsigned)(random_word(&seed) % NODES);
        vm_map_entry_t entry = &entries[i];
        if (live[i]) {
            vm_map_entry_t next_free = map.first_free;
            if (!flags && entry->vme_start <= map.first_free->vme_start) next_free = VME_PREV(entry);
            vm_map_store_entry_unlink_ll(&map.hdr, entry);
            update_first_free_ll(&map, flags ? NULL : next_free);
        } else {
            vm_map_entry_t after = vm_map_to_entry(&map);
            while (after->vme_next != vm_map_to_entry(&map) && after->vme_next->vme_start < entry->vme_start) after = after->vme_next;
            vm_map_store_entry_link_ll(&map.hdr, after, entry);
            update_first_free_ll(&map, flags ? NULL : map.first_free);
        }
        live[i] = !live[i];
        rebuild(&map);
        query(&map, entry->vme_start);
        query(&map, entry->vme_end - 1);
        query(&map, entry->vme_end);
        query(&map, random_word(&seed));
        query(&map, map.hdr.links.start + random_word(&seed) % (120 * page));
        snapshot(&map, entries);
    }
    query(&map, 0); query(&map, UINT64_MAX);
    /* Existing detached entry links survive reset for downstream RB cleanup. */
    copy.cpy_hdr = map.hdr;
    current_header = &copy.cpy_hdr;
    vm_map_store_copy_reset_ll(&copy, copy.cpy_hdr.links.next, copy.cpy_hdr.nentries);
    record((uint64_t)copy.cpy_hdr.nentries);
    record(ident(copy.cpy_hdr.links.next)); record(ident(VMH_PREV(&copy.cpy_hdr)));
    for (unsigned i = 0; i < NODES; i++) { record(ident(entries[i].vme_next)); record(ident(VME_PREV(&entries[i]))); }
}
