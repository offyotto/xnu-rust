// Copyright (c) 2000-2014 Apple Inc. All rights reserved.
// SPDX-License-Identifier: APSL-2.0
// Rust translation of the WKdm algorithms in osfmk/{x86_64,arm64}.

//! XNU's dictionary-based page compressor, with bounded, allocation-free APIs.
//!
//! The default library has no C, assembly, allocator or global state. It supports
//! the current three-word header, sparse encoding, zero/single-value convention,
//! checkpoint rejection, and architecture-specific budget behavior. Streams use
//! little-endian words even when this Rust code is built for another host.
//!
//! A zero-byte upstream result means a uniform page, **not** an empty stream.
//! [`Compression::Uniform`] carries the value that the VM caller stores separately.
//! [`decompress`] only accepts actual nonempty compressed streams.

#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]
#![cfg_attr(not(feature = "ffi"), forbid(unsafe_code))]

#[cfg(feature = "ffi")]
pub mod ffi;
mod hash;

pub const PAGE_4K_WORDS: usize = 1024;
pub const PAGE_16K_WORDS: usize = 4096;
pub const SPARSE_MAGIC: u32 = 17185;

/// Selects both the page size and the upstream compression-policy conventions.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Profile {
    X86_64_4K,
    Arm64_4K,
    Arm64_16K,
}

impl Profile {
    pub const fn words(self) -> usize {
        match self {
            Self::X86_64_4K | Self::Arm64_4K => PAGE_4K_WORDS,
            Self::Arm64_16K => PAGE_16K_WORDS,
        }
    }
    pub const fn page_bytes(self) -> usize {
        self.words() * 4
    }
    /// The original scratch layout, but without alignment requirements.
    pub const fn scratch_bytes(self) -> usize {
        self.page_bytes()
    }
    pub const fn header_and_tags_bytes(self) -> usize {
        12 + self.words() / 4
    }
    /// Safe destination capacity for every representable standard stream.
    pub const fn max_encoded_bytes(self) -> usize {
        self.header_and_tags_bytes() + self.page_bytes()
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Compression {
    /// No output bytes were written. The caller records this value separately.
    Uniform(u32),
    /// The first `bytes` of the output slice contain a complete stream.
    Encoded { bytes: usize, format: Format },
}

impl Compression {
    /// The legacy C ABI return value; a uniform page has no compressed stream.
    pub const fn upstream_size(self) -> i32 {
        match self {
            Self::Uniform(_) => 0,
            Self::Encoded { bytes, .. } => bytes as i32,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Format {
    Dictionary,
    Sparse,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CompressError {
    WrongPageLength,
    ScratchTooSmall,
    /// The bounded API does not accept budgets outside a signed 32-bit range.
    InvalidBudget,
    BudgetExhausted,
    /// The original early-abort estimate rejected the page regardless of budget.
    CheckpointRejected,
    OutputTooSmall {
        needed: usize,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DecodeError {
    WrongPageLength,
    Truncated,
    InvalidBoundaries,
    InconsistentSections,
    InvalidSparseLength,
    InvalidSparseOffset,
}

#[inline(always)]
fn dictionary_index(word: u32) -> usize {
    hash::HASH[((word >> 10) & 255) as usize] as usize
}

#[inline(always)]
fn read_word(bytes: &[u8], offset: usize) -> u32 {
    // Decoder/encoder callers establish a complete four-byte word first.
    let s = &bytes[offset..offset + 4];
    u32::from_le_bytes([s[0], s[1], s[2], s[3]])
}

#[inline(always)]
fn write_word(bytes: &mut [u8], offset: usize, word: u32) {
    let b = word.to_le_bytes();
    let dst = &mut bytes[offset..offset + 4];
    dst[0] = b[0];
    dst[1] = b[1];
    dst[2] = b[2];
    dst[3] = b[3];
}

#[inline]
fn estimated_payload(misses: usize, hits: usize, partial: usize) -> usize {
    // Preserve the original integer approximation, not a rounded division.
    misses * 4 + hits / 2 + ((partial * 2 * 1365) >> 11)
}

/// Compress one 4K or 16K page using the exact selected upstream policy.
///
/// `scratch` needs [`Profile::scratch_bytes`] bytes. `output` only needs to fit
/// the successful representation; [`Profile::max_encoded_bytes`] is sufficient
/// for any stream. `budget` is separate from buffer capacity, as in XNU.
///
/// On errors or uniform pages, `output` is unchanged. The scratch contents are
/// unspecified on return. Unlike the assembly ABI, no alignment is required.
/// The checkpoint can reject a page that another compressor could compress.
pub fn compress(
    input: &[u32],
    output: &mut [u8],
    scratch: &mut [u8],
    budget: u32,
    profile: Profile,
) -> Result<Compression, CompressError> {
    let words = profile.words();
    if input.len() != words {
        return Err(CompressError::WrongPageLength);
    }
    if scratch.len() < profile.scratch_bytes() {
        return Err(CompressError::ScratchTooSmall);
    }
    if budget > i32::MAX as u32 {
        return Err(CompressError::InvalidBudget);
    }
    let base = profile.header_and_tags_bytes();
    let mut remaining = i64::from(budget) - base as i64;
    // ARM64 has no initial <= 0 check. In particular its zero-page convention
    // succeeds even with a zero budget; the x86_64 implementation rejects it.
    if profile == Profile::X86_64_4K && remaining <= 0 {
        return Err(CompressError::BudgetExhausted);
    }
    let (tags, rest) = scratch[..words * 4].split_at_mut(words);
    let (positions, lows) = rest.split_at_mut(words);
    let mut dictionary = [0u32; 16];
    let mut misses = 0;
    let mut hits = 0;
    let mut partial = 0;
    let scale = words / PAGE_4K_WORDS;
    let checkpoint = 104 * scale;

    // Split around the early-abort checkpoint so the hot tail loop has no checkpoint branch.
    let (head_in, tail_in) = input.split_at(checkpoint);
    let (head_tags, tail_tags) = tags.split_at_mut(checkpoint);
    for (dst_tag, &word) in head_tags.iter_mut().zip(head_in.iter()) {
        let tag;
        if word == 0 {
            tag = 0;
        } else {
            let slot = dictionary_index(word);
            let old = dictionary[slot];
            if word == old {
                tag = 3;
                positions[hits] = slot as u8;
                hits += 1;
            } else if (word ^ old) >> 10 == 0 {
                tag = 1;
                positions[hits] = slot as u8;
                hits += 1;
                let lb = ((word & 1023) as u16).to_le_bytes();
                lows[partial * 2] = lb[0];
                lows[partial * 2 + 1] = lb[1];
                partial += 1;
                dictionary[slot] = word;
            } else {
                remaining -= 4;
                if remaining <= 0 {
                    return Err(CompressError::BudgetExhausted);
                }
                tag = 2;
                misses += 1;
                dictionary[slot] = word;
            }
        }
        *dst_tag = tag;
    }
    if estimated_payload(misses, hits, partial) > 400 * scale {
        return Err(CompressError::CheckpointRejected);
    }
    for (dst_tag, &word) in tail_tags.iter_mut().zip(tail_in.iter()) {
        let tag;
        if word == 0 {
            tag = 0;
        } else {
            let slot = dictionary_index(word);
            let old = dictionary[slot];
            if word == old {
                tag = 3;
                positions[hits] = slot as u8;
                hits += 1;
            } else if (word ^ old) >> 10 == 0 {
                tag = 1;
                positions[hits] = slot as u8;
                hits += 1;
                let lb = ((word & 1023) as u16).to_le_bytes();
                lows[partial * 2] = lb[0];
                lows[partial * 2 + 1] = lb[1];
                partial += 1;
                dictionary[slot] = word;
            } else {
                remaining -= 4;
                if remaining <= 0 {
                    return Err(CompressError::BudgetExhausted);
                }
                tag = 2;
                misses += 1;
                dictionary[slot] = word;
            }
        }
        *dst_tag = tag;
    }

    if (misses == 0 && hits == 0)
        || (partial == 0 && hits == words - 1 && misses == 1 && tags[0] == 2)
        || (partial == 1 && hits == words && tags[0] == 1)
    {
        return Ok(Compression::Uniform(input[0]));
    }

    let sparse_bytes = 4 + 6 * (misses + hits);
    if sparse_bytes <= base + estimated_payload(misses, hits, partial) {
        if sparse_bytes > budget as usize {
            return Err(CompressError::BudgetExhausted);
        }
        if output.len() < sparse_bytes {
            return Err(CompressError::OutputTooSmall {
                needed: sparse_bytes,
            });
        }
        write_word(output, 0, SPARSE_MAGIC);
        let mut next = 4;
        for (index, &word) in input.iter().enumerate() {
            if word != 0 {
                write_word(output, next, word);
                output[next + 4..next + 6].copy_from_slice(&((index * 4) as u16).to_le_bytes());
                next += 6;
            }
        }
        return Ok(Compression::Encoded {
            bytes: sparse_bytes,
            format: Format::Sparse,
        });
    }

    let qpos_start = base / 4 + misses;
    let low_start = qpos_start + hits.div_ceil(8);
    let end = low_start + partial.div_ceil(3);
    remaining -= (hits.div_ceil(8) * 4) as i64;
    if remaining < 0 {
        return Err(CompressError::BudgetExhausted);
    }
    if partial != 0 {
        remaining -= (partial.div_ceil(3) * 4) as i64;
        if remaining <= 0 {
            return Err(CompressError::BudgetExhausted);
        }
    }
    let bytes = end * 4;
    if output.len() < bytes {
        return Err(CompressError::OutputTooSmall { needed: bytes });
    }
    write_word(output, 0, qpos_start as u32);
    write_word(output, 4, low_start as u32);
    write_word(output, 8, end as u32);

    // Tag/index order is byte-lane interleaved, not consecutive bit fields.
    for (dst, c) in output[12..base]
        .chunks_exact_mut(4)
        .zip(tags.chunks_exact(16))
    {
        dst[0] = c[0] | (c[4] << 2) | (c[8] << 4) | (c[12] << 6);
        dst[1] = c[1] | (c[5] << 2) | (c[9] << 4) | (c[13] << 6);
        dst[2] = c[2] | (c[6] << 2) | (c[10] << 4) | (c[14] << 6);
        dst[3] = c[3] | (c[7] << 2) | (c[11] << 4) | (c[15] << 6);
    }
    let mut next = base;
    for (&tag, &word) in tags.iter().zip(input.iter()) {
        if tag == 2 {
            write_word(output, next, word);
            next += 4;
        }
    }
    let qpos_chunks = positions[..hits].chunks_exact(8);
    let qpos_rem = qpos_chunks.remainder();
    let mut qpos_off = qpos_start * 4;
    for c in qpos_chunks {
        let dst = &mut output[qpos_off..qpos_off + 4];
        dst[0] = c[0] | (c[4] << 4);
        dst[1] = c[1] | (c[5] << 4);
        dst[2] = c[2] | (c[6] << 4);
        dst[3] = c[3] | (c[7] << 4);
        qpos_off += 4;
    }
    if !qpos_rem.is_empty() {
        let mut packed = 0u32;
        for (index, &slot) in qpos_rem.iter().enumerate() {
            packed |= u32::from(slot) << (8 * (index & 3) + 4 * (index >> 2));
        }
        write_word(output, qpos_off, packed);
    }
    let low_chunks = lows[..partial * 2].chunks_exact(6);
    let low_rem = low_chunks.remainder();
    let mut low_off = low_start * 4;
    for c in low_chunks {
        let l0 = u32::from(u16::from_le_bytes([c[0], c[1]]));
        let l1 = u32::from(u16::from_le_bytes([c[2], c[3]]));
        let l2 = u32::from(u16::from_le_bytes([c[4], c[5]]));
        write_word(output, low_off, l0 | (l1 << 10) | (l2 << 20));
        low_off += 4;
    }
    if !low_rem.is_empty() {
        let mut packed = u32::from(u16::from_le_bytes([low_rem[0], low_rem[1]]));
        if low_rem.len() >= 4 {
            packed |= u32::from(u16::from_le_bytes([low_rem[2], low_rem[3]])) << 10;
        }
        write_word(output, low_off, packed);
    }
    Ok(Compression::Encoded {
        bytes,
        format: Format::Dictionary,
    })
}

/// Decode one complete WKdm stream into exactly one page.
///
/// Validates section bounds and counts before modifying `output`. Sparse
/// records must have in-page, word-aligned byte offsets. Nonzero padding bits
/// are ignored as by the upstream decoders. Uniform pages are stored separately
/// by XNU and must be restored by filling the page with the recorded value.
///
/// The scratch-free decoder never reads beyond the supplied compressed slice.
/// `profile` determines the page size; both architectures use the same format.
pub fn decompress(
    input: &[u8],
    output: &mut [u32],
    profile: Profile,
) -> Result<Format, DecodeError> {
    if output.len() != profile.words() {
        return Err(DecodeError::WrongPageLength);
    }
    if input.len() < 4 {
        return Err(DecodeError::Truncated);
    }
    if read_word(input, 0) == SPARSE_MAGIC {
        if input.len() <= 4 || !(input.len() - 4).is_multiple_of(6) {
            return Err(DecodeError::InvalidSparseLength);
        }
        for record in input[4..].chunks_exact(6) {
            let offset = u16::from_le_bytes([record[4], record[5]]) as usize;
            if offset >= profile.page_bytes() || !offset.is_multiple_of(4) {
                return Err(DecodeError::InvalidSparseOffset);
            }
        }
        output.fill(0);
        for record in input[4..].chunks_exact(6) {
            let index = u16::from_le_bytes([record[4], record[5]]) as usize / 4;
            output[index] = read_word(record, 0);
        }
        return Ok(Format::Sparse);
    }
    let base = profile.header_and_tags_bytes();
    if input.len() < base {
        return Err(DecodeError::Truncated);
    }
    let qpos_start = read_word(input, 0) as usize;
    let low_start = read_word(input, 4) as usize;
    let end = read_word(input, 8) as usize;
    if !input.len().is_multiple_of(4)
        || qpos_start < base / 4
        || qpos_start > low_start
        || low_start > end
        || end != input.len() / 4
    {
        return Err(DecodeError::InvalidBoundaries);
    }
    // Branchless SWAR count of all 16 two-bit tags per 32-bit tag word.
    let mut misses = 0usize;
    let mut hits = 0usize;
    let mut partial = 0usize;
    let tag_bytes = &input[12..base];
    for c in tag_bytes.chunks_exact(4) {
        let w = u32::from_le_bytes([c[0], c[1], c[2], c[3]]);
        let lo = w & 0x5555_5555;
        let hi = (w >> 1) & 0x5555_5555;
        hits += lo.count_ones() as usize;
        partial += (lo & !hi).count_ones() as usize;
        misses += (hi & !lo).count_ones() as usize;
    }
    if qpos_start - base / 4 != misses
        || low_start - qpos_start != hits.div_ceil(8)
        || end - low_start != partial.div_ceil(3)
    {
        return Err(DecodeError::InconsistentSections);
    }
    let mut dictionary = [0u32; 16];
    let mut full_off = base;
    let mut qpos_off = qpos_start * 4;
    let mut qpos_bytes = [0u8; 4];
    let mut qpos_sub = 8usize;
    let mut low_off = low_start * 4;
    let mut low_word = 0u32;
    let mut low_rem = 0usize;

    for (tb, out_chunk) in tag_bytes.chunks_exact(4).zip(output.chunks_exact_mut(16)) {
        for (j, word) in out_chunk.iter_mut().enumerate() {
            let tag = (tb[j & 3] >> ((j >> 2) << 1)) & 3;
            *word = match tag {
                0 => 0,
                2 => {
                    let full = read_word(input, full_off);
                    full_off += 4;
                    dictionary[dictionary_index(full)] = full;
                    full
                }
                _ => {
                    if qpos_sub == 8 {
                        let s = &input[qpos_off..qpos_off + 4];
                        qpos_bytes = [s[0], s[1], s[2], s[3]];
                        qpos_off += 4;
                        qpos_sub = 0;
                    }
                    let slot = ((qpos_bytes[qpos_sub & 3] >> ((qpos_sub >> 2) << 2)) & 15) as usize;
                    qpos_sub += 1;
                    if tag == 1 {
                        if low_rem == 0 {
                            low_word = read_word(input, low_off);
                            low_off += 4;
                            low_rem = 3;
                        }
                        let low = low_word & 1023;
                        low_word >>= 10;
                        low_rem -= 1;
                        dictionary[slot] = (dictionary[slot] & !1023) | low;
                    }
                    dictionary[slot]
                }
            };
        }
    }
    Ok(Format::Dictionary)
}
