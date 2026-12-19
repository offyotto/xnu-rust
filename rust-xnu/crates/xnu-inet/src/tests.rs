use super::*;

#[test]
fn strict_ipv4_grammar_and_nul_termination() {
    assert_eq!(inet_pton4(b"127.0.0.1"), Ok([127, 0, 0, 1]));
    assert_eq!(inet_pton4(b"255.255.255.255\0ignored"), Ok([255; 4]));
    for bad in [
        &b""[..],
        b"127.1",
        b"127.0.0.1.",
        b"127.00.0.1",
        b"0xff.0.0.1",
        b"256.0.0.1",
        b" 127.0.0.1",
        b"127.0.0.1 ",
        b"+127.0.0.1",
        b"1.2.3.4.5",
    ] {
        assert_eq!(inet_pton4(bad), Err(Error::InvalidAddress));
    }
}

#[test]
fn legacy_ipv4_bases_shorthand_and_narrow_whitespace() {
    for input in [
        &b"127.1"[..],
        b"127.0.1",
        b"2130706433",
        b"0177.0.0.1",
        b"0x7f.0.0.1",
        b"0b1111111.0.0.1",
        b"\t+127.0.0.1 trailing",
    ] {
        assert_eq!(inet_aton(input), Ok([127, 0, 0, 1]), "{input:?}");
    }
    for bad in [
        &b""[..],
        b"08.0.0.1",
        b"127.0.0.1\r",
        b"\x0c127.1",
        b"0x",
        b"-1",
        b"256.1",
        b"1.16777216",
        b"1.2.65536",
        b"1.2.3.256",
        b"1.2.3.4.5",
    ] {
        assert_eq!(inet_aton(bad), Err(Error::InvalidAddress), "{bad:?}");
    }
}

#[test]
fn legacy_lp64_truncation_and_unsigned_saturation() {
    assert_eq!(inet_aton(b"4294967296"), Ok([0; 4]));
    assert_eq!(inet_aton(b"4294967297"), Ok([0, 0, 0, 1]));
    assert_eq!(inet_aton(b"-2"), Ok([255, 255, 255, 254]));
    assert_eq!(
        inet_aton(b"18446744073709551615"),
        Err(Error::InvalidAddress)
    );
    assert_eq!(
        inet_aton(b"18446744073709551616"),
        Err(Error::InvalidAddress)
    );
}

#[test]
fn ipv6_basic_forms_and_embedded_ipv4() {
    assert_eq!(inet_pton6(b"::"), Ok([0; 16]));
    let mut loopback = [0; 16];
    loopback[15] = 1;
    assert_eq!(inet_pton6(b"::1"), Ok(loopback));
    assert_eq!(inet_pton6(b"0:0:0:0:0:0:0:1"), Ok(loopback));
    let mapped = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 255, 255, 192, 0, 2, 1];
    assert_eq!(inet_pton6(b"::FFFF:192.0.2.1"), Ok(mapped));
    for bad in [
        &b""[..],
        b":",
        b"1:",
        b":::1",
        b"1::2::3",
        b"1:2:3:4:5:6:7",
        b"1:2:3:4:5:6:7:8:9",
        b"1:2:3:4:5:6:7::8",
        b"12345::",
        b"[::1]",
        b"fe80::1%en0",
        b"::ffff:192.00.2.1",
        b"::ffff:256.0.0.1",
        b"g::",
    ] {
        assert_eq!(inet_pton6(bad), Err(Error::InvalidAddress), "{bad:?}");
    }
}

fn formatted6(input: &[u8], expected: &[u8]) {
    let address = inet_pton6(input).unwrap();
    let mut output = [0xaa; 48];
    let length = inet_ntop(AF_INET6, &address, &mut output).unwrap();
    assert_eq!(&output[..length], expected);
    assert!(output[length..].iter().all(|&byte| byte == 0));
}

#[test]
fn ipv6_canonical_zero_runs_and_mapped_text() {
    formatted6(b"0:0:0:0:0:0:0:0", b"::");
    formatted6(b"0:0:0:0:0:0:0:1", b"::1");
    formatted6(b"1:0:0:2:0:0:3:4", b"1::2:0:0:3:4"); // First equal-length run.
    formatted6(b"1:0:2:3:4:5:6:7", b"1:0:2:3:4:5:6:7"); // No single-zero compression.
    formatted6(b"2001:DB8:0:0:0:0:0:0", b"2001:db8::");
    formatted6(b"::ffff:c000:201", b"::ffff:192.0.2.1");
    formatted6(b"::c000:201", b"::192.0.2.1");
    formatted6(b"::2", b"::2");
}

#[test]
fn parser_failure_preserves_destination_and_family_is_darwin() {
    let mut output = [0xaa; 20];
    assert_eq!(
        inet_pton(10, b"::1", &mut output),
        Err(Error::UnsupportedFamily)
    );
    assert_eq!(output, [0xaa; 20]);
    assert_eq!(
        inet_pton(AF_INET, b"invalid", &mut output),
        Err(Error::InvalidAddress)
    );
    assert_eq!(output, [0xaa; 20]);
    assert_eq!(
        inet_pton(AF_INET6, b"::1", &mut output[..15]),
        Err(Error::OutputTooSmall)
    );
    assert_eq!(output, [0xaa; 20]);
    assert_eq!(inet_pton(AF_INET, b"127.0.0.1", &mut output), Ok(4));
    assert_eq!(&output[..4], &[127, 0, 0, 1]);
    assert_eq!(&output[4..], &[0xaa; 16]);
}

#[test]
fn formatter_clears_destination_including_failure() {
    let mut output = [0xaa; 7];
    assert_eq!(
        inet_ntop(AF_INET, &[127, 0, 0, 1], &mut output),
        Err(Error::OutputTooSmall)
    );
    assert_eq!(output, [0; 7]);
    output.fill(0xaa);
    assert_eq!(
        inet_ntop(99, &[], &mut output),
        Err(Error::UnsupportedFamily)
    );
    assert_eq!(output, [0; 7]);
    output.fill(0xaa);
    assert_eq!(
        inet_ntop(AF_INET6, &[0; 15], &mut output),
        Err(Error::InputTooShort)
    );
    assert_eq!(output, [0; 7]);
}

#[test]
fn owned_and_truncating_ipv4_formatters() {
    let first = inet_ntoa([127, 0, 0, 1]);
    let second = inet_ntoa([255; 4]);
    assert_eq!(first.as_str(), "127.0.0.1");
    assert_eq!(first.as_bytes_with_nul(), b"127.0.0.1\0");
    assert_eq!(second.as_str(), "255.255.255.255");
    let mut output = [0xaa; 8];
    assert_eq!(
        inet_ntoa_r([127, 0, 0, 1], &mut output),
        Formatted {
            written: 7,
            required: 9
        }
    );
    assert_eq!(&output, b"127.0.0\0");
    assert_eq!(
        inet_ntoa_r([0; 4], &mut []),
        Formatted {
            written: 0,
            required: 7
        }
    );
}

#[test]
fn deterministic_parser_and_formatter_roundtrips() {
    let mut state = 0xea7f3192u32;
    let mut input = [0; 16];
    let mut text = [0; INET6_ADDRSTRLEN];
    for _ in 0..50_000 {
        for byte in &mut input {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            *byte = state as u8;
        }
        let count = inet_ntop(AF_INET6, &input, &mut text).unwrap();
        assert_eq!(inet_pton6(&text[..count]), Ok(input));
        let _ = inet_pton4(&input);
        let _ = inet_pton6(&input);
        let _ = inet_aton(&input);
        let ipv4 = [input[0], input[1], input[2], input[3]];
        let formatted = inet_ntoa(ipv4);
        assert_eq!(inet_pton4(formatted.as_bytes()), Ok(ipv4));
        assert_eq!(inet_aton(formatted.as_bytes()), Ok(ipv4));
    }
}
