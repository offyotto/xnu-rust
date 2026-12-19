#![cfg(feature = "reference-tests")]
use xnu_lz4::*;
unsafe extern "C" {
    fn ref_encode(
        dst: *mut u8,
        dn: usize,
        src: *const u8,
        sn: usize,
        table: *mut HashEntry,
    ) -> usize;
    fn ref_decode(
        dst: *mut u8,
        dn: usize,
        src: *const u8,
        sn: usize,
        work: *mut core::ffi::c_void,
    ) -> usize;
    fn ref_decode_c(dst: *mut u8, dn: usize, src: *const u8, sn: usize) -> usize;
    fn ref_encode_block(
        dp: *mut *mut u8,
        dn: usize,
        sp: *mut *const u8,
        begin: *const u8,
        sn: usize,
        table: *mut HashEntry,
        skip: i32,
    );
    fn ref_decode_block(
        dp: *mut *mut u8,
        begin: *mut u8,
        end: *mut u8,
        sp: *mut *const u8,
        end_src: *const u8,
    ) -> i32;
}
fn random(state: &mut u32) -> u8 {
    *state ^= *state << 13;
    *state ^= *state >> 17;
    *state ^= *state << 5;
    *state as u8
}
fn data(case: usize, length: usize) -> Vec<u8> {
    let mut out = vec![0; length];
    let mut state = case as u32 + 1;
    for i in 0..length {
        let r = random(&mut state);
        out[i] = match case % 9 {
            0 => r,
            1 => 0,
            2 => (i % 7) as u8,
            3 => (i / 17) as u8,
            4 => {
                if i % 113 == 0 {
                    r
                } else {
                    0
                }
            }
            5 => r & 3,
            6 => {
                if i > 300 && i % 411 < 310 {
                    out[i - 299]
                } else {
                    r
                }
            }
            7 => {
                if i < 1024 {
                    r
                } else {
                    out[i % 1024]
                }
            }
            _ => (i % (case % 43 + 1)) as u8,
        };
    }
    out
}
fn compare(input: &[u8], budget: usize) -> Option<Vec<u8>> {
    // Storage padding covers upstream speculative loads/stores. Logical lengths
    // remain exact. Only valid source data is passed to native reference code.
    let mut source = input.to_vec();
    source.extend([0; 128]);
    let mut c_out = vec![0xa5; budget + 256];
    let mut c_table = [HashEntry { offset: 0, word: 0 }; HASH_ENTRIES];
    let mut r_out = vec![0xa5; budget];
    let mut scratch = HashTable::new();
    let c_size = unsafe {
        ref_encode(
            c_out.as_mut_ptr(),
            budget,
            source.as_ptr(),
            input.len(),
            c_table.as_mut_ptr(),
        )
    };
    let r_size = encode(input, &mut r_out, &mut scratch).unwrap_or(0);
    assert_eq!(r_size, c_size, "input={} budget={}", input.len(), budget);
    if input.is_empty() {
        return Some(Vec::new());
    }
    assert_eq!(
        scratch.entries(),
        &c_table,
        "scratch differs, input={} budget={}",
        input.len(),
        budget
    );
    if c_size == 0 {
        return None;
    }
    assert_eq!(
        &r_out[..r_size],
        &c_out[..c_size],
        "bytes differ, input={} budget={}",
        input.len(),
        budget
    );
    let mut c_plain = vec![0xcc; input.len() + 256];
    let n = unsafe {
        ref_decode(
            c_plain.as_mut_ptr(),
            input.len(),
            r_out.as_ptr(),
            r_size,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(n, input.len());
    assert_eq!(&c_plain[..n], input);
    let mut rust_plain = vec![0xcc; input.len() + 7];
    let p = decode(&c_out[..c_size], &mut rust_plain).unwrap();
    assert_eq!(p.produced, input.len());
    assert_eq!(&rust_plain[..p.produced], input);
    r_out.truncate(r_size);
    Some(r_out)
}

#[test]
fn pinned_encoder_bytes_scratch_and_cross_decode() {
    for case in 0..3600 {
        let length = match case % 12 {
            0..=3 => case % 512,
            4 => 4096,
            5 => 16384,
            6 => 65536,
            7 => 65537,
            8 => 70000,
            _ => (case * 43) % 8192,
        };
        let input = data(case, length);
        compare(&input, encode_bound(length).unwrap()).unwrap();
    }
}

#[test]
fn pinned_encoder_budget_boundaries() {
    for case in 0..400 {
        let input = data(case, 256 + case * 7);
        let bound = encode_bound(input.len()).unwrap();
        let encoded = compare(&input, bound).unwrap();
        let mut budgets = vec![128, 129, 130, 144, 255, 256, bound];
        for center in [encoded.len(), encoded.len() + 128, input.len(), bound] {
            for delta in -2isize..=2 {
                let n = center as isize + delta;
                if n >= 128 {
                    budgets.push(n as usize);
                }
            }
        }
        budgets.sort_unstable();
        budgets.dedup();
        for budget in budgets {
            compare(&input, budget);
        }
    }
}

#[test]
fn block_progress_and_hash_history() {
    for case in 0..240 {
        let input = data(case, 16384);
        let mut source = input.clone();
        source.extend([0; 128]);
        let mut scratch = HashTable::new();
        let mut encoder = Encoder::new(&input, &mut scratch);
        let mut c_table = [HashEntry {
            offset: 0x8000_0000,
            word: 0,
        }; HASH_ENTRIES];
        let mut c_src = source.as_ptr();
        let mut rust_joined = Vec::new();
        for (limit, skip, budget) in [
            (1024, 1, 1800),
            (2048, 1, 640),
            (4096, 1, 5000),
            (0, 0, 20000),
        ] {
            let used = encoder.position();
            let size = if limit == 0 {
                input.len() - used
            } else {
                limit
            };
            let mut c_output = vec![0xa5; budget + 256];
            let mut c_dst = c_output.as_mut_ptr();
            let before_src = c_src;
            unsafe {
                ref_encode_block(
                    &mut c_dst,
                    budget,
                    &mut c_src,
                    source.as_ptr(),
                    size,
                    c_table.as_mut_ptr(),
                    skip,
                );
            }
            let c_produced = unsafe { c_dst.offset_from(c_output.as_ptr()) } as usize;
            let c_consumed = unsafe { c_src.offset_from(before_src) } as usize;
            let mut r_output = vec![0xa5; budget];
            let p = encoder.process(&mut r_output, size, skip != 0).unwrap();
            assert_eq!(
                (p.consumed, p.produced),
                (c_consumed, c_produced),
                "case={case} limit={limit} budget={budget}"
            );
            assert_eq!(&r_output[..p.produced], &c_output[..c_produced]);
            rust_joined.extend_from_slice(&r_output[..p.produced]);
        }
        assert_eq!(encoder.position(), input.len());
        let mut output = vec![0; input.len()];
        assert_eq!(
            decode(&rust_joined, &mut output).unwrap().produced,
            input.len()
        );
        assert_eq!(output, input);
        assert_eq!(scratch.entries(), &c_table);
    }
}

#[test]
fn c_decoder_prefix_and_progress_on_valid_streams() {
    for case in 0..500 {
        let input = data(case, 128 + case * 5);
        let wire = compare(&input, encode_bound(input.len()).unwrap()).unwrap();
        let capacities: Vec<usize> = if case < 10 {
            (0..=input.len() + 1).collect()
        } else {
            vec![
                0,
                1,
                2,
                14,
                15,
                16,
                127,
                128,
                129,
                input.len() - 1,
                input.len(),
                input.len() + 1,
            ]
        };
        for capacity in capacities {
            let mut c_out = vec![0xcc; capacity + 128];
            let mut r_out = vec![0xcc; capacity];
            let mut cp = c_out.as_mut_ptr();
            let mut cs = wire.as_ptr();
            let status = unsafe {
                ref_decode_block(
                    &mut cp,
                    c_out.as_mut_ptr(),
                    c_out.as_mut_ptr().add(capacity),
                    &mut cs,
                    wire.as_ptr().add(wire.len()),
                )
            };
            assert_eq!(status, 0);
            let produced = unsafe { cp.offset_from(c_out.as_ptr()) } as usize;
            let consumed = unsafe { cs.offset_from(wire.as_ptr()) } as usize;
            let p = decode(&wire, &mut r_out).unwrap();
            assert_eq!(
                (p.consumed, p.produced),
                (consumed, produced),
                "case={case} cap={capacity}"
            );
            assert_eq!(r_out, c_out[..capacity]);
            let simple =
                unsafe { ref_decode_c(c_out.as_mut_ptr(), capacity, wire.as_ptr(), wire.len()) };
            assert_eq!(simple, produced);
            let hybrid = unsafe {
                ref_decode(
                    c_out.as_mut_ptr(),
                    capacity,
                    wire.as_ptr(),
                    wire.len(),
                    core::ptr::null_mut(),
                )
            };
            assert_eq!(hybrid, produced);
            assert_eq!(&c_out[..produced], &r_out[..produced]);
        }
    }
}

#[cfg(feature = "ffi")]
#[test]
fn separately_compiled_c_consumer() {
    // Referencing Rust symbols makes the rlib objects available to the C caller.
    let _exports = (
        xnu_lz4::ffi::lz4raw_encode_buffer as *const (),
        xnu_lz4::ffi::lz4raw_decode_buffer as *const (),
        xnu_lz4::ffi::lz4_encode_2gb as *const (),
        xnu_lz4::ffi::lz4_decode as *const (),
    );
    unsafe extern "C" {
        fn xnu_lz4_c_abi_test() -> i32;
    }
    assert_eq!(unsafe { xnu_lz4_c_abi_test() }, 0);
}

#[test]
fn optional_early_abort_matches_pinned_c_build() {
    unsafe extern "C" {
        fn ref_abort_encode(
            dst: *mut u8,
            dn: usize,
            src: *const u8,
            sn: usize,
            table: *mut HashEntry,
        ) -> usize;
        fn ref_abort_count() -> i32;
    }
    let before = unsafe { ref_abort_count() };
    let mut aborts = 0;
    for case in 0..1000 {
        let input = data(case, 512 + case * 4);
        let mut c_source = input.clone();
        c_source.extend([0; 128]);
        let budget = encode_bound(input.len()).unwrap();
        let mut c_output = vec![0xa5; budget + 128];
        let mut c_table = [HashEntry { offset: 0, word: 0 }; HASH_ENTRIES];
        let c_size = unsafe {
            ref_abort_encode(
                c_output.as_mut_ptr(),
                budget,
                c_source.as_ptr(),
                input.len(),
                c_table.as_mut_ptr(),
            )
        };
        let mut r_output = vec![0xa5; budget];
        let mut table = HashTable::new();
        let r_size = match encode_with_options(
            &input,
            &mut r_output,
            &mut table,
            EncodeOptions { early_abort: true },
        ) {
            Ok(n) => n,
            Err(EncodeError::EarlyAbort) => {
                aborts += 1;
                0
            }
            Err(e) => panic!("unexpected {e:?}"),
        };
        assert_eq!(r_size, c_size, "case={case}");
        assert_eq!(table.entries(), &c_table, "case={case}");
        assert_eq!(&r_output[..r_size], &c_output[..c_size]);
    }
    assert_eq!(aborts, unsafe { ref_abort_count() } - before);
    assert!(aborts > 0);
}
