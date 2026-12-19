void DISPATCH(void *fixture,uint32_t op,uint32_t value,uint32_t die) {
    F=fixture;F->policy.pol_kobject_no_senders=kobject_callback;F->events_count=0;ipc_port_t p=&F->p[0];ipc_notify_nsenders_t token={};
    if(op==5 || op==7 || op==8) {p->locked=1;}
    switch(op) {
    case 0:ipc_notify_dead_name(p,value);break;
    case 1:ipc_notify_send_possible(p,value);break;
    case 2:ipc_notify_port_deleted(p,value);break;
    case 3:ipc_notify_no_senders_mqueue(p,value);break;
    case 4:ipc_notify_port_destroyed(p,&F->p[1]);break;
    case 5:token=ipc_notify_no_senders_prepare(p);break;
    case 6:ipc_notify_no_senders_kobject(p,value);break;
    case 7:ipc_notify_send_once_and_unlock(p);break;
    case 8:
        token=ipc_notify_no_senders_prepare(p);p->locked=0;
        if(token.ns_notify && die){token.ns_notify->active=0;}
        ipc_notify_no_senders_emit(token);break;
    case 9:ipc_notify_no_senders_emit(token);break;
    default:abort();
    }
    F->token_port=token.ns_notify?token.ns_notify->id:0;F->token_count=token.ns_mscount;F->token_kind=token.ns_is_kobject;
}
#ifdef PROVIDE_NOTIFY_SUPPORT
void *xnu26_notify_new(void) { return calloc(1,sizeof(struct fixture)); }
void xnu26_notify_free(void *f) { free(f); }
void xnu26_notify_setup(void *fixture,uint32_t flags,uint32_t count,uint64_t reply,int32_t send_result) {
    struct fixture *f=fixture;memset(f,0,sizeof(*f));f->flags=flags;f->send_result=send_result;
    f->policy.pol_notif_no_senders=(flags&8)!=0;f->policy.pol_kobject_no_senders=kobject_callback;
    for(uint32_t i=0;i<2;i++){f->p[i].id=i+1;f->p[i].refs=2;f->p[i].sonce=1;f->p[i].guard0=0x12345abcdef+i;f->p[i].guard1=0x98765fedcba+i;}
    struct port *p=&f->p[0];p->active=(flags&1)!=0;p->kind=(flags&2)?2:1;p->kernel_space=(flags&16)!=0;p->full=(flags&32)!=0;
    p->ip_nsrequest=(flags&4)?&f->p[1]:NULL;p->ip_mscount=count;p->ip_reply_context=reply;f->p[1].active=(flags&64)==0;
}
uint32_t xnu26_notify_dump(void *fixture,uint64_t *out) {
    struct fixture *f=fixture;uint32_t n=0;
#define D(v) out[n++]=(uint64_t)(v)
    D(f->token_port);D(f->token_count);D(f->token_kind);
    for(uint32_t i=0;i<2;i++) {struct port *p=&f->p[i];D(p->guard0);D(p->active);D(p->locked);D(p->kind);D(p->refs);D(p->sonce);D(p->kernel_space);D(p->full);D(p->ip_nsrequest?p->ip_nsrequest->id:0);D(p->ip_mscount);D(p->ip_reply_context);D(p->guard1);}
    D(f->events_count);for(uint32_t i=0;i<f->events_count;i++)D(f->events[i]);
#undef D
    return n;
}
#endif
