//! XNU packet-buffer traversal and socket-buffer accounting candidate.
//!
//! Native structs remain opaque. The feature-gated entry points require the
//! original kernel ownership/locking preconditions and native callbacks.
#![no_std]

#[cfg(feature = "mbuf-ffi")]
mod mbuf;
#[cfg(feature = "sockbuf-ffi")]
mod sockbuf;

/// Native unsigned subtraction followed by signed interpretation, before the
/// content-filter adjustment. Neither arithmetic saturation nor unsigned min
/// matches the socket-buffer contract.
pub fn base_space(hiwat: u32, cc: u32, mbmax: u32, mbcnt: u32, preconn: u32, kctl: bool) -> i32 {
    let mut space = hiwat.wrapping_sub(cc) as i32;
    if !kctl {
        space = space.min(mbmax.wrapping_sub(mbcnt) as i32);
    }
    if preconn != 0 {
        space = space.min(preconn.wrapping_sub(cc) as i32);
    }
    space.max(0)
}

/// Preserve the native content-filter pending-byte compensation.
/// Valid native pending counts are nonnegative.
pub fn filtered_space(space: i32, pending: i32) -> i32 {
    if pending > space {
        0
    } else {
        space.wrapping_sub(pending)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn signed_space_and_filter_limits() {
        assert_eq!(base_space(100, 30, 200, 150, 0, false), 50);
        assert_eq!(base_space(100, 30, 200, 150, 0, true), 70);
        assert_eq!(base_space(100, 30, 200, 150, 40, true), 10);
        assert_eq!(base_space(30, 31, 100, 10, 0, false), 0);
        assert_eq!(base_space(u32::MAX, 0, u32::MAX, 0, 0, false), 0);
        assert_eq!(filtered_space(20, 21), 0);
        assert_eq!(filtered_space(20, 15), 5);
    }
}
