// Derived from the XNU sources identified in LICENSES. Copyright and license
// notices, including ISC, MIT, BSD and Apple terms, are retained in that file.
//! Bounded, allocation-free XNU IPv4/IPv6 parsing and presentation.
//!
//! Network addresses are byte arrays in network order, avoiding target-endian
//! `in_addr` ambiguity. Inputs are bounded byte slices; as in the C routines,
//! the first NUL ends the address. No DNS resolution or networking occurs.
//!
//! The legacy [`inet_aton`] is intentionally permissive. [`inet_pton`] enforces
//! decimal dotted-quad IPv4 and the pinned IPv6 grammar. Do not substitute one
//! for the other. All default runtime code is safe Rust with no dependencies.
#![no_std]
#![forbid(unsafe_code)]

/// Darwin address-family value (not the host platform's IPv6 value).
pub const AF_INET: i32 = 2;
/// Darwin address-family value; Linux uses a different number.
pub const AF_INET6: i32 = 30;
/// IPv4 presentation buffer including NUL.
pub const INET_ADDRSTRLEN: usize = 16;
/// Maximum generic IPv6 presentation buffer including NUL.
pub const INET6_ADDRSTRLEN: usize = 46;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    InvalidAddress,
    UnsupportedFamily,
    OutputTooSmall,
    InputTooShort,
}

fn nul_prefix(input: &[u8]) -> &[u8] {
    &input[..input
        .iter()
        .position(|&byte| byte == 0)
        .unwrap_or(input.len())]
}

fn whitespace(byte: u8) -> bool {
    // The pinned helper spells '\12', which is another newline, not formfeed.
    matches!(byte, b' ' | b'\t' | b'\n')
}

fn digit(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'z' => Some(byte - b'a' + 10),
        b'A'..=b'Z' => Some(byte - b'A' + 10),
        _ => None,
    }
}

// Base-zero LP64 strtoul semantics from iokit/Kernel/IOStringFuncs.c, including
// binary prefixes, its narrow whitespace set, unsigned negation and saturation.
fn unsigned_number(input: &[u8]) -> Option<(u64, usize)> {
    let mut index = 0;
    while input.get(index).is_some_and(|&byte| whitespace(byte)) {
        index += 1;
    }
    let negative = input.get(index) == Some(&b'-');
    if negative || input.get(index) == Some(&b'+') {
        index += 1;
    }
    let base;
    if input.get(index) == Some(&b'0') {
        match input.get(index + 1) {
            Some(b'x' | b'X') => {
                base = 16;
                index += 2;
            }
            Some(b'b' | b'B') => {
                base = 2;
                index += 2;
            }
            _ => base = 8,
        }
    } else {
        base = 10;
    }
    let start = index;
    let mut value = 0u64;
    let mut overflow = false;
    while let Some(&byte) = input.get(index) {
        let Some(number) = digit(byte) else { break };
        if number >= base {
            break;
        }
        if let Some(next) = value
            .checked_mul(u64::from(base))
            .and_then(|v| v.checked_add(u64::from(number)))
        {
            value = next;
        } else {
            overflow = true;
        }
        index += 1;
    }
    if index == start {
        return None;
    }
    if overflow {
        value = u64::MAX;
    } else if negative {
        value = value.wrapping_neg();
    }
    Some((value, index))
}

/// Legacy LP64 XNU IPv4 parser, with 1-, 2-, 3- or 4-part forms and base-zero
/// components (decimal, octal, `0x` hex, `0b` binary). Signs and limited leading
/// whitespace follow XNU strtoul; trailing space/tab/newline ends parsing even
/// if more text follows. Components are truncated to u32 before part bounds,
/// reflecting the pinned 64-bit implementation rather than imposing new rules.
pub fn inet_aton(input: &[u8]) -> Result<[u8; 4], Error> {
    let input = nul_prefix(input);
    let mut position = 0;
    let mut parts = [0u32; 4];
    let mut count = 0;
    loop {
        let (number, consumed) =
            unsigned_number(&input[position..]).ok_or(Error::InvalidAddress)?;
        if number == u64::MAX {
            return Err(Error::InvalidAddress);
        }
        parts[count] = number as u32;
        position += consumed;
        count += 1;
        match input.get(position) {
            None => break,
            Some(&byte) if whitespace(byte) => break,
            Some(b'.') if count < 4 => position += 1,
            _ => return Err(Error::InvalidAddress),
        }
    }
    let last = parts[count - 1];
    let value = match count {
        1 => last,
        2 if parts[0] <= 255 && last <= 0x00ff_ffff => (parts[0] << 24) | last,
        3 if parts[0] <= 255 && parts[1] <= 255 && last <= 0xffff => {
            (parts[0] << 24) | (parts[1] << 16) | last
        }
        4 if parts[..4].iter().all(|&part| part <= 255) => {
            (parts[0] << 24) | (parts[1] << 16) | (parts[2] << 8) | last
        }
        _ => return Err(Error::InvalidAddress),
    };
    Ok(value.to_be_bytes())
}

/// Strict dotted-quad parser. Rejects whitespace, signs, shorthand, radix
/// prefixes, and multi-digit octets beginning with zero.
pub fn inet_pton4(input: &[u8]) -> Result<[u8; 4], Error> {
    let input = nul_prefix(input);
    let mut output = [0u8; 4];
    let mut octet = 0;
    let mut seen = false;
    for &byte in input {
        match byte {
            b'0'..=b'9' => {
                if seen && output[octet] == 0 {
                    return Err(Error::InvalidAddress);
                }
                let value = u16::from(output[octet]) * 10 + u16::from(byte - b'0');
                if value > 255 {
                    return Err(Error::InvalidAddress);
                }
                output[octet] = value as u8;
                seen = true;
            }
            b'.' if seen && octet < 3 => {
                octet += 1;
                seen = false;
            }
            _ => return Err(Error::InvalidAddress),
        }
    }
    if octet != 3 || !seen {
        return Err(Error::InvalidAddress);
    }
    Ok(output)
}

/// IPv6 parser with one optional zero-run abbreviation and a strict embedded
/// dotted-quad IPv4 tail. No scope identifier, port, or enclosing brackets.
pub fn inet_pton6(input: &[u8]) -> Result<[u8; 16], Error> {
    let input = nul_prefix(input);
    let mut output = [0u8; 16];
    let mut written = 0;
    let mut position = 0;
    let mut colon = None;
    if input.first() == Some(&b':') {
        if input.get(1) != Some(&b':') {
            return Err(Error::InvalidAddress);
        }
        position = 1;
    }
    let mut token = position;
    let mut seen = 0;
    let mut value = 0u16;
    while let Some(&byte) = input.get(position) {
        position += 1;
        if let Some(number) = digit(byte).filter(|&value| value < 16) {
            seen += 1;
            if seen > 4 {
                return Err(Error::InvalidAddress);
            }
            value = (value << 4) | u16::from(number);
            continue;
        }
        if byte == b':' {
            token = position;
            if seen == 0 {
                if colon.is_some() {
                    return Err(Error::InvalidAddress);
                }
                colon = Some(written);
                continue;
            } else if position == input.len() {
                return Err(Error::InvalidAddress);
            }
            if written > 14 {
                return Err(Error::InvalidAddress);
            }
            output[written..written + 2].copy_from_slice(&value.to_be_bytes());
            written += 2;
            seen = 0;
            value = 0;
            continue;
        }
        if byte == b'.' && written <= 12 {
            let ipv4 = inet_pton4(&input[token..])?;
            output[written..written + 4].copy_from_slice(&ipv4);
            written += 4;
            seen = 0;
            break;
        }
        return Err(Error::InvalidAddress);
    }
    if seen != 0 {
        if written > 14 {
            return Err(Error::InvalidAddress);
        }
        output[written..written + 2].copy_from_slice(&value.to_be_bytes());
        written += 2;
    }
    if let Some(start) = colon {
        if written == 16 {
            return Err(Error::InvalidAddress);
        }
        let length = written - start;
        output.copy_within(start..written, 16 - length);
        output[start..16 - length].fill(0);
        written = 16;
    }
    if written != 16 {
        return Err(Error::InvalidAddress);
    }
    Ok(output)
}

/// Generic parser using **Darwin** address family numbers. On every failure,
/// output is untouched. Success returns 4 or 16 bytes, leaving the tail intact.
pub fn inet_pton(family: i32, input: &[u8], output: &mut [u8]) -> Result<usize, Error> {
    match family {
        AF_INET => {
            let address = inet_pton4(input)?;
            let destination = output.get_mut(..4).ok_or(Error::OutputTooSmall)?;
            destination.copy_from_slice(&address);
            Ok(4)
        }
        AF_INET6 => {
            let address = inet_pton6(input)?;
            let destination = output.get_mut(..16).ok_or(Error::OutputTooSmall)?;
            destination.copy_from_slice(&address);
            Ok(16)
        }
        _ => Err(Error::UnsupportedFamily),
    }
}

fn decimal_octet(value: u8, output: &mut [u8], written: &mut usize) {
    if value >= 100 {
        output[*written] = b'0' + value / 100;
        *written += 1;
        output[*written] = b'0' + (value / 10) % 10;
        *written += 1;
    } else if value >= 10 {
        output[*written] = b'0' + value / 10;
        *written += 1;
    }
    output[*written] = b'0' + value % 10;
    *written += 1;
}

fn format4(input: &[u8; 4], output: &mut [u8]) -> usize {
    let mut written = 0;
    for (index, &value) in input.iter().enumerate() {
        if index != 0 {
            output[written] = b'.';
            written += 1;
        }
        decimal_octet(value, output, &mut written);
    }
    written
}

fn format6(input: &[u8; 16], output: &mut [u8; INET6_ADDRSTRLEN]) -> usize {
    let mut words = [0; 8];
    for (index, word) in words.iter_mut().enumerate() {
        *word = u16::from_be_bytes([input[index * 2], input[index * 2 + 1]]);
    }
    let (mut best_start, mut best_len, mut run_start, mut run_len) = (0, 0, 0, 0);
    for (index, &word) in words.iter().enumerate() {
        if word == 0 {
            if run_len == 0 {
                run_start = index;
            }
            run_len += 1;
            if run_len > best_len {
                best_start = run_start;
                best_len = run_len;
            }
        } else {
            run_len = 0;
        }
    }
    if best_len < 2 {
        best_len = 0;
    }
    let mut written = 0;
    for (index, &word) in words.iter().enumerate() {
        if best_len != 0 && index >= best_start && index < best_start + best_len {
            if index == best_start {
                output[written] = b':';
                written += 1;
            }
            continue;
        }
        if index != 0 {
            output[written] = b':';
            written += 1;
        }
        if index == 6
            && best_start == 0
            && (best_len == 6
                || (best_len == 7 && words[7] != 1)
                || (best_len == 5 && words[5] == 0xffff))
        {
            let ipv4 = [input[12], input[13], input[14], input[15]];
            written += format4(&ipv4, &mut output[written..]);
            break;
        }
        let mut started = false;
        for shift in [12, 8, 4, 0] {
            let nibble = ((word >> shift) & 15) as usize;
            if nibble != 0 || started || shift == 0 {
                output[written] = b"0123456789abcdef"[nibble];
                written += 1;
                started = true;
            }
        }
    }
    if best_len != 0 && best_start + best_len == 8 {
        output[written] = b':';
        written += 1;
    }
    written
}

/// Generic formatter using Darwin address family numbers. Like XNU, zeros the
/// entire destination before validating the family/capacity. Returns text bytes
/// excluding NUL; insufficient capacity returns `OutputTooSmall` with all zeros.
/// Source requires at least 4 or 16 bytes; additional bytes are ignored.
pub fn inet_ntop(family: i32, input: &[u8], output: &mut [u8]) -> Result<usize, Error> {
    output.fill(0);
    let mut text = [0; INET6_ADDRSTRLEN];
    let length = match family {
        AF_INET => {
            let source: &[u8; 4] = input
                .get(..4)
                .ok_or(Error::InputTooShort)?
                .try_into()
                .map_err(|_| Error::InputTooShort)?;
            format4(source, &mut text)
        }
        AF_INET6 => {
            let source: &[u8; 16] = input
                .get(..16)
                .ok_or(Error::InputTooShort)?
                .try_into()
                .map_err(|_| Error::InputTooShort)?;
            format6(source, &mut text)
        }
        _ => return Err(Error::UnsupportedFamily),
    };
    if length >= output.len() {
        return Err(Error::OutputTooSmall);
    }
    output[..length].copy_from_slice(&text[..length]);
    Ok(length)
}

/// Owned, fixed-size replacement for inet_ntoa's shared static buffer.
/// Keeping two results alive cannot overwrite either; no allocation needed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Ipv4Text {
    bytes: [u8; INET_ADDRSTRLEN],
    length: usize,
}
impl Ipv4Text {
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes[..self.length]
    }
    pub fn as_bytes_with_nul(&self) -> &[u8] {
        &self.bytes[..self.length + 1]
    }
    pub fn as_str(&self) -> &str {
        // The private formatter only emits ASCII digits and dots.
        core::str::from_utf8(self.as_bytes()).unwrap()
    }
}

pub fn inet_ntoa(input: [u8; 4]) -> Ipv4Text {
    let mut bytes = [0; INET_ADDRSTRLEN];
    let length = format4(&input, &mut bytes);
    Ipv4Text { bytes, length }
}

/// snprintf-style progress for the reentrant IPv4 formatter.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Formatted {
    /// Actually copied bytes, excluding NUL.
    pub written: usize,
    /// Full text bytes needed, excluding NUL.
    pub required: usize,
}

/// The truncating `inet_ntoa_r` contract, unlike all-or-nothing `inet_ntop`.
/// A nonempty destination is always NUL terminated. Unwritten tail is untouched.
pub fn inet_ntoa_r(input: [u8; 4], output: &mut [u8]) -> Formatted {
    let text = inet_ntoa(input);
    let written = text.length.min(output.len().saturating_sub(1));
    if !output.is_empty() {
        output[..written].copy_from_slice(&text.bytes[..written]);
        output[written] = 0;
    }
    Formatted {
        written,
        required: text.length,
    }
}

#[cfg(test)]
mod tests;
