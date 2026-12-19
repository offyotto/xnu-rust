#![cfg(feature = "c-integration")]
//! Reuse the existing exhaustive UTF corpus through ACTUAL production C entries.
//! Both the candidate translation unit and the pinned original are compiled.
//! C calls only receive live, aligned buffers and defined capacities; native
//! allocation and bswap shims substitute platform services. No kernel runs.
use xnu_utfconv::*;

unsafe extern "C" {
    fn bsd_reference_unicode_combinable(character: u16) -> i32;
    fn bsd_reference_unicode_decomposeable(character: u16) -> i32;
    fn bsd_reference_utf8_encodelen(
        input: *const u16,
        bytes: usize,
        slash: u16,
        flags: i32,
    ) -> usize;
    fn bsd_reference_utf8_encodestr(
        input: *const u16,
        bytes: usize,
        output: *mut u8,
        written: *mut usize,
        capacity: usize,
        slash: u16,
        flags: i32,
    ) -> i32;
    fn bsd_reference_utf8_decodestr(
        input: *const u8,
        bytes: usize,
        output: *mut u16,
        written: *mut usize,
        capacity: usize,
        slash: u16,
        flags: i32,
    ) -> i32;
    fn bsd_reference_utf8_validatestr(input: *const u8, bytes: usize) -> i32;
    fn bsd_reference_utf8_normalizestr(
        input: *const u8,
        bytes: usize,
        output: *mut u8,
        written: *mut usize,
        capacity: usize,
        flags: i32,
    ) -> i32;
}

fn encode(input: &[u16], capacity: usize, slash: u16, flags: u32) {
    assert!(capacity <= 256);
    assert!(capacity > 0 || flags & UTF_NO_NULL_TERM != 0);
    let mut expected = [0xa5; 256];
    let mut actual = expected;
    let mut length = usize::MAX;
    // SAFETY: All objects are live for the call, length is in bytes, output is
    // writable for capacity; null termination always has a nonempty buffer.
    let errno = unsafe {
        bsd_reference_utf8_encodestr(
            input.as_ptr(),
            input.len() * 2,
            expected.as_mut_ptr(),
            &mut length,
            capacity,
            slash,
            flags as i32,
        )
    };
    let converted = utf8_encodestr(input, &mut actual[..capacity], slash, flags);
    assert_eq!(
        (converted.errno(), converted.written),
        (errno, length),
        "encode input={input:04x?} capacity={capacity} flags={flags:x} slash={slash:x}"
    );
    assert_eq!(
        actual, expected,
        "encode output input={input:04x?} flags={flags:x}"
    );
    // SAFETY: Input slice is valid for all input units.
    let estimate = unsafe {
        bsd_reference_utf8_encodelen(input.as_ptr(), input.len() * 2, slash, flags as i32)
    };
    assert_eq!(
        utf8_encodelen(input, slash, flags),
        estimate,
        "estimate input={input:04x?} flags={flags:x}"
    );
}

fn decode(input: &[u8], capacity: usize, slash: u16, flags: u32) {
    assert!(capacity <= 256);
    let mut expected = [0xa5a5; 256];
    let mut actual = expected;
    let mut length = usize::MAX;
    // SAFETY: Buffer is aligned and writable for capacity u16s, no aliasing.
    // Test inputs with escaping have at least four trailing ASCII bytes, so
    // no truncated multibyte escape relies on storage beyond the input slice.
    let errno = unsafe {
        bsd_reference_utf8_decodestr(
            input.as_ptr(),
            input.len(),
            expected.as_mut_ptr(),
            &mut length,
            capacity * 2,
            slash,
            flags as i32,
        )
    };
    let converted = utf8_decodestr(input, &mut actual[..capacity], slash, flags);
    assert_eq!(
        (converted.errno(), converted.written),
        (errno, length),
        "decode input={input:02x?} capacity={capacity} flags={flags:x} slash={slash:x}"
    );
    assert_eq!(
        actual, expected,
        "decode output input={input:02x?} capacity={capacity} flags={flags:x} slash={slash:x}"
    );
    // SAFETY: The validator consumes at most the declared input length.
    let valid = unsafe { bsd_reference_utf8_validatestr(input.as_ptr(), input.len()) };
    assert_eq!(
        utf8_validatestr(input).err().map_or(0, |e| e as i32),
        valid,
        "validate input={input:02x?}"
    );
}

fn normalize(input: &[u8], capacity: usize, flags: u32) {
    let mut expected = [0xa5; 256];
    let mut actual = expected;
    let mut scratch = [0; 1536];
    let mut length = usize::MAX;
    // SAFETY: Valid non-aliasing buffers, bounded lengths, and valid flags.
    // Corpus uses scalar Unicode without illegal-byte escaping in this oracle.
    let errno = unsafe {
        bsd_reference_utf8_normalizestr(
            input.as_ptr(),
            input.len(),
            expected.as_mut_ptr(),
            &mut length,
            capacity,
            flags as i32,
        )
    };
    let converted = utf8_normalizestr(input, &mut actual[..capacity], &mut scratch, flags);
    assert_eq!(
        (converted.errno(), converted.written),
        (errno, length),
        "normalize input={input:02x?} capacity={capacity} flags={flags:x}"
    );
    assert_eq!(
        actual, expected,
        "normalize output input={input:02x?} capacity={capacity} flags={flags:x}"
    );
}

#[test]
fn exhaustive_bmp_classification_and_encoder_parity() {
    for character in 0..=u16::MAX {
        // SAFETY: Value-only predicates have no pointer preconditions.
        unsafe {
            assert_eq!(
                unicode_combinable(character),
                bsd_reference_unicode_combinable(character) != 0,
                "combinable {character:04x}"
            );
            assert_eq!(
                unicode_decomposeable(character),
                bsd_reference_unicode_decomposeable(character) != 0,
                "decomposeable {character:04x}"
            );
        }
        for flags in [
            0,
            UTF_DECOMPOSED,
            UTF_NO_NULL_TERM | UTF_SFM_CONVERSIONS,
            UTF_DECOMPOSED | UTF_REVERSE_ENDIAN,
        ] {
            encode(&[character], 32, 0, flags);
        }
    }
}

#[test]
fn every_unicode_scalar_decodes_and_validates_like_xnu() {
    for scalar in 0..=0x10ffff {
        if let Some(character) = char::from_u32(scalar) {
            let mut buffer = [0; 4];
            let input = character.encode_utf8(&mut buffer).as_bytes();
            for flags in [0, UTF_DECOMPOSED, UTF_PRECOMPOSED | UTF_REVERSE_ENDIAN] {
                decode(input, 16, b':' as u16, flags);
            }
        }
    }
}

#[test]
fn exact_capacity_partial_output_and_canonical_sequences() {
    let corpus = [
        "",
        "ASCII/path.",
        "é",
        "ǜ",
        "e\u{301}",
        "a\u{301}\u{323}b",
        "\u{301}\u{323}",
        "a\u{301}\u{300}",
        "\u{1100}\u{1161}\u{11a8}",
        "각힣",
        "😀",
        "😀/é",
        "\u{2400}",
        "foo\0é",
        "\u{f000}\u{f022}",
        "اَلْعَرَبِيَّةُ",
    ];
    for text in corpus {
        let utf16: Vec<_> = text.encode_utf16().collect();
        for capacity in 0..=20 {
            for flags in 0..64 {
                decode(text.as_bytes(), capacity, 0, flags);
                if capacity > 0 || flags & UTF_NO_NULL_TERM != 0 {
                    encode(&utf16, capacity, 0, flags);
                }
            }
            for flags in [
                UTF_DECOMPOSED,
                UTF_PRECOMPOSED,
                UTF_DECOMPOSED | UTF_NO_NULL_TERM,
                UTF_PRECOMPOSED | UTF_NO_NULL_TERM,
            ] {
                normalize(text.as_bytes(), capacity, flags);
            }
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
fn randomized_utf16_encoding_with_capacity_and_mapping_variants() {
    let mut random = Random(0xe9d52a73);
    for iteration in 0..30_000 {
        let length = (random.next() % 24) as usize;
        let mut input = [0u16; 24];
        for unit in &mut input[..length] {
            *unit = random.next() as u16;
        }
        let flags = random.next() % 64;
        let capacity = (random.next() % 96) as usize + 1;
        let slash = [0, 0x3a, 0x2215][iteration % 3];
        encode(&input[..length], capacity, slash, flags);
    }
}

#[test]
fn randomized_valid_unicode_roundtrips_and_normalization() {
    let mut random = Random(0xf7c19b43);
    for iteration in 0..20_000 {
        let mut text = String::new();
        for _ in 0..random.next() % 20 {
            // Mix ASCII, combining, Hangul, BMP and supplementary characters.
            let value = match random.next() % 5 {
                0 => random.next() % 128,
                1 => 0x0300 + random.next() % 0x70,
                2 => 0xac00 + random.next() % 11172,
                3 => random.next() % 0x10000,
                _ => random.next() % 0x110000,
            };
            if let Some(character) = char::from_u32(value) {
                text.push(character);
            }
        }
        let capacity = (random.next() % 128) as usize;
        let flags = random.next() % 64;
        decode(
            text.as_bytes(),
            capacity,
            [0, 0x3a, 0x2215][iteration % 3],
            flags,
        );
        normalize(
            text.as_bytes(),
            capacity,
            [
                UTF_DECOMPOSED,
                UTF_PRECOMPOSED,
                UTF_DECOMPOSED | UTF_NO_NULL_TERM,
                UTF_PRECOMPOSED | UTF_NO_NULL_TERM,
            ][iteration % 4],
        );
    }
}

#[test]
fn arbitrary_bytes_with_bounded_nontruncated_escape_oracle() {
    let mut random = Random(0x713e8ca9);
    for iteration in 0..20_000 {
        let length = (random.next() % 28) as usize;
        let mut input = [b'A'; 32];
        for byte in &mut input[..length] {
            *byte = random.next() as u8;
        }
        // The four trailing ASCII bytes make the declared sequence complete
        // for all possible leading-byte widths; no C truncated-escape path.
        let flags = random.next() % 64;
        let capacity = (random.next() % 128) as usize;
        decode(
            &input[..length + 4],
            capacity,
            [0, 0x3a, 0x2215][iteration % 3],
            flags,
        );
    }
}

unsafe extern "C" {
    fn bsd_integrated_unicode_combinable(character: u16) -> i32;
    fn bsd_integrated_unicode_decomposeable(character: u16) -> i32;
    fn bsd_integrated_utf8_encodelen(
        input: *const u16,
        bytes: usize,
        slash: u16,
        flags: i32,
    ) -> usize;
    fn bsd_integrated_utf8_encodestr(
        input: *const u16,
        bytes: usize,
        output: *mut u8,
        written: *mut usize,
        capacity: usize,
        slash: u16,
        flags: i32,
    ) -> i32;
    fn bsd_integrated_utf8_decodestr(
        input: *const u8,
        bytes: usize,
        output: *mut u16,
        written: *mut usize,
        capacity: usize,
        slash: u16,
        flags: i32,
    ) -> i32;
    fn bsd_integrated_utf8_validatestr(input: *const u8, bytes: usize) -> i32;
    fn bsd_integrated_utf8_normalizestr(
        input: *const u8,
        bytes: usize,
        output: *mut u8,
        written: *mut usize,
        capacity: usize,
        flags: i32,
    ) -> i32;
}

fn converted(errno: i32, written: usize) -> Conversion {
    // Explicit symbol use ensures Cargo links the implementation of the C ABI.
    assert_eq!(xnu_bsd_abi::xnu_rust_unicode_combinable(0), 0);
    Conversion {
        written,
        error: match errno {
            0 => None,
            22 => Some(Error::Invalid),
            63 => Some(Error::NameTooLong),
            _ => panic!("unexpected errno {errno}"),
        },
    }
}
fn unicode_combinable(character: u16) -> bool {
    unsafe { bsd_integrated_unicode_combinable(character) != 0 }
}
fn unicode_decomposeable(character: u16) -> bool {
    unsafe { bsd_integrated_unicode_decomposeable(character) != 0 }
}
fn utf8_encodelen(source: &[u16], slash: u16, flags: u32) -> usize {
    unsafe { bsd_integrated_utf8_encodelen(source.as_ptr(), source.len() * 2, slash, flags as i32) }
}
fn utf8_encodestr(source: &[u16], output: &mut [u8], slash: u16, flags: u32) -> Conversion {
    let mut written = usize::MAX;
    let status = unsafe {
        bsd_integrated_utf8_encodestr(
            source.as_ptr(),
            source.len() * 2,
            output.as_mut_ptr(),
            &mut written,
            output.len(),
            slash,
            flags as i32,
        )
    };
    converted(status, written)
}
fn utf8_decodestr(source: &[u8], output: &mut [u16], slash: u16, flags: u32) -> Conversion {
    let mut written = usize::MAX;
    let status = unsafe {
        bsd_integrated_utf8_decodestr(
            source.as_ptr(),
            source.len(),
            output.as_mut_ptr(),
            &mut written,
            output.len() * 2,
            slash,
            flags as i32,
        )
    };
    converted(status, written)
}
fn utf8_validatestr(source: &[u8]) -> Result<(), Error> {
    let status = unsafe { bsd_integrated_utf8_validatestr(source.as_ptr(), source.len()) };
    if status == 0 {
        Ok(())
    } else {
        assert_eq!(status, 22);
        Err(Error::Invalid)
    }
}
fn utf8_normalizestr(
    source: &[u8],
    output: &mut [u8],
    _scratch: &mut [u16],
    flags: u32,
) -> Conversion {
    let mut written = usize::MAX;
    let status = unsafe {
        bsd_integrated_utf8_normalizestr(
            source.as_ptr(),
            source.len(),
            output.as_mut_ptr(),
            &mut written,
            output.len(),
            flags as i32,
        )
    };
    converted(status, written)
}
