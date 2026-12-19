#include "wait_prelude.h"
struct wait_world wait_world;
struct wait_ledger_ids wait_ledgers={1,2};
static struct wait_event events[128], saved_events[128];
static size_t event_count;
static void event(uint64_t kind,uint64_t a,uint64_t b)
{
    assert(event_count < 128);
    struct wait_event *e=&events[event_count++];
    memset(e,0,sizeof(*e));
    e->kind=kind;e->a=a;e->b=b;e->run_count=wait_world.run_count;
    memcpy(e->threads,wait_world.threads,sizeof(e->threads));
}
thread_t wait_current_thread(void) { event(1,wait_world.current,0); return &wait_world.threads[wait_world.current]; }
processor_t wait_current_processor(void) { event(2,0,0); return &wait_world.processors[0]; }
void wait_assert_magic(thread_t t) { event(3,t->tid,0); assert(t->tid<2); }
bool wait_interrupts(void) { event(4,0,0); return false; }
void wait_lock(thread_t t) { event(5,t->tid,0); assert(t->lock==0); t->lock=1; }
void wait_unlock(thread_t t) { event(6,t->tid,0); assert(t->lock==1); t->lock=0; }
void wait_lock_assert(thread_t t,int a) { event(7,t->tid,a); assert(t->lock==1); }
bool wait_cancel(void *timer) { event(8,((thread_t)timer)->tid,0); return wait_world.cancel; }
void wait_power(boolean_t *a,boolean_t *b) { event(9,0,0); *a=(wait_world.power&4)?-7:(wait_world.power&1); *b=(wait_world.power&8)?3:((wait_world.power>>1)&1); }
uint64_t wait_approx_time(void) { event(10,0,0); return wait_world.now; }
uint64_t wait_abs_time(void) { event(11,0,0); return wait_world.now+1; }
void wait_check_time(uint64_t t) { event(12,t,0); }
void wait_timer_start(struct wait_timer *timer,uint64_t t) { event(13,t,0); timer->stamp=t; }
uint32_t wait_run_count_incr(thread_t t) { event(14,t->tid,0); return ++wait_world.run_count; }
uint32_t wait_load(uint32_t *p) { event(15,0,0); return *p; }
bool wait_should_propagate(thread_t self,thread_t t) { event(16,self->tid,t->tid); return wait_world.propagate; }
void wait_propagate(thread_t self,thread_t t) { event(17,self->tid,t->tid); }
int wait_tag(thread_t t) { event(18,t->tid,0); return t->tag; }
uint64_t wait_tid(thread_t t) { return t->tid; }
void wait_ledger(thread_t t,int ledger,int entry,int value) { event(19,t->tid,((uint64_t)ledger<<32)|((unsigned)entry<<16)|(unsigned)value); }
void wait_kperf(thread_t t,boolean_t a) { event(20,t->tid,a); }
void wait_reference(thread_t t) { event(21,t->tid,0); t->references++; }
void wait_setrun(thread_t t,uint32_t options) { event(22,t->tid,options); t->enqueues++;t->chosen_processor=&wait_world.processors[0]; }
int wait_is_kernel(thread_t t) { event(23,t->tid,0); return t->kernel; }
int wait_no_smt(thread_t t) { event(24,t->tid,0); return t->no_smt; }
bool wait_remove(thread_t t) { event(25,t->tid,0); return wait_world.removal; }
void wait_clear(thread_t t,int result) {
    event(26,t->tid,result);
    /* Deliberately drop/reacquire and mutate relevant state while the native
     * primitive runs. Rust must reread active, not use a borrowed snapshot. */
    wait_unlock(t); t->wait_result=result;
    if(wait_world.clear_rearm){t->wait_timer_active++;t->wait_timer_armed=true;}
    wait_lock(t);
}
void wait_backtrace(uint64_t *p,size_t n,void *a,void *b) { (void)a;(void)b;event(27,n,0);for(size_t i=0;i<n;i++)p[i]=i+91; }
void wait_panic(const char *s,...) { fprintf(stderr,"wait fixture panic: %s\n",s);abort(); }
void wait_trace_sleep(thread_t t) { (void)t;event(28,0,0); }
void wait_trace_iwakeup(thread_t t) { event(29,t->tid,0); }
void wait_trace_wakeup(thread_t t) { event(30,t->tid,0); }
void wait_trace_rt(uint64_t id,uint64_t deadline,uint64_t computation) { event(31,id,deadline);assert(computation==wait_world.threads[id].realtime.computation); }
void wait_trace_run(uint64_t id,int pri,int result,uint32_t count) { event(32,id,(uint32_t)result);assert(pri==wait_world.threads[id].sched_pri);assert(count==wait_world.run_count); }
uint32_t wait_initial_quantum_size(thread_t t) { event(34,t->tid,0);return wait_world.initial_quantum; }
uint64_t wait_cpu_remaining(uint64_t now) { event(35,now,0);return wait_world.cpu_remaining; }
static void sched_call(int kind,thread_t t) { event(33,t->tid,kind); }

struct wait_api {
    void (*expire)(void *,void *);
    int (*unblock)(thread_t,int);
    int (*allowed)(thread_t);
    void (*go)(thread_t,int,bool);
    int (*mark)(thread_t,int);
    int (*interrupt)(int);
    thread_t (*remove)(thread_t);
    thread_t (*prepare)(thread_t,uint32_t);
    void (*quantum)(thread_t,uint64_t);
    uint64_t (*read)(thread_t,uint32_t);
    void (*write)(thread_t,uint32_t,uint64_t);
    uint64_t (*op)(thread_t,void *,uint32_t,uint64_t);
    thread_t (*current)(void);
    processor_t (*processor)(void);
};
#include "wait_apis.h"
static const struct wait_api *active;
uint64_t xnu_sched_wait_read(thread_t t,uint32_t field) { return active->read(t,field); }
void xnu_sched_wait_write(thread_t t,uint32_t field,uint64_t v) { active->write(t,field,v); }
uint64_t xnu_sched_wait_op(thread_t t,void *c,uint32_t op,uint64_t v) { return active->op(t,c,op,v); }
thread_t xnu_sched_wait_current_thread(void) { return active->current(); }
processor_t xnu_sched_wait_current_processor(void) { return active->processor(); }
static uint64_t random64(uint64_t *s) { *s^=*s<<13;*s^=*s>>7;*s^=*s<<17;return *s; }
static void initialize(uint64_t *seed)
{
    memset(&wait_world,0,sizeof(wait_world));
    for(int i=0;i<2;i++) {
        thread_t t=&wait_world.threads[i];
        uint64_t x=random64(seed);
        t->tid=i;t->state=TH_RUN;t->options=x>>7;t->wait_result=5;
        t->sched_flags=(x>>16)&(TH_SFLAG_ABORTED_MASK|0x1080);
        t->sched_mode=x%4;t->sched_pri=(x>>4)%128;
        t->wait_timer_active=(x&1)?UINT16_MAX:1;t->wait_timer_armed=(x>>1)&1;
        t->wait_timer=t;t->realtime.constraint=x;t->realtime.computation=(x>>32)|1;
        t->realtime.deadline=random64(seed);t->last_made_runnable_time=random64(seed);
        t->last_basepri_change_time=random64(seed);t->runnable_timer.stamp=random64(seed);
        t->runnable_timer.accumulated=random64(seed);t->quantum_remaining=x;
        t->computation_metered=random64(seed);t->reason=x;t->pending_block_hint=x;
        t->thread_callout_interrupt_wakeups=UINT32_MAX;t->thread_callout_platform_idle_wakeups=UINT32_MAX;
        t->thread_timer_wakeups_bin_1=UINT32_MAX;t->thread_timer_wakeups_bin_2=UINT32_MAX;
        t->callout_woken_from_icontext=(x>>2)&1;t->callout_woken_from_platform_idle=(x>>3)&1;
        t->callout_woke_thread=(x>>8)&1;t->sched_call=(x&4)?sched_call:NULL;
        t->t_ledger=31;t->tag=(x&8)?THREAD_TAG_CALLOUT:0;t->kernel=(x>>6)&1;
        t->started=(x>>9)&1;t->no_smt=(x>>10)&1;
        t->bound_processor=(x&64)?&wait_world.processors[(x>>11)&1]:NULL;
        t->th_bound_cluster_id=(x>>12)%3-1;
        wait_world.processors[i].current_pri=(x>>14)%128;
        wait_world.processors[i].processor_set=&wait_world.psets[i];
        wait_world.psets[i].pset_id=i;
    }
    uint64_t x=random64(seed);
    wait_world.current=x&1;wait_world.power=(x>>1)&15;wait_world.cancel=(x>>3)&1;
    wait_world.propagate=(x>>4)&1;wait_world.removal=(x>>5)&1;wait_world.clear_rearm=(x>>6)&1;
    wait_world.allow_handoff=(x>>7)&1;wait_world.run_count=x;wait_world.now=random64(seed);
    /* Include absolute-time addition overflow and both inclusive bin boundaries. */
    if(x&8)wait_world.now=UINT64_MAX-3;
    static const uint64_t ttds[]={0,1,100,101,200,201,UINT64_MAX};
    wait_world.processors[0].timer_call_ttd=ttds[(x>>9)%7];
    wait_world.ttd_bin1=100;wait_world.ttd_bin2=200;
    wait_world.max_rt=300000;wait_world.max_fixed=200000;
    wait_world.cpulimit=(x>>15)&1;wait_world.cpu_remaining=(x&4)?0:((x>>17)|1);
    wait_world.initial_quantum=(uint32_t)((x>>16)|1);
}
static int invoke(const struct wait_api *api,unsigned operation,int arg)
{
    thread_t t=&wait_world.threads[0];
    active=api;
    switch(operation) {
    case 0:return api->mark(t,arg);
    case 1:return api->unblock(t,arg%6);
    case 2:api->go(t,arg%6,arg&1);return 0;
    case 3:return api->interrupt(arg);
    case 4:api->expire(t,NULL);return 0;
    case 5:return api->allowed(t);
    case 6:return api->remove(t)!=NULL;
    case 7:return api->prepare(t,(uint32_t)arg)!=NULL;
    case 8: {
        int result=api->mark(t,arg);
        if(result==THREAD_WAITING) {
            /* Native waitq removal clears the safe point before thread_go;
             * choose both pre-context-switch and fully asleep wake cases. */
            t->at_safe_point=false;t->state|=TH_WAKING;
            if(arg&32)t->state&=~TH_RUN;
            api->go(t,0,(arg&64)!=0);
        }
        return result;
    }
    case 9:api->quantum(t,wait_world.now);return 0;
    default:abort();
    }
}
int scheduler_wait_reference(uint64_t seed,uint32_t steps)
{
    for(unsigned cfg=0;cfg<32;cfg++) {
        for(uint32_t n=0;n<steps;n++) {
            initialize(&seed);
            unsigned operation=n%10;
            int arg=(int)random64(&seed);
            /* valid entry preconditions, including all interruptibility masks */
            thread_t t=&wait_world.threads[0];
            if(operation==0||operation==8) {
                t->lock=1;t->state=TH_RUN|((operation==0&&(n&16))?TH_TERMINATE:0);
                arg=(arg&~3)|(int)((n/8)%4);
            } else if(operation==1||operation==2) {
                t->lock=1;t->state=TH_WAIT|TH_WAKING|((n&16)?TH_RUN:0)|((n&32)?TH_UNINT:0);
                if(t->sched_call)t->state|=TH_WAIT_REPORT;
                if(operation==2)wait_world.current=1;
            }
            struct wait_world initial=wait_world,expected;
            int wanted=0;size_t expected_events=0;
            for(unsigned mode=0;mode<3;mode++) {
                wait_world=initial;event_count=0;memset(events,0,sizeof(events));
                int result=invoke(&all_apis[cfg*3+mode],operation,arg);
                if(mode==0) {
                    expected=wait_world;wanted=result;expected_events=event_count;
                    memcpy(saved_events,events,sizeof(events));
                } else if(result!=wanted||memcmp(&wait_world,&expected,sizeof(expected))||event_count!=expected_events||memcmp(events,saved_events,sizeof(events))) {
                    fprintf(stderr,"wait oracle mismatch cfg=%u step=%u operation=%u mode=%u result=%d/%d events=%zu/%zu\n",cfg,n,operation,mode,result,wanted,event_count,expected_events);
                    for(size_t i=0;i<event_count&&i<expected_events;i++)if(memcmp(&events[i],&saved_events[i],sizeof(events[i]))){fprintf(stderr,"first event difference %zu kinds %llu/%llu\n",i,(unsigned long long)events[i].kind,(unsigned long long)saved_events[i].kind);break;}
                    return 1;
                }
            }
        }
    }
    return 0;
}
