/* Native bridge for opt-in Rust packet/socket-buffer candidates.
 * Original uipc_mbuf.c/uipc_socket2.c licenses apply; see APPLE_LICENSE and
 * rust-xnu/crates/xnu-net-buffer/LICENSES. This is not public kernel ABI.
 * Native layouts, pointer qualifiers, allocators and locking remain C-owned.
 */
#include "uipc_sockbuf_rust.h"
_Static_assert(sizeof(int) == sizeof(int32_t), "sockbuf int ABI");
_Static_assert(sizeof(((struct sockbuf *)0)->sb_cc) == sizeof(uint32_t), "sb_cc ABI");
uint32_t xnu_sockbuf_cc(void *p) { return ((struct sockbuf *)p)->sb_cc; }
void xnu_sockbuf_set_cc(void *p, uint32_t n) { ((struct sockbuf *)p)->sb_cc = n; }
_Static_assert(sizeof(((struct sockbuf *)0)->sb_ctl) == sizeof(uint32_t), "sb_ctl ABI");
uint32_t xnu_sockbuf_ctl(void *p) { return ((struct sockbuf *)p)->sb_ctl; }
void xnu_sockbuf_set_ctl(void *p, uint32_t n) { ((struct sockbuf *)p)->sb_ctl = n; }
_Static_assert(sizeof(((struct sockbuf *)0)->sb_mbcnt) == sizeof(uint32_t), "sb_mbcnt ABI");
uint32_t xnu_sockbuf_mbcnt(void *p) { return ((struct sockbuf *)p)->sb_mbcnt; }
void xnu_sockbuf_set_mbcnt(void *p, uint32_t n) { ((struct sockbuf *)p)->sb_mbcnt = n; }
_Static_assert(sizeof(((struct sockbuf *)0)->sb_hiwat) == sizeof(uint32_t), "sb_hiwat ABI");
uint32_t xnu_sockbuf_hiwat(void *p) { return ((struct sockbuf *)p)->sb_hiwat; }
void xnu_sockbuf_set_hiwat(void *p, uint32_t n) { ((struct sockbuf *)p)->sb_hiwat = n; }
_Static_assert(sizeof(((struct sockbuf *)0)->sb_mbmax) == sizeof(uint32_t), "sb_mbmax ABI");
uint32_t xnu_sockbuf_mbmax(void *p) { return ((struct sockbuf *)p)->sb_mbmax; }
void xnu_sockbuf_set_mbmax(void *p, uint32_t n) { ((struct sockbuf *)p)->sb_mbmax = n; }
_Static_assert(sizeof(((struct sockbuf *)0)->sb_lowat) == sizeof(uint32_t), "sb_lowat ABI");
uint32_t xnu_sockbuf_lowat(void *p) { return ((struct sockbuf *)p)->sb_lowat; }
void xnu_sockbuf_set_lowat(void *p, uint32_t n) { ((struct sockbuf *)p)->sb_lowat = n; }
_Static_assert(sizeof(((struct sockbuf *)0)->sb_preconn_hiwat) == sizeof(uint32_t), "sb_preconn_hiwat ABI");
uint32_t xnu_sockbuf_preconn_hiwat(void *p) { return ((struct sockbuf *)p)->sb_preconn_hiwat; }
bool xnu_sockbuf_limited(void *p) { return (((struct sockbuf *)p)->sb_flags & SB_LIMITED) != 0; }
bool xnu_sockbuf_kctl(void *p) { return (((struct sockbuf *)p)->sb_flags & SB_KCTL) != 0; }
bool xnu_sockbuf_sendbyte(void *p) { return (((struct sockbuf *)p)->sb_flags & SB_SNDBYTE_CNT) != 0; }
bool xnu_sockbuf_sendhead_enabled(void *p) { return (((struct sockbuf *)p)->sb_flags & SB_SENDHEAD) != 0; }
void *xnu_sockbuf_sendhead(void *p) { return ((struct sockbuf *)p)->sb_sendhead; }
void xnu_sockbuf_clear_sendhead(void *p) { ((struct sockbuf *)p)->sb_sendhead = NULL; }
int32_t
xnu_sockbuf_pending(void *p)
{
#if CONTENT_FILTER
    return cfil_sock_data_space((struct sockbuf *)p);
#else
    (void)p;
    return 0;
#endif
}
int32_t xnu_sockbuf_mbuf_len(void *p) { return ((struct mbuf *)p)->m_len; }
int32_t xnu_sockbuf_mbuf_capacity(void *p) { return m_capacity((struct mbuf *)p); }
bool xnu_sockbuf_mbuf_control(void *p) { return !m_has_mtype((struct mbuf *)p, MTF_DATA | MTF_HEADER | MTF_OOBDATA); }
void xnu_sockbuf_mem_add(void *p, int32_t n) { struct sockbuf *sb = p; proto_memacct_add(sb->sb_so->so_proto, n); }
void xnu_sockbuf_mem_sub(void *p, int32_t n) { struct sockbuf *sb = p; proto_memacct_sub(sb->sb_so->so_proto, n); }
void xnu_sockbuf_send_total_add(void *p, int32_t n) { struct sockbuf *sb = p; inp_incr_sndbytes_total(sb->sb_so, n); }
void xnu_sockbuf_send_unsent_add(void *p, int32_t n) { struct sockbuf *sb = p; inp_incr_sndbytes_unsent(sb->sb_so, n); }
void xnu_sockbuf_send_total_sub(void *p, int32_t n) { struct sockbuf *sb = p; inp_decr_sndbytes_total(sb->sb_so, n); }

void *xnu_sockbuf_first(void *p) { return ((struct sockbuf *)p)->sb_mb; }
void xnu_sockbuf_set_first(void *p, void *m) { ((struct sockbuf *)p)->sb_mb = m; }
void *xnu_sockbuf_mbuf_next_record(void *p) { return ((struct mbuf *)p)->m_nextpkt; }
void *xnu_sockbuf_mbuf_free(void *p) { struct mbuf *next; MFREE((struct mbuf *)p, next); return next; }
void xnu_sockbuf_empty_fixup(void *p) { SB_EMPTY_FIXUP((struct sockbuf *)p); }
