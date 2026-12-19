// Host differential of the real sched_clutch.c three-link transactions. The
// surrounding policy/group/CPU decisions are NOT emulated or claimed ported.
#include <cassert>
#include <cstddef>
#include <cstdint>
#include <cstdlib>
#include <cstring>
#define KERNEL 0
#define KERNEL_PRIVATE 1
#define CONFIG_KERNEL_TAGGING 0
#define OS_NOINLINE __attribute__((noinline))
#define __unused __attribute__((unused))
#define __improbable(x) (x)
#define __compiler_barrier() __asm__ volatile("" ::: "memory")
#define __enum_decl(name,type,...) enum name : type __VA_ARGS__
#define MACRO_BEGIN do {
#define MACRO_END } while(false)
#define __container_of(p,t,f) ((t *)((char *)(p)-offsetof(t,f)))
extern "C" {
void *_NSConcreteGlobalBlock[32] = {};
void *_NSConcreteStackBlock[32] = {};
void ml_fatal_trap_invalid_list_linkage(unsigned long) __attribute__((noreturn));
}
#include "queue.h"
#include "osfmk/kern/priority_queue.h"
#include "libkern/c++/priority_queue.cpp"
#define SCHED_TAILQ 1
struct bucket {
    priority_queue_sched_stable_max scb_thread_runq;
    priority_queue_sched_max scb_clutchpri_prioq;
    queue_head_t scb_thread_timeshare_queue;
};
struct clutch_thread {
    uint64_t id;
    char pad[32];
    priority_queue_entry_stable th_clutch_runq_link;
    priority_queue_entry_sched th_clutch_pri_link;
    queue_chain_t th_clutch_timeshare_link;
    int sched_pri,base_pri;
    bool promoted,linked;
};
static bool sched_thread_sched_pri_promoted(clutch_thread *t) { return t->promoted; }
#include "ref_clutch.h"
#define CONFIG_SCHED_TIMESHARE_CORE 1
#define CONFIG_RUST_SCHEDULER 1
extern "C" {
#include "osfmk/kern/rust_sched.h"
}
#include "candidate_clutch.h"
static uint64_t next(uint64_t &s) { s^=s<<13;s^=s>>7;s^=s<<17;return s; }
static uint64_t norm(void *ptr, bucket *b, clutch_thread *threads) {
    if(!ptr) return 0;
    uintptr_t p=(uintptr_t)ptr, bh=(uintptr_t)b, th=(uintptr_t)threads;
    if(p>=bh && p<bh+sizeof(bucket)) return 1+(p-bh);
    assert(p>=th && p<th+sizeof(clutch_thread)*128);
    return 4096+(p-th);
}
static void same(bucket &a,bucket &b,clutch_thread *ta,clutch_thread *tb) {
    assert(norm(a.scb_thread_runq.pq_root,&a,ta)==norm(b.scb_thread_runq.pq_root,&b,tb));
    assert(norm(a.scb_clutchpri_prioq.pq_root,&a,ta)==norm(b.scb_clutchpri_prioq.pq_root,&b,tb));
    assert(norm(a.scb_thread_timeshare_queue.next,&a,ta)==norm(b.scb_thread_timeshare_queue.next,&b,tb));
    for(int n=0;n<128;n++) {
        auto &ra=ta[n].th_clutch_runq_link;auto &rb=tb[n].th_clutch_runq_link;
        auto &pa=ta[n].th_clutch_pri_link;auto &pb=tb[n].th_clutch_pri_link;
        assert(ra.key==rb.key && ra.stamp==rb.stamp && pa.key==pb.key);
        if(!ta[n].linked) {
            assert(!ta[n].th_clutch_timeshare_link.next && !tb[n].th_clutch_timeshare_link.next);
            continue;
        }
        assert(norm(ra.next,&a,ta)==norm(rb.next,&b,tb));
        assert(norm(ra.prev,&a,ta)==norm(rb.prev,&b,tb));
        assert(norm((void *)((uintptr_t)ra.child<<16>>16),&a,ta)==norm((void *)((uintptr_t)rb.child<<16>>16),&b,tb));
        assert(norm(pa.next,&a,ta)==norm(pb.next,&b,tb));
        assert(norm(pa.prev,&a,ta)==norm(pb.prev,&b,tb));
        assert(norm((void *)((uintptr_t)pa.child<<16>>16),&a,ta)==norm((void *)((uintptr_t)pb.child<<16>>16),&b,tb));
        auto ea=&ta[n].th_clutch_timeshare_link;auto eb=&tb[n].th_clutch_timeshare_link;
        assert(norm(ea->next,&a,ta)==norm(eb->next,&b,tb));
        assert(norm(ea->prev,&a,ta)==norm(eb->prev,&b,tb));
    }
}
extern "C" int scheduler_clutch_reference(uint64_t seed,unsigned steps) {
    bucket a={},b={};clutch_thread ta[128]={},tb[128]={};
    queue_init(&a.scb_thread_timeshare_queue);queue_init(&b.scb_thread_timeshare_queue);
    for(int n=0;n<128;n++) ta[n].id=tb[n].id=n;
    for(unsigned step=0;step<steps;step++) {
        unsigned n=next(seed)%128;
        if(!ta[n].linked) {
            ta[n].sched_pri=tb[n].sched_pri=next(seed)%128;
            ta[n].base_pri=tb[n].base_pri=next(seed)%128;
            ta[n].promoted=tb[n].promoted=next(seed)&1;
            uint64_t stamp=next(seed)&255;uint32_t options=next(seed)&31;
            ref_insert(&a,ta+n,stamp,options);candidate_insert(&b,tb+n,stamp,options);
            ta[n].linked=tb[n].linked=true;
        } else {
            ref_remove(&a,ta+n);candidate_remove(&b,tb+n);
            ta[n].linked=tb[n].linked=false;
        }
        same(a,b,ta,tb);
    }
    while(a.scb_thread_runq.pq_root) {
        auto t=__container_of(a.scb_thread_runq.pq_root,clutch_thread,th_clutch_runq_link);
        auto u=__container_of(b.scb_thread_runq.pq_root,clutch_thread,th_clutch_runq_link);
        assert(t->id==u->id);ref_remove(&a,t);candidate_remove(&b,u);t->linked=u->linked=false;
        same(a,b,ta,tb);
    }
    assert(!b.scb_thread_runq.pq_root);
    return 0;
}
