use std::{
    cell::Cell,
    cmp::Ordering,
    panic::{catch_unwind, AssertUnwindSafe},
    rc::Rc,
};

use xnu_sort::{
    bsearch, bsearch_by, bsearch_records_by, sort, sort_by, sort_records_by, RecordsError,
};

#[test]
fn all_small_and_boundary_lengths() {
    for len in (0usize..=80).chain([127, 128, 255, 256, 1024, 4096]) {
        let mut seed = 0x6a2f0123u32;
        for pattern in 0..8 {
            let mut values: Vec<i32> = (0..len)
                .map(|i| match pattern {
                    0 => i as i32,
                    1 => -(i as i32),
                    2 => 42,
                    3 => i as i32 % 7,
                    4 => (i.min(len - 1 - i)) as i32,
                    5 => {
                        if i % 2 == 0 {
                            i32::MIN
                        } else {
                            i32::MAX
                        }
                    }
                    6 => {
                        seed ^= seed << 13;
                        seed ^= seed >> 17;
                        seed ^= seed << 5;
                        seed as i32
                    }
                    _ => (i / 3) as i32,
                })
                .collect();
            let mut expected = values.clone();
            expected.sort();
            sort(&mut values);
            assert_eq!(values, expected, "len={len}, pattern={pattern}");
        }
    }
}

#[test]
fn noncopy_elements_are_relocated_and_dropped_once() {
    struct Owned {
        key: String,
        count: Rc<Cell<usize>>,
    }
    impl Drop for Owned {
        fn drop(&mut self) {
            self.count.set(self.count.get() + 1);
        }
    }
    let drops = Rc::new(Cell::new(0));
    {
        let mut values: Vec<_> = (0..100)
            .rev()
            .map(|i| Owned {
                key: format!("{:03}", i % 9),
                count: drops.clone(),
            })
            .collect();
        sort_by(&mut values, |a, b| a.key.cmp(&b.key));
        assert!(values.windows(2).all(|pair| pair[0].key <= pair[1].key));
        assert_eq!(drops.get(), 0);
    }
    assert_eq!(drops.get(), 100);
}

#[test]
fn panic_preserves_ownership_at_every_comparison_boundary() {
    #[derive(Debug)]
    struct Value {
        key: usize,
        count: Rc<Cell<usize>>,
    }
    impl Drop for Value {
        fn drop(&mut self) {
            self.count.set(self.count.get() + 1);
        }
    }
    let input: Vec<_> = (0..41).map(|i| (i * 23) % 41).collect();
    let mut total = 0;
    let mut baseline = input.clone();
    sort_by(&mut baseline, |a, b| {
        total += 1;
        a.cmp(b)
    });
    for stop in 0..total {
        let drops = Rc::new(Cell::new(0));
        let mut values: Vec<_> = input
            .iter()
            .map(|key| Value {
                key: *key,
                count: drops.clone(),
            })
            .collect();
        let mut calls = 0;
        assert!(catch_unwind(AssertUnwindSafe(|| {
            sort_by(&mut values, |a, b| {
                if calls == stop {
                    panic!("test comparator interruption");
                }
                calls += 1;
                a.key.cmp(&b.key)
            });
        }))
        .is_err());
        let mut keys: Vec<_> = values.iter().map(|v| v.key).collect();
        keys.sort();
        assert_eq!(keys, baseline);
        assert_eq!(drops.get(), 0);
        drop(values);
        assert_eq!(drops.get(), input.len());
    }
}

#[test]
fn empty_singleton_and_zero_sized_elements() {
    sort_by::<u32, _>(&mut [], |_, _| panic!("unexpected comparison"));
    sort_by(&mut [5], |_, _| panic!("unexpected comparison"));
    let mut zst = [(); 100];
    let mut calls = 0;
    sort_by(&mut zst, |_, _| {
        calls += 1;
        Ordering::Equal
    });
    assert!(calls > 0);
}

#[test]
fn records_validate_dimensions_transactionally() {
    let mut bytes = [5, 3, 1, 4, 2];
    let original = bytes;
    assert_eq!(
        sort_records_by(&mut bytes, 0, |_, _| panic!()),
        Err(RecordsError::ZeroRecordSize)
    );
    assert_eq!(
        sort_records_by(&mut bytes, 2, |_, _| panic!()),
        Err(RecordsError::PartialRecord)
    );
    assert_eq!(bytes, original);
    assert_eq!(
        bsearch_records_by(&[], &bytes, 0, |_, _| panic!()),
        Err(RecordsError::ZeroRecordSize)
    );
    assert_eq!(
        bsearch_records_by(&[], &bytes, 2, |_, _| panic!()),
        Err(RecordsError::PartialRecord)
    );
    sort_records_by(&mut [], 7, |_, _| panic!()).unwrap();
    assert_eq!(bsearch_records_by(&[], &[], 7, |_, _| panic!()), Ok(None));
}

#[test]
fn records_preserve_payloads_and_unaligned_boundaries() {
    let mut bytes = [0xaa, 4, 9, 2, 8, 3, 7, 1, 6, 0xbb];
    sort_records_by(&mut bytes[1..9], 2, |a, b| a[0].cmp(&b[0])).unwrap();
    assert_eq!(bytes, [0xaa, 1, 6, 2, 8, 3, 7, 4, 9, 0xbb]);
    assert_eq!(
        bsearch_records_by(&[3], &bytes[1..9], 2, |a, b| a[0].cmp(&b[0])),
        Ok(Some(2))
    );
}

#[test]
fn search_duplicate_midpoints_and_comparator_orientation() {
    assert_eq!(bsearch(&1, &[1, 1, 1, 1]), Some(2));
    assert_eq!(bsearch(&0, &[]), None);
    assert_eq!(bsearch(&1, &[1]), Some(0));
    assert_eq!(bsearch(&2, &[1]), None);
    let records = [(1, "one"), (3, "three"), (8, "eight"), (9, "nine")];
    assert_eq!(
        bsearch_by(&3, &records, |key, record| key.cmp(&record.0)),
        Some(1)
    );
    assert_eq!(
        bsearch_by(&7, &records, |key, record| key.cmp(&record.0)),
        None
    );
    for len in 0..128 {
        let values: Vec<_> = (0..len).map(|v| v * 3).collect();
        for key in -1..len * 3 + 1 {
            assert_eq!(
                bsearch(&key, &values),
                values.iter().position(|v| *v == key)
            );
        }
    }
}

#[test]
fn inconsistent_safe_comparators_preserve_permutation() {
    for n in 0..128 {
        for mode in 0..5 {
            let mut values: Vec<_> = (0..n).collect();
            let mut calls = 0;
            sort_by(&mut values, |_, _| {
                calls += 1;
                match mode {
                    0 => Ordering::Less,
                    1 => Ordering::Greater,
                    2 => Ordering::Equal,
                    3 => {
                        if calls % 2 == 0 {
                            Ordering::Less
                        } else {
                            Ordering::Greater
                        }
                    }
                    _ => match calls % 3 {
                        0 => Ordering::Less,
                        1 => Ordering::Equal,
                        _ => Ordering::Greater,
                    },
                }
            });
            values.sort();
            assert_eq!(values, (0..n).collect::<Vec<_>>());
        }
    }
}
