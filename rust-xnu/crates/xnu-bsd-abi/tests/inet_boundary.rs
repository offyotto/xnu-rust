#![cfg(feature = "c-integration")]
use core::{
    ffi::{CStr, c_char, c_void},
    mem::MaybeUninit,
    ptr,
};
use xnu_bsd_abi::*;
use xnu_inet::{AF_INET, AF_INET6};

#[repr(C)]
#[derive(Clone, Copy)]
struct InAddr {
    s_addr: u32,
}
unsafe extern "C" {
    fn net_reference_inet_aton(source: *const c_char, output: *mut InAddr) -> i32;
    fn net_integrated_inet_aton(source: *const c_char, output: *mut InAddr) -> i32;
    fn net_disabled_inet_aton(source: *const c_char, output: *mut InAddr) -> i32;
    fn net_reference_inet_pton(family: i32, source: *const c_char, output: *mut c_void) -> i32;
    fn net_integrated_inet_pton(family: i32, source: *const c_char, output: *mut c_void) -> i32;
    fn net_disabled_inet_pton(family: i32, source: *const c_char, output: *mut c_void) -> i32;
    fn net_reference_inet_ntop(
        family: i32,
        source: *const c_void,
        output: *mut c_char,
        capacity: u32,
    ) -> *const c_char;
    fn net_integrated_inet_ntop(
        family: i32,
        source: *const c_void,
        output: *mut c_char,
        capacity: u32,
    ) -> *const c_char;
    fn net_disabled_inet_ntop(
        family: i32,
        source: *const c_void,
        output: *mut c_char,
        capacity: u32,
    ) -> *const c_char;
    fn net_reference_inet_ntoa(address: InAddr) -> *mut c_char;
    fn net_integrated_inet_ntoa(address: InAddr) -> *mut c_char;
    fn net_disabled_inet_ntoa(address: InAddr) -> *mut c_char;
}

#[test]
fn optional_output_and_unsupported_families_preserve_no_access_cases() {
    unsafe {
        for source in [c"127.1", c"0x7f.1", c"bogus"] {
            let expected = net_reference_inet_aton(source.as_ptr(), ptr::null_mut());
            assert_eq!(
                net_integrated_inet_aton(source.as_ptr(), ptr::null_mut()),
                expected
            );
            assert_eq!(
                net_disabled_inet_aton(source.as_ptr(), ptr::null_mut()),
                expected
            );
        }
        assert_eq!(xnu_rust_inet_pton(99, ptr::null(), ptr::null_mut()), -1);
        assert_eq!(
            net_integrated_inet_pton(99, ptr::null(), ptr::null_mut()),
            -1
        );
        let mut output = [0xa5u8; 48];
        assert!(xnu_rust_inet_ntop(99, ptr::null(), output.as_mut_ptr().cast(), 40).is_null());
        assert_eq!(&output[..40], &[0; 40]);
        assert_eq!(&output[40..], &[0xa5; 8]);
        assert!(xnu_rust_inet_ntop(99, ptr::null(), ptr::null_mut(), 0).is_null());
        assert!(xnu_rust_inet_ntoa_r(0, ptr::null_mut(), 0).is_null());
    }
}

#[test]
fn parse_before_write_preserves_overlapping_buffers() {
    for (text, family) in [(c"192.0.2.1", AF_INET), (c"2001:db8::1", AF_INET6)] {
        let mut expected = [0xa5u8; 64];
        expected[..text.to_bytes_with_nul().len()].copy_from_slice(text.to_bytes_with_nul());
        let mut actual = expected;
        let mut disabled = expected;
        unsafe {
            let status = net_reference_inet_pton(
                family,
                expected.as_ptr().cast(),
                expected.as_mut_ptr().cast(),
            );
            assert_eq!(
                net_integrated_inet_pton(
                    family,
                    actual.as_ptr().cast(),
                    actual.as_mut_ptr().cast()
                ),
                status
            );
            assert_eq!(
                net_disabled_inet_pton(
                    family,
                    disabled.as_ptr().cast(),
                    disabled.as_mut_ptr().cast()
                ),
                status
            );
        }
        assert_eq!(actual, expected);
        assert_eq!(disabled, expected);
    }
    // aton writes only after its complete legacy parse, including in-place use.
    #[repr(C, align(4))]
    struct Aligned([u8; 64]);
    let mut a = Aligned([0xa5; 64]);
    a.0[..10].copy_from_slice(b"127.0.0.1\0");
    let mut b = Aligned(a.0);
    unsafe {
        assert_eq!(
            net_reference_inet_aton(a.0.as_ptr().cast(), a.0.as_mut_ptr().cast()),
            1
        );
        assert_eq!(
            net_integrated_inet_aton(b.0.as_ptr().cast(), b.0.as_mut_ptr().cast()),
            1
        );
    }
    assert_eq!(a.0, b.0);
}

#[test]
fn formatting_overlap_preserves_zero_before_source_read() {
    for family in [AF_INET, AF_INET6] {
        for offset in [0usize, 1, 3, 8] {
            let mut expected = [0x22u8; 80];
            let mut actual = expected;
            let mut disabled = expected;
            unsafe {
                let reference = net_reference_inet_ntop(
                    family,
                    expected.as_ptr().cast(),
                    expected.as_mut_ptr().add(offset).cast(),
                    46,
                );
                let candidate = net_integrated_inet_ntop(
                    family,
                    actual.as_ptr().cast(),
                    actual.as_mut_ptr().add(offset).cast(),
                    46,
                );
                let default = net_disabled_inet_ntop(
                    family,
                    disabled.as_ptr().cast(),
                    disabled.as_mut_ptr().add(offset).cast(),
                    46,
                );
                assert_eq!(reference.is_null(), candidate.is_null());
                assert_eq!(reference.is_null(), default.is_null());
            }
            assert_eq!(actual, expected);
            assert_eq!(disabled, expected);
        }
    }
}

#[test]
fn c_static_buffer_identity_lifetime_and_tail_are_retained() {
    let first = InAddr {
        s_addr: u32::from_ne_bytes([255, 255, 255, 255]),
    };
    let second = InAddr {
        s_addr: u32::from_ne_bytes([1, 2, 3, 4]),
    };
    unsafe {
        let original_a = net_reference_inet_ntoa(first);
        let candidate_a = net_integrated_inet_ntoa(first);
        let disabled_a = net_disabled_inet_ntoa(first);
        assert_eq!(CStr::from_ptr(candidate_a), CStr::from_ptr(original_a));
        let original_b = net_reference_inet_ntoa(second);
        let candidate_b = net_integrated_inet_ntoa(second);
        let disabled_b = net_disabled_inet_ntoa(second);
        assert_eq!(original_a, original_b);
        assert_eq!(candidate_a, candidate_b);
        assert_eq!(disabled_a, disabled_b);
        // Entire static arrays were zero-initialized by C, including the tail.
        assert_eq!(
            std::slice::from_raw_parts(original_b, 16),
            std::slice::from_raw_parts(candidate_b, 16)
        );
        assert_eq!(
            std::slice::from_raw_parts(original_b, 16),
            std::slice::from_raw_parts(disabled_b, 16)
        );
    }
}

#[test]
fn uninitialized_destinations_and_exact_return_pointers() {
    unsafe {
        let mut address = MaybeUninit::<[u8; 16]>::uninit();
        assert_eq!(
            net_integrated_inet_pton(
                AF_INET6,
                c"2001:db8::1".as_ptr(),
                address.as_mut_ptr().cast()
            ),
            1
        );
        let address = address.assume_init();
        assert_eq!(
            address,
            [0x20, 1, 0xd, 0xb8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1]
        );
        let mut output = MaybeUninit::<[u8; 64]>::uninit();
        let returned = net_integrated_inet_ntop(
            AF_INET6,
            address.as_ptr().cast(),
            output.as_mut_ptr().cast(),
            64,
        );
        assert_eq!(returned, output.as_ptr().cast());
        let output = output.assume_init();
        assert_eq!(&output[..12], b"2001:db8::1\0");
        assert!(output[11..].iter().all(|&b| b == 0));
        let mut one = [0xa5u8; 2];
        assert_eq!(
            xnu_rust_inet_ntoa_r(0, one.as_mut_ptr().cast(), 1),
            one.as_mut_ptr().cast()
        );
        assert_eq!(one, [0, 0xa5]);
    }
}
