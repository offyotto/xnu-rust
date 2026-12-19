//! Opaque sockbuf field/callback boundary. Native callers retain locking,
//! content-filter policy, protocol references, counters and packet lifetimes.
use core::ffi::c_void;
type Ptr = *mut c_void;
extern "C" {
    fn xnu_sockbuf_cc(sb: Ptr) -> u32;
    fn xnu_sockbuf_ctl(sb: Ptr) -> u32;
    fn xnu_sockbuf_mbcnt(sb: Ptr) -> u32;
    fn xnu_sockbuf_hiwat(sb: Ptr) -> u32;
    fn xnu_sockbuf_mbmax(sb: Ptr) -> u32;
    fn xnu_sockbuf_lowat(sb: Ptr) -> u32;
    fn xnu_sockbuf_preconn_hiwat(sb: Ptr) -> u32;
    fn xnu_sockbuf_set_cc(sb: Ptr, value: u32);
    fn xnu_sockbuf_set_ctl(sb: Ptr, value: u32);
    fn xnu_sockbuf_set_mbcnt(sb: Ptr, value: u32);
    fn xnu_sockbuf_set_hiwat(sb: Ptr, value: u32);
    fn xnu_sockbuf_set_mbmax(sb: Ptr, value: u32);
    fn xnu_sockbuf_set_lowat(sb: Ptr, value: u32);
    fn xnu_sockbuf_limited(sb: Ptr) -> bool;
    fn xnu_sockbuf_kctl(sb: Ptr) -> bool;
    fn xnu_sockbuf_sendbyte(sb: Ptr) -> bool;
    fn xnu_sockbuf_sendhead_enabled(sb: Ptr) -> bool;
    fn xnu_sockbuf_sendhead(sb: Ptr) -> Ptr;
    fn xnu_sockbuf_clear_sendhead(sb: Ptr);
    fn xnu_sockbuf_pending(sb: Ptr) -> i32;
    fn xnu_sockbuf_mbuf_len(m: Ptr) -> i32;
    fn xnu_sockbuf_mbuf_capacity(m: Ptr) -> i32;
    fn xnu_sockbuf_mbuf_control(m: Ptr) -> bool;
    fn xnu_sockbuf_mem_add(sb: Ptr, count: i32);
    fn xnu_sockbuf_mem_sub(sb: Ptr, count: i32);
    fn xnu_sockbuf_send_total_add(sb: Ptr, count: i32);
    fn xnu_sockbuf_send_unsent_add(sb: Ptr, count: i32);
    fn xnu_sockbuf_send_total_sub(sb: Ptr, count: i32);
}

/// # Safety
/// sb is a live native sockbuf under the original sbreserve synchronization.
/// maximum/efficiency are the native sb_max/sb_efficiency values; no policy is
/// inferred or substituted. Unsigned multiplication intentionally wraps.
#[no_mangle]
pub unsafe extern "C" fn xnu_rs_sbreserve(
    sb: Ptr,
    mut cc: u32,
    maximum: u32,
    efficiency: u32,
) -> i32 {
    if cc > maximum {
        if xnu_sockbuf_hiwat(sb) == maximum {
            return 0;
        }
        cc = maximum;
    }
    if cc > xnu_sockbuf_hiwat(sb) && xnu_sockbuf_limited(sb) {
        return 0;
    }
    xnu_sockbuf_set_hiwat(sb, cc);
    xnu_sockbuf_set_mbmax(sb, cc.wrapping_mul(efficiency));
    if xnu_sockbuf_lowat(sb) > xnu_sockbuf_hiwat(sb) {
        xnu_sockbuf_set_lowat(sb, xnu_sockbuf_hiwat(sb));
    }
    1
}

/// # Safety
/// sb remains live under native sbspace caller requirements. Existing native
/// approximate/unlocked peer-space queries stay approximate; this creates no
/// Rust reference and does not promise an atomic snapshot. The pending callback
/// must retain native CONTENT_FILTER behavior.
#[no_mangle]
pub unsafe extern "C" fn xnu_rs_sbspace(sb: Ptr) -> i32 {
    let kctl = xnu_sockbuf_kctl(sb);
    let mut space = xnu_sockbuf_hiwat(sb).wrapping_sub(xnu_sockbuf_cc(sb)) as i32;
    if !kctl {
        space = space.min(xnu_sockbuf_mbmax(sb).wrapping_sub(xnu_sockbuf_mbcnt(sb)) as i32);
    }
    if xnu_sockbuf_preconn_hiwat(sb) != 0 {
        space = space.min(xnu_sockbuf_preconn_hiwat(sb).wrapping_sub(xnu_sockbuf_cc(sb)) as i32);
    }
    space = space.max(0);
    crate::filtered_space(space, xnu_sockbuf_pending(sb))
}

/// # Safety
/// sb/m are live native objects under original sballoc ownership and locking.
/// This accounts for, but does not allocate or link, m. Native callbacks preserve
/// protocol memory and send-byte accounting in their original order.
#[no_mangle]
pub unsafe extern "C" fn xnu_rs_sballoc(sb: Ptr, m: Ptr) {
    let capacity = xnu_sockbuf_mbuf_capacity(m);
    xnu_sockbuf_set_cc(
        sb,
        xnu_sockbuf_cc(sb).wrapping_add(xnu_sockbuf_mbuf_len(m) as u32),
    );
    if xnu_sockbuf_mbuf_control(m) {
        xnu_sockbuf_set_ctl(
            sb,
            xnu_sockbuf_ctl(sb).wrapping_add(xnu_sockbuf_mbuf_len(m) as u32),
        );
    }
    xnu_sockbuf_set_mbcnt(sb, xnu_sockbuf_mbcnt(sb).wrapping_add(capacity as u32));
    xnu_sockbuf_mem_add(sb, capacity);
    if xnu_sockbuf_sendbyte(sb) {
        xnu_sockbuf_send_total_add(sb, xnu_sockbuf_mbuf_len(m));
        xnu_sockbuf_send_unsent_add(sb, xnu_sockbuf_mbuf_len(m));
    }
}

/// # Safety
/// sb/m are live native objects under original sbfree ownership and locking.
/// This subtracts accounting but does not release m; the caller still owns it.
/// Existing protocol/send counters and sendhead cleanup remain authoritative.
#[no_mangle]
pub unsafe extern "C" fn xnu_rs_sbfree(sb: Ptr, m: Ptr) {
    let capacity = xnu_sockbuf_mbuf_capacity(m);
    xnu_sockbuf_set_cc(
        sb,
        xnu_sockbuf_cc(sb).wrapping_sub(xnu_sockbuf_mbuf_len(m) as u32),
    );
    if xnu_sockbuf_mbuf_control(m) {
        xnu_sockbuf_set_ctl(
            sb,
            xnu_sockbuf_ctl(sb).wrapping_sub(xnu_sockbuf_mbuf_len(m) as u32),
        );
    }
    xnu_sockbuf_set_mbcnt(sb, xnu_sockbuf_mbcnt(sb).wrapping_sub(capacity as u32));
    xnu_sockbuf_mem_sub(sb, capacity);
    if xnu_sockbuf_sendbyte(sb) {
        xnu_sockbuf_send_total_sub(sb, xnu_sockbuf_mbuf_len(m));
    }
    if xnu_sockbuf_sendhead_enabled(sb) && m == xnu_sockbuf_sendhead(sb) {
        xnu_sockbuf_clear_sendhead(sb);
    }
}

extern "C" {
    fn xnu_sockbuf_first(sb: Ptr) -> Ptr;
    fn xnu_sockbuf_set_first(sb: Ptr, first: Ptr);
    fn xnu_sockbuf_mbuf_next_record(m: Ptr) -> Ptr;
    fn xnu_sockbuf_mbuf_free(m: Ptr) -> Ptr;
    fn xnu_sockbuf_empty_fixup(sb: Ptr);
}

/// # Safety
/// sb is exclusively owned under the native socket lock; its record chains and
/// accounting are valid. This consumes/frees the first record's nodes with
/// native MFREE, after per-node accounting, and keeps later records alive.
#[no_mangle]
pub unsafe extern "C" fn xnu_rs_sbdroprecord(sb: Ptr) {
    let mut m = xnu_sockbuf_first(sb);
    if !m.is_null() {
        xnu_sockbuf_set_first(sb, xnu_sockbuf_mbuf_next_record(m));
        loop {
            xnu_rs_sbfree(sb, m);
            m = xnu_sockbuf_mbuf_free(m);
            if m.is_null() {
                break;
            }
        }
    }
    xnu_sockbuf_empty_fixup(sb);
}
