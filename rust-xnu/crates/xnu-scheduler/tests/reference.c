/* Differentially drive the original and actual gated production entry points.
 * Events expose callback order, including old count and visibility at clear.
 * No scheduler implementation is copied here. All selection/linking/accounting
 * functions reside in generated original.c and candidate.c from their sources. */
#include "prelude.h"
void ref_run_queue_init(run_queue_t);
boolean_t ref_run_queue_enqueue(run_queue_t, thread_t, sched_options_t);
thread_t ref_run_queue_dequeue(run_queue_t, sched_options_t);
void ref_run_queue_remove(run_queue_t, thread_t);
thread_t ref_run_queue_peek(run_queue_t);
void ref_sched_stats_handle_runq_change(struct runq_stats *, int);
void ref_timer_init(timer_t);
void ref_timer_start(timer_t, uint64_t);
void ref_timer_stop(timer_t, uint64_t);
void ref_timer_update(timer_t, uint64_t);
uint64_t candidate_timer_grab(timer_t);
void candidate_timer_copy(timer_t, timer_t);
#define MAGIC UINT64_C(0x1234abcdccbb4321)
#define N 128
#define Q 3
struct context { struct run_queue *q; uint64_t clock; uint64_t events[64]; size_t nevents; };
static struct context *current;
static uint64_t preempt[2];
bool sched_stats_active;
void panic(const char *format, ...) { (void)format; abort(); }
void ml_fatal_trap_invalid_list_linkage(unsigned long p) { (void)p; abort(); }
static void event(unsigned op, unsigned arg) {
    assert(current && current->nevents + 2 <= 64);
    current->events[current->nevents++] = ((uint64_t)op << 32) | arg;
    current->events[current->nevents++] = ((uint64_t)(uint16_t)current->q->highq << 48) |
        ((uint64_t)(uint16_t)current->q->urgency << 32) | (unsigned)current->q->count;
}
void host_validate(thread_t t) { assert(t->thread_magic == MAGIC); event(1, t->id); }
void thread_assert_runq_nonnull(thread_t t) { assert(t->runq != 0); event(2,t->id); }
void thread_clear_runq(thread_t t) {
    assert(t->runq != 0); event(3,t->id); t->runq = 0;
    /* Simulates another CPU owning thread_lock immediately after publication. */
    if(t->mutate_on_clear) t->sched_pri = -999;
}
int priority_is_urgent(int p) { assert(p>=0 && p<NRQS); event(4,p); return bitmap_test(preempt,p); }
uint64_t mach_absolute_time(void) { event(5,0); return current->clock; }
static uint64_t next(uint64_t *seed) { uint64_t s=*seed; s^=s<<13; s^=s>>7; s^=s<<17; return *seed=s; }
static int id(queue_entry_t e) { return e ? cqe_element(e, struct thread, runq_links)->id : -1; }
static int tid(thread_t t) { return t ? t->id : -1; }
static void same(struct run_queue *a, struct run_queue *b, struct thread *ta, struct thread *tb) {
    assert(a->highq==b->highq && a->count==b->count && a->urgency==b->urgency);
    assert(!memcmp(a->bitmap,b->bitmap,sizeof(a->bitmap)));
    assert(!memcmp(&a->runq_stats,&b->runq_stats,sizeof(a->runq_stats)));
    unsigned count=0, urgent=0; int high=-1;
    for(int p=0;p<NRQS;p++) {
        queue_entry_t ea=a->queues[p].head, eb=b->queues[p].head;
        assert(id(ea)==id(eb));
        assert(bitmap_test(a->bitmap,p)==(ea!=NULL));
        if(ea) {
            high=p; unsigned in_bucket=0;
            do {
                assert(id(ea)==id(eb));
                assert(ea->next->prev==ea && ea->prev->next==ea);
                assert(eb->next->prev==eb && eb->prev->next==eb);
                assert(id(ea->prev)==id(eb->prev));
                assert(cqe_element(ea,struct thread,runq_links)->sched_pri==p);
                count++; urgent+=bitmap_test(preempt,p); assert(++in_bucket<=N);
                ea=ea->next; eb=eb->next;
            } while(ea!=a->queues[p].head);
            assert(eb==b->queues[p].head);
        }
    }
    assert(high==a->highq && count==(unsigned)a->count && urgent==(unsigned)a->urgency);
    for(int n=0;n<N;n++) {
        assert(ta[n].runq==tb[n].runq && ta[n].sched_pri==tb[n].sched_pri);
        if(!ta[n].runq) {
            assert(!ta[n].runq_links.next && !ta[n].runq_links.prev);
            assert(!tb[n].runq_links.next && !tb[n].runq_links.prev);
        }
    }
}
int scheduler_reference_run(uint64_t seed, unsigned steps, int enabled) {
    struct run_queue a[Q],b[Q]; struct thread ta[N]={0},tb[N]={0};
    struct context ca={0},cb={0};
    memset(a,0,sizeof a);memset(b,0,sizeof b);
    preempt[0]=next(&seed);preempt[1]=next(&seed)&UINT32_MAX;
    sched_stats_active=enabled;
    for(int i=0;i<N;i++) { ta[i].id=tb[i].id=i;ta[i].thread_magic=tb[i].thread_magic=MAGIC; }
    for(int q=0;q<Q;q++) {
        a[q].runq_stats.count_sum=b[q].runq_stats.count_sum=UINT64_MAX-q;
        a[q].runq_stats.last_change_timestamp=b[q].runq_stats.last_change_timestamp=next(&seed);
        ref_run_queue_init(a+q);run_queue_init(b+q);
        same(a+q,b+q,ta,tb);
    }
    for(unsigned step=0;step<steps;step++) {
        unsigned n=next(&seed)%N,q=next(&seed)%Q,op=next(&seed)%5;
        uint32_t options=next(&seed)&31;
        if(ta[n].runq) q=ta[n].runq-1;
        ca.q=a+q;cb.q=b+q;ca.clock=cb.clock=next(&seed);ca.nevents=cb.nevents=0;
        if(!ta[n].runq && op<3) {
            int pri=next(&seed)%NRQS;
            ta[n].sched_pri=tb[n].sched_pri=pri;ta[n].runq=tb[n].runq=q+1;
            ta[n].mutate_on_clear=tb[n].mutate_on_clear=(step&1)!=0;
            current=&ca;int ra=ref_run_queue_enqueue(a+q,ta+n,options);
            current=&cb;int rb=run_queue_enqueue(b+q,tb+n,options);assert(ra==rb);
        } else if(ta[n].runq && op<3) {
            current=&ca;ref_run_queue_remove(a+q,ta+n);
            current=&cb;run_queue_remove(b+q,tb+n);
        } else if(a[q].count && op==3) {
            current=&ca;int ra=tid(ref_run_queue_dequeue(a+q,options));
            current=&cb;int rb=tid(run_queue_dequeue(b+q,options));assert(ra==rb);
        } else {
            current=&ca;int ra=tid(ref_run_queue_peek(a+q));
            current=&cb;int rb=tid(run_queue_peek(b+q));assert(ra==rb);
        }
        assert(ca.nevents==cb.nevents && !memcmp(ca.events,cb.events,ca.nevents*sizeof(uint64_t)));
        for(int k=0;k<Q;k++) same(a+k,b+k,ta,tb);
    }
    return 0;
}
int scheduler_accounting_reference(uint64_t seed, unsigned steps) {
    struct timer a={0},b={0};struct runq_stats sa={0},sb={0};
    struct run_queue q={0};struct context ctx={.q=&q};current=&ctx;
    for(unsigned n=0;n<steps;n++) {
        uint64_t stamp=next(&seed);unsigned op=next(&seed)%4;
        switch(op) {
        case 0: ref_timer_init(&a);timer_init(&b);break;
        case 1: ref_timer_start(&a,stamp);timer_start(&b,stamp);break;
        case 2: ref_timer_stop(&a,stamp);timer_stop(&b,stamp);break;
        default: ref_timer_update(&a,stamp);timer_update(&b,stamp);break;
        }
        assert(!memcmp(&a,&b,sizeof a));
        assert(timer_grab(&a)==candidate_timer_grab(&b));
        struct timer snapshot;candidate_timer_copy(&snapshot,&b);
        assert(!memcmp(&a,&snapshot,sizeof a));
        int count=(int)next(&seed);
        ctx.clock=stamp;ctx.nevents=0;ref_sched_stats_handle_runq_change(&sa,count);
        ctx.nevents=0;sched_stats_handle_runq_change(&sb,count);
        assert(!memcmp(&sa,&sb,sizeof sa));
    }
    return 0;
}
size_t scheduler_layout(unsigned n) {
    switch(n) {
    case 0: return sizeof(struct run_queue);
    case 1: return _Alignof(struct run_queue);
    case 2: return offsetof(struct run_queue,bitmap);
    case 3: return offsetof(struct run_queue,queues);
    case 4: return offsetof(struct run_queue,runq_stats);
    case 5: return sizeof(struct timer);
    case 6: return sizeof(struct runq_stats);
    case 7: return sizeof(queue_chain_t);
    default:return 0;
    }
}
