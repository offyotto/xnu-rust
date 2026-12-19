#![cfg(feature = "c-abi")]
use std::{ffi::c_void, mem::size_of, ptr};

use xnu_sort::ffi::{bsearch_raw, sort_raw, RawError};

unsafe extern "C" fn compare(a: *const c_void, b: *const c_void) -> i32 {
    let (a, b) = unsafe {
        (
            a.cast::<i64>().read_unaligned(),
            b.cast::<i64>().read_unaligned(),
        )
    };
    match a.cmp(&b) {
        std::cmp::Ordering::Less => i32::MIN,
        std::cmp::Ordering::Equal => 0,
        std::cmp::Ordering::Greater => i32::MAX,
    }
}

#[test]
fn checked_dimensions_do_not_access_rejected_raw_storage() {
    unsafe {
        assert_eq!(sort_raw(ptr::null_mut(), 0, 0, compare), Ok(()));
        assert_eq!(
            sort_raw(ptr::null_mut(), 1, 0, compare),
            Err(RawError::ZeroRecordSize)
        );
        assert_eq!(
            sort_raw(ptr::null_mut(), usize::MAX, 2, compare),
            Err(RawError::SizeOverflow)
        );
        assert_eq!(
            sort_raw(ptr::null_mut(), 1, isize::MAX as usize + 1, compare),
            Err(RawError::SizeOverflow)
        );
        assert_eq!(
            bsearch_raw(ptr::null(), ptr::null(), 0, 0, compare),
            Ok(ptr::null())
        );
        assert_eq!(
            bsearch_raw(ptr::null(), ptr::null(), 1, 0, compare),
            Err(RawError::ZeroRecordSize)
        );
        assert_eq!(
            bsearch_raw(ptr::null(), ptr::null(), usize::MAX, 2, compare),
            Err(RawError::SizeOverflow)
        );
    }
}

#[test]
fn aligned_raw_typed_records_preserve_complete_values() {
    for n in 0..256 {
        let mut records: Vec<i64> = (0..n).map(|i| ((i * 37) % 53) - 26).collect();
        let mut expected = records.clone();
        expected.sort();
        unsafe {
            sort_raw(
                records.as_mut_ptr().cast(),
                records.len(),
                size_of::<i64>(),
                compare,
            )
            .unwrap();
        }
        assert_eq!(records, expected);
        for key in -30..=30i64 {
            let found = unsafe {
                bsearch_raw(
                    (&key as *const i64).cast(),
                    records.as_ptr().cast(),
                    records.len(),
                    size_of::<i64>(),
                    compare,
                )
                .unwrap()
            };
            assert_eq!(!found.is_null(), records.contains(&key));
            if !found.is_null() {
                assert_eq!(unsafe { found.cast::<i64>().read() }, key);
            }
        }
    }
}

#[test]
fn unaligned_raw_records_preserve_prefix_suffix_and_payloads() {
    for offset in 0..8 {
        let mut bytes = [0xa5; 8 + 41 * 16 + 8];
        for i in 0..41 {
            let start = offset + i * 16;
            bytes[start..start + 8].copy_from_slice(&((40 - i) as i64).to_ne_bytes());
            bytes[start + 8..start + 16].copy_from_slice(&(i as i64).to_ne_bytes());
        }
        unsafe {
            sort_raw(bytes.as_mut_ptr().add(offset).cast(), 41, 16, compare).unwrap();
        }
        assert!(bytes[..offset].iter().all(|b| *b == 0xa5));
        assert!(bytes[offset + 41 * 16..].iter().all(|b| *b == 0xa5));
        for i in 0..41 {
            let start = offset + i * 16;
            assert_eq!(
                i64::from_ne_bytes(bytes[start..start + 8].try_into().unwrap()),
                i as i64
            );
            assert_eq!(
                i64::from_ne_bytes(bytes[start + 8..start + 16].try_into().unwrap()),
                (40 - i) as i64
            );
        }
    }
}
