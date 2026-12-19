uint32_t reference_regular(uint32_t *word, unsigned op, uint32_t arg) {
    os_ref_atomic_t rc; atomic_init(&rc, *word); uint32_t result = 0;
    switch(op) {
        case 0: os_ref_init_count_internal(&rc,NULL,arg); break;
        case 1: os_ref_retain_internal(&rc,NULL); break;
        case 2: os_ref_retain_floor_internal(&rc,arg,NULL); break;
        case 3: result = os_ref_retain_try_internal(&rc,NULL); break;
        case 4: result = os_ref_retain_floor_try_internal(&rc,arg,NULL); break;
        case 5: result = os_ref_release_barrier_internal(&rc,NULL); break;
        case 6: result = os_ref_release_relaxed_internal(&rc,NULL); break;
        case 7: os_ref_retain_locked_internal(&rc,NULL); break;
        case 8: os_ref_retain_floor_locked_internal(&rc,arg,NULL); break;
        case 9: result = os_ref_release_locked_internal(&rc,NULL); break;
        case 10: result = os_ref_release_internal(&rc,NULL,memory_order_seq_cst,memory_order_seq_cst); break;
        default: abort();
    }
    *word = atomic_load(&rc); return result;
}
uint32_t reference_mask(uint32_t *word, unsigned bits, unsigned op, uint32_t arg) {
    os_ref_atomic_t rc; atomic_init(&rc,*word); uint32_t result=0;
    switch(op) {
        case 0: os_ref_init_count_mask(&rc,bits,NULL,arg,*word); break;
        case 1: os_ref_retain_mask(&rc,bits,NULL); break;
        case 2: os_ref_retain_acquire_mask(&rc,bits,NULL); break;
        case 3: result=os_ref_retain_try_mask(&rc,bits,arg,NULL); break;
        case 4: result=(os_ref_retain_try_acquire_mask)(&rc,bits,arg,NULL); break;
        case 5: result=os_ref_release_raw_mask(&rc,bits,NULL); break;
        case 6: result=os_ref_release_raw_relaxed_mask(&rc,bits,NULL); break;
        case 7: result=os_ref_release_mask(&rc,bits,NULL); break;
        case 8: result=os_ref_release_relaxed_mask(&rc,bits,NULL); break;
        case 9: result=os_ref_release_live_raw_mask(&rc,bits,NULL); break;
        case 10: result=os_ref_release_last_raw_mask(&rc,bits,NULL); break;
        default: abort();
    }
    *word=atomic_load(&rc);return result;
}
void *reference_pcpu_new(unsigned cpus) {
    host_cpu_count=cpus; os_pcpu_ref_t value; os_pcpu_ref_init(&value,NULL); return (void *)value;
}
uint32_t reference_pcpu(void *ptr, unsigned cpus, unsigned cpu, unsigned op) {
    host_cpu_count=cpus;host_cpu=cpu;os_pcpu_ref_t rc=(uintptr_t)ptr;
    switch(op) {
        case 0: return os_pcpu_ref_count(rc);
        case 1: os_pcpu_ref_retain(rc,NULL); return 0;
        case 2: return os_pcpu_ref_retain_try(rc,NULL);
        case 3: os_pcpu_ref_release_live(rc,NULL); return 0;
        case 4: return os_pcpu_ref_release(rc,NULL);
        case 5: return os_pcpu_ref_kill(rc,NULL);
        case 6: os_pcpu_ref_destroy(&rc,NULL); return 0;
        case 7: os_pcpu_ref_wait_for_death(rc); return 0;
        default: abort();
    }
}
uint64_t reference_pcpu_slot(void *p, unsigned i) { return atomic_load(((_Atomic uint64_t *)p)+i); }
size_t reference_size(void) { return sizeof(os_ref_atomic_t); }
size_t reference_align(void) { return _Alignof(os_ref_atomic_t); }

static struct os_refgrp host_parent, host_leaf;
static os_ref_atomic_t host_ref;
void reference_group_new(uint32_t count, unsigned bits, unsigned flags, bool enabled,
                         bool leaf_always, bool parent_always, unsigned logger) {
    memset(&global_ref_group,0,sizeof(global_ref_group));
    global_ref_group.grp_name="all";
    memset(&host_parent,0,sizeof(host_parent));
    memset(&host_leaf,0,sizeof(host_leaf));
    host_parent.grp_name="parent"; host_parent.grp_parent=&global_ref_group;
    host_leaf.grp_name="leaf";host_leaf.grp_parent=&host_parent;
    host_leaf.grp_flags=leaf_always;host_parent.grp_flags=parent_always;
    host_boot_arg=logger==1?"leaf":logger==2?"parent":logger==3?"all":NULL;
    host_event_count=0;ref_debug_enable=enabled;
    os_ref_init_count_mask(&host_ref,bits,&host_leaf,count,flags);
}
uint32_t reference_group_action(unsigned bits, unsigned op, uint32_t arg) {
    switch(op) {
        case 1: os_ref_retain_mask(&host_ref,bits,&host_leaf); return 0;
        case 2: os_ref_retain_acquire_mask(&host_ref,bits,&host_leaf); return 0;
        case 3: return os_ref_retain_try_mask(&host_ref,bits,arg,&host_leaf);
        case 4: return (os_ref_retain_try_acquire_mask)(&host_ref,bits,arg,&host_leaf);
        case 5: return os_ref_release_raw_mask(&host_ref,bits,&host_leaf);
        case 6: return os_ref_release_raw_relaxed_mask(&host_ref,bits,&host_leaf);
        case 7: os_ref_log_fini(&host_leaf);os_ref_log_fini(&host_parent);os_ref_log_fini(&global_ref_group);return 0;
        default: abort();
    }
}
void reference_group_stats(unsigned group, uint64_t *out) {
    struct os_refgrp *g=group==0?&host_leaf:group==1?&host_parent:&global_ref_group;
    out[0]=atomic_load(&g->grp_children);out[1]=atomic_load(&g->grp_count);
    out[2]=atomic_load(&g->grp_retain_total);out[3]=atomic_load(&g->grp_release_total);
}
unsigned reference_events(uint64_t *out) {
    for(unsigned i=0;i<host_event_count;i++) {
        out[i*3]=host_events[i].kind;
        out[i*3+1]=host_events[i].identity?42:0; /* normalize counter address */
        out[i*3+2]=host_events[i].operation;
    }
    return host_event_count;
}
