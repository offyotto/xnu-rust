#![cfg(feature = "reference-tests")]
use std::sync::Mutex;
use xnu_arm64_platform::{
    aperture::{self, Entry, LinearMap},
    fault, geometry,
};
static LOCK: Mutex<()> = Mutex::new(());
#[repr(C)]
#[derive(Clone, Copy, Debug)]
struct Context {
    phys_base: u64,
    virt_base: u64,
    phys_size: u64,
    real_size: u64,
    page_size: u64,
}
#[derive(Clone, Copy)]
struct Oracle {
    name: &'static str,
    flags: unsafe extern "C" fn(u32) -> u32,
    inspect: unsafe extern "C" fn(u32, u32, *mut u64, *mut u64) -> u64,
    index: unsafe extern "C" fn(u64, u64, u64, u64) -> u32,
    descriptor: unsafe extern "C" fn(u64) -> u32,
    translate:
        unsafe extern "C" fn(u32, *const Entry, *const Context, u64, *mut u64, *mut u64) -> u32,
}
macro_rules! declare {
    ($name:ident,$flags:ident,$inspect:ident,$index:ident,$descriptor:ident,$translate:ident) => {
        unsafe extern "C" {
            fn $flags(status: u32) -> u32;
            fn $inspect(iss: u32, instruction: u32, ic: *mut u64, dc: *mut u64) -> u64;
            fn $index(va: u64, va_mask: u64, mask: u64, shift: u64) -> u32;
            fn $descriptor(entry: u64) -> u32;
            fn $translate(
                mode: u32,
                entries: *const Entry,
                context: *const Context,
                addr: u64,
                length: *mut u64,
                out: *mut u64,
            ) -> u32;
        }
        const $name: Oracle = Oracle {
            name: stringify!($name),
            flags: $flags,
            inspect: $inspect,
            index: $index,
            descriptor: $descriptor,
            translate: $translate,
        };
    };
}
declare!(
    REF0,
    ref0_flags,
    ref0_inspect,
    ref0_index,
    ref0_descriptor,
    ref0_translate
);
declare!(
    REF1,
    ref1_flags,
    ref1_inspect,
    ref1_index,
    ref1_descriptor,
    ref1_translate
);
declare!(
    FALLBACK0,
    fallback0_flags,
    fallback0_inspect,
    fallback0_index,
    fallback0_descriptor,
    fallback0_translate
);
declare!(
    FALLBACK1,
    fallback1_flags,
    fallback1_inspect,
    fallback1_index,
    fallback1_descriptor,
    fallback1_translate
);
declare!(
    CANDIDATE0,
    candidate0_flags,
    candidate0_inspect,
    candidate0_index,
    candidate0_descriptor,
    candidate0_translate
);
declare!(
    CANDIDATE1,
    candidate1_flags,
    candidate1_inspect,
    candidate1_index,
    candidate1_descriptor,
    candidate1_translate
);
const ORACLES: [[Oracle; 3]; 2] = [[REF0, FALLBACK0, CANDIDATE0], [REF1, FALLBACK1, CANDIDATE1]];
fn next(r: &mut u64) -> u64 {
    *r ^= *r << 13;
    *r ^= *r >> 7;
    *r ^= *r << 17;
    *r
}

#[test]
fn all_fault_codes_plus_unknown_values_match_both_boards() {
    let _guard = LOCK.lock().unwrap();
    let mut rng = 0x32102851ed5;
    for i in 0..100_000 {
        let status = if i < 65536 { i } else { next(&mut rng) as u32 };
        for (board, oracles) in ORACLES.iter().enumerate() {
            let expected = fault::classify(status, board != 0);
            for oracle in oracles {
                assert_eq!(
                    unsafe { (oracle.flags)(status) },
                    expected,
                    "{} {status:x}",
                    oracle.name
                );
            }
        }
    }
}

#[test]
fn abort_inspection_matches_actual_wrappers_and_counters() {
    let _guard = LOCK.lock().unwrap();
    let mut rng = 0x755b9982e01;
    for i in 0..100_000 {
        let iss = if i < 65536 { i } else { next(&mut rng) as u32 };
        for instruction in [false, true] {
            let abort = fault::inspect(iss, instruction);
            let packed = u64::from(abort.status) | (u64::from(abort.protection) << 32);
            let count = if i % 2 == 0 { u64::MAX } else { next(&mut rng) };
            for oracle in ORACLES.into_iter().flatten() {
                let (mut ic, mut dc) = (count, count);
                let result =
                    unsafe { (oracle.inspect)(iss, u32::from(instruction), &mut ic, &mut dc) };
                assert_eq!(result, packed, "{} {iss:x}", oracle.name);
                assert_eq!(ic, count.wrapping_add(u64::from(instruction)));
                assert_eq!(dc, count.wrapping_add(u64::from(!instruction)));
            }
        }
    }
}

#[test]
fn pmap_geometry_indices_and_descriptor_bits_match() {
    let _guard = LOCK.lock().unwrap();
    let mut rng = 0x153afb001;
    for i in 0..100_000 {
        let entry = if i < 65536 { i } else { next(&mut rng) };
        let address = next(&mut rng);
        let va_mask = next(&mut rng);
        let mask = next(&mut rng);
        let shift = i % 64;
        for oracle in ORACLES.into_iter().flatten() {
            assert_eq!(
                unsafe { (oracle.descriptor)(entry) },
                geometry::descriptor_flags(entry),
                "{} {entry:x}",
                oracle.name
            );
            assert_eq!(
                unsafe { (oracle.index)(address, va_mask, mask, shift) },
                geometry::index(address, va_mask, mask, shift)
            );
        }
    }
    // Real four-level 4K and three-level 16K geometries, each VA/tag boundary.
    for shifts in [[39, 30, 21, 12], [47, 36, 25, 14]] {
        let bits = if shifts[3] == 12 { 9 } else { 11 };
        for shift in shifts {
            let mask = ((1u64 << bits) - 1) << shift;
            for address in [0, 1, (1 << shift) - 1, 1 << shift, u64::MAX] {
                for oracle in ORACLES.into_iter().flatten() {
                    assert_eq!(
                        unsafe { (oracle.index)(address, 0x0000_ffff_ffff_ffff, mask, shift) },
                        geometry::index(address, 0x0000_ffff_ffff_ffff, mask, shift)
                    );
                }
            }
        }
    }
}

fn check_map(entries: &[Entry; 8], ctx: Context, address: u64, length: u64) {
    for mode in 0..3 {
        let linear = LinearMap {
            physical_base: ctx.phys_base,
            virtual_base: ctx.virt_base,
            size: if mode == 2 {
                ctx.phys_size
            } else {
                ctx.real_size
            },
        };
        let mut expected_len = length;
        let result = match mode {
            0 => aperture::physical_to_virtual(entries, linear, address),
            1 => aperture::physical_to_virtual_range(
                entries,
                linear,
                address,
                ctx.page_size,
                &mut expected_len,
            ),
            _ => aperture::virtual_to_physical(entries, linear, address),
        };
        for oracle in ORACLES.into_iter().flatten() {
            let (mut out, mut len) = (0xdead_1234_face_4567, length);
            let valid = unsafe {
                (oracle.translate)(mode, entries.as_ptr(), &ctx, address, &mut len, &mut out)
            };
            assert_eq!(
                valid,
                u32::from(result.is_ok()),
                "{} mode {mode} addr {address:x} {ctx:?} {entries:?}",
                oracle.name
            );
            assert_eq!(out, result.unwrap_or(0xdead_1234_face_4567));
            assert_eq!(
                len, expected_len,
                "{} failure/range side effect",
                oracle.name
            );
        }
    }
}

#[test]
fn bootstrap_lookup_boundaries_order_and_failure_side_effects() {
    let _guard = LOCK.lock().unwrap();
    for page_size in [4096, 16384] {
        let ctx = Context {
            phys_base: 0x1000,
            virt_base: 0xffff_0000_0000_1000,
            phys_size: 0x10000,
            real_size: 0x20000,
            page_size,
        };
        for sentinel in 0..=8 {
            let mut entries = [Entry::default(); 8];
            for (i, entry) in entries.iter_mut().enumerate() {
                *entry = Entry {
                    pa: 0x1000 + (i as u64) * 0x700,
                    va: 0x10000 + (i as u64) * 0x1000,
                    len: if i == sentinel { 0 } else { 0x1000 },
                };
            }
            for len in [0, 1, 0x1000, u64::MAX] {
                for address in [
                    0,
                    0xfff,
                    0x1000,
                    0x1700,
                    0x1fff,
                    0x2000,
                    0x10000,
                    0x20fff,
                    0x21000,
                    ctx.virt_base,
                    ctx.virt_base + ctx.phys_size - 1,
                    ctx.virt_base + ctx.phys_size,
                    u64::MAX,
                ] {
                    check_map(&entries, ctx, address, len);
                }
                for entry in entries {
                    for base in [entry.pa, entry.va] {
                        for address in [
                            base.wrapping_sub(1),
                            base,
                            base + 1,
                            base.wrapping_add(entry.len).wrapping_sub(1),
                            base.wrapping_add(entry.len),
                        ] {
                            check_map(&entries, ctx, address, len);
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn bootstrap_lookup_differential_random_and_unsigned_wrap() {
    let _guard = LOCK.lock().unwrap();
    let mut rng = 0x56aadb01fa3;
    for i in 0..20_000 {
        let mut entries = [Entry::default(); 8];
        for entry in &mut entries {
            *entry = Entry {
                pa: next(&mut rng),
                va: next(&mut rng),
                len: next(&mut rng),
            };
        }
        if i % 3 == 0 {
            entries[i % 8].len = 0;
        }
        let ctx = Context {
            phys_base: next(&mut rng),
            virt_base: next(&mut rng),
            phys_size: next(&mut rng),
            real_size: next(&mut rng),
            page_size: if i % 2 == 0 { 4096 } else { 16384 },
        };
        let selected = entries[i % 8];
        let address = match i % 8 {
            0 => selected.pa,
            1 => selected.va,
            2 => selected.pa.wrapping_add(selected.len).wrapping_sub(1),
            3 => selected.va.wrapping_add(selected.len),
            4 => ctx.phys_base.wrapping_add(ctx.real_size / 2),
            5 => ctx.virt_base.wrapping_add(ctx.phys_size / 2),
            _ => next(&mut rng),
        };
        check_map(&entries, ctx, address, next(&mut rng));
    }
}
