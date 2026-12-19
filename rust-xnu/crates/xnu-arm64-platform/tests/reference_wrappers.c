uint32_t PREFIX_flags(uint32_t status) {
    return (is_vm_fault((fault_status_t)status) ? 1u : 0u)
        | (is_translation_fault((fault_status_t)status) ? 2u : 0u)
        | (is_permission_fault((fault_status_t)status) ? 4u : 0u)
        | (is_alignment_fault((fault_status_t)status) ? 8u : 0u)
        | (is_parity_error((fault_status_t)status) ? 16u : 0u)
        | (is_sync_external_abort((fault_status_t)status) ? 32u : 0u)
        | (is_table_walk_error((fault_status_t)status) ? 64u : 0u);
}
uint64_t PREFIX_inspect(uint32_t iss, uint32_t instruction, uint64_t *ic, uint64_t *dc) {
    fault_status_t status;
    vm_prot_t protection;
    oracle_cpu.cpu_stat.instr_ex_cnt = *ic;
    oracle_cpu.cpu_stat.data_ex_cnt = *dc;
    if (instruction) inspect_instruction_abort(iss, &status, &protection);
    else inspect_data_abort(iss, &status, &protection);
    *ic = oracle_cpu.cpu_stat.instr_ex_cnt;
    *dc = oracle_cpu.cpu_stat.data_ex_cnt;
    return (uint64_t)(uint32_t)status | ((uint64_t)(uint32_t)protection << 32);
}
uint32_t PREFIX_index(uint64_t va, uint64_t va_mask, uint64_t mask, uint64_t shift) {
    const struct page_table_level_info level = { 0, 0, shift, mask, 0, 0, 0 };
    const pt_attr_t attr = { &level, va_mask };
    return ttn_index(&attr, va, 0);
}
uint32_t PREFIX_descriptor(uint64_t entry) {
    return (pte_is_valid(entry) ? 1u : 0u)
        | (tte_is_valid_table(entry) ? 2u : 0u)
        | (tte_is_valid_block(entry) ? 4u : 0u)
        | (tte_is_table(entry) ? 8u : 0u)
        | (tte_is_block(entry) ? 16u : 0u);
}
uint32_t PREFIX_translate(uint32_t mode, const struct xnu_arm64_ptov_entry *entries,
    const struct map_context *context, uint64_t address, uint64_t *length, uint64_t *out) {
    memcpy(ptov_table, entries, sizeof(ptov_table));
    gPhysBase = context->phys_base;
    gVirtBase = context->virt_base;
    gPhysSize = context->phys_size;
    real_phys_size = context->real_size;
    oracle_page_size = context->page_size;
    if (setjmp(panic_target)) return 0;
    switch (mode) {
    case 0: *out = phystokv(address); break;
    case 1: *out = phystokv_range(address, length); break;
    case 2: *out = ml_static_vtop(address); break;
    default: return 2;
    }
    return 1;
}
