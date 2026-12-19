#![cfg(feature = "kext-version-native-tests")]
use core::ffi::c_char;
use std::{mem::MaybeUninit, ptr};
use xnu_libkern::{kext_version_ffi, version};

#[derive(Clone, Copy)]
struct Api {
    parse: unsafe extern "C" fn(*const c_char) -> i64,
    format: unsafe extern "C" fn(i64, *mut c_char, u32) -> u8,
    abi: unsafe extern "C" fn(u32) -> u32,
}
macro_rules! declare {
    ($module:ident) => {
        mod $module {
            use super::*;
            extern "C" {
                #[link_name=concat!(stringify!($module),"_call_parse")]
                fn parse(s: *const c_char) -> i64;
                #[link_name=concat!(stringify!($module),"_call_format")]
                fn format(v: i64, p: *mut c_char, n: u32) -> u8;
                #[link_name=concat!(stringify!($module),"_abi")]
                fn abi(field: u32) -> u32;
            }
            pub(super) const API: Api = Api { parse, format, abi };
        }
    };
}
declare!(original_signed);
declare!(fallback_signed);
declare!(candidate_signed);
declare!(original_unsigned);
declare!(fallback_unsigned);
declare!(candidate_unsigned);
const APIS: [Api; 6] = [
    original_signed::API,
    fallback_signed::API,
    candidate_signed::API,
    original_unsigned::API,
    fallback_unsigned::API,
    candidate_unsigned::API,
];

fn compare_parse(bytes: &[u8]) {
    let mut text = Vec::from(bytes);
    text.push(0);
    let expected = unsafe { (APIS[0].parse)(text.as_ptr().cast()) };
    assert_eq!(version::parse(bytes), expected, "safe slice: {bytes:?}");
    assert_eq!(
        unsafe { kext_version_ffi::xnu_kext_parse_version(text.as_ptr().cast()) },
        expected,
        "private ABI: {bytes:?}"
    );
    for (index, api) in APIS.iter().enumerate() {
        assert_eq!(
            unsafe { (api.parse)(text.as_ptr().cast()) },
            expected,
            "native variant {index}: {bytes:?}"
        );
    }
}

#[test]
fn native_parse_complete_boundary_product_and_generated_strings() {
    for major in ["0", "1", "9", "9999", "10000"] {
        for minor in ["", ".", ".0", ".7", ".9999", ".10000"] {
            for revision in ["", ".", ".0", ".9999", ".9999.", ".10000"] {
                for stage in ["", "d", "a", "b", "f", "fc", "rc"] {
                    for level in ["", "0", "1", "255", "256", "000", "999", "0000"] {
                        for suffix in ["", " ", "\tignored", "\nignored", "x", "\0ignored"] {
                            compare_parse(
                                format!("{major}{minor}{revision}{stage}{level}{suffix}")
                                    .as_bytes(),
                            );
                        }
                    }
                }
            }
        }
    }
    let mut seed = 0x9778a5d455c23369u64;
    let alphabet = b"0123456789.dabfc \t\r\n\0\xff\x80!?";
    for count in 0..60000 {
        let length = count % 49;
        let mut text = vec![0; length];
        for byte in &mut text {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            *byte = alphabet[(seed >> 32) as usize % alphabet.len()];
        }
        compare_parse(&text);
    }
    for byte in 0..=255u8 {
        compare_parse(&[byte]);
        compare_parse(&[b'1', byte]);
        compare_parse(&[b'1', b'f', byte]);
    }
}

#[test]
fn parser_retains_null_and_early_stop_readable_prefix_contract() {
    for api in APIS {
        assert_eq!(unsafe { (api.parse)(ptr::null()) }, -1);
    }
    assert_eq!(
        unsafe { kext_version_ffi::xnu_kext_parse_version(ptr::null()) },
        -1
    );
    // These exact-sized heap prefixes deliberately have no readable tail. Each
    // is sufficient for the original grammar to stop. ASan catches accidental
    // strlen/copy read-ahead without requiring any actual invalid native call.
    for prefix in [
        &b"x"[..],
        b" ",
        b"1 ",
        b"1f ",
        b"1fc ",
        b"1d0 ",
        b"10000",
        b"1..0!",
        b"9999.9999.9999.fc255 ",
    ] {
        let bytes = prefix.to_vec().into_boxed_slice();
        let expected = unsafe { (APIS[0].parse)(bytes.as_ptr().cast()) };
        for api in APIS {
            assert_eq!(unsafe { (api.parse)(bytes.as_ptr().cast()) }, expected);
        }
    }
}

fn compare_format(value: i64, length: usize) {
    let mut original = [0x93u8; 128];
    let expected = unsafe { (APIS[0].format)(value, original.as_mut_ptr().cast(), length as u32) };
    let mut safe = [0x93u8; 128];
    assert_eq!(
        u8::from(version::format_into(value, &mut safe[..length])),
        expected
    );
    assert_eq!(
        safe, original,
        "safe full mutation for value {value}, length {length}"
    );
    for (i, api) in APIS.iter().enumerate() {
        let mut actual = [0x93u8; 128];
        assert_eq!(
            unsafe { (api.format)(value, actual.as_mut_ptr().cast(), length as u32) },
            expected
        );
        assert_eq!(
            actual, original,
            "native {i} full mutation for value {value}, length {length}"
        );
    }
}

#[test]
fn native_format_complete_buffers_stage_values_lengths_and_canaries() {
    for value in [
        i64::MIN,
        -1,
        0,
        1,
        999,
        1000,
        9000,
        1_000_000_009_000,
        99_999_999_999_000,
        i64::MAX,
    ] {
        for length in [0, 1, 9, 19, 20, 21, 32, 80, 128] {
            compare_format(value, length);
        }
    }
    for stage in 0..=10i64 {
        for level in [0, 1, 254, 255, 256, 999] {
            for major in [0, 1, 9, 9999, 10000] {
                for minor in [0, 1, 9999] {
                    for revision in [0, 1, 9999] {
                        let value = major * 1_000_000_000_000
                            + minor * 100_000_000
                            + revision * 10_000
                            + stage * 1_000
                            + level;
                        for length in [19, 20, 21, 80] {
                            compare_format(value, length);
                        }
                    }
                }
            }
        }
    }
    let mut seed = 0x42e53765341aab93u64;
    for _ in 0..30000 {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let value = if seed & 1 == 0 {
            (seed % 10_001_000_000_000_000) as i64
        } else {
            seed as i64
        };
        compare_format(value, [19, 20, 32, 80][(seed >> 32) as usize % 4]);
    }
}

#[test]
fn native_output_initialization_null_rejection_and_public_types() {
    for api in APIS {
        for (field, expected) in [8, 8, 1, 1, 20].into_iter().enumerate() {
            assert_eq!(unsafe { (api.abi)(field as u32) }, expected);
        }
        for length in [0, 1, 19, 20, u32::MAX] {
            assert_eq!(unsafe { (api.format)(1, ptr::null_mut(), length) }, 0);
        }
        let mut storage = [MaybeUninit::<u8>::uninit(); 80];
        assert_eq!(
            unsafe {
                (api.format)(
                    version::parse(b"9999.9999.9999fc255"),
                    storage.as_mut_ptr().cast(),
                    80,
                )
            },
            1
        );
        let actual = storage.map(|byte| unsafe { byte.assume_init() });
        let mut expected = [0; 80];
        assert!(version::format_into(
            version::parse(b"9999.9999.9999fc255"),
            &mut expected
        ));
        assert_eq!(actual, expected);
    }
}
