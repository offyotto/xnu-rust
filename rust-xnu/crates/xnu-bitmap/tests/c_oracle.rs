#![cfg(feature = "c-oracle")]
// SAFETY: every oracle call below receives correctly sized, live buffers;
// operation selectors and bit/range arguments are within the C preconditions.
use core::sync::atomic::{AtomicU64, AtomicU8, Ordering};
use xnu_bitmap::{bitmap::*, bits::*, bitstring::*};

extern "C" {
    fn oracle_scalar(op: u32, value: u64, n: i32, m: u32) -> u64;
    fn oracle_scalar_mut(op: u32, value: *mut u64, n: u32) -> i32;
    fn oracle_atomic(op: u32, value: *mut u64, n: u32) -> i32;
    fn oracle_bitmap(op: u32, out: *mut u64, a: *mut u64, b: *const u64, nbits: u32, n: u32)
        -> i64;
    fn oracle_bitstring(op: u32, map: *mut u8, nbits: i32, start: i32, stop: i32) -> i32;
}

fn random(state: &mut u64) -> u64 {
    *state = state
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    *state
}
fn sentinel(n: Option<u32>) -> u64 {
    n.map(u64::from).unwrap_or(u64::MAX)
}
fn position(n: Option<usize>) -> i64 {
    n.map(|n| n as i64).unwrap_or(-1)
}

#[test]
fn scalar_operations_match_actual_upstream_header() {
    let mut state = 0x1298_fab7_0349_e412;
    for iteration in 0..20000 {
        let value = if iteration < 65 {
            if iteration == 64 {
                0
            } else {
                1 << iteration
            }
        } else {
            random(&mut state)
        };
        let n = (random(&mut state) % 64) as u32;
        let width = (random(&mut state) % 70) as u32;
        let high = n + ((random(&mut state) % u64::from(64 - n)) as u32);
        let count = random(&mut state) as u32;
        let previous = (random(&mut state) % 65) as i32 - 1;
        let expected = [
            (0, n as i32, 0, mask(n)),
            (1, n as i32, width, extract(value, n, width).unwrap()),
            (2, high as i32, n, bits(value, high, n).unwrap()),
            (3, count as i32, 0, bit_ror64(value, count)),
            (4, count as i32, 0, bit_rol64(value, count)),
            (5, 0, 0, sentinel(bit_first(value))),
            (6, n as i32, 0, sentinel(bit_next(value, n))),
            (7, 0, 0, sentinel(lsb_first(value))),
            (8, previous, 0, sentinel(lsb_next(value, previous).unwrap())),
            (9, 0, 0, u64::from(bit_count(value))),
            (10, 0, 0, sentinel(bit_floor(value))),
            (11, 0, 0, sentinel(bit_ceiling(value))),
            (12, 0, 0, sentinel(bit_log2(value))),
        ];
        for (op, n, m, rust) in expected {
            assert_eq!(
                unsafe { oracle_scalar(op, value, n, m) },
                rust,
                "op={op} value={value:#x} n={n} m={m}"
            );
        }
        for op in 0..6 {
            let mut c = value;
            let mut rust = value;
            let expected = match op {
                0 => {
                    bit_set(&mut rust, n).unwrap();
                    0
                }
                1 => {
                    bit_clear(&mut rust, n).unwrap();
                    0
                }
                2 => i32::from(bit_set_if_clear(&mut rust, n).unwrap()),
                3 => i32::from(bit_clear_if_set(&mut rust, n).unwrap()),
                4 => {
                    bit_assign(&mut rust, n, true).unwrap();
                    0
                }
                5 => {
                    bit_assign(&mut rust, n, false).unwrap();
                    0
                }
                _ => unreachable!(),
            };
            assert_eq!(unsafe { oracle_scalar_mut(op, &mut c, n) }, expected);
            assert_eq!(c, rust);
        }
        for op in 0..2 {
            let mut c = value;
            let rust = AtomicU64::new(value);
            let expected = if op == 0 {
                atomic_bit_set(&rust, n, Ordering::Relaxed).unwrap()
            } else {
                atomic_bit_clear(&rust, n, Ordering::Relaxed).unwrap()
            };
            assert_eq!(unsafe { oracle_atomic(op, &mut c, n) } != 0, expected);
            assert_eq!(c, rust.load(Ordering::Relaxed));
        }
    }
}

#[test]
fn bitmap_operations_match_actual_upstream_header_including_padding() {
    let mut state = 0xd278_b1b9_9a56_3261;
    for nbits in 1..=513 {
        let len = bitmap_len(nbits);
        for _ in 0..16 {
            let mut a: Vec<_> = (0..len + 1).map(|_| random(&mut state)).collect();
            let b: Vec<_> = (0..len + 1).map(|_| random(&mut state)).collect();
            let mut c = vec![0xabc123; len + 1];
            let mut rust = c.clone();
            let n = (random(&mut state) as usize) % nbits;
            for op in [0, 1, 4, 5, 8, 9, 10, 11] {
                unsafe {
                    oracle_bitmap(
                        op,
                        c.as_mut_ptr(),
                        a.as_mut_ptr(),
                        b.as_ptr(),
                        nbits as u32,
                        n as u32,
                    );
                }
                match op {
                    0 => bitmap_zero(&mut rust, nbits).unwrap(),
                    1 => bitmap_full(&mut rust, nbits).unwrap(),
                    4 => bitmap_set(&mut rust, n).unwrap(),
                    5 => bitmap_clear(&mut rust, n).unwrap(),
                    8 => bitmap_not(&mut rust, &a, nbits).unwrap(),
                    9 => bitmap_and(&mut rust, &a, &b, nbits).unwrap(),
                    10 => bitmap_and_not(&mut rust, &a, &b, nbits).unwrap(),
                    11 => bitmap_or(&mut rust, &a, &b, nbits).unwrap(),
                    _ => unreachable!(),
                }
                assert_eq!(c, rust, "op={op} nbits={nbits}");
            }
            for (op, rust) in [
                (2, i64::from(bitmap_is_empty(&a, nbits).unwrap())),
                (3, i64::from(bitmap_is_full(&a, nbits).unwrap())),
                (6, i64::from(bitmap_test(&a, n).unwrap())),
                (7, position(bitmap_first(&a, nbits).unwrap())),
                (12, i64::from(bitmap_equal(&a, &b, nbits).unwrap())),
                (
                    13,
                    position(bitmap_and_not_mask_first(&a, &b, nbits).unwrap()),
                ),
                (14, position(bitmap_lsb_first(&a, nbits).unwrap())),
                (15, position(bitmap_next(&a, n).unwrap())),
                (16, position(bitmap_lsb_next(&a, nbits, n).unwrap())),
            ] {
                let c_result = unsafe {
                    oracle_bitmap(
                        op,
                        c.as_mut_ptr(),
                        a.as_mut_ptr(),
                        b.as_ptr(),
                        nbits as u32,
                        n as u32,
                    )
                };
                assert_eq!(c_result, rust, "op={op} nbits={nbits} n={n}");
            }
            // Noncommutative in-place alias of the right operand.
            let mut right_c = b.clone();
            let mut right_rust = b.clone();
            unsafe {
                oracle_bitmap(
                    10,
                    right_c.as_mut_ptr(),
                    a.as_mut_ptr(),
                    right_c.as_ptr(),
                    nbits as u32,
                    0,
                );
            }
            bitmap_and_not_from(&mut right_rust, &a, nbits).unwrap();
            assert_eq!(right_c, right_rust);
            // Upstream allows out == in. Rust uses explicit non-aliasing assign APIs.
            for op in [8, 9, 10, 11] {
                let mut c = a.clone();
                let mut rust = a.clone();
                unsafe {
                    oracle_bitmap(
                        op,
                        c.as_mut_ptr(),
                        c.as_mut_ptr(),
                        b.as_ptr(),
                        nbits as u32,
                        0,
                    );
                }
                match op {
                    8 => bitmap_not_assign(&mut rust, nbits).unwrap(),
                    9 => bitmap_and_assign(&mut rust, &b, nbits).unwrap(),
                    10 => bitmap_and_not_assign(&mut rust, &b, nbits).unwrap(),
                    11 => bitmap_or_assign(&mut rust, &b, nbits).unwrap(),
                    _ => unreachable!(),
                }
                assert_eq!(c, rust);
            }
        }
    }
}

#[test]
fn byte_bitstrings_match_actual_upstream_header() {
    let mut state = 0x9236_9325_679b_f421;
    for nbits in 1..=257 {
        let len = bitstr_size(nbits);
        for _ in 0..32 {
            let mut c: Vec<_> = (0..len + 1).map(|_| random(&mut state) as u8).collect();
            let mut rust = c.clone();
            let start = random(&mut state) as usize % nbits;
            let stop = start + (random(&mut state) as usize % (nbits - start));
            for op in [1, 2, 3, 4] {
                unsafe {
                    oracle_bitstring(op, c.as_mut_ptr(), nbits as i32, start as i32, stop as i32);
                }
                match op {
                    1 => bitstr_set(&mut rust, start).unwrap(),
                    2 => bitstr_clear(&mut rust, start).unwrap(),
                    3 => bitstr_nset(&mut rust, start, stop).unwrap(),
                    4 => bitstr_nclear(&mut rust, start, stop).unwrap(),
                    _ => unreachable!(),
                }
                assert_eq!(c, rust, "op={op} nbits={nbits} start={start} stop={stop}");
            }
            for (op, expected) in [
                (0, i64::from(bitstr_test(&rust, start).unwrap())),
                (5, position(bitstr_ffs(&rust, nbits).unwrap())),
                (6, position(bitstr_ffc(&rust, nbits).unwrap())),
            ] {
                assert_eq!(
                    i64::from(unsafe {
                        oracle_bitstring(
                            op,
                            c.as_mut_ptr(),
                            nbits as i32,
                            start as i32,
                            stop as i32,
                        )
                    }),
                    expected
                );
            }
            let atomic: Vec<_> = c.iter().map(|&byte| AtomicU8::new(byte)).collect();
            for op in [7, 8] {
                unsafe {
                    oracle_bitstring(op, c.as_mut_ptr(), nbits as i32, start as i32, stop as i32);
                }
                if op == 7 {
                    bitstr_set_atomic(&atomic, start).unwrap();
                } else {
                    bitstr_clear_atomic(&atomic, start).unwrap();
                }
                assert_eq!(
                    c,
                    atomic
                        .iter()
                        .map(|byte| byte.load(Ordering::Relaxed))
                        .collect::<Vec<_>>()
                );
            }
        }
    }
    let mut empty = [];
    for op in [5, 6] {
        assert_eq!(
            unsafe { oracle_bitstring(op, empty.as_mut_ptr(), 0, 0, 0) },
            -1
        );
    }
}
