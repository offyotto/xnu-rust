//! Kernel-mode `libkern/OSKextVersion.c` translation. See `NOTICE.md`.
//!
//! This is Apple's kext-version grammar, not SemVer. Notably, empty minor and
//! revision components are accepted, and whitespace terminates parsing without
//! examining the rest of the input. These compatibility details are intentional.

pub type KextVersion = i64;
pub const MAX_LENGTH: usize = 20;
pub const INVALID: KextVersion = -1;
const MAJOR_MULT: i64 = 1_000_000_000_000;
const MINOR_MULT: i64 = 100_000_000;
const REVISION_MULT: i64 = 10_000;
const STAGE_MULT: i64 = 1_000;

#[repr(i64)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Stage {
    Development = 1,
    Alpha = 3,
    Beta = 5,
    Candidate = 7,
    Release = 9,
}

fn terminal(byte: u8) -> bool {
    matches!(byte, 0 | b' ' | b'\t' | b'\r' | b'\n')
}

fn stage_letter(byte: u8) -> bool {
    matches!(byte, b'd' | b'a' | b'b' | b'f')
}

fn encode(parts: [i64; 3], stage: Stage, level: i64) -> KextVersion {
    parts[0] * MAJOR_MULT
        + parts[1] * MINOR_MULT
        + parts[2] * REVISION_MULT
        + stage as i64 * STAGE_MULT
        + level
}

/// Parse a byte slice as an ASCII kext version. End of slice acts like C NUL;
/// embedded NUL terminates input. Returns -1 on invalid input, matching C.
pub fn parse(input: &[u8]) -> KextVersion {
    parse_with_reader(|position| input.get(position).copied().unwrap_or(0))
}

// The private native boundary supplies a pointer reader with the original C
// readable-prefix contract. It does not strlen() ignored tails or borrow an
// entire C buffer. The safe public slice API uses exactly this same grammar.
pub(crate) fn parse_with_reader(mut read: impl FnMut(usize) -> u8) -> KextVersion {
    if !read(0).is_ascii_digit() {
        return INVALID;
    }
    let mut parts = [0; 3];
    let mut position = 0;
    'components: for (component, part) in parts.iter_mut().enumerate() {
        let mut digits = 0;
        while digits < 4 {
            let byte = read(position);
            if terminal(byte) {
                return encode(parts, Stage::Release, 0);
            }
            if byte.is_ascii_digit() {
                *part = *part * 10 + i64::from(byte - b'0');
                digits += 1;
                position += 1;
            } else if stage_letter(byte) {
                break 'components;
            } else if byte == b'.' && component < 2 {
                position += 1;
                continue 'components;
            } else {
                return INVALID;
            }
        }
        // The original also consumes a period after a four-digit revision.
        // Do not "fix" this quirk and thereby change accepted kext versions.
        let byte = read(position);
        if byte == b'.' {
            position += 1;
        } else if byte.is_ascii_digit() {
            return INVALID;
        }
    }
    let byte = read(position);
    if terminal(byte) {
        return encode(parts, Stage::Release, 0);
    }
    let stage = match byte {
        b'd' => Stage::Development,
        b'a' => Stage::Alpha,
        b'b' => Stage::Beta,
        b'f' => Stage::Candidate,
        _ => return INVALID,
    };
    position += 1;
    if stage == Stage::Candidate && read(position) == b'c' {
        position += 1;
    }
    if !read(position).is_ascii_digit() {
        return INVALID;
    }
    let mut level = 0;
    let mut digits = 0;
    while digits < 3 {
        let byte = read(position);
        if terminal(byte) {
            break;
        }
        if !byte.is_ascii_digit() {
            return INVALID;
        }
        level = level * 10 + i64::from(byte - b'0');
        position += 1;
        digits += 1;
    }
    if !terminal(read(position)) || level > 255 {
        return INVALID;
    }
    if stage == Stage::Candidate && level == 0 {
        return INVALID;
    }
    encode(parts, stage, level)
}

fn write_literal(buffer: &mut [u8], literal: &[u8]) {
    buffer[..literal.len()].copy_from_slice(literal);
    buffer[literal.len()] = 0;
}

fn write_decimal(buffer: &mut [u8], position: &mut usize, mut value: u32) {
    let mut reversed = [0; 10];
    let mut count = 0;
    loop {
        reversed[count] = b'0' + (value % 10) as u8;
        count += 1;
        value /= 10;
        if value == 0 {
            break;
        }
    }
    for index in (0..count).rev() {
        buffer[*position] = reversed[index];
        *position += 1;
    }
    buffer[*position] = 0;
}

/// Panic-context suitable formatting: no allocation, locks or locale.
///
/// Requires at least MAX_LENGTH bytes, even if the particular text is shorter.
/// On insufficient space, returns false and leaves the buffer untouched. On
/// success, clears the whole buffer then emits a NUL-terminated canonical form.
/// Negative/zero/invalid values become `(invalid)`/`(missing)`/`(invalid)`.
/// This matches OSKextVersionGetString, including its release-level behavior.
pub fn format_into(version: KextVersion, buffer: &mut [u8]) -> bool {
    if buffer.len() < MAX_LENGTH {
        return false;
    }
    buffer.fill(0);
    if version <= 0 {
        write_literal(
            buffer,
            if version == 0 {
                b"(missing)"
            } else {
                b"(invalid)"
            },
        );
        return true;
    }
    let major = version / MAJOR_MULT;
    let minor = (version % MAJOR_MULT) / MINOR_MULT;
    let revision = (version % MINOR_MULT) / REVISION_MULT;
    let stage = (version % REVISION_MULT) / STAGE_MULT;
    let level = version % STAGE_MULT;
    if major > 9999 || level > 255 {
        write_literal(buffer, b"(invalid)");
        return true;
    }
    let mut position = 0;
    write_decimal(buffer, &mut position, major as u32);
    buffer[position] = b'.';
    position += 1;
    write_decimal(buffer, &mut position, minor as u32);
    if revision != 0 {
        buffer[position] = b'.';
        position += 1;
        write_decimal(buffer, &mut position, revision as u32);
    }
    let suffix = match stage {
        1 => b'd',
        3 => b'a',
        5 => b'b',
        7 => b'f',
        9 => 0,
        _ => {
            write_literal(buffer, b"(invalid)");
            return true;
        }
    };
    if suffix != 0 {
        buffer[position] = suffix;
        position += 1;
        write_decimal(buffer, &mut position, level as u32);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn formatted(value: KextVersion) -> [u8; MAX_LENGTH] {
        let mut buffer = [0xaa; MAX_LENGTH];
        assert!(format_into(value, &mut buffer));
        buffer
    }

    #[test]
    fn accepts_original_grammar() {
        assert_eq!(parse(b"1.2.3"), 1_000_200_039_000);
        assert_eq!(parse(b"1..3"), parse(b"1.0.3"));
        assert_eq!(parse(b"1."), parse(b"1.0"));
        assert_eq!(parse(b"1.2.1234."), parse(b"1.2.1234"));
        assert_eq!(parse(b"1.2fc1"), parse(b"1.2f1"));
        assert_eq!(parse(b"1 ignored"), parse(b"1"));
        assert_eq!(parse(b"1\0ignored"), parse(b"1"));
        assert_eq!(parse(b"0000.0000.0000d0"), 1000);
    }

    #[test]
    fn rejects_original_invalid_cases() {
        for input in [
            &b""[..],
            b" 1",
            b"1.2.3.",
            b"1f0",
            b"1fc000",
            b"1d256",
            b"1d0000",
            b"1a",
            b"1a1x",
            b"10000",
            b"1.10000",
            b"1.2.10000",
            b"1\x0b",
        ] {
            assert_eq!(parse(input), INVALID, "input: {:?}", input);
        }
    }

    #[test]
    fn versions_sort_by_stage() {
        let versions = [
            parse(b"1d255"),
            parse(b"1a0"),
            parse(b"1b0"),
            parse(b"1f1"),
            parse(b"1"),
        ];
        assert!(versions.windows(2).all(|pair| pair[0] < pair[1]));
    }

    #[test]
    fn canonical_formats_and_buffer_contract() {
        assert_eq!(&formatted(parse(b"1"))[..4], b"1.0\0");
        assert_eq!(&formatted(parse(b"1.0fc2"))[..6], b"1.0f2\0");
        assert_eq!(&formatted(-1)[..10], b"(invalid)\0");
        assert_eq!(&formatted(0)[..10], b"(missing)\0");
        assert_eq!(&formatted(i64::MAX)[..10], b"(invalid)\0");
        let mut short = [0xaa; MAX_LENGTH - 1];
        assert!(!format_into(parse(b"1"), &mut short));
        assert_eq!(short, [0xaa; MAX_LENGTH - 1]);
        let maximum = parse(b"9999.9999.9999fc255");
        assert_eq!(&formatted(maximum)[..19], b"9999.9999.9999f255\0");
        // Raw release values may carry a nonzero level; C omits it.
        assert_eq!(formatted(parse(b"1") + 10), formatted(parse(b"1")));
    }
}
