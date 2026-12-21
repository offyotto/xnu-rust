// Copyright (c) 2016-2016 Apple Inc. All rights reserved. See ../NOTICE.
use crate::{BLOCK_SIZE, DISTANCE_BOUND, HASH_ENTRIES, HASH_MULTIPLY, HASH_SHIFT, SAFETY_MARGIN};

/// Original `lz4_hash_entry_t` layout. Read-only snapshots can be used for ABI tests.
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HashEntry {
    pub offset: u32,
    pub word: u32,
}
impl HashEntry {
    const EMPTY: Self = Self {
        offset: 0x8000_0000,
        word: 0,
    };
}

/// 8192 bytes of caller-owned hash scratch, no allocator required.
#[repr(transparent)]
#[derive(Clone)]
pub struct HashTable(pub(crate) [HashEntry; HASH_ENTRIES]);
impl HashTable {
    pub const fn new() -> Self {
        Self([HashEntry::EMPTY; HASH_ENTRIES])
    }
    pub fn reset(&mut self) {
        self.0.fill(HashEntry::EMPTY);
    }
    pub const fn entries(&self) -> &[HashEntry; HASH_ENTRIES] {
        &self.0
    }
}
impl Default for HashTable {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EncodeStop {
    InputComplete,
    FinalLiteralsSkipped,
    OutputFull,
    /// Opt-in original LZ4_EARLY_ABORT policy rejected a block after scanning
    /// position 448 without emitting a match in the current worker call.
    EarlyAbort,
}

/// The upstream build disables early abort unless LZ4_EARLY_ABORT is defined.
/// Rust makes that optional behavior explicit and keeps its counter per session.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct EncodeOptions {
    pub early_abort: bool,
}

/// Only complete instructions are included in these byte counts.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct EncodeProgress {
    pub consumed: usize,
    pub produced: usize,
    pub stop: EncodeStop,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EncodeError {
    /// A block must fit the original 31-bit position domain.
    BlockTooLarge,
    /// Requested input range exceeds the retained immutable source.
    InvalidRange,
    /// The buffer cannot hold a complete raw stream with XNU's margin policy.
    OutputFull,
    EarlyAbort,
    /// An intermediate 2 GiB block left 65536 or more literal bytes.
    TooManyTrailingLiterals,
}

/// Retains the immutable source and scratch across block-worker calls.
///
/// `process` may leave a final literal run unconsumed. Its returned output must
/// be concatenated with later output, not decoded as an independent raw block.
/// A new session resets the table. Immutable source ownership prevents stale
/// hash entries from referring to altered input during a session.
pub struct Encoder<'source, 'scratch> {
    source: &'source [u8],
    table: &'scratch mut HashTable,
    position: usize,
    options: EncodeOptions,
    early_aborts: u32,
}
impl<'source, 'scratch> Encoder<'source, 'scratch> {
    pub fn new(source: &'source [u8], table: &'scratch mut HashTable) -> Self {
        Self::with_options(source, table, EncodeOptions::default())
    }
    pub fn with_options(
        source: &'source [u8],
        table: &'scratch mut HashTable,
        options: EncodeOptions,
    ) -> Self {
        table.reset();
        Self {
            source,
            table,
            position: 0,
            options,
            early_aborts: 0,
        }
    }
    pub const fn early_aborts(&self) -> u32 {
        self.early_aborts
    }
    pub const fn position(&self) -> usize {
        self.position
    }
    pub const fn remaining(&self) -> usize {
        self.source.len() - self.position
    }
    /// Encode at most `input_size` bytes starting at the current source position.
    ///
    /// `skip_final_literals` mirrors `lz4_encode_2gb`; true leaves the final run
    /// unconsumed so another call can extend it. The table can advance while an
    /// output-full call makes no progress, exactly as in the C worker.
    pub fn process(
        &mut self,
        output: &mut [u8],
        input_size: usize,
        skip_final_literals: bool,
    ) -> Result<EncodeProgress, EncodeError> {
        let end = self
            .position
            .checked_add(input_size)
            .ok_or(EncodeError::InvalidRange)?;
        if end > self.source.len() {
            return Err(EncodeError::InvalidRange);
        }
        if end > i32::MAX as usize {
            return Err(EncodeError::BlockTooLarge);
        }
        let progress = block(
            self.source,
            self.position,
            end,
            output,
            self.table,
            skip_final_literals,
            self.options,
        );
        if progress.stop == EncodeStop::EarlyAbort {
            self.early_aborts = self.early_aborts.wrapping_add(1);
        }
        self.position += progress.consumed;
        Ok(progress)
    }
}

/// Encode a complete raw buffer. Empty input returns zero without touching scratch.
///
/// On failure some complete instructions may have been written. Only success
/// yields a complete stream; no output after an error should be submitted to a
/// consumer. Safe code does not perform the original implementation's wild
/// copies into the margin or out-of-range pointer formation.
pub fn encode(
    input: &[u8],
    output: &mut [u8],
    scratch: &mut HashTable,
) -> Result<usize, EncodeError> {
    encode_with_options(input, output, scratch, EncodeOptions::default())
}

/// Complete-buffer encoder with the optional early-abort policy enabled.
pub fn encode_with_options(
    input: &[u8],
    output: &mut [u8],
    scratch: &mut HashTable,
    options: EncodeOptions,
) -> Result<usize, EncodeError> {
    let (mut read, mut written) = (0, 0);
    while read < input.len() {
        let input_size = (input.len() - read).min(BLOCK_SIZE);
        let skip = input_size < input.len() - read;
        let mut encoder = Encoder::with_options(&input[read..], scratch, options);
        let progress = encoder.process(&mut output[written..], input_size, skip)?;
        if progress.stop == EncodeStop::EarlyAbort {
            return Err(EncodeError::EarlyAbort);
        }
        if !skip && progress.consumed < input_size {
            return Err(EncodeError::OutputFull);
        }
        if skip && input_size - progress.consumed >= DISTANCE_BOUND {
            return Err(EncodeError::TooManyTrailingLiterals);
        }
        read += progress.consumed;
        written += progress.produced;
    }
    Ok(written)
}

#[inline(always)]
fn word(input: &[u8], position: usize) -> u32 {
    // Callers establish a complete four-byte match window before reading.
    let s = &input[position..position + 4];
    u32::from_le_bytes([s[0], s[1], s[2], s[3]])
}
#[inline(always)]
fn read_u64(input: &[u8], position: usize) -> u64 {
    let s = &input[position..position + 8];
    u64::from_le_bytes([s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7]])
}
#[inline(always)]
fn hash(value: u32) -> usize {
    (value.wrapping_mul(HASH_MULTIPLY) >> HASH_SHIFT) as usize
}
#[inline(always)]
fn extension_size(length: usize) -> usize {
    length / 255 + 1
}
#[inline]
fn store_extension(output: &mut [u8], position: &mut usize, mut length: usize) {
    while length >= 255 {
        output[*position] = 255;
        *position += 1;
        length -= 255;
    }
    output[*position] = length as u8;
    *position += 1;
}

/// Internal worker also used by the opt-in raw ABI. Caller table entries are
/// checked against the immutable input before trusting a match, so stale scratch
/// cannot fabricate bytes or create an out-of-range access.
pub(crate) fn block(
    input: &[u8],
    start: usize,
    input_end: usize,
    output: &mut [u8],
    table: &mut HashTable,
    skip: bool,
    options: EncodeOptions,
) -> EncodeProgress {
    let (mut source, mut written) = (start, 0usize);
    let output_end = output.len().saturating_sub(SAFETY_MARGIN);
    let search_end = input_end.saturating_sub(SAFETY_MARGIN);
    let mut evaluate_abort = options.early_abort;
    while written < output_end {
        let mut match_begin = source;
        let mut found = None;
        while match_begin < search_end {
            // All four old entries must be read before ANY of the four writes.
            // Colliding hashes are intentionally overwritten in increasing order.
            // SAFETY_MARGIN (128) guarantees match_begin + 8 <= input.len().
            let w64 = read_u64(input, match_begin);
            let words = [
                w64 as u32,
                (w64 >> 8) as u32,
                (w64 >> 16) as u32,
                (w64 >> 24) as u32,
            ];
            let indices = [
                hash(words[0]),
                hash(words[1]),
                hash(words[2]),
                hash(words[3]),
            ];
            let previous = [
                table.0[indices[0]],
                table.0[indices[1]],
                table.0[indices[2]],
                table.0[indices[3]],
            ];
            for i in 0..4 {
                table.0[indices[i]] = HashEntry {
                    offset: (match_begin + i) as u32,
                    word: words[i],
                };
            }
            for i in 0..4 {
                let candidate = previous[i].offset as usize;
                let pos = match_begin + i;
                if words[i] == previous[i].word
                    && candidate < pos
                    && pos - candidate < DISTANCE_BOUND
                    && word(input, candidate) == words[i]
                {
                    found = Some((pos, pos - candidate));
                    break;
                }
            }
            if found.is_some() {
                break;
            }
            if evaluate_abort && match_begin >= 448 {
                if written == 0 {
                    return EncodeProgress {
                        consumed: source - start,
                        produced: written,
                        stop: EncodeStop::EarlyAbort,
                    };
                }
                evaluate_abort = false;
            }
            match_begin += 4;
        }
        let Some((mut match_begin, distance)) = found else {
            if skip {
                return EncodeProgress {
                    consumed: source - start,
                    produced: written,
                    stop: EncodeStop::FinalLiteralsSkipped,
                };
            }
            let length = input_end - source;
            let extra = if length < 15 {
                0
            } else {
                extension_size(length - 15)
            };
            let next = written + 1 + extra + length;
            // Upstream keeps the margin for >=15 final literals, but not short ones.
            if next > output.len() || (length >= 15 && next >= output_end) {
                break;
            }
            output[written] = (length.min(15) as u8) << 4;
            written += 1;
            if length >= 15 {
                store_extension(output, &mut written, length - 15);
            }
            output[written..written + length].copy_from_slice(&input[source..input_end]);
            written += length;
            return EncodeProgress {
                consumed: input_end - start,
                produced: written,
                stop: EncodeStop::InputComplete,
            };
        };
        let mut match_end = match_begin + 4;
        while match_end < search_end {
            // 32-byte expansion granularity via four 64-bit XOR + trailing_zeros checks.
            // SAFETY_MARGIN (128) guarantees match_end + 32 <= input.len().
            let mut matched_full_32 = true;
            for step in [0usize, 8, 16, 24] {
                let diff = read_u64(input, match_end + step)
                    ^ read_u64(input, match_end - distance + step);
                if diff != 0 {
                    match_end += step + (diff.trailing_zeros() >> 3) as usize;
                    matched_full_32 = false;
                    break;
                }
            }
            if matched_full_32 {
                match_end += 32;
            } else {
                break;
            }
        }
        let minimum = source.max(distance);
        while match_begin > minimum && input[match_begin - 1] == input[match_begin - distance - 1] {
            match_begin -= 1;
        }
        let literal = match_begin - source;
        let matched = match_end - match_begin - 4;
        let literal_extra = if literal < 15 {
            0
        } else {
            extension_size(literal - 15)
        };
        let match_extra = if matched < 15 {
            0
        } else {
            extension_size(matched - 15)
        };
        let after_literals = written + 1 + literal_extra + literal;
        let next = after_literals + 2 + match_extra;
        if next > output.len() || (literal >= 15 && after_literals >= output_end) {
            break;
        }
        output[written] = ((literal.min(15) as u8) << 4) | matched.min(15) as u8;
        written += 1;
        if literal >= 15 {
            store_extension(output, &mut written, literal - 15);
        }
        output[written..written + literal].copy_from_slice(&input[source..match_begin]);
        written += literal;
        output[written..written + 2].copy_from_slice(&(distance as u16).to_le_bytes());
        written += 2;
        if matched >= 15 {
            store_extension(output, &mut written, matched - 15);
        }
        source = match_end;
    }
    EncodeProgress {
        consumed: source - start,
        produced: written,
        stop: EncodeStop::OutputFull,
    }
}
