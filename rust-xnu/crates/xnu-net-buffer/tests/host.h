#ifndef XNU_NET_BUFFER_HOST_H
#define XNU_NET_BUFFER_HOST_H
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
/* Deliberately NOT a kernel layout. C accesses all field offsets. */
#define MLEN 256
#define MHLEN 128
#define m_pktdat m_dat
#define _MSIZE 512
#define MTF_DATA (1 << MT_DATA)
#define MTF_HEADER (1 << MT_HEADER)
#define MTF_OOBDATA (1 << MT_OOBDATA)
typedef char *caddr_t;
typedef unsigned int u_int;
struct mbuf {
    uint64_t guard0;
    char m_dat[MLEN];
    int32_t m_len;
    struct { int32_t len; uint32_t checksum_guard, tag, classifier, scratch; } m_pkthdr;
    struct mbuf *m_nextpkt;
    uint16_t m_type, m_flags;
    struct { uint32_t ext_size; char *ext_buf; } m_ext;
    uint32_t readonly;
    uintptr_t m_data;
    struct mbuf *m_next;
    uint32_t freed;
    uint64_t guard1;
};
struct socket;
struct protosw { struct socket *owner; int64_t mem; };
struct event { int32_t kind, count; uint32_t cc, ctl, mbcnt; };
struct socket {
    uint64_t guard;
    struct protosw *so_proto;
    struct sockbuf *observed;
    int64_t total, unsent;
    struct event events[512];
    uint32_t event_count;
};
struct sockbuf {
    uint64_t guard0;
    struct mbuf *sb_sendhead;
    uint32_t sb_hiwat, sb_cc, sb_mbmax, sb_mbcnt, sb_lowat, sb_ctl;
    struct socket *sb_so;
    uint32_t sb_flags, sb_preconn_hiwat;
    struct mbuf *sb_mb, *sb_mbtail, *sb_lastrecord;
    int32_t pending;
    uint32_t pending_calls;
    uint64_t guard1;
};
#define __stateful_pure
#define __header_bidi_indexable
#define __private_extern__
#include "pinned-headers.h"
#define MIN(a,b) ((a) < (b) ? (a) : (b))
#define imin(a,b) MIN(a,b)
#define min(a,b) MIN(a,b)
#define MAX(a,b) ((a) > (b) ? (a) : (b))
#define max(a,b) MAX(a,b)
#define OS_LOG_DEFAULT ((void *)0)
#define __sized_by(x)
#define __improbable(x) (x)

#define VERIFY(x) do { if (!(x)) panic("VERIFY failed: %s", #x); } while (0)
extern void bcopy(const void *, void *, size_t);
extern void *memcpy(void *, const void *, size_t);
extern void os_log_info(void *, const char *, ...);
extern struct mbuf *m_get_common(int, short, int);
extern void m_freem(struct mbuf *);
extern void m_copy_pkthdr(struct mbuf *, struct mbuf *);
extern void m_tag_delete_chain(struct mbuf *);
extern void m_classifier_init(struct mbuf *, uint32_t);
extern void m_tag_init(struct mbuf *, int);
extern void m_scratch_init(struct mbuf *);
extern int max_protohdr;
extern void panic(const char *, ...) __attribute__((noreturn));
extern struct mbuf *m_free(struct mbuf *);
extern struct mbuf *m_get(int, int);
extern int m_mclhasreference(struct mbuf *);
extern void proto_memacct_add(struct protosw *, int);
extern void proto_memacct_sub(struct protosw *, int);
extern void inp_incr_sndbytes_total(struct socket *, int);
extern void inp_incr_sndbytes_unsent(struct socket *, int);
extern void inp_decr_sndbytes_total(struct socket *, int);
extern int cfil_sock_data_space(struct sockbuf *);
extern uint32_t sb_max, sb_efficiency;
extern void m_copydata(struct mbuf *, int, int, void *);
extern void m_cat(struct mbuf *, struct mbuf *);
extern void m_adj(struct mbuf *, int);
extern int m_append(struct mbuf *, int, caddr_t);
extern struct mbuf *m_pullup(struct mbuf *, int);
extern struct mbuf *m_copyup(struct mbuf *, int, int);
extern unsigned int m_length(struct mbuf *);
extern int m_chain_capacity(const struct mbuf *);
extern struct mbuf *m_last(struct mbuf *);
extern unsigned int m_fixhdr(struct mbuf *);
extern unsigned int m_length2(struct mbuf *, struct mbuf **);
extern struct mbuf *m_getptr(struct mbuf *, int, int *);
extern int sbreserve(struct sockbuf *, uint32_t);
extern int sbspace(struct sockbuf *);
extern void sballoc(struct sockbuf *, struct mbuf *);
extern void sbfree(struct sockbuf *, struct mbuf *);
extern void sbdroprecord(struct sockbuf *);
#endif
