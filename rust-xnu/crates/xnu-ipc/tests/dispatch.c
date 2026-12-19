struct outcome { int32_t code; uint32_t name; uint32_t index; };
void DISPATCH(ipc_space_t s, uint32_t operation, uint32_t name, uintptr_t object,
    uint32_t needed, struct outcome *out) {
	ipc_entry_t entry=NULL;
	out->code=KERN_SUCCESS; out->name=0xaabbccdd; out->index=0x11223344;
	switch(operation) {
	case 0: entry=ipc_entry_lookup(s,name); out->index=entry ? (uint32_t)(entry-s->table.entries) : 0; break;
	case 1: out->code=ipc_entries_hold(s,needed); break;
	case 2: out->code=ipc_entry_claim(s,(void*)object,&out->name,&entry); break;
	case 3: out->code=ipc_entry_alloc(s,(void*)object,&out->name,&entry); break;
	case 4: out->code=ipc_entry_alloc_name(s,name,&entry); break;
	case 5: ipc_entry_dealloc(s,(void*)object,name,&s->table.entries[MACH_PORT_INDEX(name)]); break;
	case 6: ipc_entry_modified(s,name,&s->table.entries[MACH_PORT_INDEX(name)]); break;
	case 7: out->name=ipc_entry_name_mask(name); break;
	default: abort();
	}
	if(operation>=2 && operation<=4 && out->code==KERN_SUCCESS) { out->index=(uint32_t)(entry-s->table.entries); }
}
#ifdef PROVIDE_HOST_SUPPORT
void *xnu20_space_new(uint32_t count, uint32_t seed) {
	assert(count>=2 && count<=HOST_CAPACITY);
	ipc_space_t s=calloc(1,sizeof(*s)); assert(s); s->table.count=count;
	s->active=1; s->is_task=23; s->is_table_free=count-1; s->is_low_mod=count;
	s->is_prng.state=seed; s->table.entries[0].ie_next=1;
	for(uint32_t i=1;i<count;i++) {
		s->table.entries[i].ie_bits=IE_BITS_GEN_MASK;
		s->table.entries[i].ie_next = i+1<count ? i+1 : 0;
	}
	/* Independent hash fields must be preserved, even for freelist metadata. */
	for(uint32_t i=0;i<HOST_CAPACITY;i++) { s->table.entries[i].ie_dist=i*3; s->table.entries[i].ie_index=i^0x55555555; }
	return s;
}
void xnu20_space_free(void *p) { free(p); }
void xnu20_set_meta(ipc_space_t s, uint32_t field, uint32_t value) {
	switch(field) {
	case 0:s->locked=value;break; case 1:s->active=value;break;
	case 2:s->is_table_hashed=value;break; case 3:s->grow_mode=value;break;
	case 4:s->is_task=value;break; case 5:s->is_low_mod=value;break;
	case 6:s->is_high_mod=value;break; default:abort();
	}
}
void xnu20_set_entry(ipc_space_t s,uint32_t index,uintptr_t object,uint32_t bits,uint32_t request) {
	assert(index<s->table.count); s->table.entries[index].ie_object=(void*)object;
	s->table.entries[index].ie_bits=bits; s->table.entries[index].ie_request=request;
}
uint32_t xnu20_dump(ipc_space_t s, uint64_t *out) {
	uint32_t n=0;
#define PUT(v) out[n++]=(uint64_t)(v)
	PUT(s->table.count); PUT(s->is_table_hashed); PUT(s->is_table_free);
	PUT(s->is_low_mod); PUT(s->is_high_mod); PUT(s->is_entropy[0]);
	PUT(s->is_prng.state); PUT(s->is_prng.calls); PUT(s->is_task);
	PUT(s->active); PUT(s->locked); PUT(s->locks); PUT(s->unlocks);
	PUT(s->limits); PUT(s->grows); PUT(s->grow_mode); PUT(s->traces);
	PUT(s->last_name); PUT(s->last_bits); PUT(s->last_pid); PUT(s->trace_digest);
	for(uint32_t i=0;i<HOST_CAPACITY;i++) {
		PUT((uintptr_t)s->table.entries[i].ie_object); PUT(s->table.entries[i].ie_bits);
		PUT(s->table.entries[i].ie_request); PUT(s->table.entries[i].ie_dist); PUT(s->table.entries[i].ie_index);
	}
#undef PUT
	return n;
}
#endif

#if defined(CONFIG_XNU_RUST_IPC_ENTRY) && CONFIG_XNU_RUST_IPC_ENTRY
size_t xnu20_bridge_layout(uint32_t field) {
    switch(field) {
    case 0:return sizeof(struct xnu_ipc_entry_snapshot);
    case 1:return _Alignof(struct xnu_ipc_entry_snapshot);
    case 2:return offsetof(struct xnu_ipc_entry_snapshot,object);
    case 3:return offsetof(struct xnu_ipc_entry_snapshot,bits);
    case 4:return offsetof(struct xnu_ipc_entry_snapshot,request);
    case 5:return sizeof(struct xnu_ipc_space_state);
    case 6:return _Alignof(struct xnu_ipc_space_state);
    case 7:return offsetof(struct xnu_ipc_space_state,count);
    case 8:return offsetof(struct xnu_ipc_space_state,free);
    case 9:return offsetof(struct xnu_ipc_space_state,hashed);
    case 10:return offsetof(struct xnu_ipc_space_state,low_mod);
    case 11:return offsetof(struct xnu_ipc_space_state,high_mod);
    default:abort();
    }
}
#endif
