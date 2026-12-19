use core::sync::atomic::{AtomicU64, AtomicU8, Ordering};
use xnu_bitmap::{bitmap::*, bits::*, bitstring::*, Error};

#[test]
fn scalar_post_test_and_return_conventions() {
    let mut word = 0;
    for i in 0..64 {
        assert!(bit_set_if_clear(&mut word, i).unwrap());
    }
    assert_eq!(word, u64::MAX);
    for i in 0..64 {
        assert!(!bit_set_if_clear(&mut word, i).unwrap());
    }
    for i in 0..64 {
        assert!(bit_clear_if_set(&mut word, i).unwrap());
    }
    assert_eq!(word, 0);
    for i in 0..64 {
        assert!(!bit_clear_if_set(&mut word, i).unwrap());
    }
    for i in 0..64 {
        bit_assign(&mut word, i, true).unwrap();
        assert!(bit_test(word, i).unwrap());
        bit_assign(&mut word, i, false).unwrap();
        assert!(!bit_test(word, i).unwrap());
    }
    let atomic = AtomicU64::new(0);
    for order in [
        Ordering::Relaxed,
        Ordering::Release,
        Ordering::Acquire,
        Ordering::AcqRel,
        Ordering::SeqCst,
    ] {
        for i in 0..64 {
            assert!(!atomic_bit_set(&atomic, i, order).unwrap());
            assert!(atomic_bit_set(&atomic, i, order).unwrap());
            assert!(atomic_bit_clear(&atomic, i, order).unwrap());
            assert!(!atomic_bit_clear(&atomic, i, order).unwrap());
        }
    }
}

#[test]
fn scalar_scans_fields_and_rotations() {
    for value in 0..=u16::MAX {
        for offset in [0, 17, 32, 48] {
            let word = u64::from(value) << offset;
            let low = (0..64).find(|&n| word & (1 << n) != 0);
            let high = (0..64).rev().find(|&n| word & (1 << n) != 0);
            assert_eq!(bit_first(word), high);
            assert_eq!(lsb_first(word), low);
            assert_eq!(bit_floor(word), high);
            assert_eq!(bit_log2(word), high);
            assert_eq!(bit_count(word), value.count_ones());
        }
    }
    for value in [0, 1, 2, 3, 64, 65, 1 << 63, u64::MAX] {
        for previous in 0..=64 {
            assert_eq!(
                bit_next(value, previous),
                (0..previous).rev().find(|&n| value & (1 << n) != 0)
            );
        }
        for previous in -1..64 {
            assert_eq!(
                lsb_next(value, previous).unwrap(),
                ((previous + 1) as u32..64).find(|&n| value & (1 << n) != 0)
            );
        }
        for count in 0..=129 {
            assert_eq!(bit_rol64(bit_ror64(value, count), count), value);
        }
        for lo in 0..64 {
            for hi in lo..64 {
                let expected = (value >> lo) & mask(hi - lo + 1);
                assert_eq!(bits(value, hi, lo).unwrap(), expected);
            }
        }
    }
    assert_eq!(bit_ceiling(0), None);
    assert_eq!(bit_ceiling(1), Some(0));
    assert_eq!(bit_ceiling(3), Some(2));
    assert_eq!(bit_ceiling(1 << 63), Some(63));
    assert_eq!(bit_ceiling((1 << 63) + 1), Some(64));
    assert_eq!(bit_ceiling(u64::MAX), Some(64));
    assert_eq!(mask(0), 0);
    assert_eq!(mask(64), u64::MAX);
    assert_eq!(mask(u32::MAX), u64::MAX);
}

// A direct port of the behavioral checks in osfmk/tests/bitmap_test.c,
// expanded below its original 60-bit lower bound and above its 192-bit maximum.
#[test]
fn upstream_bitmap_post_test() {
    for nbits in 1..=256 {
        let mut map = vec![0; bitmap_len(nbits)];
        for i in 0..nbits {
            bitmap_set(&mut map, i).unwrap();
        }
        assert!(bitmap_is_full(&map, nbits).unwrap());
        let mut found = bitmap_first(&map, nbits).unwrap();
        for expected in (0..nbits).rev() {
            assert_eq!(found, Some(expected));
            found = bitmap_next(&map, expected).unwrap();
        }
        assert_eq!(found, None);
        bitmap_zero(&mut map, nbits).unwrap();
        assert_eq!(bitmap_first(&map, nbits).unwrap(), None);
        assert_eq!(bitmap_lsb_first(&map, nbits).unwrap(), None);
        bitmap_full(&mut map, nbits).unwrap();
        assert!(bitmap_is_full(&map, nbits).unwrap());
        let mut found = bitmap_lsb_first(&map, nbits).unwrap();
        for expected in 0..nbits {
            assert_eq!(found, Some(expected));
            found = bitmap_lsb_next(&map, nbits, expected).unwrap();
        }
        assert_eq!(found, None);
        for i in 0..nbits {
            bitmap_clear(&mut map, i).unwrap();
            assert!(!bitmap_is_full(&map, nbits).unwrap());
            bitmap_set(&mut map, i).unwrap();
            assert!(bitmap_is_full(&map, nbits).unwrap());
        }
        for i in 0..nbits {
            bitmap_clear(&mut map, i).unwrap();
        }
        assert!(bitmap_is_empty(&map, nbits).unwrap());
        bitmap_not_assign(&mut map, nbits).unwrap();
        assert!(bitmap_is_full(&map, nbits).unwrap());
        bitmap_not_assign(&mut map, nbits).unwrap();
        assert!(bitmap_is_empty(&map, nbits).unwrap());
        let zero = map.clone();
        let mut full = map.clone();
        bitmap_full(&mut full, nbits).unwrap();
        bitmap_and(&mut map, &zero, &full, nbits).unwrap();
        assert!(bitmap_is_empty(&map, nbits).unwrap());
        bitmap_and(&mut map, &full, &full, nbits).unwrap();
        assert!(bitmap_is_full(&map, nbits).unwrap());
        bitmap_or(&mut map, &full, &zero, nbits).unwrap();
        assert!(bitmap_is_full(&map, nbits).unwrap());
        bitmap_or(&mut map, &zero, &zero, nbits).unwrap();
        assert!(bitmap_is_empty(&map, nbits).unwrap());
        bitmap_and_not(&mut map, &zero, &full, nbits).unwrap();
        assert!(bitmap_is_empty(&map, nbits).unwrap());
        bitmap_and_not(&mut map, &full, &zero, nbits).unwrap();
        assert!(bitmap_is_full(&map, nbits).unwrap());
        for i in 0..nbits {
            bitmap_clear(&mut map, i).unwrap();
            assert!(!bitmap_equal(&map, &full, nbits).unwrap());
            assert_eq!(
                bitmap_and_not_mask_first(&full, &map, nbits).unwrap(),
                Some(i)
            );
            bitmap_set(&mut map, i).unwrap();
            assert!(bitmap_equal(&map, &full, nbits).unwrap());
            assert_eq!(bitmap_and_not_mask_first(&full, &map, nbits).unwrap(), None);
        }
    }
}

#[test]
fn padding_semantics_are_explicit() {
    let padding = [1_u64 << 63];
    assert_eq!(bitmap_first(&padding, 1).unwrap(), Some(63));
    assert_eq!(bitmap_lsb_first(&padding, 1).unwrap(), Some(63));
    assert!(!bitmap_is_empty(&padding, 1).unwrap());
    assert!(!bitmap_equal(&padding, &[0], 1).unwrap());
    assert!(!bitmap_is_full(&[u64::MAX], 1).unwrap());
    let mut out = [0];
    bitmap_or(&mut out, &padding, &[1], 1).unwrap();
    assert_eq!(out, [padding[0] | 1]);
    bitmap_not_assign(&mut out, 1).unwrap();
    assert_eq!(out, [0]);
    assert_eq!(bitstr_ffs(&[0x80], 1).unwrap(), None);
    assert_eq!(bitstr_ffc(&[0x7f], 1).unwrap(), None);
}

#[test]
fn scans_and_boolean_algebra_match_bit_model() {
    let mut state = 0x182b_d09f_cc73_44a1_u64;
    for nbits in [1, 2, 63, 64, 65, 127, 128, 129, 511, 512, 513] {
        let mut a = vec![0; bitmap_len(nbits)];
        let mut b = a.clone();
        let mut model = vec![false; nbits];
        for step in 0..2000 {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
            let index = ((state >> 16) as usize) % nbits;
            let set = state & 1 != 0;
            if set {
                bitmap_set(&mut a, index).unwrap();
            } else {
                bitmap_clear(&mut a, index).unwrap();
            }
            model[index] = set;
            assert_eq!(bitmap_test(&a, index).unwrap(), set);
            assert_eq!(
                bitmap_first(&a, nbits).unwrap(),
                model.iter().rposition(|&b| b)
            );
            assert_eq!(
                bitmap_lsb_first(&a, nbits).unwrap(),
                model.iter().position(|&b| b)
            );
            assert_eq!(
                bitmap_next(&a, index).unwrap(),
                model[..index].iter().rposition(|&b| b)
            );
            assert_eq!(
                bitmap_lsb_next(&a, nbits, index).unwrap(),
                (index + 1..nbits).find(|&i| model[i])
            );
            if step % 13 == 0 {
                b.clone_from(&a);
            }
            let mut out = vec![0; bitmap_len(nbits)];
            bitmap_and(&mut out, &a, &b, nbits).unwrap();
            let mut inplace = a.clone();
            bitmap_and_assign(&mut inplace, &b, nbits).unwrap();
            assert_eq!(inplace, out);
            bitmap_and_not(&mut out, &a, &b, nbits).unwrap();
            let mut inplace = a.clone();
            bitmap_and_not_assign(&mut inplace, &b, nbits).unwrap();
            assert_eq!(inplace, out);
            bitmap_or(&mut out, &a, &b, nbits).unwrap();
            let mut inplace = a.clone();
            bitmap_or_assign(&mut inplace, &b, nbits).unwrap();
            assert_eq!(inplace, out);
        }
    }
}

#[test]
fn bitstring_ranges_match_individual_bit_updates() {
    for count in 1..=6 {
        for start in 0..count * 8 {
            for stop in start..count * 8 {
                for seed in [0x00, 0xff, 0x55, 0xaa, 0xe7] {
                    let initial = vec![seed; count];
                    let mut actual = initial.clone();
                    let mut expected = initial.clone();
                    bitstr_nset(&mut actual, start, stop).unwrap();
                    for bit in start..=stop {
                        bitstr_set(&mut expected, bit).unwrap();
                    }
                    assert_eq!(actual, expected);
                    let mut actual = initial.clone();
                    let mut expected = initial;
                    bitstr_nclear(&mut actual, start, stop).unwrap();
                    for bit in start..=stop {
                        bitstr_clear(&mut expected, bit).unwrap();
                    }
                    assert_eq!(actual, expected);
                    for nbits in [0, count * 8 - 1, count * 8] {
                        assert_eq!(
                            bitstr_ffs(&actual, nbits).unwrap(),
                            (0..nbits).find(|&i| bitstr_test(&actual, i).unwrap())
                        );
                        assert_eq!(
                            bitstr_ffc(&actual, nbits).unwrap(),
                            (0..nbits).find(|&i| !bitstr_test(&actual, i).unwrap())
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn atomic_bitmaps_are_linearizable_under_contention() {
    let words = [AtomicU64::new(0), AtomicU64::new(0)];
    std::thread::scope(|scope| {
        let workers: Vec<_> = (0..8)
            .map(|_| {
                scope.spawn(|| {
                    (0..128)
                        .filter(|&i| !atomic_bitmap_set(&words, i, Ordering::Relaxed).unwrap())
                        .count()
                })
            })
            .collect();
        assert_eq!(
            workers
                .into_iter()
                .map(|w| w.join().unwrap())
                .sum::<usize>(),
            128
        );
    });
    assert!(words.iter().all(|w| w.load(Ordering::Relaxed) == u64::MAX));
    std::thread::scope(|scope| {
        let workers: Vec<_> = (0..8)
            .map(|_| {
                scope.spawn(|| {
                    (0..128)
                        .filter(|&i| atomic_bitmap_clear(&words, i, Ordering::Relaxed).unwrap())
                        .count()
                })
            })
            .collect();
        assert_eq!(
            workers
                .into_iter()
                .map(|w| w.join().unwrap())
                .sum::<usize>(),
            128
        );
    });
    assert!(words.iter().all(|w| w.load(Ordering::Relaxed) == 0));
    let bytes = [AtomicU8::new(0), AtomicU8::new(0)];
    std::thread::scope(|scope| {
        for i in 0..16 {
            let bytes = &bytes;
            scope.spawn(move || bitstr_set_atomic(bytes, i).unwrap());
        }
    });
    assert!(bytes.iter().all(|w| w.load(Ordering::Relaxed) == u8::MAX));
    std::thread::scope(|scope| {
        for i in 0..16 {
            let bytes = &bytes;
            scope.spawn(move || bitstr_clear_atomic(bytes, i).unwrap());
        }
    });
    assert!(bytes.iter().all(|w| w.load(Ordering::Relaxed) == 0));
}

#[test]
fn invalid_inputs_are_rejected_before_mutation_and_empty_maps_are_defined() {
    let mut word = 123;
    assert_eq!(bit_set(&mut word, 64), Err(Error::IndexOutOfBounds));
    assert_eq!(bit_clear(&mut word, 64), Err(Error::IndexOutOfBounds));
    assert_eq!(
        bit_assign(&mut word, 64, true),
        Err(Error::IndexOutOfBounds)
    );
    assert_eq!(word, 123);
    assert_eq!(extract(word, 64, 0), Err(Error::IndexOutOfBounds));
    assert_eq!(bits(word, 64, 0), Err(Error::InvalidRange));
    assert_eq!(bits(word, 5, 6), Err(Error::InvalidRange));
    assert_eq!(lsb_next(word, -2), Err(Error::IndexOutOfBounds));
    let mut out = [1, 2, 3];
    assert!(bitmap_and(&mut out, &[0], &[0; 3], 129).is_err());
    assert_eq!(out, [1, 2, 3]);
    assert!(bitmap_not(&mut out, &[0], 129).is_err());
    assert_eq!(out, [1, 2, 3]);
    assert!(bitmap_full(&mut out, 193).is_err());
    assert_eq!(out, [1, 2, 3]);
    assert!(bitmap_set(&mut out, usize::MAX).is_err());
    assert!(bitmap_clear(&mut out, 192).is_err());
    assert_eq!(bitmap_lsb_next(&out, 192, usize::MAX).unwrap(), None);
    let mut bytes = [1, 2, 3];
    assert_eq!(bitstr_nset(&mut bytes, 10, 9), Err(Error::InvalidRange));
    assert_eq!(
        bitstr_nclear(&mut bytes, 2, 24),
        Err(Error::IndexOutOfBounds)
    );
    assert_eq!(bytes, [1, 2, 3]);
    assert!(bitstr_ffs(&bytes, 25).is_err());
    assert!(bitstr_ffc(&bytes, 25).is_err());
    bitmap_full(&mut [], 0).unwrap();
    bitmap_zero(&mut [], 0).unwrap();
    bitmap_not_assign(&mut [], 0).unwrap();
    assert!(bitmap_is_empty(&[], 0).unwrap());
    assert!(bitmap_is_full(&[], 0).unwrap());
    assert!(bitmap_equal(&[], &[], 0).unwrap());
    assert_eq!(bitmap_first(&[], 0).unwrap(), None);
    assert_eq!(bitmap_lsb_first(&[], 0).unwrap(), None);
    assert_eq!(bitstr_ffs(&[], 0).unwrap(), None);
    assert_eq!(bitstr_ffc(&[], 0).unwrap(), None);
    assert_eq!(bitmap_len(usize::MAX), usize::MAX / 64 + 1);
    assert_eq!(bitmap_size(usize::MAX), (usize::MAX / 64 + 1) * 8);
    assert_eq!(bitstr_size(usize::MAX), usize::MAX / 8 + 1);
}

#[cfg(feature = "alloc")]
#[test]
fn owned_allocation_is_zero_initialized_and_fallible() {
    for nbits in [0, 1, 64, 65, 4096] {
        let map = bitmap_alloc(nbits).unwrap();
        assert_eq!(map.len(), bitmap_len(nbits));
        assert!(map.iter().all(|&word| word == 0));
        bitmap_free(map);
    }
}
