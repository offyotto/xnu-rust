//! Opaque native mbuf boundary. No Rust references to packet storage or structs
//! are formed. The original C memcpy/memmove, metadata and allocator boundaries
//! retain their semantics, including m_free side effects and pointer qualifiers.
use core::ffi::c_void;
type Mbuf = *mut c_void;

extern "C" {
    fn xnu_mbuf_next(m: Mbuf) -> Mbuf;
    fn xnu_mbuf_set_next(m: Mbuf, next: Mbuf);
    fn xnu_mbuf_len(m: Mbuf) -> i32;
    fn xnu_mbuf_set_len(m: Mbuf, len: i32);
    fn xnu_mbuf_advance(m: Mbuf, count: i32);
    fn xnu_mbuf_has_header(m: Mbuf) -> bool;
    fn xnu_mbuf_header_len(m: Mbuf) -> i32;
    fn xnu_mbuf_set_header_len(m: Mbuf, len: i32);
    fn xnu_mbuf_capacity(m: Mbuf) -> i32;
    fn xnu_mbuf_copyout(m: Mbuf, off: i32, out: *mut c_void, count: u32);
    fn xnu_mbuf_can_coalesce(m: Mbuf, n: Mbuf) -> bool;
    fn xnu_mbuf_coalesce_copy(m: Mbuf, n: Mbuf);
    fn xnu_mbuf_free(m: Mbuf) -> Mbuf;
    fn xnu_mbuf_copydata_panic(reason: u32, m: Mbuf, off: i32, len: i32) -> !;
}

/// # Safety
/// Native m_copydata preconditions: a finite live chain and writable destination
/// covering len bytes (including native bcopy overlap semantics). Chain storage
/// must remain stable; native callers provide synchronization and ownership.
#[no_mangle]
pub unsafe extern "C" fn xnu_rs_m_copydata(m0: Mbuf, off0: i32, len0: i32, out: *mut c_void) {
    let (mut m, mut off, mut len, mut cp) = (m0, off0, len0, out.cast::<u8>());
    if off < 0 || len < 0 {
        xnu_mbuf_copydata_panic(0, m0, off0, len0);
    }
    while off > 0 {
        if m.is_null() {
            xnu_mbuf_copydata_panic(1, m0, off0, len0);
        }
        let count = xnu_mbuf_len(m);
        if off < count {
            break;
        }
        off = off.wrapping_sub(count);
        m = xnu_mbuf_next(m);
    }
    while len > 0 {
        if m.is_null() {
            xnu_mbuf_copydata_panic(1, m0, off0, len0);
        }
        let count = xnu_mbuf_len(m).wrapping_sub(off).min(len) as u32;
        xnu_mbuf_copyout(m, off, cp.cast(), count);
        len = len.wrapping_sub(count as i32);
        cp = cp.wrapping_add(count as usize);
        off = 0;
        m = xnu_mbuf_next(m);
    }
}

/// # Safety
/// m is a nonempty exclusively owned finite chain; n is a disjoint finite chain
/// of the same native mbuf type. Payload capacity and allocator ownership meet
/// m_cat's native preconditions. This consumes/frees some or all of n.
#[no_mangle]
pub unsafe extern "C" fn xnu_rs_m_cat(mut m: Mbuf, mut n: Mbuf) {
    while !xnu_mbuf_next(m).is_null() {
        m = xnu_mbuf_next(m);
    }
    while !n.is_null() {
        if !xnu_mbuf_can_coalesce(m, n) {
            xnu_mbuf_set_next(m, n);
            return;
        }
        xnu_mbuf_coalesce_copy(m, n);
        xnu_mbuf_set_len(m, xnu_mbuf_len(m).wrapping_add(xnu_mbuf_len(n)));
        n = xnu_mbuf_free(n);
    }
}

/// # Safety
/// mp is null or an exclusively owned finite live chain with nonnegative node
/// lengths. Valid totals and req_len meet native signed arithmetic bounds.
/// Storage, next-packet linkage and metadata not listed in m_adj remain owned
/// by the caller; no node is unlinked or freed.
#[no_mangle]
pub unsafe extern "C" fn xnu_rs_m_adj(mp: Mbuf, req_len: i32) {
    let (mut m, mut len) = (mp, req_len);
    if m.is_null() {
        return;
    }
    if len >= 0 {
        while !m.is_null() && len > 0 {
            let count = xnu_mbuf_len(m);
            if count <= len {
                len = len.wrapping_sub(count);
                xnu_mbuf_set_len(m, 0);
                m = xnu_mbuf_next(m);
            } else {
                xnu_mbuf_set_len(m, count.wrapping_sub(len));
                xnu_mbuf_advance(m, len);
                len = 0;
            }
        }
        if xnu_mbuf_has_header(mp) {
            xnu_mbuf_set_header_len(
                mp,
                xnu_mbuf_header_len(mp).wrapping_sub(req_len.wrapping_sub(len)),
            );
        }
    } else {
        len = len.wrapping_neg();
        let mut count = 0i32;
        loop {
            count = count.wrapping_add(xnu_mbuf_len(m));
            if xnu_mbuf_next(m).is_null() {
                break;
            }
            m = xnu_mbuf_next(m);
        }
        if xnu_mbuf_len(m) >= len {
            xnu_mbuf_set_len(m, xnu_mbuf_len(m).wrapping_sub(len));
            if xnu_mbuf_has_header(mp) {
                xnu_mbuf_set_header_len(mp, xnu_mbuf_header_len(mp).wrapping_sub(len));
            }
            return;
        }
        count = count.wrapping_sub(len).max(0);
        m = mp;
        if xnu_mbuf_has_header(m) {
            xnu_mbuf_set_header_len(m, count);
        }
        while !m.is_null() {
            if xnu_mbuf_len(m) >= count {
                xnu_mbuf_set_len(m, count);
                break;
            }
            count = count.wrapping_sub(xnu_mbuf_len(m));
            m = xnu_mbuf_next(m);
        }
        m = xnu_mbuf_next(m);
        while !m.is_null() {
            xnu_mbuf_set_len(m, 0);
            m = xnu_mbuf_next(m);
        }
    }
}

/// # Safety
/// m is a nonempty stable native mbuf chain. Packet header, if present, is
/// authoritative even if it differs from the sum of node lengths.
#[no_mangle]
pub unsafe extern "C" fn xnu_rs_m_length(m: Mbuf) -> u32 {
    if xnu_mbuf_has_header(m) {
        xnu_mbuf_header_len(m) as u32
    } else {
        xnu_rs_m_length2(m, core::ptr::null_mut())
    }
}

/// # Safety
/// m is null or a stable finite native chain; native capacity totals fit i32.
#[no_mangle]
pub unsafe extern "C" fn xnu_rs_m_chain_capacity(mut m: Mbuf) -> i32 {
    let mut total = 0i32;
    while !m.is_null() {
        total = total.wrapping_add(xnu_mbuf_capacity(m));
        m = xnu_mbuf_next(m);
    }
    total
}

/// # Safety
/// m is a nonempty stable finite native chain. The returned node is borrowed,
/// with no retain/refcount adjustment, under the caller's original ownership.
#[no_mangle]
pub unsafe extern "C" fn xnu_rs_m_last(mut m: Mbuf) -> Mbuf {
    while !xnu_mbuf_next(m).is_null() {
        m = xnu_mbuf_next(m);
    }
    m
}

/// # Safety
/// m has the native packet header verified by the C entry, and is exclusively
/// owned for header mutation. Its finite chain remains stable throughout.
#[no_mangle]
pub unsafe extern "C" fn xnu_rs_m_fixhdr(m: Mbuf) -> u32 {
    let len = xnu_rs_m_length2(m, core::ptr::null_mut());
    xnu_mbuf_set_header_len(m, len as i32);
    len
}

/// # Safety
/// m is null or a stable finite native chain. last is null or a valid writable
/// native pointer slot. It is written only after traversal, as in native C.
#[no_mangle]
pub unsafe extern "C" fn xnu_rs_m_length2(mut m: Mbuf, last: *mut Mbuf) -> u32 {
    let mut len = 0u32;
    while !m.is_null() {
        len = len.wrapping_add(xnu_mbuf_len(m) as u32);
        if xnu_mbuf_next(m).is_null() {
            break;
        }
        m = xnu_mbuf_next(m);
    }
    if !last.is_null() {
        last.write(m);
    }
    len
}

/// # Safety
/// For nonnegative loc, m is a nonempty stable finite native chain. off points
/// to writable i32 storage when a result can be found; failures leave it intact.
#[no_mangle]
pub unsafe extern "C" fn xnu_rs_m_getptr(mut m: Mbuf, mut loc: i32, off: *mut i32) -> Mbuf {
    while loc >= 0 {
        if xnu_mbuf_len(m) > loc {
            off.write(loc);
            return m;
        }
        loc = loc.wrapping_sub(xnu_mbuf_len(m));
        if xnu_mbuf_next(m).is_null() {
            if loc == 0 {
                off.write(xnu_mbuf_len(m));
                return m;
            }
            return core::ptr::null_mut();
        }
        m = xnu_mbuf_next(m);
    }
    core::ptr::null_mut()
}

extern "C" {
    fn xnu_mbuf_trailing_space(m: Mbuf) -> i32;
    fn xnu_mbuf_mlen() -> i32;
    fn xnu_mbuf_alloc_like(m: Mbuf) -> Mbuf;
    fn xnu_mbuf_copyin(m: Mbuf, off: i32, src: *const c_void, count: i32);
}

/// # Safety
/// m0 is a nonempty, finite, exclusively owned native chain; len is nonnegative
/// and src covers len readable bytes. Native M_TRAILINGSPACE determines whether
/// existing storage is writable. Allocation can sleep, as with native M_WAITOK.
/// A false result retains the successfully appended prefix, not rollback.
#[no_mangle]
pub unsafe extern "C" fn xnu_rs_m_append(m0: Mbuf, len: i32, src: *const c_void) -> i32 {
    let mut m = xnu_rs_m_last(m0);
    let mut remainder = len;
    let mut cp = src.cast::<u8>();
    let mut space = xnu_mbuf_trailing_space(m);
    if space > 0 {
        if space > remainder {
            space = remainder;
        }
        xnu_mbuf_copyin(m, xnu_mbuf_len(m), cp.cast(), space);
        xnu_mbuf_set_len(m, xnu_mbuf_len(m).wrapping_add(space));
        cp = cp.wrapping_add(space as usize);
        remainder = remainder.wrapping_sub(space);
    }
    while remainder > 0 {
        let n = xnu_mbuf_alloc_like(m);
        if n.is_null() {
            break;
        }
        xnu_mbuf_set_len(n, xnu_mbuf_mlen().min(remainder));
        xnu_mbuf_copyin(n, 0, cp.cast(), xnu_mbuf_len(n));
        cp = cp.wrapping_add(xnu_mbuf_len(n) as usize);
        remainder = remainder.wrapping_sub(xnu_mbuf_len(n));
        xnu_mbuf_set_next(m, n);
        m = n;
    }
    if xnu_mbuf_has_header(m0) {
        xnu_mbuf_set_header_len(
            m0,
            xnu_mbuf_header_len(m0).wrapping_add(len.wrapping_sub(remainder)),
        );
    }
    i32::from(remainder == 0)
}

extern "C" {
    fn xnu_mbuf_pullup_valid(m: Mbuf, len: i32) -> bool;
    fn xnu_mbuf_has_ext(m: Mbuf) -> bool;
    fn xnu_mbuf_upper_span(m: Mbuf) -> i32;
    fn xnu_mbuf_end_space(m: Mbuf) -> i32;
    fn xnu_mbuf_mhlen() -> i32;
    fn xnu_mbuf_max_protohdr() -> i32;
    fn xnu_mbuf_alloc_nowait(m: Mbuf, optimized: bool) -> Mbuf;
    fn xnu_mbuf_move_header(m: Mbuf, n: Mbuf);
    fn xnu_mbuf_copy_between(m: Mbuf, n: Mbuf, count: i32, nonoverlapping: bool);
    fn xnu_mbuf_free_chain(m: Mbuf);
}

// Shared do/while transfer from m_pullup/m_copyup; the copy mode retains the
// original bcopy versus memcpy contract. All allocation/header policy is in
// the respective entry and native callbacks.
unsafe fn pull_into(m: Mbuf, mut n: Mbuf, mut len: i32, nonoverlapping: bool) -> Mbuf {
    let mut space = xnu_mbuf_end_space(m);
    loop {
        let count = len
            .max(xnu_mbuf_max_protohdr())
            .min(space)
            .min(xnu_mbuf_len(n));
        xnu_mbuf_copy_between(m, n, count, nonoverlapping);
        len = len.wrapping_sub(count);
        xnu_mbuf_set_len(m, xnu_mbuf_len(m).wrapping_add(count));
        xnu_mbuf_set_len(n, xnu_mbuf_len(n).wrapping_sub(count));
        space = space.wrapping_sub(count);
        if xnu_mbuf_len(n) != 0 {
            xnu_mbuf_advance(n, count);
        } else {
            n = xnu_mbuf_free(n);
        }
        if len <= 0 || n.is_null() {
            break;
        }
    }
    if len > 0 {
        xnu_mbuf_free(m);
        xnu_mbuf_free_chain(n);
        return core::ptr::null_mut();
    }
    xnu_mbuf_set_next(m, n);
    m
}

/// # Safety
/// n is a nonempty, finite exclusively owned native mbuf chain with valid
/// storage bounds. Native argument checks retain their failure behavior. The
/// call consumes the chain, frees it on failure, and returns the new owned head
/// on success. Native header/tag/refcount/allocation services must be present.
#[no_mangle]
pub unsafe extern "C" fn xnu_rs_m_pullup(mut n: Mbuf, mut len: i32) -> Mbuf {
    if !xnu_mbuf_pullup_valid(n, len) {
        xnu_mbuf_free_chain(n);
        return core::ptr::null_mut();
    }
    let m;
    if !xnu_mbuf_has_ext(n) && len < xnu_mbuf_upper_span(n) && !xnu_mbuf_next(n).is_null() {
        if xnu_mbuf_len(n) >= len {
            return n;
        }
        m = n;
        n = xnu_mbuf_next(n);
        len = len.wrapping_sub(xnu_mbuf_len(m));
    } else {
        if len > xnu_mbuf_mhlen() {
            xnu_mbuf_free_chain(n);
            return core::ptr::null_mut();
        }
        m = xnu_mbuf_alloc_nowait(n, true);
        if m.is_null() {
            xnu_mbuf_free_chain(n);
            return core::ptr::null_mut();
        }
        xnu_mbuf_set_len(m, 0);
        if xnu_mbuf_has_header(n) {
            xnu_mbuf_move_header(m, n);
        }
    }
    pull_into(m, n, len, false)
}

/// # Safety
/// n is a nonempty, finite exclusively owned native chain. The C entry has
/// verified nonnegative len/dstoff. This consumes the chain on both success
/// and failure; failure frees it. Native header ownership is moved, not cloned.
#[no_mangle]
pub unsafe extern "C" fn xnu_rs_m_copyup(n: Mbuf, len: i32, dstoff: i32) -> Mbuf {
    if len > xnu_mbuf_mhlen().wrapping_sub(dstoff) {
        xnu_mbuf_free_chain(n);
        return core::ptr::null_mut();
    }
    let m = xnu_mbuf_alloc_nowait(n, false);
    if m.is_null() {
        xnu_mbuf_free_chain(n);
        return core::ptr::null_mut();
    }
    xnu_mbuf_set_len(m, 0);
    if xnu_mbuf_has_header(n) {
        xnu_mbuf_move_header(m, n);
    }
    xnu_mbuf_advance(m, dstoff);
    pull_into(m, n, len, true)
}
