/* Native bridge for opt-in Rust packet/socket-buffer candidates.
 * Original uipc_mbuf.c/uipc_socket2.c licenses apply; see APPLE_LICENSE and
 * rust-xnu/crates/xnu-net-buffer/LICENSES. This is not public kernel ABI.
 * Native layouts, pointer qualifiers, allocators and locking remain C-owned.
 */
#ifndef _KERN_UIPC_SOCKBUF_RUST_H_
#define _KERN_UIPC_SOCKBUF_RUST_H_
#include <stdint.h>
#include <stdbool.h>
struct sockbuf;
struct mbuf;
extern int32_t xnu_rs_sbreserve(struct sockbuf *, uint32_t, uint32_t, uint32_t);
extern int32_t xnu_rs_sbspace(struct sockbuf *);
extern void xnu_rs_sballoc(struct sockbuf *, struct mbuf *);
extern void xnu_rs_sbfree(struct sockbuf *, struct mbuf *);
extern uint32_t xnu_sockbuf_cc(void *);
extern void xnu_sockbuf_set_cc(void *, uint32_t);
extern uint32_t xnu_sockbuf_ctl(void *);
extern void xnu_sockbuf_set_ctl(void *, uint32_t);
extern uint32_t xnu_sockbuf_mbcnt(void *);
extern void xnu_sockbuf_set_mbcnt(void *, uint32_t);
extern uint32_t xnu_sockbuf_hiwat(void *);
extern void xnu_sockbuf_set_hiwat(void *, uint32_t);
extern uint32_t xnu_sockbuf_mbmax(void *);
extern void xnu_sockbuf_set_mbmax(void *, uint32_t);
extern uint32_t xnu_sockbuf_lowat(void *);
extern void xnu_sockbuf_set_lowat(void *, uint32_t);
extern uint32_t xnu_sockbuf_preconn_hiwat(void *);
extern bool xnu_sockbuf_limited(void *);
extern bool xnu_sockbuf_kctl(void *);
extern bool xnu_sockbuf_sendbyte(void *);
extern bool xnu_sockbuf_sendhead_enabled(void *);
extern void *xnu_sockbuf_sendhead(void *);
extern void xnu_sockbuf_clear_sendhead(void *);
extern int32_t xnu_sockbuf_pending(void *);
extern int32_t xnu_sockbuf_mbuf_len(void *);
extern int32_t xnu_sockbuf_mbuf_capacity(void *);
extern bool xnu_sockbuf_mbuf_control(void *);
extern void xnu_sockbuf_mem_add(void *, int32_t);
extern void xnu_sockbuf_mem_sub(void *, int32_t);
extern void xnu_sockbuf_send_total_add(void *, int32_t);
extern void xnu_sockbuf_send_unsent_add(void *, int32_t);
extern void xnu_sockbuf_send_total_sub(void *, int32_t);
extern void xnu_rs_sbdroprecord(struct sockbuf *);
extern void *xnu_sockbuf_first(void *);
extern void xnu_sockbuf_set_first(void *, void *);
extern void *xnu_sockbuf_mbuf_next_record(void *);
extern void *xnu_sockbuf_mbuf_free(void *);
extern void xnu_sockbuf_empty_fixup(void *);
#endif
