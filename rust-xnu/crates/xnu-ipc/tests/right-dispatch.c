int32_t DISPATCH(void *f, uint32_t op, uint32_t name, uint32_t other, uint16_t reason) {
    F=f;
    struct space *s=&F->space;
    ipc_entry_t e=&F->a.entries[1], e2=&F->a.entries[7];
    ipc_object_t object=&F->ports[3];
    uint32_t bits=0x5a5a5a5a, refs=0xa5a5a5a5, n=0x12345678;
    int32_t result=0;
    F->event_count=0;
    if (op==3 || op==4 || op==5 || op==6 || op==8 || op==9 || op==11) s->locked=1;
    if (op==3 || op==4) F->ports[0].locked=1;
    switch(op) {
    case 0: result=ipc_right_lookup_read(s,name,&bits,&object);break;
    case 1: e=e2;result=ipc_right_lookup_write(s,name,&e);break;
    case 2: e=e2;result=ipc_right_lookup_two_write(s,name,&e,other,&e2);break;
    case 3: e=e2;result=ipc_right_reverse(s,&F->ports[0],&n,&e);break;
    case 4: object=ipc_right_request_cancel(&F->ports[0],name,e);break;
    case 5: result=ipc_right_inuse(e);break;
    case 6: result=ipc_right_check(s,&F->ports[0],name,e,reason);break;
    case 7: ipc_right_terminate(s,name,e);break;
    case 8: result=ipc_right_destroy(s,name,e);break;
    case 9: result=ipc_right_info(s,name,e,&bits,&refs);break;
    case 10: e=e2;result=ipc_right_lookup_two_write(s,name,&e,other,&e);break;
    case 11: result=ipc_right_info(s,name,e,&bits,&bits);break;
    default: abort();
    }
    F->out_bits=bits; F->out_refs=refs; F->out_name=n;
    F->out_entry=entry_id(e); F->out_entry2=entry_id(e2); F->out_object=port_id(object);
    return result;
}
#ifdef PROVIDE_RIGHT_SUPPORT
void *xnu26_right_new(void) { return calloc(1,sizeof(struct fixture)); }
void xnu26_right_free(void *p) { free(p); }
void xnu26_right_setup(void *ptr,uint32_t bits,uint32_t flags,uint32_t request,uint32_t reqtype,uint64_t context,uint32_t srights,uint32_t phase) {
    struct fixture *f=ptr; memset(f,0,sizeof(*f));
    f->a.guard=0x617261797461626c; f->a.count=8;
    f->space.guard=0x7370616365677561;f->space.is_table=(flags&1)?&f->a:NULL;
    f->space.hashed=(flags&64)?1:0;f->phase=phase;
    for(uint32_t i=0;i<8;i++) {
        f->a.entries[i].guard0=0xabcdef0000+i; f->a.entries[i].guard1=0x1034560000+i;
        f->a.entries[i].hash_words=0x9876540000+i;
    }
    for(uint32_t i=0;i<4;i++) {
        struct port *p=&f->ports[i];p->id=i+1;p->active=1;p->lockable=1;p->refs=2;p->sorights=1;
        p->guard0=0x1122330000+i;p->guard1=0x3322110000+i;
    }
    struct port *p=&f->ports[0];p->active=(flags&2)!=0;p->lockable=(flags&16)!=0;
    p->ip_guarded=(flags&4)!=0;p->ip_context=context;p->ip_srights=srights;p->request_type=reqtype;
    p->receiver=(flags&8)?&f->space:NULL;p->receiver_name=MACH_PORT_MAKE(1,IE_BITS_GEN(bits));
    p->request=request?&f->ports[1]:NULL;p->nsnotify=(flags&32)?&f->ports[2]:NULL;
    p->mscount=0x87654321;p->ns_kobj=(flags&128)!=0;
    f->a.entries[1].ie_bits=bits;f->a.entries[1].ie_request=request;
    f->a.entries[1].ie_object=(flags&256)?NULL:p;
    f->a.entries[2].ie_bits=bits;f->a.entries[2].ie_object=p;
    f->b=f->a;
}
uint32_t xnu26_right_dump(void *ptr,uint64_t *out) {
    struct fixture *f=ptr;F=f;uint32_t n=0;
#define D(v) out[n++]=(uint64_t)(v)
    D(f->space.is_table==&f->a?1:f->space.is_table==&f->b?2:0);D(f->space.locked);D(f->space.hashed);D(f->space.modified);D(f->space.dealloc);
    D(f->smr);D(f->loads);D(f->out_bits);D(f->out_refs);D(f->out_name);D(f->out_entry);D(f->out_entry2);D(f->out_object);
    for(uint32_t t=0;t<2;t++) {
        struct table *a=t?&f->b:&f->a;D(a->guard);D(a->count);
        for(uint32_t i=0;i<8;i++) {struct entry *e=&a->entries[i];D(e->guard0);D(e->ie_bits);D(e->ie_request);D(port_id(e->ie_object));D(e->hash_words);D(e->guard1);}
    }
    for(uint32_t i=0;i<4;i++) {
        struct port *p=&f->ports[i];D(p->guard0);D(p->locked);D(p->active);D(p->lockable);D(p->ip_srights);D(p->sorights);D(p->refs);D(p->ip_guarded);D(p->ip_context);
        D(p->receiver==&f->space);D(p->receiver_name);D(p->request_type);D(port_id(p->request));D(port_id(p->nsnotify));D(p->mscount);D(p->ns_kobj);D(p->guard1);
    }
    D(f->event_count); for(uint32_t i=0;i<f->event_count;i++) D(f->events[i]);
#undef D
    return n;
}
uint64_t xnu26_right_layout(uint32_t index) {
    switch(index) {
    case 0:return sizeof(struct xnu_ipc_right_nsenders);
    case 1:return _Alignof(struct xnu_ipc_right_nsenders);
    case 2:return offsetof(struct xnu_ipc_right_nsenders,port);
    case 3:return offsetof(struct xnu_ipc_right_nsenders,mscount);
    case 4:return offsetof(struct xnu_ipc_right_nsenders,is_kobject);
    default:abort();
    }
}
void xnu26_right_schedule(void *ptr, uint32_t growth_at, uint32_t mutation_at, uint32_t kind) {
    struct fixture *f = ptr;
    assert(growth_at < 6 && mutation_at < 6 && kind >= 1 && kind <= 3);
    assert(f->phase == 0 && f->space.is_table == &f->a);
    f->scheduled = 1;
    f->growth_at = growth_at;
    f->mutation_at = mutation_at;
    f->mutation_kind = kind;
    f->original_bits = f->a.entries[1].ie_bits;
    f->a.count = 4;
    f->b.count = 4;
}
uint32_t xnu26_right_schedule_snapshot(void *ptr, uint64_t *out) {
    struct fixture *f = ptr;
    uint32_t n = 0;
#define S(v) out[n++] = (uint64_t)(v)
    S(f->growth_done); S(f->mutation_done); S(f->mutation_blocked); S(f->checkpoints);
    S(f->first_table); S(f->second_table); S(f->original_bits);
    S(f->a.entries[1].ie_bits); S(f->b.entries[1].ie_bits);
    S(f->space.locked); S(f->ports[0].locked); S(f->smr);
    S(f->ports[0].refs); S(f->ports[0].ip_srights);
    S(f->out_bits); S(f->out_object);
#undef S
    return n;
}
#endif
