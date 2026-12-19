use super::*;

fn decode(input: &[u8], flags: u32, expected: &[u16]) {
    let mut output = [0xcc; 32];
    let result = utf8_decodestr(input, &mut output, 0, flags);
    assert_eq!(result, Conversion::new(expected.len() * 2, None));
    assert_eq!(&output[..expected.len()], expected);
    assert!(output[expected.len()..].iter().all(|&unit| unit == 0xcc));
}

#[test]
fn classification_and_historical_exclusions() {
    assert!(!unicode_combinable(0x2ff));
    assert!(unicode_combinable(0x0301));
    assert!(!unicode_combinable(0x1100));
    assert!(unicode_combinable(0x1161));
    assert!(unicode_decomposeable(0x00e9));
    assert!(unicode_decomposeable(0xac00));
    assert!(!unicode_decomposeable(0x212b)); // HFS excludes U+2000..U+2FFF.
    assert!(!unicode_decomposeable(0xf900)); // HFS compatibility ideographs excluded.
    assert!(!unicode_decomposeable(0xd7a4)); // Just past Hangul range.
}

#[test]
fn recursive_decomposition_and_canonical_order() {
    decode("ǜ".as_bytes(), UTF_DECOMPOSED, &[0x75, 0x0308, 0x0300]);
    decode(
        "Åé".as_bytes(),
        UTF_DECOMPOSED,
        &[0x41, 0x030a, 0x65, 0x0301],
    );
    decode(
        "a\u{301}\u{323}b".as_bytes(),
        0,
        &[0x61, 0x0323, 0x0301, 0x62],
    );
    decode("a\u{301}\u{300}".as_bytes(), 0, &[0x61, 0x0301, 0x0300]); // Stable equal class.
}

#[test]
fn precomposition_and_hangul() {
    decode("e\u{301}".as_bytes(), UTF_PRECOMPOSED, &[0x00e9]);
    decode("\u{1100}\u{1161}".as_bytes(), UTF_PRECOMPOSED, &[0xac00]);
    decode(
        "\u{1100}\u{1161}\u{11a8}".as_bytes(),
        UTF_PRECOMPOSED,
        &[0xac01],
    );
    decode("각".as_bytes(), UTF_DECOMPOSED, &[0x1100, 0x1161, 0x11a8]);
    decode("힣".as_bytes(), UTF_DECOMPOSED, &[0x1112, 0x1175, 0x11c2]);
    decode(
        "é".as_bytes(),
        UTF_PRECOMPOSED | UTF_DECOMPOSED,
        &[0x65, 0x0301],
    );
}

#[test]
fn every_decomposable_bmp_unit_has_a_bounded_nonempty_sequence() {
    let mut sequence = [0; 8];
    for character in 0..=u16::MAX {
        if unicode_decomposeable(character) {
            let count = decompose(character, &mut sequence);
            assert!((1..=8).contains(&count), "{character:04x}");
            assert!(
                sequence[..count]
                    .iter()
                    .all(|&c| !(0xd800..=0xdfff).contains(&c))
            );
        }
    }
}

#[test]
fn all_hangul_syllables_roundtrip_algorithmically() {
    let mut sequence = [0; 8];
    for character in HANGUL_SBASE..HANGUL_SBASE + HANGUL_SCOUNT {
        let count = decompose(character, &mut sequence);
        let mut composed = combine(sequence[0], sequence[1]);
        if count == 3 {
            composed = combine(composed, sequence[2]);
        }
        assert_eq!(composed, character);
    }
}

#[test]
fn nul_and_alternate_slash_are_not_general_unicode_semantics() {
    let mut output = [0xaa; 16];
    let result = utf8_encodestr(&[0, b'/' as u16, 0x41], &mut output, 0, 0);
    assert_eq!(result, Conversion::new(5, Some(Error::Invalid)));
    assert_eq!(&output[..6], b"\xe2\x90\x80_A\0");
    decode("␀".as_bytes(), 0, &[b'/' as u16]); // ALT_NULL -> NUL -> altslash 0.
    let mut decoded = [0; 8];
    let result = utf8_decodestr("␀:".as_bytes(), &mut decoded, b':' as u16, 0);
    assert_eq!(result.errno(), 0);
    assert_eq!(&decoded[..2], &[0, b'/' as u16]);
    decode(b"ab\0ignored\xff", 0, &[0x61, 0x62]);
}

#[test]
fn sfm_filename_mapping_including_trailing_rules() {
    decode(
        b"a:?.",
        UTF_SFM_CONVERSIONS,
        &[0x61, 0xf022, 0xf025, 0xf029],
    );
    decode(b"a.\0", UTF_SFM_CONVERSIONS, &[0x61, 0x2e]); // NUL is included in input length.
    decode(b"a ", UTF_SFM_CONVERSIONS, &[0x61, 0xf028]);
    decode(b" /\x01", UTF_SFM_CONVERSIONS, &[0x20, 0xf022, 0xf001]);
    let mut output = [0xaa; 8];
    let result = utf8_encodestr(
        &[0xf001, 0xf020, 0xf022, 0xf028, 0xf029],
        &mut output,
        0,
        UTF_SFM_CONVERSIONS | UTF_NO_NULL_TERM,
    );
    assert_eq!(result, Conversion::new(5, None));
    assert_eq!(&output[..5], b"\x01\": .");
}

#[test]
fn endian_conversion_and_failure_legacy() {
    let mut output = [0; 8];
    let result = utf8_encodestr(&[0xe900], &mut output, 0, UTF_REVERSE_ENDIAN);
    assert_eq!(result.written, 2);
    assert_eq!(&output[..3], b"\xc3\xa9\0");
    decode("é".as_bytes(), UTF_REVERSE_ENDIAN, &[0xe900]);
    let mut decoded = [0; 8];
    let result = utf8_decodestr(b"a\xff", &mut decoded, 0, UTF_REVERSE_ENDIAN);
    assert_eq!(result, Conversion::new(2, Some(Error::Invalid)));
    assert_eq!(decoded[0], 0x0061); // Error exit skips final swap, deliberately.
}

#[test]
fn supplementary_scalars_and_partial_surrogate() {
    decode("😀".as_bytes(), UTF_DECOMPOSED, &[0xd83d, 0xde00]);
    let mut output = [0; 5];
    assert_eq!(
        utf8_encodestr(&[0xd83d, 0xde00], &mut output, 0, 0).errno(),
        0
    );
    assert_eq!(&output, b"\xf0\x9f\x98\x80\0");
    let mut one = [0; 1];
    assert_eq!(
        utf8_decodestr("😀".as_bytes(), &mut one, 0, 0),
        Conversion::new(2, Some(Error::NameTooLong))
    );
    assert_eq!(one[0], 0xd83d);
}

#[test]
fn estimate_preserves_legacy_surrogate_and_sfm_behavior() {
    assert_eq!(utf8_encodelen(&[0xd800], 0, 0), 2);
    let mut output = [0; 8];
    let encoded = utf8_encodestr(&[0xd800], &mut output, 0, 0);
    assert_eq!(encoded.written, 3);
    assert_eq!(utf8_validatestr(&output[..3]), Err(Error::Invalid));
    assert_eq!(utf8_encodelen(&[0xf022], 0, UTF_SFM_CONVERSIONS), 3);
    assert_eq!(
        utf8_encodestr(&[0xf022], &mut output, 0, UTF_SFM_CONVERSIONS).written,
        1
    );
    assert_eq!(utf8_encodelen(&[0x01dc], 0, UTF_DECOMPOSED), 5);
}

#[test]
fn illegal_sequences_and_bounded_escaping() {
    for bytes in [
        &b"\x80"[..],
        b"\xc0\x80",
        b"\xc2",
        b"\xe0\x80\x80",
        b"\xed\xa0\x80",
        b"\xef\xbf\xbe",
        b"\xef\xbf\xbf",
        b"\xf4\x90\x80\x80",
        b"\xf5\x80\x80\x80",
    ] {
        assert_eq!(utf8_validatestr(bytes), Err(Error::Invalid));
    }
    assert_eq!(utf8_validatestr(b"\0\xff"), Ok(()));
    assert_eq!(utf8_validatestr(b"\xef\xb7\x90"), Ok(())); // FDD0 allowed by XNU.
    assert_eq!(utf8_validatestr(b"\xf4\x8f\xbf\xbf"), Ok(())); // 10FFFF allowed.
    decode(
        b"\xff\xfe",
        UTF_ESCAPE_ILLEGAL,
        &[0x25, 0x46, 0x46, 0x25, 0x46, 0x45],
    );
    decode(
        b"\xe2\x82",
        UTF_ESCAPE_ILLEGAL,
        &[0x25, 0x45, 0x32, 0x25, 0x38, 0x32],
    );
}

#[test]
fn precise_capacity_and_error_precedence() {
    let mut output = [0xaa; 2];
    assert_eq!(
        utf8_encodestr(&[0xe9], &mut output, 0, 0),
        Conversion::new(0, Some(Error::NameTooLong))
    );
    assert_eq!(output, [0, 0xaa]);
    assert_eq!(
        utf8_encodestr(&[], &mut [], 0, 0).error,
        Some(Error::NameTooLong)
    );
    assert_eq!(
        utf8_encodestr(&[], &mut [], 0, UTF_NO_NULL_TERM).error,
        None
    );
    assert_eq!(
        utf8_encodestr(&[0x2f, 0x41], &mut output, 0, 0),
        Conversion::new(1, Some(Error::NameTooLong))
    );
    let mut unicode = [0; 1];
    assert_eq!(
        utf8_decodestr("e\u{301}".as_bytes(), &mut unicode, 0, UTF_PRECOMPOSED),
        Conversion::new(2, Some(Error::NameTooLong))
    ); // No free slot before attempted compose.
}

#[test]
fn normalization_fast_path_and_whole_input_non_ascii_path() {
    let mut output = [0xaa; 32];
    let mut scratch = [0; 32];
    let result = utf8_normalizestr(b"path/name", &mut output, &mut [], UTF_DECOMPOSED);
    assert_eq!(result, Conversion::new(9, None));
    assert_eq!(&output[..10], b"path/name\0");
    let result = utf8_normalizestr(
        "path/é".as_bytes(),
        &mut output,
        &mut scratch,
        UTF_DECOMPOSED,
    );
    assert_eq!(result, Conversion::new(8, Some(Error::Invalid)));
    assert_eq!(&output[..9], b"path_e\xcc\x81\0");
    let result = utf8_normalizestr(
        "e\u{301}".as_bytes(),
        &mut output,
        &mut scratch,
        UTF_PRECOMPOSED,
    );
    assert_eq!(result, Conversion::new(2, None));
    assert_eq!(&output[..3], b"\xc3\xa9\0");
}

#[test]
fn normalization_preserves_prefix_on_failure_and_checks_flags() {
    let mut output = [0xaa; 16];
    let mut scratch = [0; 16];
    let result = utf8_normalizestr(b"ab\xff", &mut output, &mut scratch, UTF_DECOMPOSED);
    assert_eq!(result, Conversion::new(2, Some(Error::Invalid)));
    assert_eq!(&output[..3], b"ab\0");
    for flag in [
        0,
        UTF_DECOMPOSED | UTF_PRECOMPOSED,
        UTF_DECOMPOSED | UTF_SFM_CONVERSIONS,
        0x8000,
    ] {
        output.fill(0xaa);
        assert_eq!(
            utf8_normalizestr(b"a", &mut output, &mut scratch, flag),
            Conversion::new(0, Some(Error::Invalid))
        );
        assert_eq!(output, [0xaa; 16]);
    }
    assert_eq!(normalization_scratch_len(b"abc", UTF_PRECOMPOSED), Ok(0));
    assert_eq!(
        normalization_scratch_len("é".as_bytes(), UTF_PRECOMPOSED),
        Ok(2)
    );
    assert_eq!(
        normalization_scratch_len("é".as_bytes(), UTF_DECOMPOSED),
        Ok(3)
    );
}

#[test]
fn normalization_exact_capacity_and_long_ascii() {
    let mut output = [0; 2];
    let mut scratch = [0; 8];
    let result = utf8_normalizestr("é".as_bytes(), &mut output, &mut scratch, UTF_PRECOMPOSED);
    assert_eq!(result, Conversion::new(2, Some(Error::NameTooLong)));
    assert_eq!(&output, "é".as_bytes());
    let long = [b'a'; MAX_PATH_LEN + 1];
    let mut output = [0; MAX_PATH_LEN + 2];
    assert_eq!(
        utf8_normalizestr(&long, &mut output, &mut [], UTF_DECOMPOSED).error,
        None
    );
    let mut non_ascii = long;
    non_ascii[0] = 0xc3;
    non_ascii[1] = 0xa9;
    assert_eq!(
        utf8_normalizestr(&non_ascii, &mut output, &mut scratch, UTF_DECOMPOSED).error,
        Some(Error::NameTooLong)
    );
}

#[test]
fn deterministic_bounded_slice_stress() {
    let mut state = 0x69b831a4u32;
    let mut input = [0; 31];
    let mut output = [0; 128];
    let mut utf16 = [0; 128];
    let mut scratch = [0; 128];
    for iteration in 0..10_000 {
        for byte in &mut input {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            *byte = state as u8;
        }
        let length = iteration % 32;
        let limit = (iteration / 32) % 128;
        let flags = iteration as u32 % 64;
        let result = utf8_decodestr(&input[..length], &mut utf16[..limit], 0, flags);
        assert!(result.written <= limit * 2);
        let result = utf8_encodestr(&utf16[..result.written / 2], &mut output[..limit], 0, flags);
        assert!(result.written <= limit);
        let result = utf8_normalizestr(&input[..length], &mut output[..limit], &mut scratch, flags);
        assert!(result.written <= limit);
        let _ = utf8_validatestr(&input[..length]);
    }
}
