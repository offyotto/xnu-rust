/* Included after the original pinned C implementation by build.rs. */
uint32_t reference_insert(struct ipc_entry *entries, uint32_t size, uint32_t hashed, uint32_t index, int local)
{
    struct space space = { { entries, size }, hashed };
    if (local) {
        ipc_hash_table_insert(&space.table, entries[index].ie_object, index, &entries[index]);
        return hashed + 1;
    }
    ipc_hash_insert(&space, entries[index].ie_object, MACH_PORT_MAKE(index, IE_BITS_GEN(entries[index].ie_bits)), &entries[index]);
    return space.is_table_hashed;
}
uint32_t reference_remove(struct ipc_entry *entries, uint32_t size, uint32_t hashed, uint32_t index, int local)
{
    struct space space = { { entries, size }, hashed };
    if (local) {
        ipc_hash_table_delete(&space.table, entries[index].ie_object, index, &entries[index]);
        return hashed - 1;
    }
    ipc_hash_delete(&space, entries[index].ie_object, MACH_PORT_MAKE(index, IE_BITS_GEN(entries[index].ie_bits)), &entries[index]);
    return space.is_table_hashed;
}
int reference_lookup(struct ipc_entry *entries, uint32_t size, uintptr_t object, uint32_t *name, uint32_t *index, int local)
{
    struct space space = { { entries, size }, 0 };
    struct ipc_entry *entry = NULL;
    int found = local ? ipc_hash_table_lookup(&space.table, (void*)object, name, &entry) :
                        ipc_hash_lookup(&space, (void*)object, name, &entry);
    if (found) *index = (uint32_t)(entry - entries);
    return found;
}
size_t reference_entry_size(void) { return sizeof(struct ipc_entry); }
size_t reference_entry_align(void) { return _Alignof(struct ipc_entry); }
size_t reference_entry_offset(int field)
{
    switch (field) {
    case 0: return offsetof(struct ipc_entry, ie_object);
    case 1: return offsetof(struct ipc_entry, ie_bits);
    case 2: return offsetof(struct ipc_entry, ie_request);
    case 3: return offsetof(struct ipc_entry, ie_dist);
    default: return offsetof(struct ipc_entry, ie_index);
    }
}

uint32_t reference_make_name(uint32_t index, uint32_t bits) { return MACH_PORT_MAKE(index, bits); }
uint32_t reference_name_index(uint32_t name) { return MACH_PORT_INDEX(name); }
uint32_t reference_name_generation(uint32_t name) { return MACH_PORT_GEN(name); }
uint32_t reference_entry_generation(uint32_t bits) { return IE_BITS_GEN(bits); }
