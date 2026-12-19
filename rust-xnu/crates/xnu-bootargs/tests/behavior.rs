use xnu_bootargs::{ffi, parse};
#[derive(Debug)]
struct Sink([u8; 64]);
impl parse::Output for Sink {
    fn string(&mut self, source: &[u8], limit: usize) {
        let n = source
            .iter()
            .take(limit)
            .take_while(|c| !matches!(**c, 0 | b' ' | b'\t'))
            .count();
        self.0[..n].copy_from_slice(&source[..n]);
        self.0[n] = 0;
    }
    fn number(&mut self, value: u64, width: u32) {
        let n = match width {
            0 => 0,
            1..=4 | 8 => width,
            _ => 4,
        } as usize;
        self.0[..n].copy_from_slice(&value.to_le_bytes()[..n]);
    }
}
#[test]
fn values_keep_native_grammar_and_modular_arithmetic() {
    for (s, want) in [
        ("", Some(1)),
        ("=0x12", Some(18)),
        ("=077", Some(63)),
        ("=0b101", Some(5)),
        ("=0x", Some(0)),
        ("=1G", Some(1 << 30)),
        ("=-1K", Some(0u64.wrapping_sub(1024))),
        ("=18446744073709551616", Some(0)),
        ("=0K", None),
        ("=08", None),
        ("=1KB", None),
        ("=1\n", None),
    ] {
        assert_eq!(parse::value(s.as_bytes(), false, false), want, "{s}");
    }
}
#[test]
fn duplicate_and_truncation_contracts() {
    let mut sink = Sink([0xa5; 64]);
    assert!(parse::parse(b"a=7 a=last", b"a", 4, true, true, &mut sink));
    assert_eq!(&sink.0[..5], b"las\0\xa5");
    assert!(parse::parse(b"-a -a=last", b"-a", 1, true, true, &mut sink));
    assert_eq!(&sink.0[..2], b"1\0");
    sink = Sink([0xa5; 64]);
    assert!(parse::parse(
        b"_a=0123456789abcdefghijk _a=last",
        b"_a",
        1,
        false,
        false,
        &mut sink
    ));
    assert_eq!(&sink.0[..17], b"0123456789abcdef\0");
    sink = Sink([0xa5; 64]);
    assert!(parse::parse(
        b"a=0x123456",
        b"a",
        3,
        false,
        false,
        &mut sink
    ));
    assert_eq!(&sink.0[..4], &[0x56, 0x34, 0x12, 0xa5]);
}
#[test]
fn architecture_and_range_partial_outputs_are_explicit() {
    let mut sink = Sink([0xa5; 64]);
    assert!(!parse::parse(b"a=word", b"a", -1, false, false, &mut sink));
    assert_eq!(sink.0, [0xa5; 64]);
    assert!(parse::parse(b"a=word", b"a", -1, false, true, &mut sink));
    assert_eq!(&sink.0[..5], b"word\0");
    assert_eq!(parse::range_values(b"9_bad"), (Some(9), None));
    assert_eq!(parse::range_values(b"9,2_3"), (Some(9), None));
    assert_eq!(parse::range_values(b"9_2,10_20"), (Some(9), Some(2)));
    assert_eq!(parse::range_values(b"bad_2"), (None, None));
}
#[test]
fn empty_or_absent_output_paths_do_not_dereference_it() {
    unsafe {
        assert_eq!(
            ffi::xnu_bootargs_parse(
                c"".as_ptr().cast(),
                std::ptr::null(),
                std::ptr::null_mut(),
                8,
                0,
                1
            ),
            0
        );
        assert_eq!(
            ffi::xnu_bootargs_parse(
                c" \t ".as_ptr().cast(),
                std::ptr::null(),
                std::ptr::null_mut(),
                8,
                0,
                1
            ),
            0
        );
        assert_eq!(
            ffi::xnu_bootargs_parse(
                c"a=word".as_ptr().cast(),
                std::ptr::null(),
                std::ptr::null_mut(),
                -1,
                0,
                0
            ),
            0
        );
        assert_eq!(
            ffi::xnu_bootargs_parse(
                c"a=2".as_ptr().cast(),
                c"a".as_ptr().cast(),
                std::ptr::null_mut(),
                0,
                0,
                1
            ),
            1
        );
    }
}
