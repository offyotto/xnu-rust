#![cfg(feature = "reference-tests")]
use std::{ffi::c_void, sync::Mutex};
use xnu_bootargs::ffi;
static LOCK: Mutex<()> = Mutex::new(());
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Scenario {
    lookup: i32,
    property: i32,
    io: i32,
    size: u32,
    io_size: u32,
    count: u32,
    events: [u32; 3],
}
#[derive(Clone, Copy)]
struct Oracle {
    name: &'static str,
    parse: unsafe extern "C" fn(*const u8, *const u8, *mut c_void, i32, u32) -> u32,
    equals: unsafe extern "C" fn(*const u8, *const u8, u64) -> u32,
    range: unsafe extern "C" fn(*const u8, *mut i64, *mut i64) -> u32,
    defaults: unsafe extern "C" fn(*mut Scenario, *mut c_void, u32) -> u32,
}
macro_rules! oracle {
    ($name:ident, $parse:ident, $eq:ident, $range:ident, $defaults:ident) => {
        unsafe extern "C" {
            fn $parse(a: *const u8, n: *const u8, o: *mut c_void, l: i32, f: u32) -> u32;
            fn $eq(a: *const u8, n: *const u8, v: u64) -> u32;
            fn $range(s: *const u8, lo: *mut i64, hi: *mut i64) -> u32;
            fn $defaults(s: *mut Scenario, o: *mut c_void, m: u32) -> u32;
        }
        const $name: Oracle = Oracle {
            name: stringify!($name),
            parse: $parse,
            equals: $eq,
            range: $range,
            defaults: $defaults,
        };
    };
}
oracle!(
    REF_X86,
    ref_x86_parse,
    ref_x86_equals,
    ref_x86_range,
    ref_x86_defaults
);
oracle!(
    REF_ARM,
    ref_arm_parse,
    ref_arm_equals,
    ref_arm_range,
    ref_arm_defaults
);
oracle!(
    FALLBACK_X86,
    fallback_x86_parse,
    fallback_x86_equals,
    fallback_x86_range,
    fallback_x86_defaults
);
oracle!(
    FALLBACK_ARM,
    fallback_arm_parse,
    fallback_arm_equals,
    fallback_arm_range,
    fallback_arm_defaults
);
oracle!(
    CANDIDATE_X86,
    candidate_x86_parse,
    candidate_x86_equals,
    candidate_x86_range,
    candidate_x86_defaults
);
oracle!(
    CANDIDATE_ARM,
    candidate_arm_parse,
    candidate_arm_equals,
    candidate_arm_range,
    candidate_arm_defaults
);
const ORACLES: [[Oracle; 3]; 2] = [
    [REF_X86, FALLBACK_X86, CANDIDATE_X86],
    [REF_ARM, FALLBACK_ARM, CANDIDATE_ARM],
];
#[repr(align(8))]
#[derive(Clone, Debug, PartialEq, Eq)]
struct Buffer([u8; 256]);
fn z(s: &[u8]) -> Vec<u8> {
    // Backing boot buffers contain room beyond their NUL, as do these fixtures.
    // Undefined C overreads are not an oracle: no fixtures depend on suffix data
    // located after a NUL. Padding is all zero and included in the allocation.
    let mut v = s.to_vec();
    v.extend_from_slice(&[0; 8]);
    v
}
fn rng(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}
fn compare(args: &[u8], name: &[u8], len: i32, force: u32) {
    let args = z(args);
    let name = z(name);
    for (arch, oracles) in ORACLES.iter().enumerate() {
        let mut reference = Buffer([0xa5; 256]);
        let found = unsafe {
            (oracles[0].parse)(
                args.as_ptr(),
                name.as_ptr(),
                reference.0.as_mut_ptr().add(8).cast(),
                len,
                force,
            )
        };
        for oracle in &oracles[1..] {
            let mut actual = Buffer([0xa5; 256]);
            let got = unsafe {
                (oracle.parse)(
                    args.as_ptr(),
                    name.as_ptr(),
                    actual.0.as_mut_ptr().add(8).cast(),
                    len,
                    force,
                )
            };
            assert_eq!(
                (got, &actual),
                (found, &reference),
                "{} args={args:?} name={name:?} len={len} force={force}",
                oracle.name
            );
        }
        let mut direct = Buffer([0xa5; 256]);
        let got = unsafe {
            ffi::xnu_bootargs_parse(
                args.as_ptr(),
                name.as_ptr(),
                direct.0.as_mut_ptr().add(8).cast(),
                len,
                force,
                u32::from(arch == 0),
            )
        };
        assert_eq!((got, direct), (found, reference));
    }
}
#[test]
fn native_bootarg_tests_and_legacy_widths() {
    let _lock = LOCK.lock().unwrap();
    let cases: &[(&[u8], &[u8])] = &[
        (b"-x -a b=3 y=42", b"-a"),
        (b"-x -a b=3 y=42", b"b"),
        (b"-x -a b=2 ba=3 y=42", b"b"),
        (b"-x -a ba=3 b=2 y=42", b"b"),
        (b"-x -a b=2 ba=3 y=42", b"ba"),
        (b"-x -a ba=3 b=2 y=42", b"ba"),
        (b"-x -ab -aa y=42", b"-a"),
        (b"-x b=96 y=42", b"bx"),
        (b"-x ab=96 y=42", b"a"),
        (
            b"hello=world -foobar abc debug=0xBAADF00D",
            b"notarealthing",
        ),
        (b"hello=world -foobar abc debug=0xBAADF00D", b"hello"),
        (b"hello=world -foobar abc debug=0xBAADF00D", b"debug"),
        (b"hello=world -foobar abc debug=0xBAADF00D", b"-foobar"),
        (b"hello=world -foobar abc debug=0xBAADF00D", b"abc"),
        (b"_name=0123456789abcdefghijklmnop _name=second", b"_name"),
        (b"_name barevalue", b"_name"),
        (b"_name = value", b"_name"),
        (b"a=1 a=two a=3", b"a"),
        (b"a=two a=3 a=last", b"a"),
        (b"a = ignored a=final", b"a"),
        (b"-a -a=other", b"-a"),
        (b"a\nb=7 a=8", b"a"),
        (b"=7 =8", b""),
        (b"a", b"a"),
        (b"", b"a"),
        (b"\t \t", b"a"),
        (b"a=", b"a"),
        (b"a=0x a=-0b a=08 a=0K", b"a"),
    ];
    for (args, name) in cases {
        for len in [-7, -2, -1, 0, 1, 2, 3, 4, 5, 7, 8, 9, 16, 17, 18, 32, 128] {
            for force in 0..=1 {
                compare(args, name, len, force);
            }
        }
    }
    for oracles in ORACLES {
        for oracle in oracles {
            assert_eq!(
                unsafe {
                    (oracle.parse)(
                        c"-a".as_ptr().cast(),
                        c"-a".as_ptr().cast(),
                        std::ptr::null_mut(),
                        0,
                        0,
                    )
                },
                1
            );
            assert_eq!(
                unsafe {
                    (oracle.equals)(
                        c"a=18446744073709551615".as_ptr().cast(),
                        c"a".as_ptr().cast(),
                        u64::MAX,
                    )
                },
                1
            );
            assert_eq!(
                unsafe { (oracle.equals)(c"a=42".as_ptr().cast(), c"a".as_ptr().cast(), 41) },
                0
            );
            assert_eq!(
                unsafe { (oracle.equals)(c"a=42".as_ptr().cast(), c"missing".as_ptr().cast(), 42) },
                0
            );
        }
    }
}
#[test]
fn seeded_boot_inputs_compare_actual_entries() {
    let _lock = LOCK.lock().unwrap();
    let mut state = 0xd11837a245fe;
    let names = ["a", "b", "_a", "-a", "ab", ""];
    let values = [
        "0",
        "1",
        "-1",
        "42",
        "1234",
        "0xBAADF00D",
        "0X12",
        "0b101",
        "0b102",
        "0077",
        "08",
        "0k",
        "1K",
        "2m",
        "-3G",
        "1KB",
        "18446744073709551615",
        "18446744073709551616",
        "0xfffffffffffffffff",
        "0x",
        "0b",
        "",
        "hello",
        "world",
        "a\rb",
        "a\nb",
        "1_4",
        "-",
        "--1",
        "0.5",
    ];
    let widths = [-3, -1, 0, 1, 2, 3, 4, 5, 7, 8, 16, 17, 32, 128];
    for _ in 0..80_000 {
        let mut args = String::new();
        let count = 1 + rng(&mut state) % 8;
        for _ in 0..count {
            args.push_str(if rng(&mut state) & 1 == 0 { " " } else { "\t" });
            let name = names[rng(&mut state) as usize % names.len()];
            args.push_str(name);
            match rng(&mut state) % 4 {
                0 => args.push_str(" = "),
                1 | 2 => args.push('='),
                _ => {
                    args.push(' ');
                    continue;
                }
            }
            args.push_str(values[rng(&mut state) as usize % values.len()]);
        }
        let name = names[rng(&mut state) as usize % names.len()];
        let width = widths[rng(&mut state) as usize % widths.len()];
        compare(
            args.as_bytes(),
            name.as_bytes(),
            width,
            (rng(&mut state) & 1) as u32,
        );
    }
}
#[test]
fn numeric_radices_suffixes_and_wrapping() {
    let _lock = LOCK.lock().unwrap();
    let mut state = 0xd515699937;
    for _ in 0..20_000 {
        let val = rng(&mut state);
        let numeric = match val % 5 {
            0 => format!("{val}"),
            1 => format!("-{val}"),
            2 => format!("0x{val:x}"),
            3 => format!("0b{val:b}"),
            _ => format!("0{val:o}"),
        };
        for suffix in ["", "K", "m", "G", "kB"] {
            compare(format!("a={numeric}{suffix}").as_bytes(), b"a", 8, 0);
        }
    }
}
fn compare_range(input: &[u8]) {
    let input = z(input);
    let mut expected = (0x123456789i64, -932183671i64);
    let found = unsafe { (REF_X86.range)(input.as_ptr(), &mut expected.0, &mut expected.1) };
    for oracle in ORACLES.into_iter().flatten() {
        let mut actual = (0x123456789i64, -932183671i64);
        let got = unsafe { (oracle.range)(input.as_ptr(), &mut actual.0, &mut actual.1) };
        assert_eq!(
            (got, actual),
            (found, expected),
            "{} {input:?}",
            oracle.name
        );
        let mut shared = 0x11223344i64;
        let p = &mut shared as *mut i64;
        let got = unsafe { (oracle.range)(input.as_ptr(), p, p) };
        let mut expected_shared = 0x11223344i64;
        let q = &mut expected_shared as *mut i64;
        let exp = unsafe { (REF_X86.range)(input.as_ptr(), q, q) };
        assert_eq!((got, shared), (exp, expected_shared));
    }
}
#[test]
fn ranges_preserve_partial_writes_nulls_and_aliases() {
    let _lock = LOCK.lock().unwrap();
    for input in [
        "1_3,10,15_20",
        "1",
        "1,2_3",
        "1_bad",
        "bad_1",
        "-3_-9",
        "0x10_0b100",
        "=3_=7",
        "1K_2m",
        "1_",
        "_1",
        "",
        "18446744073709551616_4",
        "9_2",
        "4\t_8",
        "4 suffix_8",
    ] {
        compare_range(input.as_bytes());
    }
    let mut state = 0x555da9128;
    let pieces = [
        "1",
        "-7",
        "0x10",
        "0b10",
        "077",
        "08",
        "1K",
        "0",
        "",
        "=2",
        "word",
        "0x",
        "1KB",
        "18446744073709551615",
    ];
    for _ in 0..20_000 {
        let a = pieces[rng(&mut state) as usize % pieces.len()];
        let b = pieces[rng(&mut state) as usize % pieces.len()];
        let separator = ["_", ",", "\t", " "][rng(&mut state) as usize % 4];
        compare_range(format!("{a}{separator}{b},8_9").as_bytes());
    }
    for oracle in ORACLES.into_iter().flatten() {
        let mut value = 7i64;
        for nulls in 1..8 {
            let s = if nulls & 1 != 0 {
                std::ptr::null()
            } else {
                c"1_2".as_ptr().cast()
            };
            let p = &mut value as *mut i64;
            let lo = if nulls & 2 != 0 {
                std::ptr::null_mut()
            } else {
                p
            };
            let hi = if nulls & 4 != 0 {
                std::ptr::null_mut()
            } else {
                p
            };
            assert_eq!(unsafe { (oracle.range)(s, lo, hi) }, 0);
            assert_eq!(value, 7);
        }
    }
}
#[test]
fn defaults_retain_native_lookup_order_failure_and_output_behavior() {
    let _lock = LOCK.lock().unwrap();
    for lookup in [-1, 0, 1, 2] {
        for property in [-1, 0, 1, 2] {
            for io in [-123, 0, 1, 99] {
                for size in [0, 1, 3, 4, 8, 16, 31, 32, 64, 127, u32::MAX] {
                    for max in [0, 1, 3, 4, 8, 31, 64, 128] {
                        let input = Scenario {
                            lookup,
                            property,
                            io,
                            size,
                            io_size: 7,
                            count: 0,
                            events: [0; 3],
                        };
                        let mut ref_s = input;
                        let mut ref_out = Buffer([0xa5; 256]);
                        let found = unsafe {
                            (REF_X86.defaults)(
                                &mut ref_s,
                                ref_out.0.as_mut_ptr().add(8).cast(),
                                max,
                            )
                        };
                        for oracle in ORACLES.into_iter().flatten() {
                            let mut s = input;
                            let mut out = Buffer([0xa5; 256]);
                            let got = unsafe {
                                (oracle.defaults)(&mut s, out.0.as_mut_ptr().add(8).cast(), max)
                            };
                            assert_eq!(
                                (got, &s, &out),
                                (found, &ref_s, &ref_out),
                                "{} {input:?} max={max}",
                                oracle.name
                            );
                        }
                    }
                }
            }
        }
    }
}
