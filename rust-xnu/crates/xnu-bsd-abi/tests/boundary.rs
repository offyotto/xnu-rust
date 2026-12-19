#![cfg(feature = "c-integration")]
use std::{ffi::c_char, mem::MaybeUninit, ptr};
use xnu_bsd_abi::*;
use xnu_utfconv::*;

#[repr(C)]
#[derive(Debug, Default)]
struct Stats {
    allocs: usize,
    frees: usize,
    allocated: usize,
    freed: usize,
    mismatches: usize,
}
unsafe extern "C" {
    fn bsd_reference_xattr_validatename(name: *const c_char) -> i32;
    fn bsd_integrated_xattr_validatename(name: *const c_char) -> i32;
    fn bsd_disabled_xattr_validatename(name: *const c_char) -> i32;
    fn bsd_reference_utf8_encodestr(
        source: *const u16,
        bytes: usize,
        dest: *mut u8,
        written: *mut usize,
        capacity: usize,
        slash: u16,
        flags: i32,
    ) -> i32;
    fn bsd_integrated_utf8_encodestr(
        source: *const u16,
        bytes: usize,
        dest: *mut u8,
        written: *mut usize,
        capacity: usize,
        slash: u16,
        flags: i32,
    ) -> i32;
    fn bsd_integrated_utf8_decodestr(
        source: *const u8,
        bytes: usize,
        dest: *mut u16,
        written: *mut usize,
        capacity: usize,
        slash: u16,
        flags: i32,
    ) -> i32;
    fn bsd_reference_utf8_normalizestr(
        source: *const u8,
        bytes: usize,
        dest: *mut u8,
        written: *mut usize,
        capacity: usize,
        flags: i32,
    ) -> i32;
    fn bsd_integrated_utf8_normalizestr(
        source: *const u8,
        bytes: usize,
        dest: *mut u8,
        written: *mut usize,
        capacity: usize,
        flags: i32,
    ) -> i32;
    fn bsd_disabled_utf8_normalizestr(
        source: *const u8,
        bytes: usize,
        dest: *mut u8,
        written: *mut usize,
        capacity: usize,
        flags: i32,
    ) -> i32;
    fn bsd_harness_reset();
    fn bsd_harness_fail_alloc(fail: i32);
    fn bsd_harness_stats(variant: i32) -> Stats;
}

#[test]
fn real_xattr_validation_consumer_preserves_rejections_and_default_gate() {
    // These invoke the unchanged extracted production xattr_validatename body,
    // then the full changed vfs_utfconv translation unit and Rust ABI.
    assert_eq!(xnu_rust_unicode_combinable(0), 0);
    for name in [
        b"user.comment\0".as_slice(),
        b"\0",
        b"com.apple.metadata:\xc3\xa9\0",
        b"\xff\0",
        b"\xed\xa0\x80\0",
        b"\xef\xbf\xbf\0",
        b"a\0\xff\0",
    ] {
        unsafe {
            let expected = bsd_reference_xattr_validatename(name.as_ptr().cast());
            assert_eq!(
                bsd_integrated_xattr_validatename(name.as_ptr().cast()),
                expected
            );
            assert_eq!(
                bsd_disabled_xattr_validatename(name.as_ptr().cast()),
                expected
            );
        }
    }
    unsafe {
        assert_eq!(bsd_integrated_xattr_validatename(ptr::null()), 22);
        assert_eq!(bsd_disabled_xattr_validatename(ptr::null()), 22);
    }
}

#[test]
fn uninitialized_output_is_written_before_any_rust_read() {
    let input = "a\u{301}\u{323}각😀";
    for flags in 0..64 {
        let mut output = MaybeUninit::<[u16; 64]>::uninit();
        let mut length = usize::MAX;
        let mut expected = [0u16; 64];
        let result = utf8_decodestr(input.as_bytes(), &mut expected, 0, flags);
        unsafe {
            assert_eq!(
                bsd_integrated_utf8_decodestr(
                    input.as_ptr(),
                    input.len(),
                    output.as_mut_ptr().cast(),
                    &mut length,
                    128,
                    0,
                    flags as i32
                ),
                result.errno()
            );
            assert_eq!(length, result.written);
            let initialized = std::slice::from_raw_parts(output.as_ptr().cast::<u16>(), length / 2);
            assert_eq!(initialized, &expected[..length / 2]);
        }
    }
    let mut output = MaybeUninit::<[u8; 256]>::uninit();
    let mut length = usize::MAX;
    unsafe {
        assert_eq!(
            bsd_integrated_utf8_normalizestr(
                input.as_ptr(),
                input.len(),
                output.as_mut_ptr().cast(),
                &mut length,
                256,
                UTF_PRECOMPOSED as i32
            ),
            0
        );
        let bytes = std::slice::from_raw_parts(output.as_ptr().cast::<u8>(), length + 1);
        assert_eq!(bytes.last(), Some(&0));
    }
}

#[test]
fn allocation_extent_is_not_confused_with_converted_length() {
    let input = "é".repeat(100);
    let mut expected = [0xa5; 512];
    let mut actual = expected;
    let mut disabled = expected;
    let (mut a, mut b, mut c) = (usize::MAX, usize::MAX, usize::MAX);
    unsafe {
        bsd_harness_reset();
        let status = bsd_reference_utf8_normalizestr(
            input.as_ptr(),
            input.len(),
            expected.as_mut_ptr(),
            &mut a,
            512,
            UTF_DECOMPOSED as i32,
        );
        assert_eq!(
            bsd_integrated_utf8_normalizestr(
                input.as_ptr(),
                input.len(),
                actual.as_mut_ptr(),
                &mut b,
                512,
                UTF_DECOMPOSED as i32
            ),
            status
        );
        assert_eq!(
            bsd_disabled_utf8_normalizestr(
                input.as_ptr(),
                input.len(),
                disabled.as_mut_ptr(),
                &mut c,
                512,
                UTF_DECOMPOSED as i32
            ),
            status
        );
        assert_eq!((a, expected), (b, actual));
        assert_eq!((a, expected), (c, disabled));
        let stats = bsd_harness_stats(1);
        assert_eq!(
            (
                stats.allocs,
                stats.frees,
                stats.allocated,
                stats.freed,
                stats.mismatches
            ),
            (1, 1, 600, 600, 0)
        );
    }
}

#[test]
fn fast_paths_do_not_allocate_and_invalid_flags_do_not_touch_outputs() {
    let input = [b'A'; 2048];
    let mut output = [0xa5; 2050];
    let mut length = usize::MAX;
    unsafe {
        bsd_harness_reset();
        assert_eq!(
            bsd_integrated_utf8_normalizestr(
                input.as_ptr(),
                input.len(),
                output.as_mut_ptr(),
                &mut length,
                output.len(),
                UTF_PRECOMPOSED as i32
            ),
            0
        );
        assert_eq!(length, input.len());
        assert_eq!(bsd_harness_stats(1).allocs, 0);
    }
    for flags in [0, 1, 12, 32, -1] {
        let mut output = [0xa5; 128];
        let mut length = usize::MAX;
        unsafe {
            assert_eq!(
                bsd_integrated_utf8_normalizestr(
                    input.as_ptr(),
                    50,
                    output.as_mut_ptr(),
                    &mut length,
                    128,
                    flags
                ),
                22
            );
        }
        assert_eq!(output, [0xa5; 128]);
        assert_eq!(length, usize::MAX);
    }
    let input = "é".repeat(100);
    unsafe {
        bsd_harness_reset();
        // No space before reaching the first non-ASCII byte: no heap allocation.
        assert_eq!(
            bsd_integrated_utf8_normalizestr(
                input.as_ptr(),
                input.len(),
                output.as_mut_ptr(),
                &mut length,
                0,
                UTF_PRECOMPOSED as i32
            ),
            63
        );
        assert_eq!(bsd_harness_stats(1).allocs, 0);
        bsd_harness_fail_alloc(1);
        assert_eq!(
            bsd_integrated_utf8_normalizestr(
                input.as_ptr(),
                input.len(),
                output.as_mut_ptr(),
                &mut length,
                output.len(),
                UTF_PRECOMPOSED as i32
            ),
            12
        );
        bsd_harness_reset();
    }
}

#[test]
fn overlapping_c_buffers_keep_original_c_semantics() {
    let mut original = [0x41u16; 32];
    original[3] = 0x00e9;
    let mut candidate = original;
    let (mut a, mut b) = (usize::MAX, usize::MAX);
    unsafe {
        let status = bsd_reference_utf8_encodestr(
            original.as_ptr(),
            16,
            original.as_mut_ptr().cast(),
            &mut a,
            64,
            0,
            0,
        );
        assert_eq!(
            bsd_integrated_utf8_encodestr(
                candidate.as_ptr(),
                16,
                candidate.as_mut_ptr().cast(),
                &mut b,
                64,
                0,
                0
            ),
            status
        );
    }
    assert_eq!((a, original), (b, candidate));
}

#[test]
fn zero_extents_and_odd_input_bytes_are_bounded() {
    unsafe {
        assert_eq!(xnu_rust_utf8_validatestr(ptr::null(), 0), 0);
        assert_eq!(xnu_rust_utf8_encodelen(ptr::null(), 0, 0, 0), 0);
        let mut n = usize::MAX;
        assert_eq!(
            xnu_rust_utf8_encodestr(
                ptr::null(),
                0,
                ptr::null_mut(),
                &mut n,
                0,
                0,
                UTF_NO_NULL_TERM as i32
            ),
            0
        );
        assert_eq!(n, 0);
        assert_eq!(
            xnu_rust_utf8_encodestr(ptr::null(), 0, ptr::null_mut(), &mut n, 0, 0, 0),
            63
        );
        let source = [0x41, 0x42];
        assert_eq!(xnu_rust_utf8_encodelen(source.as_ptr(), 3, 0, 0), 1);
    }
}
