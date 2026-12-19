//! Byte-oriented routines from `bsd/libkern`; see `NOTICE.md` for licenses.

/// BCD table from `bcd.c`, including zero entries for invalid low nibbles.
pub const BCD2BIN_DATA: [u8; 154] = {
    let mut table = [0; 154];
    let mut i = 0;
    while i < 154 {
        if i % 16 < 10 {
            table[i] = ((i / 16) * 10 + i % 16) as u8;
        }
        i += 1;
    }
    table
};

pub const BIN2BCD_DATA: [u8; 100] = {
    let mut table = [0; 100];
    let mut i = 0;
    while i < 100 {
        table[i] = ((i / 10) * 16 + i % 10) as u8;
        i += 1;
    }
    table
};

pub const HEX2ASCII_DATA: &[u8; 37] = b"0123456789abcdefghijklmnopqrstuvwxyz\0";

/// Table-compatible BCD lookup. Values above 0x99 were outside the C table.
pub fn bcd2bin(value: u8) -> Option<u8> {
    BCD2BIN_DATA.get(value as usize).copied()
}

/// Table-compatible binary lookup; only values 0..=99 are in the C table.
pub fn bin2bcd(value: u8) -> Option<u8> {
    BIN2BCD_DATA.get(value as usize).copied()
}

/// Ordinary byte search for new Rust callers.
pub fn memchr(bytes: &[u8], needle: u8) -> Option<usize> {
    bytes.iter().position(|&byte| byte == needle)
}

/// Compatibility with XNU's C implementation, which compares `char` directly
/// with an `int` (rather than first converting the int to unsigned char).
///
/// Pass the target ABI's plain-char signedness explicitly. On signed-char ABIs,
/// a byte 0xff matches -1 and does not match 255. This distinction is deliberate.
pub fn memchr_c(bytes: &[u8], needle: i32, signed_char: bool) -> Option<usize> {
    bytes.iter().position(|&byte| {
        let value = if signed_char {
            (byte as i8) as i32
        } else {
            byte as i32
        };
        value == needle
    })
}

/// Count bytes remaining starting at the first byte whose table entry intersects
/// mask, as in `scanc.c`. This is a remaining-length, not an index.
pub fn scanc(bytes: &[u8], table: &[u8; 256], mask: u8) -> usize {
    bytes
        .iter()
        .position(|&byte| table[byte as usize] & mask != 0)
        .map_or(0, |index| bytes.len() - index)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MissingTerminator;

/// Mutable, in-place `strsep` cursor, retaining empty fields and honoring NUL.
/// Delimiters can change on each call; delimiter NUL ends the delimiter set.
pub struct StrSep<'a> {
    remaining: Option<&'a mut [u8]>,
}

impl<'a> StrSep<'a> {
    /// Require a terminator so malformed input is rejected without mutation.
    pub fn new(bytes: &'a mut [u8]) -> Result<Self, MissingTerminator> {
        let end = memchr(bytes, 0).ok_or(MissingTerminator)?;
        Ok(Self {
            remaining: Some(&mut bytes[..=end]),
        })
    }

    /// Return the next field, without its terminator. The returned field may
    /// remain borrowed while later nonoverlapping fields are consumed.
    pub fn next(&mut self, delimiters: &[u8]) -> Option<&'a mut [u8]> {
        let bytes = self.remaining.take()?;
        let delim_end = memchr(delimiters, 0).unwrap_or(delimiters.len());
        let delimiter = &delimiters[..delim_end];
        let end = bytes
            .iter()
            .position(|byte| *byte == 0 || delimiter.contains(byte))
            .expect("StrSep retains the original NUL terminator");
        let (token, rest) = bytes.split_at_mut(end);
        if rest[0] != 0 {
            rest[0] = 0;
            self.remaining = Some(&mut rest[1..]);
        }
        Some(token)
    }

    /// True after the original terminating NUL has been reached.
    pub fn is_exhausted(&self) -> bool {
        self.remaining.is_none()
    }
}

const fn hex2int(byte: u8) -> u8 {
    match byte {
        b'0'..=b'9' => byte - b'0',
        b'A'..=b'F' => byte - b'A' + 10,
        b'a'..=b'f' => byte - b'a' + 10,
        _ => 0,
    }
}

/// XNU's in-place percent decoder, not a general URL decoder.
///
/// Only printable ASCII results (0x20..=0x7e) replace escapes. Invalid hex
/// digits contribute zero, plus signs are unchanged, and escapes are not
/// recursively decoded. Reject an unterminated slice without modifying it.
/// Return the resulting string length excluding NUL. Bytes after the new NUL
/// are unspecified, as in upstream memmove-based decoding.
pub fn url_decode(bytes: &mut [u8]) -> Result<usize, MissingTerminator> {
    let len = memchr(bytes, 0).ok_or(MissingTerminator)?;
    let mut read = 0;
    let mut write = 0;
    while read < len {
        if bytes[read] != b'%' {
            bytes[write] = bytes[read];
            read += 1;
            write += 1;
            continue;
        }
        let start = read;
        read += 1;
        let mut value = 0;
        if read < len {
            value = hex2int(bytes[read]);
            read += 1;
        }
        if read < len {
            value = (value << 4) + hex2int(bytes[read]);
            read += 1;
        }
        if (0x20..=0x7e).contains(&value) {
            bytes[write] = value;
            write += 1;
        } else {
            // Keep the whole consumed escape, including invalid characters.
            for index in start..read {
                bytes[write] = bytes[index];
                write += 1;
            }
        }
    }
    bytes[write] = 0;
    Ok(write)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tables_retain_original_domain() {
        for number in 0..100 {
            assert_eq!(bcd2bin(bin2bcd(number).unwrap()), Some(number));
        }
        assert_eq!(bcd2bin(0x1f), Some(0));
        assert_eq!(bcd2bin(0x9a), None);
        assert_eq!(bin2bcd(100), None);
        assert_eq!(HEX2ASCII_DATA.len(), 37);
    }

    #[test]
    fn memchr_integer_semantics() {
        assert_eq!(memchr(&[0xff], 255), Some(0));
        assert_eq!(memchr_c(&[0xff], 255, true), None);
        assert_eq!(memchr_c(&[0xff], -1, true), Some(0));
        assert_eq!(memchr_c(&[0xff], -1, false), None);
        assert_eq!(memchr_c(&[0xff], 511, false), None);
    }

    #[test]
    fn scanc_returns_remaining_length() {
        let mut table = [0; 256];
        table[b'x' as usize] = 4;
        assert_eq!(scanc(b"abxc", &table, 4), 2);
        assert_eq!(scanc(b"abxc", &table, 2), 0);
        assert_eq!(scanc(b"x", &table, 4), 1);
        assert_eq!(scanc(b"", &table, 4), 0);
    }

    #[test]
    fn tokenization_includes_empty_fields_and_changing_delimiters() {
        let mut input = *b",ab:cd,,\0ignored";
        let mut cursor = StrSep::new(&mut input).unwrap();
        assert_eq!(cursor.next(b",").as_deref(), Some(&b""[..]));
        let first = cursor.next(b":").unwrap();
        assert_eq!(cursor.next(b",").as_deref(), Some(&b"cd"[..]));
        assert_eq!(cursor.next(b",").as_deref(), Some(&b""[..]));
        assert_eq!(cursor.next(b",").as_deref(), Some(&b""[..]));
        assert!(cursor.next(b",").is_none());
        assert_eq!(first, b"ab");
        assert!(cursor.is_exhausted());
    }

    #[test]
    fn url_compatibility_edge_cases() {
        for (source, expected) in [
            (&b"a%20b%2Fc\0"[..], &b"a b/c"[..]),
            (b"%00%7f%ff%\0", b"%00%7f%ff%"),
            (b"%4G+%2531\0", b"@+%31"),
            (b"%G4%2\0", b"%G4%2"),
            (b"%2520\0", b"%20"),
        ] {
            let mut bytes = [0; 32];
            bytes[..source.len()].copy_from_slice(source);
            let length = url_decode(&mut bytes).unwrap();
            assert_eq!(&bytes[..length], expected);
            assert_eq!(bytes[length], 0);
        }
        let mut missing = *b"abc";
        assert_eq!(url_decode(&mut missing), Err(MissingTerminator));
        assert_eq!(missing, *b"abc");
        assert!(StrSep::new(&mut missing).is_err());
    }
}
