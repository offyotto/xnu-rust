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
