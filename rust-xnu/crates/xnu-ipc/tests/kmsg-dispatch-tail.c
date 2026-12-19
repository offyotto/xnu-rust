int32_t KMSG_DISPATCH(struct kmsg_fixture *fixture, uint32_t operation,
    uint32_t queue, uint32_t index, uint32_t other, uint8_t qos) {
	assert(queue<3 && index<NODE_COUNT && other<3);
	ipc_kmsg_queue_t q=&fixture->queues[queue];
	ipc_kmsg_t m=&fixture->nodes[index];
	switch(operation) {
	case 0: return ipc_kmsg_enqueue(q,m);
	case 1: return ipc_kmsg_enqueue_qos(q,m);
	case 2: ipc_kmsg_rmqueue(q,m); return 0;
	case 3: return ipc_kmsg_override_qos(q,m,qos);
	case 4:
		current.ith_messages=*q;
		{ bool result=ipc_kmsg_delayed_destroy_queue(&fixture->queues[other]); *q=current.ith_messages; return result; }
	case 5: m->ikm_qos_override=qos; return 0;
	case 6:
		current.ith_messages=*q;
		{ bool result=ipc_kmsg_delayed_destroy(m); *q=current.ith_messages; return result; }
	case 7:
#if defined(CONFIG_XNU_RUST_IPC_KMSG_QUEUE) && CONFIG_XNU_RUST_IPC_KMSG_QUEUE
		return ipc_kmsg_queue_concat_rust(q,q);
#else
		return circle_queue_concat_tail(q,q);
#endif
	default: abort();
	}
}
#ifdef PROVIDE_KMSG_SUPPORT
void *xnu20_kmsg_new(void) {
	struct kmsg_fixture *f=calloc(1,sizeof(*f));assert(f);
	for(uint32_t i=0;i<NODE_COUNT;i++) {
		f->nodes[i].id=i; f->nodes[i].leading_padding[0]=0x42ac0000+i;
		f->nodes[i].payload_guard[1]=0x531f0000+i;
	}
	return f;
}
void xnu20_kmsg_free(void *p) {free(p);}
static uint32_t node_id(queue_entry_t e) {return e ? cqe_element(e,struct ipc_kmsg,ikm_link)->id+1 : 0;}
uint32_t xnu20_kmsg_dump(struct kmsg_fixture *f,uint64_t *out) {
	uint32_t n=0;
	for(uint32_t q=0;q<3;q++) {out[n++]=node_id(f->queues[q].head);}
	for(uint32_t i=0;i<NODE_COUNT;i++) {
		struct ipc_kmsg *m=&f->nodes[i];
		out[n++]=node_id(m->ikm_link.next);out[n++]=node_id(m->ikm_link.prev);
		out[n++]=m->ikm_qos_override;out[n++]=m->id;
		out[n++]=m->leading_padding[0];out[n++]=m->payload_guard[1];
	}
	return n;
}
#endif
