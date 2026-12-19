#![cfg(feature = "c-oracle")]

use std::{cell::RefCell, cmp::Ordering, ffi::c_void};

use xnu_sort::{bsearch_records_by, sort_records_by};

type Compare = unsafe extern "C" fn(*const c_void, *const c_void) -> i32;

unsafe extern "C" {
    fn xnu_reference_qsort(base: *mut c_void, n: usize, width: usize, compare: Compare);
    fn xnu_reference_kx_qsort(base: *mut c_void, n: usize, width: usize, compare: Compare);
    fn xnu_reference_bsearch(
        key: *const c_void,
        base: *const c_void,
        n: usize,
        width: usize,
        compare: Compare,
    ) -> *const c_void;
    #[cfg(feature = "c-abi")]
    fn xnu_sort_c_abi_test() -> i32;
    #[cfg(feature = "c-abi")]
    fn xnu_sort_c_qsort_address() -> usize;
    #[cfg(feature = "c-abi")]
    fn xnu_sort_c_kx_qsort_address() -> usize;
    #[cfg(feature = "c-abi")]
    fn xnu_sort_c_bsearch_address() -> usize;
}

#[derive(Default)]
struct State {
    base: usize,
    width: usize,
    descending: bool,
    comparisons: Vec<(usize, usize)>,
    search: Vec<usize>,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State::default());
}

fn ordering(a: u8, b: u8, descending: bool) -> Ordering {
    if descending {
        (b as i8).cmp(&(a as i8))
    } else {
        (a as i8).cmp(&(b as i8))
    }
}

unsafe extern "C" fn sort_compare(a: *const c_void, b: *const c_void) -> i32 {
    // Only valid first bytes of nonempty records from our local test allocation.
    let (av, bv) = unsafe { (*a.cast::<u8>(), *b.cast::<u8>()) };
    STATE.with(|cell| {
        let mut state = cell.borrow_mut();
        let pair = (
            (a as usize - state.base) / state.width,
            (b as usize - state.base) / state.width,
        );
        state.comparisons.push(pair);
        match ordering(av, bv, state.descending) {
            Ordering::Less => i32::MIN,
            Ordering::Equal => 0,
            Ordering::Greater => i32::MAX,
        }
    })
}

unsafe extern "C" fn search_compare(key: *const c_void, value: *const c_void) -> i32 {
    let (key, byte) = unsafe { (*key.cast::<u8>(), *value.cast::<u8>()) };
    STATE.with(|cell| {
        let mut state = cell.borrow_mut();
        let index = (value as usize - state.base) / state.width;
        state.search.push(index);
        match ordering(key, byte, state.descending) {
            Ordering::Less => i32::MIN,
            Ordering::Equal => 0,
            Ordering::Greater => i32::MAX,
        }
    })
}

fn check_sort(keys: &[u8], width: usize, offset: usize, descending: bool, kx: bool) {
    let length = keys.len() * width;
    // Sentinels catch writes outside the precise valid record array.
    let mut rust = vec![0xabu8; offset + length + 17];
    for (index, key) in keys.iter().enumerate() {
        for byte in 0..width {
            rust[offset + index * width + byte] = index.wrapping_mul(31).wrapping_add(byte) as u8;
        }
        rust[offset + index * width] = *key;
    }
    let mut native = rust.clone();
    let native_base = native.as_mut_ptr().wrapping_add(offset);
    STATE.with(|cell| {
        *cell.borrow_mut() = State {
            base: native_base as usize,
            width,
            descending,
            ..State::default()
        };
    });
    // Only valid buffers and positive widths are supplied to the original C.
    unsafe {
        if kx {
            xnu_reference_kx_qsort(native_base.cast(), keys.len(), width, sort_compare);
        } else {
            xnu_reference_qsort(native_base.cast(), keys.len(), width, sort_compare);
        }
    }
    let expected_trace = STATE.with(|cell| std::mem::take(&mut cell.borrow_mut().comparisons));
    let mut actual_trace = Vec::new();
    let rust_base = rust.as_ptr().wrapping_add(offset) as usize;
    sort_records_by(&mut rust[offset..offset + length], width, |a, b| {
        actual_trace.push((
            (a.as_ptr() as usize - rust_base) / width,
            (b.as_ptr() as usize - rust_base) / width,
        ));
        ordering(a[0], b[0], descending)
    })
    .unwrap();
    assert_eq!(
        rust, native,
        "keys={keys:?}, width={width}, offset={offset}, descending={descending}"
    );
    assert_eq!(
        actual_trace, expected_trace,
        "comparison sequence: keys={keys:?}, width={width}, offset={offset}"
    );
    for pair in rust[offset..offset + length]
        .chunks(width)
        .collect::<Vec<_>>()
        .windows(2)
    {
        assert_ne!(
            ordering(pair[0][0], pair[1][0], descending),
            Ordering::Greater
        );
    }
}

#[test]
fn byte_exact_permutations_and_comparison_traces_at_all_boundaries() {
    let lengths: Vec<_> = (0..=80)
        .chain([127, 128, 255, 256, 257, 511, 1024])
        .collect();
    let widths = [1, 2, 3, 4, 7, 8, 9, 15, 16, 24, 31];
    let mut seed = 0x7cb9_7f4du32;
    for len in lengths {
        for pattern in 0..8 {
            let keys: Vec<_> = (0..len)
                .map(|i| match pattern {
                    0 => (i as u8).wrapping_add(128),
                    1 => (255 - i as u8).wrapping_add(128),
                    2 => 19,
                    3 => (i % 5) as u8,
                    4 => (i.min(len - 1 - i)) as u8,
                    5 => {
                        if i % 2 == 0 {
                            128
                        } else {
                            127
                        }
                    }
                    6 => {
                        seed ^= seed << 13;
                        seed ^= seed >> 17;
                        seed ^= seed << 5;
                        seed as u8
                    }
                    _ => (i / 3) as u8,
                })
                .collect();
            for width in widths {
                for offset in 0..8 {
                    check_sort(&keys, width, offset, offset % 2 != 0, pattern % 2 != 0);
                }
            }
        }
    }
}

fn permutations(values: &mut [u8], index: usize, count: &mut usize) {
    if index == values.len() {
        check_sort(values, 8, 0, false, false);
        *count += 1;
        return;
    }
    for j in index..values.len() {
        values.swap(index, j);
        permutations(values, index + 1, count);
        values.swap(index, j);
    }
}

#[test]
fn exhaustive_small_permutations_match_pinned_c() {
    let mut count = 0;
    for len in 0..=8 {
        permutations(&mut (0..len).collect::<Vec<u8>>(), 0, &mut count);
    }
    assert_eq!(count, 46_234);
}

#[test]
fn deterministic_generated_record_arrays_match_pinned_c() {
    let mut state = 0x5b8b_9b71u32;
    fn next(state: &mut u32) -> u32 {
        *state ^= *state << 13;
        *state ^= *state >> 17;
        *state ^= *state << 5;
        *state
    }
    for case in 0..20_000 {
        let n = next(&mut state) as usize % 257;
        let width = next(&mut state) as usize % 32 + 1;
        let offset = next(&mut state) as usize % 8;
        let range = next(&mut state) % 256 + 1;
        let keys: Vec<u8> = (0..n).map(|_| (next(&mut state) % range) as u8).collect();
        check_sort(&keys, width, offset, case % 2 != 0, case % 3 == 0);
    }
}

#[test]
fn search_exact_duplicate_indices_and_comparison_traces() {
    for n in (0..128).chain([255, 256, 257, 1024]) {
        for width in [1, 3, 8, 16] {
            for repeat in [1, 2, 7, 1024] {
                let mut bytes = vec![0; n * width + 1];
                let data = &mut bytes[1..];
                for (i, record) in data.chunks_mut(width).enumerate() {
                    record[0] = ((i / repeat).min(255) as u8).wrapping_add(128);
                    for (byte, payload) in record.iter_mut().enumerate().skip(1) {
                        *payload = i.wrapping_add(byte) as u8;
                    }
                }
                for key in 0..=255u8 {
                    let base = data.as_ptr();
                    STATE.with(|cell| {
                        *cell.borrow_mut() = State {
                            base: base as usize,
                            width,
                            ..State::default()
                        };
                    });
                    let found = unsafe {
                        xnu_reference_bsearch(
                            (&key as *const u8).cast(),
                            base.cast(),
                            n,
                            width,
                            search_compare,
                        )
                    };
                    let native = if found.is_null() {
                        None
                    } else {
                        Some((found as usize - base as usize) / width)
                    };
                    let expected_trace =
                        STATE.with(|cell| std::mem::take(&mut cell.borrow_mut().search));
                    let mut trace = Vec::new();
                    let rust = bsearch_records_by(&[key], data, width, |a, b| {
                        trace.push((b.as_ptr() as usize - base as usize) / width);
                        ordering(a[0], b[0], false)
                    })
                    .unwrap();
                    assert_eq!(rust, native);
                    assert_eq!(trace, expected_trace);
                    if let Some(index) = rust {
                        assert_eq!(data[index * width], key);
                    }
                }
            }
        }
    }
}

#[test]
#[cfg(feature = "c-abi")]
fn separately_compiled_c_caller_exercises_all_three_exports() {
    use xnu_sort::ffi;
    unsafe {
        assert_eq!(xnu_sort_c_qsort_address(), ffi::qsort as *const () as usize);
        assert_eq!(
            xnu_sort_c_kx_qsort_address(),
            ffi::kx_qsort as *const () as usize
        );
        assert_eq!(
            xnu_sort_c_bsearch_address(),
            ffi::bsearch as *const () as usize
        );
        assert_eq!(xnu_sort_c_abi_test(), 0);
    }
}
