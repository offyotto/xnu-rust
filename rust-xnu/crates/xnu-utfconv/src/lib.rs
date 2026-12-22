/*
 * Copyright (c) 2000-2005 Apple Computer, Inc. All rights reserved.
 *
 * @APPLE_OSREFERENCE_LICENSE_HEADER_START@
 *
 * This file contains Original Code and/or Modifications of Original Code
 * as defined in and that are subject to the Apple Public Source License
 * Version 2.0 (the 'License'). You may not use this file except in
 * compliance with the License. The rights granted to you under the License
 * may not be used to create, or enable the creation or redistribution of,
 * unlawful or unlicensed copies of an Apple operating system, or to
 * circumvent, violate, or enable the circumvention or violation of, any
 * terms of an Apple operating system software license agreement.
 *
 * Please obtain a copy of the License at
 * http://www.opensource.apple.com/apsl/ and read it before using this file.
 *
 * The Original Code and all software distributed under the License are
 * distributed on an 'AS IS' basis, WITHOUT WARRANTY OF ANY KIND, EITHER
 * EXPRESS OR IMPLIED, AND APPLE HEREBY DISCLAIMS ALL SUCH WARRANTIES,
 * INCLUDING WITHOUT LIMITATION, ANY WARRANTIES OF MERCHANTABILITY,
 * FITNESS FOR A PARTICULAR PURPOSE, QUIET ENJOYMENT OR NON-INFRINGEMENT.
 * Please see the License for the specific language governing rights and
 * limitations under the License.
 *
 * @APPLE_OSREFERENCE_LICENSE_HEADER_END@
 */

//! Allocation-free translation of XNU's VFS Unicode 3.2 filename conversions.
//!
//! These are **legacy filesystem transformations**, not interchangeable with
//! modern Unicode NFC/NFD. They retain the pinned XNU decomposition exclusions,
//! slash/visible-NUL mapping, SFM mapping, stop-at-NUL decoding, and historical
//! partial-output semantics. In particular, [`utf8_encodelen`] is a legacy
//! estimate, not a guarantee for arbitrary (unpaired) UTF-16 surrogates or SFM.
//!
//! All capacities derive from slices. Lengths in [`Conversion`] are bytes,
//! including for UTF-16 output, matching `bsd/sys/utfconv.h`. No heap, system
//! calls, unsafe code, C runtime, or Unicode dependency is required. Caller-owned
//! scratch replaces `kalloc_data` in [`utf8_normalizestr`].
#![no_std]
#![forbid(unsafe_code)]

mod tables;
use tables::*;

/// Interpret/write UTF-16 units with their bytes reversed.
pub const UTF_REVERSE_ENDIAN: u32 = 0x0001;
/// Suppress the UTF-8 output terminator.
pub const UTF_NO_NULL_TERM: u32 = 0x0002;
/// Apply pinned filesystem decomposition.
pub const UTF_DECOMPOSED: u32 = 0x0004;
/// Apply pinned filesystem pairwise precomposition.
pub const UTF_PRECOMPOSED: u32 = 0x0008;
/// Replace each illegal input byte with `%XX` (uppercase hexadecimal).
pub const UTF_ESCAPE_ILLEGAL: u32 = 0x0010;
/// Translate the Services for Macintosh private-use filename encoding.
pub const UTF_SFM_CONVERSIONS: u32 = 0x0020;
/// Use big-endian UTF-16, irrespective of the target's native byte order.
pub const UTF_BIG_ENDIAN: u32 = if cfg!(target_endian = "big") {
    0
} else {
    UTF_REVERSE_ENDIAN
};
/// Use little-endian UTF-16, irrespective of the target's native byte order.
pub const UTF_LITTLE_ENDIAN: u32 = if cfg!(target_endian = "little") {
    0
} else {
    UTF_REVERSE_ENDIAN
};
/// XNU MAXPATHLEN used by non-ASCII normalization (not pure ASCII fast paths).
pub const MAX_PATH_LEN: usize = 1024;

/// Portable error names with XNU/Darwin errno values, not the host libc's errno.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(i32)]
pub enum Error {
    /// Illegal input or invalid normalization flags (EINVAL).
    Invalid = 22,
    /// Output/scratch capacity exhausted or non-ASCII path too long (ENAMETOOLONG).
    NameTooLong = 63,
}

/// Partial progress remains available on failure; `written` never includes NUL.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Conversion {
    /// Bytes of output, even for the UTF-16 decoder.
    pub written: usize,
    /// No error on success. Earlier valid output is retained on error.
    pub error: Option<Error>,
}

impl Conversion {
    const fn new(written: usize, error: Option<Error>) -> Self {
        Self { written, error }
    }

    /// XNU-compatible status value: zero, EINVAL (22), or ENAMETOOLONG (63).
    pub const fn errno(self) -> i32 {
        match self.error {
            None => 0,
            Some(error) => error as i32,
        }
    }
}

/// Output storage used by the conversion engines. Implementations must retain
/// writes and enforce their own bounds. The engines only read a previously
/// written index, allowing an FFI adapter to track initialized storage without
/// forming references to uninitialized C output buffers.
///
/// The existing slice APIs remain the ordinary interface. This trait exists for
/// kernel adapters, which can also preserve untouched output tails exactly.
pub trait Output<T: Copy> {
    /// Number of writable elements, not bytes.
    fn capacity(&self) -> usize;
    /// Store an element at a checked index.
    fn write(&mut self, index: usize, value: T);
    /// Read an index initialized by an earlier `write` in the same operation.
    fn read(&self, index: usize) -> T;
    /// Store a contiguous slice starting at `index`. Default delegates to [`Self::write`].
    #[inline]
    fn write_slice(&mut self, index: usize, values: &[T]) {
        for (offset, &value) in values.iter().enumerate() {
            self.write(index + offset, value);
        }
    }
}

impl<T: Copy> Output<T> for [T] {
    #[inline(always)]
    fn capacity(&self) -> usize {
        self.len()
    }
    #[inline(always)]
    fn write(&mut self, index: usize, value: T) {
        self[index] = value;
    }
    #[inline(always)]
    fn read(&self, index: usize) -> T {
        self[index]
    }
    #[inline(always)]
    fn write_slice(&mut self, index: usize, values: &[T]) {
        self[index..index + values.len()].copy_from_slice(values);
    }
}

/// Mark the bytes that are zero or not ASCII with their top bit. Bytes above the
/// lowest marked one can be marked wrongly, because the subtraction borrows.
#[inline(always)]
fn special_bytes(word: u64) -> u64 {
    (word | word.wrapping_sub(0x0101_0101_0101_0101)) & 0x8080_8080_8080_8080
}

/// Zero-extend eight bytes, two words at a time rather than unit by unit.
#[inline(always)]
fn widen(bytes: [u8; 8]) -> [u16; 8] {
    let word = u64::from_le_bytes(bytes);
    let [low, high] = [word & 0xffff_ffff, word >> 32].map(|half| {
        let pairs = (half | half << 16) & 0x0000_ffff_0000_ffff;
        (pairs | pairs << 8) & 0x00ff_00ff_00ff_00ff
    });
    let unit = |half: u64, index: u32| (half >> (16 * index)) as u16;
    [
        unit(low, 0),
        unit(low, 1),
        unit(low, 2),
        unit(low, 3),
        unit(high, 0),
        unit(high, 1),
        unit(high, 2),
        unit(high, 3),
    ]
}

/// ASCII bytes to pass one at a time before trying eight at once again. Without
/// this, text that switches between scripts pays for a failed try each time.
const WIDE_RETRY: usize = 8;

const ALT_NULL: u16 = 0x2400;
const HANGUL_SBASE: u16 = 0xac00;
const HANGUL_LBASE: u16 = 0x1100;
const HANGUL_VBASE: u16 = 0x1161;
const HANGUL_TBASE: u16 = 0x11a7;
const HANGUL_SCOUNT: u16 = 11172;
const HANGUL_LCOUNT: u16 = 19;
const HANGUL_VCOUNT: u16 = 21;
const HANGUL_TCOUNT: u16 = 28;
const HANGUL_NCOUNT: u16 = HANGUL_VCOUNT * HANGUL_TCOUNT;
const HEX: &[u8; 16] = b"0123456789ABCDEF";

#[inline(always)]
fn bitmap_contains(bitmap: &[u8], character: u16) -> bool {
    match bitmap[usize::from(character >> 8)] {
        0 => false,
        255 => true,
        page => {
            let index = 256 + (usize::from(page) - 1) * 32 + usize::from(character & 255) / 8;
            bitmap[index] & (1 << (character % 8)) != 0
        }
    }
}

/// True for the pinned combining-character set, including Hangul Jamo.
#[inline]
pub fn unicode_combinable(character: u16) -> bool {
    character >= 0x0300 && bitmap_contains(&COMBINING, character)
}

/// XNU's deliberately spelled `decomposeable` predicate, Unicode 3.2.
#[inline]
pub fn unicode_decomposeable(character: u16) -> bool {
    character >= 0x00c0 && bitmap_contains(&DECOMPOSABLE, character)
}

fn combining_class(character: u16) -> u8 {
    let page = COMBINING_PROPERTY[usize::from(character >> 8)];
    if page == 0 {
        0
    } else {
        COMBINING_PROPERTY[usize::from(page) * 256 + usize::from(character & 255)]
    }
}

// Sorted tables store (key, value) pairs. Native integer access avoids the C
// implementation's pointer casting and is independent of alignment/endianness.
fn lookup16(table: &[u16], key: u16) -> u16 {
    let (mut lo, mut hi) = (0, table.len() / 2);
    while lo < hi {
        let middle = lo + (hi - lo) / 2;
        match key.cmp(&table[middle * 2]) {
            core::cmp::Ordering::Less => hi = middle,
            core::cmp::Ordering::Greater => lo = middle + 1,
            core::cmp::Ordering::Equal => return table[middle * 2 + 1],
        }
    }
    0
}

fn lookup32(table: &[u32], key: u16) -> u32 {
    let (mut lo, mut hi) = (0, table.len() / 2);
    while lo < hi {
        let middle = lo + (hi - lo) / 2;
        match u32::from(key).cmp(&table[middle * 2]) {
            core::cmp::Ordering::Less => hi = middle,
            core::cmp::Ordering::Greater => lo = middle + 1,
            core::cmp::Ordering::Equal => return table[middle * 2 + 1],
        }
    }
    0
}

fn recursive_decompose(character: u16, converted: &mut [u16]) -> usize {
    let value = lookup16(&DECOMPOSITION, character);
    let length = usize::from((value >> 12) & 7);
    let first = value & 0x0fff;
    let singleton = [first];
    let mapping = if length == 1 {
        &singleton[..]
    } else {
        &MULTIPLE_DECOMPOSITION[usize::from(first)..usize::from(first) + length]
    };
    if value & (1 << 15) != 0 {
        let used = recursive_decompose(mapping[0], converted);
        if used == 0 {
            return 0;
        }
        converted[used..used + length - 1].copy_from_slice(&mapping[1..]);
        used + length - 1
    } else {
        converted[..length].copy_from_slice(mapping);
        length
    }
}

fn decompose(character: u16, converted: &mut [u16; 8]) -> usize {
    if (HANGUL_SBASE..=HANGUL_SBASE + HANGUL_SCOUNT).contains(&character) {
        let syllable = character - HANGUL_SBASE;
        converted[0] = syllable / HANGUL_NCOUNT + HANGUL_LBASE;
        converted[1] = (syllable % HANGUL_NCOUNT) / HANGUL_TCOUNT + HANGUL_VBASE;
        if !syllable.is_multiple_of(HANGUL_TCOUNT) {
            converted[2] = syllable % HANGUL_TCOUNT + HANGUL_TBASE;
            3
        } else {
            2
        }
    } else {
        recursive_decompose(character, converted)
    }
}

fn combine(base: u16, combining: u16) -> u16 {
    if (HANGUL_VBASE..HANGUL_TBASE + HANGUL_TCOUNT).contains(&combining) {
        if combining < HANGUL_VBASE + HANGUL_VCOUNT
            && (HANGUL_LBASE..HANGUL_LBASE + HANGUL_LCOUNT).contains(&base)
        {
            return HANGUL_SBASE
                + (base - HANGUL_LBASE) * HANGUL_NCOUNT
                + (combining - HANGUL_VBASE) * HANGUL_TCOUNT;
        }
        if combining > HANGUL_TBASE && (HANGUL_SBASE..HANGUL_SBASE + HANGUL_SCOUNT).contains(&base)
        {
            return if (base - HANGUL_SBASE).is_multiple_of(HANGUL_TCOUNT) {
                base + (combining - HANGUL_TBASE)
            } else {
                0
            };
        }
    }
    let mapping = lookup32(&PRECOMP_SOURCE, combining);
    let length = (mapping >> 16) as usize;
    let offset = (mapping & 0xffff) as usize * 2;
    lookup16(&PRECOMP_DESTINATION[offset..offset + length * 2], base)
}

#[inline(never)]
fn priority_sort<O: Output<u16> + ?Sized>(output: &mut O, start: usize, end: usize) {
    // Stable bubble sort exactly matches the original's class-zero barriers.
    if end - start < 2 {
        return;
    }
    loop {
        let mut changes = false;
        let mut p2 = combining_class(output.read(start));
        for index in start + 1..end {
            let p1 = p2;
            p2 = combining_class(output.read(index));
            if p1 > p2 && p2 != 0 {
                let previous = output.read(index - 1);
                let current = output.read(index);
                output.write(index - 1, current);
                output.write(index, previous);
                p2 = p1;
                changes = true;
            }
        }
        if !changes {
            return;
        }
    }
}

#[inline(always)]
fn push<O: Output<u16> + ?Sized>(
    character: u16,
    output: &mut O,
    written: &mut usize,
    combining: &mut usize,
) {
    if unicode_combinable(character) {
        *combining += 1;
    } else if *combining > 0 {
        if *combining > 1 {
            priority_sort(output, *written - *combining, *written);
        }
        *combining = 0;
    }
    output.write(*written, character);
    *written += 1;
}

fn sfm_to_ucs(character: u16) -> u16 {
    const SPECIAL: &[u8; 10] = b"\"*:<>?\\| .";
    match character {
        0xf000..=0xf01f => character & 0x1f,
        0xf020..=0xf029 => u16::from(SPECIAL[usize::from(character - 0xf020)]),
        _ => character,
    }
}

fn ucs_to_sfm(character: u16, last: bool) -> u16 {
    if last {
        match character {
            0x20 => return 0xf028,
            0x2e => return 0xf029,
            _ => {}
        }
    }
    match character {
        0x00..=0x1f => character | 0xf000,
        0x22 => 0xf020,
        0x2a => 0xf021,
        0x2f | 0x3a => 0xf022,
        0x3c => 0xf023,
        0x3e => 0xf024,
        0x3f => 0xf025,
        0x5c => 0xf026,
        0x7c => 0xf027,
        _ => character,
    }
}

fn swap_if(character: u16, flags: u32) -> u16 {
    if flags & UTF_REVERSE_ENDIAN != 0 {
        character.swap_bytes()
    } else {
        character
    }
}

fn legacy_length(character: u16) -> usize {
    if character < 0x80 {
        1
    } else if character < 0x800 || character & 0xf800 == 0xd800 {
        2
    } else {
        3
    }
}

/// Calculate XNU's historical encoding estimate, excluding the terminator.
///
/// `UTF_PRECOMPOSED` and `UTF_SFM_CONVERSIONS` are ignored, as in XNU. A lone
/// surrogate counts as two bytes, although the encoder emits three. Allocate
/// conservatively or handle `NameTooLong`, rather than treating this estimate
/// as validation. All input units are processed, including embedded NULs.
pub fn utf8_encodelen(input: &[u16], altslash: u16, flags: u32) -> usize {
    let mut length = 0;
    let mut sequence = [0; 8];
    for &unit in input {
        let character = swap_if(unit, flags);
        if character == b'/' as u16 {
            length += legacy_length(if altslash == 0 { b'_' as u16 } else { altslash });
        } else if character == 0 {
            length += legacy_length(ALT_NULL);
        } else if flags & UTF_DECOMPOSED != 0 && unicode_decomposeable(character) {
            let count = decompose(character, &mut sequence);
            length += sequence[..count]
                .iter()
                .copied()
                .map(legacy_length)
                .sum::<usize>();
        } else {
            length += legacy_length(character);
        }
    }
    length
}

/// Encode UTF-16 units, preserving legacy filename and partial-output behavior.
///
/// Slash without an `altslash` is replaced by `_` and returns `Invalid` after
/// continuing; `0` becomes U+2400. Unpaired surrogates retain the legacy three
/// byte encoding (not valid scalar UTF-8). U+FFFE/U+FFFF stop conversion.
/// A requested terminator is written whenever the output slice is nonempty.
/// An empty output with a requested terminator safely returns `NameTooLong`.
pub fn utf8_encodestr(input: &[u16], output: &mut [u8], altslash: u16, flags: u32) -> Conversion {
    utf8_encodestr_into(input, output, altslash, flags)
}

#[inline(always)]
fn two_bytes(character: u16) -> [u8; 2] {
    [
        0xc0 | (character >> 6) as u8,
        0x80 | (character & 0x3f) as u8,
    ]
}

#[inline(always)]
fn three_bytes(character: u16) -> [u8; 3] {
    [
        0xe0 | (character >> 12) as u8,
        0x80 | (character >> 6 & 0x3f) as u8,
        0x80 | (character & 0x3f) as u8,
    ]
}

/// Whether a unit outside ASCII stands for itself under `flags`.
#[inline(always)]
fn plain_unit(unit: u16, flags: u32) -> bool {
    unit & 0xf800 != 0xd800
        && unit < 0xfffe
        && flags & UTF_SFM_CONVERSIONS == 0
        && (flags & UTF_DECOMPOSED == 0 || !unicode_decomposeable(unit))
}

/// Narrow four units to bytes if all are ASCII and none is NUL or a slash.
#[inline(always)]
fn narrow_plain(units: &[u16; 4]) -> Option<[u8; 4]> {
    const EACH: u64 = 0x0001_0001_0001_0001;
    let word = units
        .iter()
        .rev()
        .fold(0, |word, unit| word << 16 | u64::from(*unit));
    // A unit that is zero, or equal to a slash, turns negative here. Borrows only
    // reach further units after that, so they never cause a false match.
    let zero = word.wrapping_sub(EACH);
    let slash = (word ^ (EACH * b'/' as u64)).wrapping_sub(EACH);
    if (word | zero | slash) & (EACH * 0xff80) != 0 {
        return None;
    }
    let pairs = (word | word >> 8) & 0x0000_ffff_0000_ffff;
    Some(((pairs | pairs >> 16) as u32).to_le_bytes())
}

/// Buffer-adapter variant of [`utf8_encodestr`]. Reads no output storage.
pub fn utf8_encodestr_into<O: Output<u8> + ?Sized>(
    input: &[u16],
    output: &mut O,
    altslash: u16,
    flags: u32,
) -> Conversion {
    let nullterm = flags & UTF_NO_NULL_TERM == 0;
    if nullterm && output.capacity() == 0 {
        return Conversion::new(0, Some(Error::NameTooLong));
    }
    let limit = output.capacity() - usize::from(nullterm);
    let mut written = 0;
    let mut error = None;
    let mut next = 0;
    let mut sequence = [0; 8];
    let (mut seq_next, mut seq_len) = (0, 0);
    let native_endian = flags & UTF_REVERSE_ENDIAN == 0;
    let mut wide_from = 0;
    while next < input.len() || seq_next < seq_len {
        if native_endian && seq_next == seq_len {
            // Fast pure-ASCII path (no NUL, no '/', all < 0x80): 4-wide batch + 1-wide tail.
            if next >= wide_from {
                while written + 4 <= limit
                    && let Some(units) = input[next..].first_chunk::<4>()
                    && let Some(bytes) = narrow_plain(units)
                {
                    output.write_slice(written, &bytes);
                    next += 4;
                    written += 4;
                }
                wide_from = next + WIDE_RETRY;
            }
            while next < wide_from
                && let Some(&unit) = input.get(next)
            {
                if unit < 0x80 {
                    if unit == 0 || unit == b'/' as u16 || written == limit {
                        break;
                    }
                    output.write(written, unit as u8);
                    written += 1;
                    next += 1;
                    continue;
                }
                if !plain_unit(unit, flags) || limit - written < 3 {
                    break;
                }
                if unit < 0x800 {
                    output.write_slice(written, &two_bytes(unit));
                    written += 2;
                } else {
                    output.write_slice(written, &three_bytes(unit));
                    written += 3;
                }
                next += 1;
                wide_from = next + WIDE_RETRY;
            }
            if next == wide_from {
                continue;
            }
            if next >= input.len() {
                break;
            }
        }
        let mut character;
        if seq_next < seq_len {
            character = sequence[seq_next];
            seq_next += 1;
        } else {
            character = swap_if(input[next], flags);
            next += 1;
            wide_from = next + WIDE_RETRY;
            if flags & UTF_DECOMPOSED != 0 && unicode_decomposeable(character) {
                seq_len = decompose(character, &mut sequence);
                debug_assert!(seq_len > 0);
                character = sequence[0];
                seq_next = 1;
            }
        }
        if character == b'/' as u16 {
            character = if altslash != 0 {
                altslash
            } else {
                error = Some(Error::Invalid);
                b'_' as u16
            };
        } else if character == 0 {
            character = ALT_NULL;
        }

        if character < 0x80 {
            if written == limit {
                error = Some(Error::NameTooLong);
                break;
            }
            output.write(written, character as u8);
            written += 1;
        } else if character < 0x800 {
            if limit - written < 2 {
                error = Some(Error::NameTooLong);
                break;
            }
            output.write_slice(written, &two_bytes(character));
            written += 2;
        } else {
            if character == 0xfffe || character == 0xffff {
                error = Some(Error::Invalid);
                break;
            }
            // Decomposition data never contains surrogate code units. A pair
            // therefore always comes directly from adjacent input units.
            if (0xd800..=0xdbff).contains(&character) && next < input.len() {
                let low = swap_if(input[next], flags);
                if (0xdc00..=0xdfff).contains(&low) {
                    let pair = ((u32::from(character) - 0xd800) << 10)
                        + (u32::from(low) - 0xdc00)
                        + 0x10000;
                    if limit - written < 4 {
                        error = Some(Error::NameTooLong);
                        break;
                    }
                    let bytes = [
                        0xf0 | (pair >> 18) as u8,
                        0x80 | ((pair >> 12) & 0x3f) as u8,
                        0x80 | ((pair >> 6) & 0x3f) as u8,
                        0x80 | (pair & 0x3f) as u8,
                    ];
                    output.write_slice(written, &bytes);
                    written += 4;
                    next += 1;
                    continue;
                }
            } else if flags & UTF_SFM_CONVERSIONS != 0 {
                character = sfm_to_ucs(character);
                if character < 0x80 {
                    if written == limit {
                        error = Some(Error::NameTooLong);
                        break;
                    }
                    output.write(written, character as u8);
                    written += 1;
                    continue;
                }
            }
            if limit - written < 3 {
                error = Some(Error::NameTooLong);
                break;
            }
            output.write_slice(written, &three_bytes(character));
            written += 3;
        }
    }
    if nullterm {
        output.write(written, 0);
    }
    Conversion::new(written, error)
}

// Parse one non-ASCII sequence without reading outside the declared slice.
// The special XNU rejection of the two BMP noncharacters is preserved.
#[inline(always)]
fn scalar(input: &[u8]) -> Option<(u32, usize)> {
    let bytes = match input.first_chunk::<4>() {
        Some(bytes) => *bytes,
        // Zeros are never continuation bytes, so padding cannot complete one.
        None => [0, 1, 2, 3].map(|index| input.get(index).copied().unwrap_or(0)),
    };
    let word = u32::from_be_bytes(bytes);
    if word & 0xf0c0_c000 == 0xe080_8000 {
        let value = word >> 12 & 0xf000 | word >> 10 & 0x0fc0 | word >> 8 & 0x3f;
        let valid = value >= 0x800 && value & 0xf800 != 0xd800 && value < 0xfffe;
        return valid.then_some((value, 3));
    }
    if word & 0xe0c0_0000 == 0xc080_0000 {
        let value = word >> 18 & 0x07c0 | word >> 16 & 0x3f;
        return (value >= 0x80).then_some((value, 2));
    }
    if word & 0xf8c0_c0c0 == 0xf080_8080 {
        let high = word >> 6 & 0x1c_0000 | word >> 4 & 0x3_f000;
        let value = high | word >> 2 & 0x0fc0 | word & 0x3f;
        return (0x1_0000..=0x10_ffff)
            .contains(&value)
            .then_some((value, 4));
    }
    None
}

/// Decode through the first NUL byte or end of slice. No output terminator.
///
/// Combining runs are sorted even without a normalization flag. Decomposition
/// wins if both normalization flags are set (unlike `utf8_normalizestr`, which
/// rejects that flag combination). A full buffer is detected *before* trying
/// precomposition, matching XNU. A supplementary scalar can leave its high
/// surrogate in the partial output if only one UTF-16 unit fits.
///
/// On errors, the output is neither finally sorted nor byte-swapped, matching
/// the legacy API. Truncated illegal sequences are bounded to the input slice
/// when escaping; no bytes beyond its declared length are consulted.
pub fn utf8_decodestr(input: &[u8], output: &mut [u16], altslash: u16, flags: u32) -> Conversion {
    utf8_decodestr_into(input, output, altslash, flags)
}

/// Buffer-adapter variant of [`utf8_decodestr`]. Only reads initialized output.
pub fn utf8_decodestr_into<O: Output<u16> + ?Sized>(
    input: &[u8],
    output: &mut O,
    altslash: u16,
    flags: u32,
) -> Conversion {
    let mut position = 0;
    let mut written = 0;
    let mut combining = 0;
    let cap = output.capacity();
    let ascii_fast_ok = flags & UTF_SFM_CONVERSIONS == 0 && altslash == 0;
    let mut wide_from = 0;
    loop {
        if position >= wide_from && ascii_fast_ok && combining == 0 {
            while written + 8 <= cap
                && let Some(chunk) = input[position..].first_chunk::<8>()
                && special_bytes(u64::from_le_bytes(*chunk)) == 0
            {
                output.write_slice(written, &widen(*chunk));
                position += 8;
                written += 8;
            }
            wide_from = position + WIDE_RETRY;
        }
        let Some(&byte) = input.get(position) else {
            break;
        };
        if byte == 0 {
            break;
        }
        if written == cap {
            return Conversion::new(written * 2, Some(Error::NameTooLong));
        }
        let mut character;
        if byte < 0x80 {
            position += 1;
            character = if flags & UTF_SFM_CONVERSIONS != 0 {
                ucs_to_sfm(u16::from(byte), position == input.len())
            } else {
                u16::from(byte)
            };
        } else {
            let parsed = scalar(&input[position..]);
            let (value, consumed) = match parsed {
                Some(pair) => pair,
                None => {
                    if flags & UTF_ESCAPE_ILLEGAL == 0 {
                        return Conversion::new(written * 2, Some(Error::Invalid));
                    }
                    if output.capacity() - written < 3 {
                        return Conversion::new(written * 2, Some(Error::NameTooLong));
                    }
                    if combining > 1 {
                        priority_sort(output, written - combining, written);
                    }
                    combining = 0;
                    output.write(written, u16::from(b'%'));
                    output.write(written + 1, u16::from(HEX[usize::from(byte >> 4)]));
                    output.write(written + 2, u16::from(HEX[usize::from(byte & 15)]));
                    written += 3;
                    position += 1;
                    continue;
                }
            };
            position += consumed;
            wide_from = position + WIDE_RETRY;
            if value > 0xffff {
                let offset = value - 0x10000;
                push(
                    (offset >> 10) as u16 + 0xd800,
                    output,
                    &mut written,
                    &mut combining,
                );
                if written == output.capacity() {
                    return Conversion::new(written * 2, Some(Error::NameTooLong));
                }
                output.write(written, (offset & 0x3ff) as u16 + 0xdc00);
                written += 1;
                continue;
            }
            character = value as u16;
            if flags & UTF_DECOMPOSED != 0 {
                if unicode_decomposeable(character) {
                    let mut sequence = [0; 8];
                    let count = decompose(character, &mut sequence);
                    for &unit in &sequence[..count] {
                        if written == output.capacity() {
                            return Conversion::new(written * 2, Some(Error::NameTooLong));
                        }
                        push(unit, output, &mut written, &mut combining);
                    }
                    continue;
                }
            } else if flags & UTF_PRECOMPOSED != 0 && written != 0 && unicode_combinable(character)
            {
                let composite = combine(output.read(written - 1), character);
                if composite != 0 {
                    written -= 1;
                    character = composite;
                }
            }
            if character == ALT_NULL {
                character = 0;
            }
        }
        if character == altslash {
            character = b'/' as u16;
        }
        push(character, output, &mut written, &mut combining);
    }
    if combining > 1 {
        priority_sort(output, written - combining, written);
    }
    if flags & UTF_REVERSE_ENDIAN != 0 {
        for index in 0..written {
            let unit = output.read(index);
            output.write(index, unit.swap_bytes());
        }
    }
    Conversion::new(written * 2, None)
}

/// Validate legacy filename UTF-8 up to the first NUL, without allocating.
/// Unlike `core::str::from_utf8`, XNU rejects U+FFFE/U+FFFF but accepts other
/// noncharacters, and ignores bytes after the first literal NUL.
pub fn utf8_validatestr(input: &[u8]) -> Result<(), Error> {
    let continues = |byte: u8| byte & 0xc0 == 0x80;
    let mut rest = input;
    loop {
        while let Some((chunk, after)) = rest.split_first_chunk::<8>()
            && special_bytes(u64::from_le_bytes(*chunk)) == 0
        {
            rest = after;
        }
        let mut plain = 0;
        while plain < WIDE_RETRY {
            rest = match *rest {
                [] | [0, ..] => return Ok(()),
                [0x01..=0x7f, ref after @ ..] => {
                    plain += 1;
                    after
                }
                [0xc2..=0xdf, second, ref after @ ..] if continues(second) => {
                    plain = 0;
                    after
                }
                [lead @ 0xe0..=0xef, second, third, ref after @ ..]
                    if continues(second) && continues(third) =>
                {
                    let value = u32::from(lead & 15) << 12
                        | u32::from(second & 63) << 6
                        | u32::from(third & 63);
                    if value < 0x800 || value & 0xf800 == 0xd800 || value >= 0xfffe {
                        return Err(Error::Invalid);
                    }
                    plain = 0;
                    after
                }
                _ => {
                    let (_, used) = scalar(rest).ok_or(Error::Invalid)?;
                    plain = 0;
                    rest.get(used..).unwrap_or(&[])
                }
            };
        }
    }
}

/// Required normalization scratch in UTF-16 units (no scratch for all ASCII).
///
/// Returns `Invalid` for unsupported flags, `NameTooLong` for oversized
/// non-ASCII input. This applies XNU's historical `2*inlen`/`3*inlen` **byte**
/// bound, rounded down to whole UTF-16 units. Escape expansion can exhaust this
/// budget even with a larger supplied scratch slice, just as in the legacy API.
pub fn normalization_scratch_len(input: &[u8], flags: u32) -> Result<usize, Error> {
    let allowed = UTF_DECOMPOSED | UTF_PRECOMPOSED | UTF_NO_NULL_TERM | UTF_ESCAPE_ILLEGAL;
    if flags & !allowed != 0 || (flags & (UTF_DECOMPOSED | UTF_PRECOMPOSED)).count_ones() != 1 {
        return Err(Error::Invalid);
    }
    if !input
        .iter()
        .take_while(|&&byte| byte != 0)
        .any(|&byte| byte >= 0x80)
    {
        return Ok(0);
    }
    if input.len() > MAX_PATH_LEN {
        return Err(Error::NameTooLong);
    }
    Ok(if flags & UTF_PRECOMPOSED != 0 {
        input.len()
    } else {
        input.len() * 3 / 2
    })
}

/// Normalize UTF-8 using caller-owned UTF-16 scratch instead of kernel allocation.
///
/// The all-ASCII fast path preserves slash and needs no scratch. The non-ASCII
/// path decodes then encodes the whole input using legacy slash/NUL rules; on a
/// decode failure, the initial ASCII prefix remains in `output`. On encoding
/// success with exactly-full output and a requested terminator, all data bytes
/// are reported and `NameTooLong` is returned. No in-place aliasing is possible
/// through these safe slice arguments.
pub fn utf8_normalizestr(
    input: &[u8],
    output: &mut [u8],
    scratch: &mut [u16],
    flags: u32,
) -> Conversion {
    utf8_normalizestr_into(input, output, scratch, flags)
}

/// Buffer-adapter variant of [`utf8_normalizestr`]. Scratch is initialized Rust
/// storage, while output may be backed by initially uninitialized kernel memory.
pub fn utf8_normalizestr_into<O: Output<u8> + ?Sized>(
    input: &[u8],
    output: &mut O,
    scratch: &mut [u16],
    flags: u32,
) -> Conversion {
    let allowed = UTF_DECOMPOSED | UTF_PRECOMPOSED | UTF_NO_NULL_TERM | UTF_ESCAPE_ILLEGAL;
    if flags & !allowed != 0 || (flags & (UTF_DECOMPOSED | UTF_PRECOMPOSED)).count_ones() != 1 {
        return Conversion::new(0, Some(Error::Invalid));
    }
    let mut written = 0;
    let mut error = None;
    let cap = output.capacity();
    while written + 8 <= cap
        && let Some(chunk) = input[written..].first_chunk::<8>()
        && special_bytes(u64::from_le_bytes(*chunk)) == 0
    {
        output.write_slice(written, chunk);
        written += 8;
    }
    for &byte in &input[written..] {
        if byte == 0 {
            break;
        }
        if written == cap {
            error = Some(Error::NameTooLong);
            break;
        }
        if byte >= 0x80 {
            match normalization_scratch_len(input, flags) {
                Err(reason) => error = Some(reason),
                Ok(needed) if scratch.len() < needed => error = Some(Error::NameTooLong),
                Ok(needed) => {
                    let decoded =
                        utf8_decodestr(input, &mut scratch[..needed], 0, flags & !UTF_NO_NULL_TERM);
                    error = decoded.error;
                    if error.is_none() {
                        let encoded = utf8_encodestr_into(
                            &scratch[..decoded.written / 2],
                            output,
                            0,
                            UTF_NO_NULL_TERM,
                        );
                        written = encoded.written;
                        error = encoded.error;
                    }
                }
            }
            break;
        }
        output.write(written, byte);
        written += 1;
    }
    if flags & UTF_NO_NULL_TERM == 0 {
        if written < output.capacity() {
            output.write(written, 0);
        } else {
            error = Some(Error::NameTooLong);
        }
    }
    Conversion::new(written, error)
}

#[cfg(test)]
mod tests;
