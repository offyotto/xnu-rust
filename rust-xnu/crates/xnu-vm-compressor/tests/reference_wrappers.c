struct Probe {
    uint16_t codec;
    uint16_t reserved;
    int32_t size;
    uint32_t population;
    uint32_t wk_calls;
    uint32_t lz4_calls;
    int32_t incomp_copy;
};
int REF_policy(const compressor_tuneables_t *tune, compressor_state_t *state,
    compressor_stats_t *stats, int action, int lz4, int didwk, int wk) {
    vmctune=*tune; vmcstate=*state; compressor_stats=*stats;
    int value=0;
    if (action == 0) value=compressor_preselect();
    else compressor_selector_update(lz4,didwk,wk);
    *state=vmcstate; *stats=compressor_stats;
    return value;
}
void REF_compress(int mode, const compressor_tuneables_t *tune, compressor_state_t *state,
    compressor_stats_t *stats, int wk, int lz4, int real,
    const uint8_t *source, uint8_t *dest, int budget, struct Probe *p) {
    _Alignas(64) uint8_t scratch[16384];
    vmctune=*tune; vmcstate=*state; compressor_stats=*stats;
    vm_compressor_current_codec=mode;
    oracle_wk=wk; oracle_lz4=lz4; oracle_real=real; oracle_wk_calls=0; oracle_lz4_calls=0;
    uint16_t codec=0xffff;
    uint32_t pop=0;
    boolean_t copied=7;
    p->size=metacompressor(source,dest,budget,&codec,scratch,&copied,&pop);
    p->codec=codec; p->reserved=0; p->population=pop;
    p->wk_calls=oracle_wk_calls; p->lz4_calls=oracle_lz4_calls; p->incomp_copy=copied;
    *state=vmcstate; *stats=compressor_stats;
}
int REF_decompress(const uint8_t *source, uint8_t *dest, unsigned size, unsigned codec,
    compressor_stats_t *stats, uint32_t *population) {
    _Alignas(64) uint8_t scratch[16384];
    compressor_stats=*stats; oracle_real=1;
    int result=metadecompressor(source,dest,size,(uint16_t)codec,scratch,population);
    *stats=compressor_stats;
    return result;
}
int REF_init(int initial, compressor_tuneables_t *tune, int request, int wk, int hybrid) {
    vm_compressor_current_codec=initial; vmctune=*tune;
    boot_requested=request; boot_wk=wk; boot_hybrid=hybrid;
    vm_compressor_algorithm_init(); *tune=vmctune;
    return vm_compressor_algorithm();
}
size_t REF_scratch(int mode) { vm_compressor_current_codec=mode; return vm_compressor_get_encode_scratch_size(); }
size_t REF_layout(int what) {
    if (what == 0) return sizeof(compressor_state_t);
    if (what == 1) return sizeof(compressor_tuneables_t);
    if (what == 2) return sizeof(compressor_stats_t);
    if (what == 3) return offsetof(compressor_state_t, lz4_total_preselects);
    if (what == 4) return offsetof(compressor_state_t, lz4_total_failure_skips);
    return offsetof(compressor_state_t, lz4_total_failures);
}
