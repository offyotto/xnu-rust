/* Test-only wrappers invoke the pinned source macros, not copied algorithms. */
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#define KERNEL_PRIVATE 1
#define XNU_KERNEL_PRIVATE 1
#define _KERNEL 1
#define NOTFB31 1
#define __offsetof(t, f) offsetof(t, f)
#define insque xnu_reference_insque
#define remque xnu_reference_remque
#include "bsd/sys/queue.h"

#define N 64
struct node {
    uint64_t id;
    SLIST_ENTRY(node) s;
    STAILQ_ENTRY(node) st;
    LIST_ENTRY(node) l;
    TAILQ_ENTRY(node) t;
    CIRCLEQ_ENTRY(node) c;
    LIST_ENTRY(node) second;
};
SLIST_HEAD(shead, node);
STAILQ_HEAD(sthead, node);
LIST_HEAD(lhead, node);
TAILQ_HEAD(thead, node);
CIRCLEQ_HEAD(chead, node);
struct context {
    struct node nodes[N];
    struct shead s[2]; struct sthead st[2]; struct lhead l[2];
    struct thead t[2]; struct chead c[2];
    struct quehead old[N], oh[2];
};
void *queue_oracle_new(void) {
    struct context *x = calloc(1, sizeof(*x));
    if (!x) abort();
    for (int i=0; i<N; i++) x->nodes[i].id = (uint64_t)i;
    for (int h=0; h<2; h++) {
        SLIST_INIT(&x->s[h]); STAILQ_INIT(&x->st[h]); LIST_INIT(&x->l[h]);
        TAILQ_INIT_AFTER_BZERO(&x->t[h]); CIRCLEQ_INIT(&x->c[h]);
        x->oh[h].qh_link = x->oh[h].qh_rlink = &x->oh[h];
    }
    return x;
}
void queue_oracle_delete(void *p) { free(p); }
void queue_oracle_apply(void *p, int kind, int op, int h, int n, int at) {
    struct context *x=p; struct node *node=&x->nodes[n], *anchor=&x->nodes[at];
    int other=1-h;
    switch(kind) {
    case 0:
        switch(op) {
        case 0: SLIST_INSERT_HEAD(&x->s[h], node, s); break;
        case 2: SLIST_INSERT_AFTER(anchor, node, s); break;
        case 4: SLIST_REMOVE(&x->s[h], node, node, s); break;
        case 5: SLIST_REMOVE_HEAD(&x->s[h], s); break;
        case 6: SLIST_REMOVE_AFTER(anchor, s); break;
        default: abort(); } break;
    case 1:
        switch(op) {
        case 0: STAILQ_INSERT_HEAD(&x->st[h], node, st); break;
        case 1: STAILQ_INSERT_TAIL(&x->st[h], node, st); break;
        case 2: STAILQ_INSERT_AFTER(&x->st[h], anchor, node, st); break;
        case 4: STAILQ_REMOVE(&x->st[h], node, node, st); break;
        case 5: STAILQ_REMOVE_HEAD(&x->st[h], st); break;
        case 6: STAILQ_REMOVE_AFTER(&x->st[h], anchor, st); break;
        case 7: STAILQ_REMOVE_HEAD_UNTIL(&x->st[h], node, st); break;
        case 8: STAILQ_CONCAT(&x->st[h], &x->st[other]); break;
        case 9: STAILQ_SWAP(&x->st[h], &x->st[other], node); break;
        default: abort(); } break;
    case 2:
        switch(op) {
        case 0: LIST_INSERT_HEAD(&x->l[h], node, l); break;
        case 2: LIST_INSERT_AFTER(anchor, node, l); break;
        case 3: LIST_INSERT_BEFORE(anchor, node, l); break;
        case 4: LIST_REMOVE(node, l); break;
        case 9: LIST_SWAP(&x->l[h], &x->l[other], node, l); break;
        default: abort(); } break;
    case 3:
        switch(op) {
        case 0: TAILQ_INSERT_HEAD(&x->t[h], node, t); break;
        case 1: TAILQ_INSERT_TAIL(&x->t[h], node, t); break;
        case 2: TAILQ_INSERT_AFTER(&x->t[h], anchor, node, t); break;
        case 3: TAILQ_INSERT_BEFORE(anchor, node, t); break;
        case 4: TAILQ_REMOVE(&x->t[h], node, t); break;
        case 8: TAILQ_CONCAT(&x->t[h], &x->t[other], t); break;
        case 9: TAILQ_SWAP(&x->t[h], &x->t[other], node, t); break;
        default: abort(); } break;
    case 4:
        switch(op) {
        case 0: CIRCLEQ_INSERT_HEAD(&x->c[h], node, c); break;
        case 1: CIRCLEQ_INSERT_TAIL(&x->c[h], node, c); break;
        case 2: CIRCLEQ_INSERT_AFTER(&x->c[h], anchor, node, c); break;
        case 3: CIRCLEQ_INSERT_BEFORE(&x->c[h], anchor, node, c); break;
        case 4: CIRCLEQ_REMOVE(&x->c[h], node, c); break;
        default: abort(); } break;
    case 5:
        switch(op) {
        case 0: xnu_reference_insque(&x->old[n], &x->oh[h]); break;
        case 2: xnu_reference_insque(&x->old[n], &x->old[at]); break;
        case 4: xnu_reference_remque(&x->old[n]); break;
        default: abort(); } break;
    default: abort();
    }
}
static int node_id(struct context *x, const void *p) {
    if (p == NULL) return -1;
    if (p == (void *)(uintptr_t)-1) return -4;
    for (int i=0;i<N;i++) if (p == &x->nodes[i] || p == &x->old[i]) return i;
    for (int i=0;i<2;i++) if (p == &x->c[i] || p == &x->oh[i]) return -2-i;
    abort();
}
static int slot_id(struct context *x, const void *p, int kind) {
    if (!p) return -1;
    if (p == (void *)(uintptr_t)-1) return -4;
    for (int h=0; h<2; h++) {
        if ((kind==1 && p == &x->st[h].stqh_first) ||
            (kind==2 && p == &x->l[h].lh_first) ||
            (kind==3 && p == &x->t[h].tqh_first)) return -2-h;
    }
    for (int i=0; i<N; i++) {
        if ((kind==1 && p == &x->nodes[i].st.stqe_next) ||
            (kind==2 && p == &x->nodes[i].l.le_next) ||
            (kind==3 && p == &x->nodes[i].t.tqe_next)) return i;
    }
    abort();
}
/* Snapshot includes every detached link too, not only the live sequence. */
void queue_oracle_snapshot(void *p, int kind, int *out) {
    struct context *x=p;
    for (int h=0;h<2;h++) {
        void *first=NULL; int last=-999;
        switch(kind) {
        case 0: first=x->s[h].slh_first; break;
        case 1: first=x->st[h].stqh_first; last=slot_id(x,x->st[h].stqh_last,1); break;
        case 2: first=x->l[h].lh_first; break;
        case 3: first=x->t[h].tqh_first; last=slot_id(x,x->t[h].tqh_last,3); break;
        case 4: first=x->c[h].cqh_first; last=node_id(x,x->c[h].cqh_last); break;
        case 5: first=x->oh[h].qh_link; last=node_id(x,x->oh[h].qh_rlink); break;
        default: abort(); }
        out[h*2]=node_id(x,first); out[h*2+1]=last;
    }
    for (int i=0;i<N;i++) {
        struct node *n=&x->nodes[i]; void *next=NULL; int previous=-999;
        switch(kind) {
        case 0: next=n->s.sle_next; break;
        case 1: next=n->st.stqe_next; break;
        case 2: next=n->l.le_next; previous=slot_id(x,n->l.le_prev,2); break;
        case 3: next=n->t.tqe_next; previous=slot_id(x,n->t.tqe_prev,3); break;
        case 4: next=n->c.cqe_next; previous=node_id(x,n->c.cqe_prev); break;
        case 5: next=x->old[i].qh_link; previous=node_id(x,x->old[i].qh_rlink); break;
        default: abort(); }
        out[4+i*2]=node_id(x,next); out[5+i*2]=previous;
    }
}
void queue_oracle_layout(size_t *out) {
    out[0]=sizeof(struct node); out[1]=offsetof(struct node,s);
    out[2]=offsetof(struct node,st); out[3]=offsetof(struct node,l);
    out[4]=offsetof(struct node,t); out[5]=offsetof(struct node,c);
    out[6]=offsetof(struct node,second);
    out[7]=sizeof(struct shead); out[8]=sizeof(struct sthead);
    out[9]=sizeof(struct lhead); out[10]=sizeof(struct thead);
    out[11]=sizeof(struct chead); out[12]=sizeof(struct quehead);
    out[13]=sizeof(((struct node*)0)->s); out[14]=sizeof(((struct node*)0)->l);
    out[15]=sizeof(((struct node*)0)->t); out[16]=sizeof(((struct node*)0)->c);
}

int queue_oracle_walk(void *p, int kind, int h, int reverse, int *out) {
    struct context *x=p;struct node *n;int count=0;
#define RECORD(n) do { if (count >= N) abort(); out[count++]=node_id(x,(n)); } while(0)
    switch(kind) {
    case 0: {
        SLIST_FOREACH(n,&x->s[h],s) RECORD(n);
        struct node **slot;int i=0;
        SLIST_FOREACH_PREVPTR(n,slot,&x->s[h],s) {
            if (*slot != n || out[i++] != node_id(x,n)) abort();
        }
        if ((count==0) != SLIST_EMPTY(&x->s[h])) abort();
        break;
    }
    case 1:
        STAILQ_FOREACH(n,&x->st[h],st) RECORD(n);
        if (node_id(x,STAILQ_LAST(&x->st[h],node,st)) != (count?out[count-1]:-1)) abort();
        break;
    case 2: LIST_FOREACH(n,&x->l[h],l) RECORD(n); break;
    case 3:
        if (reverse) { TAILQ_FOREACH_REVERSE(n,&x->t[h],thead,t) RECORD(n); }
        else { TAILQ_FOREACH(n,&x->t[h],t) RECORD(n); }
        break;
    case 4:
        if (reverse) {
            for(n=CIRCLEQ_LAST(&x->c[h]);n!=(void *)&x->c[h];n=CIRCLEQ_PREV(n,c)) RECORD(n);
        } else { CIRCLEQ_FOREACH(n,&x->c[h],c) RECORD(n); }
        break;
    case 5: {
        struct quehead *q;
        for(q=x->oh[h].qh_link;q!=&x->oh[h];q=q->qh_link) RECORD(q);
        break;
    }
    default: abort();
    }
#undef RECORD
    return count;
}
void queue_oracle_drain(void *p,int kind,int h,int reverse) {
    struct context *x=p;struct node *n,*tmp;
    switch(kind) {
    case 0: SLIST_FOREACH_SAFE(n,&x->s[h],s,tmp) SLIST_REMOVE(&x->s[h],n,node,s); break;
    case 1: STAILQ_FOREACH_SAFE(n,&x->st[h],st,tmp) STAILQ_REMOVE(&x->st[h],n,node,st); break;
    case 2: LIST_FOREACH_SAFE(n,&x->l[h],l,tmp) LIST_REMOVE(n,l); break;
    case 3:
        if (reverse) { TAILQ_FOREACH_REVERSE_SAFE(n,&x->t[h],thead,t,tmp) TAILQ_REMOVE(&x->t[h],n,t); }
        else { TAILQ_FOREACH_SAFE(n,&x->t[h],t,tmp) TAILQ_REMOVE(&x->t[h],n,t); }
        break;
    case 4: CIRCLEQ_FOREACH(n,&x->c[h],c) CIRCLEQ_REMOVE(&x->c[h],n,c); break;
    case 5: while(x->oh[h].qh_link!=&x->oh[h]) xnu_reference_remque(x->oh[h].qh_link); break;
    default: abort();
    }
}
