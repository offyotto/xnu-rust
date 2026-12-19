#include "host.h"
#include <stdlib.h>
#include <string.h>
#include <stdarg.h>
#include <stdio.h>
#include <unistd.h>
#include <sys/wait.h>
#include <signal.h>

uint32_t sb_max = 8388608, sb_efficiency = 8;
int max_protohdr = 64;
static _Thread_local uint32_t free_serial;
static _Thread_local int expect_panic;
void bcopy(const void *src, void *dst, size_t len) { memmove(dst, src, len); }
void panic(const char *fmt, ...) {
    if (expect_panic) _Exit(93);
    va_list ap; va_start(ap, fmt); vfprintf(stderr,fmt,ap); va_end(ap);
    abort();
}
int m_mclhasreference(struct mbuf *m) { return m->readonly != 0; }
struct mbuf *m_free(struct mbuf *m) {
    struct mbuf *next = m->m_next;
    if (m->freed) abort();
    m->freed = ++free_serial;
    m->m_next = NULL;
    return next;
}
static void event(struct socket *so, int kind, int count) {
    if (so->event_count >= 512) abort();
    struct sockbuf *sb=so->observed;
    so->events[so->event_count++] = (struct event){kind,count,sb->sb_cc,sb->sb_ctl,sb->sb_mbcnt};
}
void proto_memacct_add(struct protosw *pr, int n) { event(pr->owner,1,n); pr->mem+=n; }
void proto_memacct_sub(struct protosw *pr, int n) { event(pr->owner,2,n); pr->mem-=n; }
void inp_incr_sndbytes_total(struct socket *so, int n) { event(so,3,n); so->total+=n; }
void inp_incr_sndbytes_unsent(struct socket *so, int n) { event(so,4,n); so->unsent+=n; }
void inp_decr_sndbytes_total(struct socket *so, int n) { event(so,5,n); so->total-=n; }
int cfil_sock_data_space(struct sockbuf *sb) { sb->pending_calls++; return sb->pending; }

#define DECL(P) \
extern void P##m_copydata(struct mbuf *,int,int,void *); \
extern void P##m_cat(struct mbuf *,struct mbuf *); \
extern void P##m_adj(struct mbuf *,int); \
extern int P##m_append(struct mbuf *,int,caddr_t); \
extern struct mbuf *P##m_pullup(struct mbuf *,int); \
extern struct mbuf *P##m_copyup(struct mbuf *,int,int); \
extern unsigned int P##m_length(struct mbuf *); \
extern int P##m_chain_capacity(const struct mbuf *); \
extern struct mbuf *P##m_last(struct mbuf *); \
extern unsigned int P##m_fixhdr(struct mbuf *); \
extern unsigned int P##m_length2(struct mbuf *,struct mbuf **); \
extern struct mbuf *P##m_getptr(struct mbuf *,int,int *); \
extern int P##sbreserve(struct sockbuf *,uint32_t); \
extern int P##sbspace(struct sockbuf *); \
extern void P##sballoc(struct sockbuf *,struct mbuf *); \
extern void P##sbfree(struct sockbuf *,struct mbuf *); \
extern void P##sbdroprecord(struct sockbuf *);
DECL(reference_) DECL(default_) DECL(candidate_)
struct ops {
    void (*copy)(struct mbuf *,int,int,void *);
    void (*cat)(struct mbuf *,struct mbuf *);
    void (*adj)(struct mbuf *,int);
    int (*append)(struct mbuf *,int,caddr_t);
    struct mbuf *(*pullup)(struct mbuf *,int);
    struct mbuf *(*copyup)(struct mbuf *,int,int);
    unsigned (*length)(struct mbuf *);
    int (*capacity)(const struct mbuf *);
    struct mbuf *(*last)(struct mbuf *);
    unsigned (*fixhdr)(struct mbuf *);
    unsigned (*length2)(struct mbuf *,struct mbuf **);
    struct mbuf *(*getptr)(struct mbuf *,int,int *);
    int (*reserve)(struct sockbuf *,uint32_t);
    int (*space)(struct sockbuf *);
    void (*alloc)(struct sockbuf *,struct mbuf *);
    void (*free)(struct sockbuf *,struct mbuf *);
    void (*drop)(struct sockbuf *);
};
#define OPS(P) {P##m_copydata,P##m_cat,P##m_adj,P##m_append,P##m_pullup,P##m_copyup,P##m_length,P##m_chain_capacity,P##m_last,P##m_fixhdr,P##m_length2,P##m_getptr,P##sbreserve,P##sbspace,P##sballoc,P##sbfree,P##sbdroprecord}
static const struct ops all[3] = {OPS(reference_),OPS(default_),OPS(candidate_)};
#define N 12
struct fixture {
    struct mbuf m[N]; struct sockbuf sb; struct socket so; struct protosw pr;
    int alloc_calls, alloc_successes, alloc_waits[N], alloc_types[N];
    int alloc_optimized, logs[3], frees_chain;
};
static _Thread_local struct fixture *alloc_fixture;
static _Thread_local int alloc_next, alloc_limit;
struct mbuf *m_get(int wait, int type) {
    struct fixture *f=alloc_fixture;
    if (!f || f->alloc_calls>=N) abort();
    f->alloc_waits[f->alloc_calls]=wait; f->alloc_types[f->alloc_calls++]=type;
    if (f->alloc_successes==alloc_limit) return NULL;
    if (alloc_next>=N) abort();
    struct mbuf *m=&f->m[alloc_next++];
    memset(m,0,sizeof(*m)); m->m_type=(uint16_t)type; m->m_data=(uintptr_t)m->m_dat; m->m_ext.ext_buf=(char *)m->m_dat;
    f->alloc_successes++;
    return m;
}
struct mbuf *m_get_common(int wait, short type, int header) {
    if (header || !alloc_fixture) abort();
    alloc_fixture->alloc_optimized++;
    return m_get(wait,type);
}
void m_freem(struct mbuf *m) {
    if (alloc_fixture) alloc_fixture->frees_chain++;
    while(m) m=m_free(m);
}
void os_log_info(void *unused, const char *fmt, ...) {
    (void)unused;
    if (!alloc_fixture) abort();
    if (strstr(fmt,"negative")) alloc_fixture->logs[0]++;
    else if (strstr(fmt,"too big")) alloc_fixture->logs[1]++;
    else if (strstr(fmt,"out of bounds")) alloc_fixture->logs[2]++;
    else abort();
}
void m_tag_delete_chain(struct mbuf *m) { m->m_pkthdr.tag=0; }
void m_classifier_init(struct mbuf *m, uint32_t mask) { m->m_pkthdr.classifier=mask; }
void m_tag_init(struct mbuf *m, int clear) { if (clear) m->m_pkthdr.tag=0; }
void m_scratch_init(struct mbuf *m) { m->m_pkthdr.scratch=0; }
#include "pinned-services.h"
#define CHECK(x) do { if (!(x)) return __LINE__; } while (0)
static uint64_t rng(uint64_t *seed) { *seed ^= *seed<<13; *seed ^= *seed>>7; *seed ^= *seed<<17; return *seed; }
static int idx(const struct fixture *f,const struct mbuf *m) { return m ? (int)(m-f->m) : -1; }
static int same(const struct fixture *a,const struct fixture *b) {
    for (int i=0;i<N;i++) {
        const struct mbuf *m=&a->m[i],*n=&b->m[i];
        if (m->guard0!=n->guard0 || m->guard1!=n->guard1 || m->m_len!=n->m_len || m->m_flags!=n->m_flags || m->m_type!=n->m_type ||
            m->readonly!=n->readonly || (uintptr_t)m->m_ext.ext_buf-(uintptr_t)m->m_dat != (uintptr_t)n->m_ext.ext_buf-(uintptr_t)n->m_dat || m->m_pkthdr.len!=n->m_pkthdr.len || memcmp(&m->m_pkthdr,&n->m_pkthdr,sizeof(m->m_pkthdr)) || m->m_ext.ext_size!=n->m_ext.ext_size || m->freed!=n->freed ||
            idx(a,m->m_next)!=idx(b,n->m_next) || idx(a,m->m_nextpkt)!=idx(b,n->m_nextpkt) ||
            m->m_data-(uintptr_t)m->m_dat != n->m_data-(uintptr_t)n->m_dat || memcmp(m->m_dat,n->m_dat,MLEN)) return 0;
    }
    const struct sockbuf *s=&a->sb,*t=&b->sb;
    if (s->guard0!=t->guard0 || s->guard1!=t->guard1 || s->sb_cc!=t->sb_cc || s->sb_ctl!=t->sb_ctl || s->sb_hiwat!=t->sb_hiwat || s->sb_mbcnt!=t->sb_mbcnt ||
        s->sb_mbmax!=t->sb_mbmax || s->sb_lowat!=t->sb_lowat || s->sb_flags!=t->sb_flags || s->sb_preconn_hiwat!=t->sb_preconn_hiwat || s->pending!=t->pending || s->pending_calls!=t->pending_calls ||
        idx(a,s->sb_mb)!=idx(b,t->sb_mb) || idx(a,s->sb_mbtail)!=idx(b,t->sb_mbtail) || idx(a,s->sb_lastrecord)!=idx(b,t->sb_lastrecord) || idx(a,s->sb_sendhead)!=idx(b,t->sb_sendhead)) return 0;
    if (a->pr.mem!=b->pr.mem || a->so.total!=b->so.total || a->so.unsent!=b->so.unsent || a->so.guard!=b->so.guard || a->so.event_count!=b->so.event_count ||
        memcmp(a->so.events,b->so.events,sizeof(a->so.events))) return 0;
    if (a->sb.sb_so!=&a->so || b->sb.sb_so!=&b->so || a->so.so_proto!=&a->pr || b->so.so_proto!=&b->pr || a->pr.owner!=&a->so || b->pr.owner!=&b->so) return 0;
    if (a->alloc_optimized!=b->alloc_optimized || a->frees_chain!=b->frees_chain || memcmp(a->logs,b->logs,sizeof(a->logs))) return 0;
    if (a->alloc_calls!=b->alloc_calls || a->alloc_successes!=b->alloc_successes || memcmp(a->alloc_waits,b->alloc_waits,sizeof(a->alloc_waits)) || memcmp(a->alloc_types,b->alloc_types,sizeof(a->alloc_types))) return 0;
    return 1;
}
static void init(struct fixture *f,uint64_t seed,int count) {
    memset(f,0,sizeof(*f));
    for (int i=0;i<N;i++) {
        struct mbuf *m=&f->m[i];
        m->guard0=rng(&seed); m->guard1=rng(&seed); m->m_len=rng(&seed)%81;
        m->m_data=(uintptr_t)m->m_dat+rng(&seed)%17;
        m->m_pkthdr.len=(int)(rng(&seed)%1000); m->m_pkthdr.checksum_guard=(uint32_t)rng(&seed);
        m->m_pkthdr.tag=(uint32_t)rng(&seed); m->m_pkthdr.classifier=(uint32_t)rng(&seed); m->m_pkthdr.scratch=(uint32_t)rng(&seed);
        m->m_next=i+1<count ? &f->m[i+1] : NULL;
        m->m_nextpkt=&f->m[rng(&seed)%N];
        m->m_type=1+rng(&seed)%15;
        m->m_flags=(rng(&seed)&1) ? M_EXT : 0;
        m->m_ext.ext_size=2048*(1+rng(&seed)%4); m->m_ext.ext_buf=(char *)m->m_dat;
        for (int j=0;j<MLEN;j++) m->m_dat[j]=(uint8_t)rng(&seed);
    }
    f->m[0].m_flags |= (rng(&seed)&1) ? M_PKTHDR : 0;
    f->sb.guard0=rng(&seed); f->sb.guard1=rng(&seed);
    f->sb.sb_so=&f->so; f->so.so_proto=&f->pr; f->pr.owner=&f->so; f->so.observed=&f->sb;
    f->so.guard=rng(&seed);
}
static int flatten(struct fixture *f,uint8_t *out) {
    int len=0;
    for (struct mbuf *m=f->m;m;m=m->m_next) { memcpy(out+len,(void *)m->m_data,(size_t)m->m_len); len+=m->m_len; }
    return len;
}
int net_test_chain(uint64_t seed,uint32_t rounds) {
    for (uint32_t round=0;round<rounds;round++) {
        int count=1+rng(&seed)%N;
        uint64_t s=rng(&seed);
        struct fixture f[3]; uint8_t before[N*MLEN],after[N*MLEN];
        unsigned lengths[3]; int capacities[3],lasts[3],ptrs[3],offsets[3];
        for (int v=0;v<3;v++) init(&f[v],s,count);
        int total=flatten(&f[0],before);
        int loc=(int)(rng(&seed)%(total+3))-1;
        for (int v=0;v<3;v++) {
            struct mbuf *last=NULL;
            lengths[v]=all[v].length2(f[v].m,&last); lasts[v]=idx(&f[v],last); capacities[v]=all[v].capacity(f[v].m);
            CHECK(lengths[v]==(unsigned)total && lasts[v]==count-1);
            CHECK(idx(&f[v],all[v].last(f[v].m))==count-1);
            CHECK(all[v].length(f[v].m)==((f[v].m[0].m_flags&M_PKTHDR) ? (unsigned)f[v].m[0].m_pkthdr.len : (unsigned)total));
            offsets[v]=0x12345678; ptrs[v]=idx(&f[v],all[v].getptr(f[v].m,loc,&offsets[v]));
            struct mbuf *empty_last=f[v].m;
            CHECK(all[v].length2(NULL,&empty_last)==0 && empty_last==NULL && all[v].capacity(NULL)==0);
            all[v].adj(NULL,0); all[v].copy(NULL,0,0,NULL);
        }
        for (int v=1;v<3;v++) CHECK(capacities[0]==capacities[v] && ptrs[0]==ptrs[v] && offsets[0]==offsets[v] && same(&f[0],&f[v]));
        int off=rng(&seed)%(total+1),len=rng(&seed)%(total-off+1);
        for (int v=0;v<3;v++) {
            memset(after,0xa5,sizeof(after)); all[v].copy(f[v].m,off,len,after+3);
            CHECK(!memcmp(after+3,before+off,(size_t)len));
            for (int j=0;j<3;j++) CHECK(after[j]==0xa5);
            for (unsigned j=3+(unsigned)len;j<sizeof(after);j++) CHECK(after[j]==0xa5);
        }
        for (int v=1;v<3;v++) CHECK(same(&f[0],&f[v]));
        int req=(int)(rng(&seed)%(total+40)); if (rng(&seed)&1) req=-req;
        int trimmed=(req<0?-req:req); if (trimmed>total) trimmed=total;
        for (int v=0;v<3;v++) {
            all[v].adj(f[v].m,req); int remain=flatten(&f[v],after);
            CHECK(remain==total-trimmed && !memcmp(after,before+(req>=0?trimmed:0),(size_t)remain));
            f[v].m[0].m_flags|=M_PKTHDR;
            CHECK(all[v].fixhdr(f[v].m)==(unsigned)remain && f[v].m[0].m_pkthdr.len==remain);
        }
        for (int v=1;v<3;v++) CHECK(same(&f[0],&f[v]));
        /* Aliasing copy is native bcopy, not Rust nonoverlapping copy. */
        for (int v=0;v<3;v++) init(&f[v],s,count);
        len=total<64?total:64;
        for (int v=0;v<3;v++) all[v].copy(f[v].m,0,len,f[v].m[0].m_dat+20);
        for (int v=1;v<3;v++) CHECK(same(&f[0],&f[v]));
    }
    return 0;
}
int net_test_cat(uint64_t seed,uint32_t rounds) {
    for (uint32_t round=0;round<rounds;round++) {
        int count=2+rng(&seed)%(N-1), split=1+rng(&seed)%(count-1);
        struct fixture f[3]; uint64_t s=rng(&seed);
        uint8_t before[N*MLEN],after[N*MLEN]; int total=0;
        for (int v=0;v<3;v++) {
            init(&f[v],s,count);
            if (round%3==0) {
                /* Exact capacity boundary is a join, not a copy. */
                f[v].m[split-1].m_flags &= ~M_EXT;
                f[v].m[split-1].m_data=(uintptr_t)f[v].m[split-1].m_dat;
                f[v].m[split-1].m_len=128;
                f[v].m[split].m_len=(round&1)?127:128;
            }
            if (v==0) total=flatten(&f[v],before);
            f[v].m[split-1].m_next=NULL;
            int old_header=f[v].m[0].m_pkthdr.len;
            free_serial=0; all[v].cat(f[v].m,&f[v].m[split]);
            CHECK(flatten(&f[v],after)==total && !memcmp(before,after,(size_t)total));
            CHECK(f[v].m[0].m_pkthdr.len==old_header);
            all[v].cat(f[v].m,NULL);
        }
        for (int v=1;v<3;v++) CHECK(same(&f[0],&f[v]));
    }
    return 0;
}
int net_test_sockbuf(uint64_t seed,uint32_t rounds) {
    for (uint32_t round=0;round<rounds;round++) {
        struct fixture f[3]; uint64_t s=rng(&seed);
        uint32_t values[7]; for(int i=0;i<7;i++) values[i]=(uint32_t)rng(&seed);
        uint32_t flags=((round&1)?SB_KCTL:0)|((round&2)?SB_LIMITED:0)|((round&4)?SB_SNDBYTE_CNT:0)|((round&8)?SB_SENDHEAD:0);
        sb_max=(round%3==0)?UINT32_MAX:8388608; sb_efficiency=(round%5==0)?UINT32_MAX:8;
        uint32_t reserve=(round%4==0)?UINT32_MAX:values[6];
        int results[3],spaces[3];
        for (int v=0;v<3;v++) {
            init(&f[v],s,1); struct sockbuf *b=&f[v].sb;
            b->sb_cc=values[0]; b->sb_ctl=values[1]; b->sb_mbcnt=values[2]; b->sb_hiwat=values[3]; b->sb_mbmax=values[4]; b->sb_lowat=values[5];
            b->sb_preconn_hiwat=(round%3)?0:values[6]; b->pending=(int)(round%1000); b->sb_flags=flags;
            if (round%7==0) b->sb_hiwat=sb_max;
            b->sb_sendhead=(round&16)?f[v].m:&f[v].m[1];
            results[v]=all[v].reserve(b,reserve); spaces[v]=all[v].space(b);
            CHECK(b->pending_calls==(CONTENT_FILTER?1u:0u));
            all[v].alloc(b,f[v].m); all[v].free(b,f[v].m);
            CHECK(b->sb_cc==values[0] && b->sb_ctl==values[1] && b->sb_mbcnt==values[2]);
            CHECK(f[v].pr.mem==0 && f[v].so.total==0);
            CHECK(f[v].so.unsent==((flags&SB_SNDBYTE_CNT)?f[v].m[0].m_len:0));
        }
        for (int v=1;v<3;v++) CHECK(results[0]==results[v] && spaces[0]==spaces[v] && same(&f[0],&f[v]));
    }
    return 0;
}
int net_test_drop(uint64_t seed,uint32_t rounds) {
    for (uint32_t round=0;round<rounds;round++) {
        struct fixture f[3]; uint64_t s=rng(&seed);
        int count=2+rng(&seed)%(N-1),split=1+rng(&seed)%(count-1);
        for (int v=0;v<3;v++) {
            init(&f[v],s,count);
            struct sockbuf *b=&f[v].sb;
            f[v].m[split-1].m_next=NULL; f[v].m[0].m_nextpkt=&f[v].m[split]; f[v].m[split].m_nextpkt=NULL;
            b->sb_flags=SB_SNDBYTE_CNT|SB_SENDHEAD; b->sb_mb=f[v].m; b->sb_mbtail=&f[v].m[count-1]; b->sb_lastrecord=&f[v].m[split]; b->sb_sendhead=f[v].m;
            for (int i=0;i<count;i++) all[v].alloc(b,&f[v].m[i]);
            free_serial=0; all[v].drop(b);
            CHECK(b->sb_mb==&f[v].m[split] && b->sb_sendhead==NULL);
            for (int i=0;i<split;i++) CHECK(f[v].m[i].freed==(uint32_t)i+1);
            all[v].drop(b); all[v].drop(b);
            CHECK(b->sb_mb==NULL && b->sb_mbtail==NULL && b->sb_lastrecord==NULL && b->sb_cc==0 && b->sb_ctl==0 && b->sb_mbcnt==0 && f[v].pr.mem==0 && f[v].so.total==0);
        }
        for (int v=1;v<3;v++) CHECK(same(&f[0],&f[v]));
    }
    return 0;
}
int net_test_panics(void) {
    /* Only documented fatal input validation, never arbitrary addresses. No
     * unwinding/longjmp crosses Rust: each child terminates at native panic. */
    for (int v=0;v<3;v++) for (int kind=0;kind<8;kind++) {
        pid_t child=fork(); CHECK(child>=0);
        if (!child) {
            struct fixture f; init(&f,1,1); f.m[0].m_len=1; f.m[0].m_flags=0;
            uint8_t out[8]; expect_panic=1;
            if (kind==0) all[v].copy(f.m,-1,0,out);
            if (kind==1) all[v].copy(f.m,0,-1,out);
            if (kind==2) all[v].copy(f.m,2,0,out);
            if (kind==3) all[v].copy(f.m,0,2,out);
            if (kind==4) all[v].fixhdr(f.m);
            if (kind==5) all[v].pullup(NULL,0);
            if (kind==6) all[v].copyup(f.m,-1,0);
            if (kind==7) all[v].copyup(f.m,0,-1);
            _Exit(7);
        }
        int status; CHECK(waitpid(child,&status,0)==child);
        CHECK(WIFEXITED(status) && WEXITSTATUS(status)==93);
    }
    return 0;
}

int net_test_append(uint64_t seed,uint32_t rounds) {
    for (uint32_t round=0;round<rounds;round++) {
        struct fixture f[3]; uint64_t s=rng(&seed);
        int count=1+rng(&seed)%4, len=rng(&seed)%1025, limit=round%6;
        if (round%13==0) len=0;
        uint8_t input[1024], before[N*MLEN], after[N*MLEN];
        for (unsigned i=0;i<sizeof(input);i++) input[i]=(uint8_t)rng(&seed);
        int results[3],old_total=0;
        for (int v=0;v<3;v++) {
            init(&f[v],s,count);
            for (int i=0;i<count;i++) f[v].m[i].m_ext.ext_size=MLEN;
            f[v].m[count-1].readonly=(round&1)?1u:0u;
            if (round%5==0) f[v].m[count-1].m_flags|=M_EXT;
            if (round%7==0) { /* No trailing space on the last node. */
                f[v].m[count-1].m_data=(uintptr_t)f[v].m[count-1].m_dat;
                f[v].m[count-1].m_len=(f[v].m[count-1].m_flags&M_EXT)?MLEN:((f[v].m[count-1].m_flags&M_PKTHDR)?MHLEN:MLEN);
            }
            if(v==0) old_total=flatten(&f[v],before);
            int old_header=f[v].m[0].m_pkthdr.len;
            alloc_fixture=&f[v]; alloc_next=count; alloc_limit=limit;
            results[v]=all[v].append(f[v].m,len,(caddr_t)input);
            alloc_fixture=NULL;
            int total=flatten(&f[v],after),added=total-old_total;
            CHECK(added>=0 && added<=len && results[v]==(added==len));
            CHECK(!memcmp(after,before,(size_t)old_total) && !memcmp(after+old_total,input,(size_t)added));
            CHECK(f[v].m[0].m_pkthdr.len==old_header+((f[v].m[0].m_flags&M_PKTHDR)?added:0));
            if (!len) CHECK(f[v].alloc_calls==0);
            for(int i=0;i<f[v].alloc_calls;i++) CHECK(f[v].alloc_waits[i]==M_WAITOK);
            for(int i=0;i<N;i++) CHECK(f[v].m[i].freed==0);
        }
        for(int v=1;v<3;v++) CHECK(results[0]==results[v] && same(&f[0],&f[v]));
    }
    return 0;
}
int net_test_pullup(uint64_t seed,uint32_t rounds,int copyup) {
    for (uint32_t round=0;round<rounds;round++) {
        struct fixture f[3]; uint64_t s=rng(&seed);
        int count=1+rng(&seed)%8, len=(int)(rng(&seed)%(MLEN+5)), dstoff=(int)(rng(&seed)%(MHLEN+20));
        int limit=(round%5)?1:0;
        max_protohdr=(int)(rng(&seed)%(MHLEN+1));
        if(round%11==0) len=0;
        if(!copyup && round%17==0) len=-1;
        if(round%3==0) dstoff=0;
        uint8_t before[N*MLEN],after[N*MLEN]; int total=0,results[3];
        for(int v=0;v<3;v++) {
            init(&f[v],s,count);
            for(int i=0;i<count;i++) f[v].m[i].m_ext.ext_size=MLEN;
            if(round%19==0) {
                f[v].m[0].m_flags &= ~M_EXT;
                f[v].m[0].m_data=(uintptr_t)f[v].m[0].m_dat+((f[v].m[0].m_flags&M_PKTHDR)?MHLEN:MLEN);
                f[v].m[0].m_len=0;
            }
            if(v==0) total=flatten(&f[v],before);
            int old_header=f[v].m[0].m_pkthdr.len;
            int had_header=f[v].m[0].m_flags&M_PKTHDR;
            alloc_fixture=&f[v]; alloc_next=count; alloc_limit=limit; free_serial=0;
            struct mbuf *result=copyup?all[v].copyup(f[v].m,len,dstoff):all[v].pullup(f[v].m,len);
            alloc_fixture=NULL; results[v]=idx(&f[v],result);
            CHECK(f[v].alloc_optimized==(copyup?0:f[v].alloc_calls));
            for(int i=0;i<f[v].alloc_calls;i++) CHECK(f[v].alloc_waits[i]==M_DONTWAIT);
            if(result) {
                CHECK(len>=0 && result->m_len>=len && len<=total);
                int found=0;
                for(struct mbuf *m=result;m;m=m->m_next) {
                    CHECK(!m->freed && m->m_len>=0 && found+m->m_len<=(int)sizeof(after));
                    memcpy(after+found,(void *)m->m_data,(size_t)m->m_len); found+=m->m_len;
                }
                CHECK(found==total && !memcmp(after,before,(size_t)total));
                CHECK(!had_header || ((result->m_flags&M_PKTHDR) && result->m_pkthdr.len==old_header));
            } else {
                for(int i=0;i<count+f[v].alloc_successes;i++) CHECK(f[v].m[i].freed!=0);
            }
        }
        for(int v=1;v<3;v++) CHECK(results[0]==results[v] && same(&f[0],&f[v]));
    }
    return 0;
}
