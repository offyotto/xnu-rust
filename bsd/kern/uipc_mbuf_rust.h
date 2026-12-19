/* Native bridge for opt-in Rust packet/socket-buffer candidates.
 * Original uipc_mbuf.c/uipc_socket2.c licenses apply; see APPLE_LICENSE and
 * rust-xnu/crates/xnu-net-buffer/LICENSES. This is not public kernel ABI.
 * Native layouts, pointer qualifiers, allocators and locking remain C-owned.
 */
#ifndef _KERN_UIPC_MBUF_RUST_H_
#define _KERN_UIPC_MBUF_RUST_H_
#include <stdint.h>
#include <stdbool.h>
struct mbuf;
extern void xnu_rs_m_copydata(struct mbuf *, int32_t, int32_t len, void * __sized_by(len));
extern void xnu_rs_m_cat(struct mbuf *, struct mbuf *);
extern void xnu_rs_m_adj(struct mbuf *, int32_t);
extern uint32_t xnu_rs_m_length(struct mbuf *);
extern int32_t xnu_rs_m_chain_capacity(const struct mbuf *);
extern struct mbuf *xnu_rs_m_last(struct mbuf *);
extern uint32_t xnu_rs_m_fixhdr(struct mbuf *);
extern uint32_t xnu_rs_m_length2(struct mbuf *, struct mbuf **);
extern struct mbuf *xnu_rs_m_getptr(struct mbuf *, int32_t, int32_t *);
extern void *xnu_mbuf_next(void *);
extern void xnu_mbuf_set_next(void *, void *);
extern int32_t xnu_mbuf_len(void *);
extern void xnu_mbuf_set_len(void *, int32_t);
extern void xnu_mbuf_advance(void *, int32_t);
extern bool xnu_mbuf_has_header(void *);
extern int32_t xnu_mbuf_header_len(void *);
extern void xnu_mbuf_set_header_len(void *, int32_t);
extern int32_t xnu_mbuf_capacity(void *);
extern void xnu_mbuf_copyout(void *, int32_t, void * __sized_by(count), uint32_t count);
extern bool xnu_mbuf_can_coalesce(void *, void *);
extern void xnu_mbuf_coalesce_copy(void *, void *);
extern void *xnu_mbuf_free(void *);
extern void xnu_mbuf_copydata_panic(uint32_t, void *, int32_t, int32_t) __attribute__((noreturn));
extern int32_t xnu_rs_m_append(struct mbuf *, int32_t len, const void * __sized_by(len));
extern int32_t xnu_mbuf_trailing_space(void *);
extern int32_t xnu_mbuf_mlen(void);
extern void *xnu_mbuf_alloc_like(void *);
extern void xnu_mbuf_copyin(void *, int32_t, const void * __sized_by(count), int32_t count);
extern struct mbuf *xnu_rs_m_pullup(struct mbuf *, int32_t);
extern struct mbuf *xnu_rs_m_copyup(struct mbuf *, int32_t, int32_t);
extern bool xnu_mbuf_pullup_valid(void *, int32_t);
extern bool xnu_mbuf_has_ext(void *);
extern int32_t xnu_mbuf_upper_span(void *);
extern int32_t xnu_mbuf_end_space(void *);
extern int32_t xnu_mbuf_mhlen(void);
extern int32_t xnu_mbuf_max_protohdr(void);
extern void *xnu_mbuf_alloc_nowait(void *, bool);
extern void xnu_mbuf_move_header(void *, void *);
extern void xnu_mbuf_copy_between(void *, void *, int32_t, bool);
extern void xnu_mbuf_free_chain(void *);
#endif
