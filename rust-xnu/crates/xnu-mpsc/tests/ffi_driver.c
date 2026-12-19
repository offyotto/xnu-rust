/* Called from the Rust integration test; all six operations below call back
 * into exported Rust symbols with C queue/node/dependency-token layouts. */
#undef mpsc_queue_restore_batch
#undef mpsc_queue_dequeue_batch
#undef mpsc_queue_batch_next
extern void xnu_mpsc_queue_init(mpsc_queue_head_t);
extern bool xnu_mpsc_queue_append(mpsc_queue_head_t, mpsc_queue_chain_t);
extern bool xnu_mpsc_queue_append_list(mpsc_queue_head_t, mpsc_queue_chain_t, mpsc_queue_chain_t);
extern mpsc_queue_chain_t mpsc_queue_dequeue_batch(mpsc_queue_head_t, mpsc_queue_chain_t *, os_atomic_dependency_t);
extern mpsc_queue_chain_t mpsc_queue_batch_next(mpsc_queue_chain_t, mpsc_queue_chain_t);
extern void mpsc_queue_restore_batch(mpsc_queue_head_t, mpsc_queue_chain_t, mpsc_queue_chain_t);

int reference_drive_rust_abi(void)
{
    struct mpsc_queue_head q;
    struct mpsc_queue_chain a, b, c;
    mpsc_queue_chain_t tail = &a;
    xnu_mpsc_queue_init(&q);
    if (mpsc_queue_dequeue_batch(&q, &tail, (os_atomic_dependency_t){0}) != NULL || tail != NULL) return 1;
    atomic_init(&a.mpqc_next, &b);
    atomic_init(&b.mpqc_next, NULL);
    atomic_init(&c.mpqc_next, NULL);
    if (!xnu_mpsc_queue_append_list(&q, &a, &b)) return 2;
    if (xnu_mpsc_queue_append(&q, &c)) return 3;
    if (mpsc_queue_dequeue_batch(&q, &tail, (os_atomic_dependency_t){0}) != &a || tail != &c) return 4;
    if (mpsc_queue_batch_next(&a, tail) != &b) return 5;
    if (mpsc_queue_batch_next(&b, tail) != &c) return 6;
    if (mpsc_queue_batch_next(&c, tail) != NULL) return 7;
    mpsc_queue_restore_batch(&q, &b, &c);
    if (mpsc_queue_dequeue_batch(&q, &tail, (os_atomic_dependency_t){0}) != &b || tail != &c) return 8;
    if (mpsc_queue_batch_next(&b, tail) != &c) return 9;
    if (mpsc_queue_batch_next(&c, tail) != NULL) return 10;
    if (mpsc_queue_dequeue_batch(&q, &tail, (os_atomic_dependency_t){0}) != NULL || tail != NULL) return 11;
    return 0;
}
