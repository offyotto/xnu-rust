#![cfg(feature = "c-integration")]
use std::ffi::{CStr, c_char, c_void};
use xnu_inet::*;

#[repr(C)]
#[derive(Clone, Copy)]
struct InAddr {
    s_addr: u32,
}

unsafe extern "C" {
    fn net_reference_inet_aton(input: *const c_char, address: *mut InAddr) -> i32;
    fn net_reference_inet_pton(family: i32, input: *const c_char, output: *mut c_void) -> i32;
    fn net_reference_inet_ntop(
        family: i32,
        input: *const c_void,
        output: *mut c_char,
        size: u32,
    ) -> *const c_char;
    fn net_reference_inet_ntoa(address: InAddr) -> *mut c_char;
    fn net_reference_inet_ntoa_r(address: InAddr, output: *mut c_char, size: usize) -> *mut c_char;
}

fn c_input(input: &[u8]) -> Vec<u8> {
    let mut result = input.to_vec();
    result.push(0);
    result
}

fn compare_parser(input: &[u8], family: i32) {
    let text = c_input(input);
    let mut expected = [0xaa; 20];
    let mut actual = expected;
    // SAFETY: text is NUL-terminated; destination has space for either family.
    let status = unsafe {
        net_reference_inet_pton(family, text.as_ptr().cast(), expected.as_mut_ptr().cast())
    };
    // Link/verify the Rust export, then enter through the actual C source.
    assert_eq!(
        unsafe { xnu_bsd_abi::xnu_rust_inet_pton(99, std::ptr::null(), std::ptr::null_mut()) },
        -1
    );
    let status_actual = unsafe {
        net_integrated_inet_pton(family, text.as_ptr().cast(), actual.as_mut_ptr().cast())
    };
    assert_eq!(status_actual, status, "family={family} input={input:?}");
    assert_eq!(actual, expected, "family={family} input={input:?}");
}

fn compare_aton(input: &[u8]) {
    let text = c_input(input);
    let mut expected = InAddr { s_addr: 0xaaaaaaaa };
    // SAFETY: text has a terminator, the output is aligned, writable and alive.
    let status = unsafe { net_reference_inet_aton(text.as_ptr().cast(), &mut expected) };
    let mut actual = InAddr { s_addr: 0xaaaaaaaa };
    let actual_status = unsafe { net_integrated_inet_aton(text.as_ptr().cast(), &mut actual) };
    assert_eq!(actual_status, status, "input={input:?}");
    assert_eq!(actual.s_addr, expected.s_addr, "input={input:?}");
}

fn compare_formatter(input: &[u8], family: i32, size: usize) {
    let mut expected = [0xaa; 64];
    let mut actual = expected;
    // SAFETY: input holds a complete binary address, outputs hold size bytes.
    let result = unsafe {
        net_reference_inet_ntop(
            family,
            input.as_ptr().cast(),
            expected.as_mut_ptr().cast(),
            size as u32,
        )
    };
    let actual_result = unsafe {
        net_integrated_inet_ntop(
            family,
            input.as_ptr().cast(),
            actual.as_mut_ptr().cast(),
            size as u32,
        )
    };
    assert_eq!(
        !actual_result.is_null(),
        !result.is_null(),
        "family={family}, size={size}, input={input:?}"
    );
    assert_eq!(
        actual, expected,
        "family={family}, size={size}, input={input:?}"
    );
    if !actual_result.is_null() {
        assert_eq!(actual_result, actual.as_ptr().cast());
    }
}

#[test]
fn explicit_parser_corpus_matches_pinned_sources() {
    let ipv4: &[&[u8]] = &[
        b"",
        b"127.0.0.1",
        b"127.1",
        b"127.0.1",
        b"127",
        b"0xffffffff",
        b"0b1111111.0.0.1",
        b"0177.0.0.1",
        b"0x",
        b"0b",
        b"+",
        b"-",
        b"-1",
        b"-2",
        b"-4294967296",
        b"4294967296",
        b"4294967297.1",
        b"18446744073709551615",
        b"18446744073709551616",
        b"127.0.0.1 trailing",
        b"127.0.0.1\r",
        b"127.0.0.1\t\xff",
        b"\x0c127.1",
        b"\n127.1",
        b"127.00.0.1",
        b"1.2.3.4.5",
        b"1.2.3.",
        b"1.2.3.4.",
        b"1.2.3.4\0ignored",
        b"256.0.0.1",
    ];
    for input in ipv4 {
        compare_parser(input, AF_INET);
        compare_aton(input);
    }
    let ipv6: &[&[u8]] = &[
        b"",
        b":",
        b"::",
        b":::",
        b"::1",
        b"1::",
        b"1:2:3:4:5:6:7:8",
        b"1:2:3:4:5:6:7::8",
        b"1:2:3:4:5:6:7:8::",
        b"12345::",
        b"::ffff:192.0.2.1",
        b"::192.0.2.1",
        b"0:0:0:0:0:ffff:192.0.2.1",
        b"1::2::3",
        b"1:2:3:4:5:6:7:",
        b"fe80::1%en0",
        b"[::1]",
        b"2001:DB8::ABCD",
        b"::1\0ignored",
        b"::192.000.2.1",
    ];
    for input in ipv6 {
        compare_parser(input, AF_INET6);
    }
    compare_parser(b"::1", 10);
}

#[test]
fn all_ipv4_octet_values_and_buffer_sizes() {
    for value in 0..=255u8 {
        let address = [value, 255 - value, value / 2, 255];
        let text = format!(
            "{}.{}.{}.{}",
            address[0], address[1], address[2], address[3]
        );
        compare_parser(text.as_bytes(), AF_INET);
        compare_aton(text.as_bytes());
        for size in 0..=20 {
            compare_formatter(&address, AF_INET, size);
        }
        let addr = InAddr {
            s_addr: u32::from_ne_bytes(address),
        };
        // SAFETY: by-value input; copy static C text immediately. No other test
        // calls the non-reentrant net_reference_inet_ntoa function.
        let reference = unsafe { CStr::from_ptr(net_reference_inet_ntoa(addr)).to_bytes() };
        let actual = unsafe { CStr::from_ptr(net_integrated_inet_ntoa(addr)).to_bytes() };
        assert_eq!(actual, reference);
        for size in 0..=20 {
            let mut expected = [0xaa; 32];
            let mut actual = expected;
            // SAFETY: output is writable for size bytes, including zero-size.
            unsafe {
                net_reference_inet_ntoa_r(addr, expected.as_mut_ptr().cast(), size);
            }
            let result =
                unsafe { net_integrated_inet_ntoa_r(addr, actual.as_mut_ptr().cast(), size) };
            assert_eq!(actual, expected);
            assert_eq!(result, actual.as_mut_ptr().cast());
        }
    }
}

#[test]
fn exhaustive_ipv6_zero_run_masks_and_all_capacities() {
    for mask in 0..256u16 {
        let mut address = [0u8; 16];
        for index in 0..8 {
            let word = if mask & (1 << index) == 0 {
                0
            } else {
                0x1001u16 + index as u16
            };
            address[index * 2..index * 2 + 2].copy_from_slice(&word.to_be_bytes());
        }
        for size in 0..=48 {
            compare_formatter(&address, AF_INET6, size);
        }
    }
    for address in [
        [0u8; 16],
        [255; 16],
        [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 255, 255, 192, 0, 2, 1],
        [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 192, 0, 2, 1],
        [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2],
    ] {
        for size in 0..=48 {
            compare_formatter(&address, AF_INET6, size);
        }
    }
}

struct Random(u32);
impl Random {
    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0
    }
}

#[test]
fn seeded_ipv4_and_ipv6_format_parse_interoperability() {
    let mut random = Random(0xa897e354);
    for iteration in 0..100_000 {
        let mut address = [0; 16];
        for byte in &mut address {
            *byte = random.next() as u8;
        }
        // Deliberately include zero-heavy addresses, not only random ones.
        if iteration % 2 == 0 {
            let start = random.next() as usize % 8;
            let end = start + random.next() as usize % (9 - start);
            address[start * 2..end * 2].fill(0);
        }
        let size = random.next() as usize % 49;
        compare_formatter(&address, AF_INET6, size);
        compare_formatter(&address[..4], AF_INET, size);
        let mut text = [0; 46];
        let length = inet_ntop(AF_INET6, &address, &mut text).unwrap();
        compare_parser(&text[..length], AF_INET6);
        let length = inet_ntop(AF_INET, &address[..4], &mut text).unwrap();
        compare_parser(&text[..length], AF_INET);
        compare_aton(&text[..length]);
    }
}

#[test]
fn seeded_address_grammar_and_base_zero_numbers() {
    let mut random = Random(0x1aeb8d43);
    const ALPHABET: &[u8] = b"0123456789abcdefABCDEFxXbB.:+- \t\n\r%[]";
    for _ in 0..100_000 {
        let length = random.next() as usize % 48;
        let mut text = [0; 48];
        for byte in &mut text[..length] {
            *byte = ALPHABET[random.next() as usize % ALPHABET.len()];
        }
        compare_aton(&text[..length]);
        compare_parser(&text[..length], AF_INET);
        compare_parser(&text[..length], AF_INET6);
    }
    for _ in 0..10_000 {
        let value = (u64::from(random.next()) << 32) | u64::from(random.next());
        for text in [
            format!("{value}"),
            format!("0x{value:x}"),
            format!("0b{value:b}"),
            format!("0{value:o}"),
            format!("-{value}"),
            format!("+{value}"),
            format!("{value}.1.2.3"),
        ] {
            compare_aton(text.as_bytes());
        }
    }
}

unsafe extern "C" {
    fn net_integrated_inet_aton(input: *const c_char, address: *mut InAddr) -> i32;
    fn net_integrated_inet_pton(family: i32, input: *const c_char, output: *mut c_void) -> i32;
    fn net_integrated_inet_ntop(
        family: i32,
        input: *const c_void,
        output: *mut c_char,
        size: u32,
    ) -> *const c_char;
    fn net_integrated_inet_ntoa(address: InAddr) -> *mut c_char;
    fn net_integrated_inet_ntoa_r(address: InAddr, output: *mut c_char, size: usize)
    -> *mut c_char;
}
