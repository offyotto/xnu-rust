/* Native bridge for opt-in Rust packet/socket-buffer candidates.
 * Original uipc_mbuf.c/uipc_socket2.c licenses apply; see APPLE_LICENSE and
 * rust-xnu/crates/xnu-net-buffer/LICENSES. This is not public kernel ABI.
 * Native layouts, pointer qualifiers, allocators and locking remain C-owned.
 */
#include "uipc_mbuf_rust.h"
_Static_assert(sizeof(int) == sizeof(int32_t), "mbuf int ABI");
_Static_assert(sizeof(unsigned int) == sizeof(uint32_t), "mbuf unsigned ABI");
_Static_assert(sizeof(((struct mbuf *)0)->m_len) == sizeof(int32_t), "mbuf length ABI");
_Static_assert(sizeof(((struct mbuf *)0)->m_pkthdr.len) == sizeof(int32_t), "packet length ABI");
void *xnu_mbuf_next(void *p) { return ((struct mbuf *)p)->m_next; }
void xnu_mbuf_set_next(void *p, void *n) { ((struct mbuf *)p)->m_next = n; }
int32_t xnu_mbuf_len(void *p) { return ((struct mbuf *)p)->m_len; }
void xnu_mbuf_set_len(void *p, int32_t n) { ((struct mbuf *)p)->m_len = n; }
void xnu_mbuf_advance(void *p, int32_t n) { ((struct mbuf *)p)->m_data += n; }
bool xnu_mbuf_has_header(void *p) { return (((struct mbuf *)p)->m_flags & M_PKTHDR) != 0; }
int32_t xnu_mbuf_header_len(void *p) { return ((struct mbuf *)p)->m_pkthdr.len; }
void xnu_mbuf_set_header_len(void *p, int32_t n) { ((struct mbuf *)p)->m_pkthdr.len = n; }
int32_t xnu_mbuf_capacity(void *p) { return m_capacity((struct mbuf *)p); }
void
xnu_mbuf_copyout(void *p, int32_t off, void *out __sized_by(count), uint32_t count)
{
    struct mbuf *m = p;
    bcopy(mtod(m, caddr_t) + off, out, count);
}
bool
xnu_mbuf_can_coalesce(void *p, void *q)
{
    struct mbuf *m = p, *n = q;
    return !((m->m_flags & M_EXT) ||
        m->m_data + m->m_len + n->m_len >= (uintptr_t)&m->m_dat[MLEN]);
}
void
xnu_mbuf_coalesce_copy(void *p, void *q)
{
    struct mbuf *m = p, *n = q;
    bcopy(mtod(n, caddr_t), mtod(m, caddr_t) + m->m_len, (u_int)n->m_len);
}
void *xnu_mbuf_free(void *p) { return m_free((struct mbuf *)p); }
void
xnu_mbuf_copydata_panic(uint32_t reason, void *m, int32_t off, int32_t len)
{
    if (reason == 0) {
        panic("%s: invalid offset %d or len %d", "m_copydata", off, len);
    }
    panic("%s: invalid mbuf chain %p [off %d, len %d]", "m_copydata", m, off, len);
}

int32_t xnu_mbuf_trailing_space(void *p) { return M_TRAILINGSPACE((struct mbuf *)p); }
int32_t xnu_mbuf_mlen(void) { return MLEN; }
void *xnu_mbuf_alloc_like(void *p) { return m_get(M_WAITOK, ((struct mbuf *)p)->m_type); }
void
xnu_mbuf_copyin(void *p, int32_t off, const void *src __sized_by(count), int32_t count)
{
    struct mbuf *m = p;
    bcopy(src, mtod(m, caddr_t) + off, count);
}

/* These native checks retain bounds/log behavior; no raw integer substitute
 * for the native bounded-data accessors is used in Rust. */
bool
xnu_mbuf_pullup_valid(void *p, int32_t len)
{
    struct mbuf *n = p;
    if (n == NULL) { panic("%s: n == NULL", "m_pullup"); }
    if (len < 0) {
        os_log_info(OS_LOG_DEFAULT, "%s: failed negative len %d", "m_pullup", len);
        return false;
    }
    if (len > MLEN) {
        os_log_info(OS_LOG_DEFAULT, "%s: failed len %d too big", "m_pullup", len);
        return false;
    }
    if ((n->m_flags & M_EXT) == 0 &&
        m_mtod_current(n) >= m_mtod_upper_bound(n)) {
        os_log_info(OS_LOG_DEFAULT, "%s: m_data out of bounds", "m_pullup");
        return false;
    }
    return true;
}
bool xnu_mbuf_has_ext(void *p) { return (((struct mbuf *)p)->m_flags & M_EXT) != 0; }
int32_t xnu_mbuf_upper_span(void *p) { struct mbuf *m = p; return m_mtod_upper_bound(m) - m_mtod_current(m); }
int32_t xnu_mbuf_end_space(void *p) { struct mbuf *m = p; return m_mtod_upper_bound(m) - m_mtod_end(m); }
int32_t xnu_mbuf_mhlen(void) { return MHLEN; }
int32_t xnu_mbuf_max_protohdr(void) { return max_protohdr; }
void *
xnu_mbuf_alloc_nowait(void *p, bool optimized)
{
    struct mbuf *m, *n = p;
    if (optimized) { _MGET(m, M_DONTWAIT, n->m_type); }
    else { MGET(m, M_DONTWAIT, n->m_type); }
    return m;
}
void
xnu_mbuf_move_header(void *p, void *q)
{
    struct mbuf *m = p, *n = q;
    m_copy_pkthdr(m, n);
    n->m_flags &= ~M_PKTHDR;
}
void
xnu_mbuf_copy_between(void *p, void *q, int32_t count, bool nonoverlapping)
{
    struct mbuf *m = p, *n = q;
    if (nonoverlapping) {
        memcpy(mtod(m, caddr_t) + m->m_len, mtod(n, caddr_t), (unsigned)count);
    } else {
        bcopy(mtod(n, caddr_t), mtod(m, caddr_t) + m->m_len, (unsigned)count);
    }
}
void xnu_mbuf_free_chain(void *p) { m_freem((struct mbuf *)p); }
