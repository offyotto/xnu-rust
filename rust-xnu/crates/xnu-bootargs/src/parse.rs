//! Lexical and numeric behavior ported from pexpert/gen/bootargs.c.
//! The slice excludes the trailing NUL; absent bytes represent that terminator.

fn byte(s: &[u8], i: usize) -> u8 {
    s.get(i).copied().unwrap_or(0)
}
fn argsep(c: u8) -> bool {
    matches!(c, 0 | b' ' | b'\t')
}
fn sep(c: u8, range: bool) -> bool {
    argsep(c) || (range && matches!(c, b'_' | b','))
}

/// Original unsigned 64-bit accumulation, signed multiplier and suffix rules.
/// None means STR, including no output write on failed numeric conversion.
pub fn value(s: &[u8], range: bool, skip_equal_sign: bool) -> Option<u64> {
    let mut p = 0;
    let has_value = byte(s, p) == b'=';
    if has_value {
        p += 1;
    }
    if !has_value && !skip_equal_sign {
        return Some(1);
    }
    let negative = byte(s, p) == b'-';
    if negative {
        p += 1;
    }
    // The original char's sign is irrelevant for valid ASCII numerals. A
    // non-ASCII first character cannot be a numeral on either supported ABI.
    let mut val = u64::from(byte(s, p)).wrapping_sub(u64::from(b'0'));
    p += 1;
    let mut radix = 10u64;
    if val == 0 {
        match byte(s, p) {
            b'x' => {
                radix = 16;
                p += 1;
            }
            b'b' => {
                radix = 2;
                p += 1;
            }
            c @ b'0'..=b'7' => {
                val = u64::from(c - b'0');
                radix = 8;
                p += 1;
            }
            c if !sep(c, range) => return None,
            _ => {}
        }
    } else if val >= radix {
        return None;
    }
    let mut multiplier = if negative { u64::MAX } else { 1 };
    let last;
    loop {
        let c = byte(s, p);
        p += 1;
        if sep(c, range) {
            last = c;
            break;
        }
        let digit = match c {
            b'0'..=b'9' if u64::from(c - b'0') < radix => c - b'0',
            b'a'..=b'f' if radix == 16 => c - b'a' + 10,
            b'A'..=b'F' if radix == 16 => c - b'A' + 10,
            b'k' | b'K' => {
                multiplier = multiplier.wrapping_mul(1024);
                last = c;
                break;
            }
            b'm' | b'M' => {
                multiplier = multiplier.wrapping_mul(1024 * 1024);
                last = c;
                break;
            }
            b'g' | b'G' => {
                multiplier = multiplier.wrapping_mul(1024 * 1024 * 1024);
                last = c;
                break;
            }
            _ => return None,
        };
        val = val.wrapping_mul(radix).wrapping_add(u64::from(digit));
    }
    if !sep(last, range) && !sep(byte(s, p), range) {
        return None;
    }
    Some(val.wrapping_mul(multiplier))
}

/// A sink isolates the original caller-buffer writes from the safe parser.
/// `string` copies up to `limit` non-separator bytes and appends one NUL.
/// `number` writes 1/2/3/4/8 bytes, or 4 bytes for any other positive length.
pub trait Output {
    fn string(&mut self, source: &[u8], limit: usize);
    fn number(&mut self, value: u64, width: u32);
}

fn tail(s: &[u8], p: usize) -> &[u8] {
    s.get(p..).unwrap_or(&[])
}

/// Preserve native matching, duplicate precedence, truncation and architecture
/// semantics. The caller must enforce the same buffer preconditions as C.
pub fn parse(
    args: &[u8],
    name: &[u8],
    max_len: i32,
    force_string: bool,
    x86_legacy: bool,
    output: &mut impl Output,
) -> bool {
    if byte(args, 0) == 0 || (!x86_legacy && max_len == -1) {
        return false;
    }
    let mut found = false;
    let mut pos = 0;
    while byte(args, pos) != 0 && argsep(byte(args, pos)) {
        pos += 1;
    }
    while byte(args, pos) != 0 {
        let boolean = byte(args, pos) == b'-';
        let mut cp = pos;
        while !argsep(byte(args, cp)) && byte(args, cp) != b'=' {
            cp += 1;
        }
        let delimiter = byte(args, cp);
        if args.get(pos..cp) == Some(name) {
            if boolean {
                if max_len > 0 {
                    if force_string {
                        output.string(b"1", max_len as usize);
                    } else {
                        output.number(1, max_len as u32);
                    }
                    found = true;
                } else if max_len == 0 {
                    found = true;
                }
                break;
            }
            while byte(args, cp) != 0 && argsep(byte(args, cp)) {
                cp += 1;
            }
            if byte(args, cp) == b'=' && delimiter != b'=' {
                pos = cp + 1;
            } else {
                if byte(name, 0) == b'_' {
                    if max_len > 0 {
                        let hack_len = max_len.max(17) as usize;
                        output.string(tail(args, cp + 1), hack_len - 1);
                        found = true;
                    } else if max_len == 0 {
                        found = true;
                    }
                    break;
                }
                let numeric = if force_string {
                    None
                } else {
                    value(tail(args, cp), false, false)
                };
                if let Some(val) = numeric {
                    if max_len > 0 {
                        output.number(val, max_len as u32);
                        found = true;
                    } else if max_len == 0 {
                        found = true;
                    }
                } else if byte(args, cp) == b'=' {
                    if max_len > 0 {
                        output.string(tail(args, cp + 1), max_len as usize - 1);
                        found = true;
                    } else if max_len == 0 {
                        found = true;
                    } else if x86_legacy && max_len == -1 {
                        output.string(tail(args, cp + 1), usize::MAX);
                        found = true;
                    }
                } else if max_len > 0 {
                    output.string(b"1", max_len as usize);
                    found = true;
                } else if max_len == 0 {
                    found = true;
                }
            }
        }
        while !argsep(byte(args, pos)) {
            pos += 1;
        }
        while byte(args, pos) != 0 && argsep(byte(args, pos)) {
            pos += 1;
        }
    }
    found
}

/// Preserve the partial-result distinction: parsing a lower bound succeeds
/// even if the underscore or upper bound is absent. Output ownership remains
/// with FFI so aliased lower/upper pointers need not become Rust references.
pub fn range_values(s: &[u8]) -> (Option<i64>, Option<i64>) {
    let Some(lower) = value(s, true, true) else {
        return (None, None);
    };
    let mut p = 0;
    while !matches!(byte(s, p), 0 | b'_' | b',') {
        p += 1;
    }
    let upper = if byte(s, p) == b'_' {
        value(tail(s, p + 1), true, true).map(|v| v as i64)
    } else {
        None
    };
    (Some(lower as i64), upper)
}
