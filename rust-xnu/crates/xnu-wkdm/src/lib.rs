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

use core::hint::select_unpredictable;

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
    // A constant page size turns every index mask below into a bounds proof.
    match words {
        PAGE_4K_WORDS => compress_page::<PAGE_4K_WORDS>(input, output, scratch, budget, profile),
        _ => compress_page::<PAGE_16K_WORDS>(input, output, scratch, budget, profile),
    }
}

/// Words classified per step. It divides both early-abort checkpoints.
const STEP: usize = 8;

/// The three side lists of a page, kept in the caller's scratch space.
struct Lists<'a, const N: usize> {
    tags: &'a mut [u8; N],
    positions: &'a mut [u8; N],
    /// Low bits of partial matches grow from the front, word indices of misses
    /// from the back. A word adds to at most one, so N entries hold both.
    shared: &'a mut [[u8; 2]; N],
}

/// List cursors, packed 16 bits apart so one addition advances all of them:
/// hits, then partial matches, then the entry the next miss goes to.
#[derive(Clone, Copy)]
struct Counts(u64);

impl Counts {
    /// What a word with each tag adds: one hit, partial match or miss.
    const ADDED: [u64; 4] = [0, 1 | 1 << 16, u64::MAX << 32, 1];

    /// The miss cursor moves down from the last entry, in the topmost field so
    /// that stepping below zero on a page of misses disturbs nothing else.
    #[inline(always)]
    fn new(words: usize) -> Self {
        Self((words as u64 - 1) << 32)
    }
    #[inline(always)]
    fn miss_entry(self) -> usize {
        (self.0 >> 32) as usize
    }

    #[inline(always)]
    fn hits(self) -> usize {
        usize::from(self.0 as u16)
    }
    #[inline(always)]
    fn partial(self) -> usize {
        usize::from((self.0 >> 16) as u16)
    }
    #[inline(always)]
    fn misses(self, words: usize) -> usize {
        (words as u32 - 1).wrapping_sub((self.0 >> 32) as u32) as usize
    }
}

/// Classify `STEP` words starting at index `first`, without branching on data.
///
/// Every list entry is written for every word and only the matching counters
/// advance, because which case comes next is unpredictable on real pages.
#[inline(always)]
fn classify<const N: usize>(
    input: &[u32; N],
    first: usize,
    dictionary: &mut [u32; 32],
    lists: &mut Lists<'_, N>,
    counts: &mut Counts,
) {
    let mask = N - 1;
    for index in first..first + STEP {
        let word = input[index & mask];
        let slot = dictionary_index(word) & 15;
        let difference = word ^ dictionary[slot];
        // Zero words go to a spare slot, so no store depends on the load above.
        dictionary[if word == 0 { 16 } else { slot }] = word;
        let mut tag = if difference == 0 { 3 } else { 1 };
        if difference >> 10 != 0 {
            tag = 2;
        }
        if word == 0 {
            tag = 0;
        }
        lists.tags[index & mask] = tag as u8;
        lists.positions[counts.hits() & mask] = slot as u8;
        lists.shared[counts.partial() & mask] = ((word & 1023) as u16).to_le_bytes();
        lists.shared[counts.miss_entry() & mask] = (index as u16).to_le_bytes();
        counts.0 = counts.0.wrapping_add(Counts::ADDED[tag]);
    }
}

fn compress_page<const N: usize>(
    input: &[u32],
    output: &mut [u8],
    scratch: &mut [u8],
    budget: u32,
    profile: Profile,
) -> Result<Compression, CompressError> {
    let Some(input) = input.first_chunk::<N>() else {
        return Err(CompressError::WrongPageLength);
    };
    let (Some((tags, rest)), words) = (scratch.split_first_chunk_mut::<N>(), N) else {
        return Err(CompressError::ScratchTooSmall);
    };
    let Some((positions, rest)) = rest.split_first_chunk_mut::<N>() else {
        return Err(CompressError::ScratchTooSmall);
    };
    let Some(shared) = rest.as_chunks_mut::<2>().0.first_chunk_mut::<N>() else {
        return Err(CompressError::ScratchTooSmall);
    };
    let mut lists = Lists {
        tags,
        positions,
        shared,
    };
    let base = profile.header_and_tags_bytes();
    let mut remaining = i64::from(budget) - base as i64;
    // ARM64 has no initial <= 0 check. In particular its zero-page convention
    // succeeds even with a zero budget; the x86_64 implementation rejects it.
    if profile == Profile::X86_64_4K && remaining <= 0 {
        return Err(CompressError::BudgetExhausted);
    }
    // The original charges each miss as it occurs and stops once nothing is
    // left. Charging a whole step at a time rejects exactly the same pages.
    let overspent = |misses: usize| misses != 0 && remaining <= misses as i64 * 4;
    let mut dictionary = [0u32; 32];
    let mut counts = Counts::new(words);
    let scale = words / PAGE_4K_WORDS;
    let checkpoint = 104 * scale;
    for first in (0..words).step_by(STEP) {
        if first == checkpoint
            && estimated_payload(counts.misses(words), counts.hits(), counts.partial())
                > 400 * scale
        {
            return Err(CompressError::CheckpointRejected);
        }
        classify(input, first, &mut dictionary, &mut lists, &mut counts);
        if overspent(counts.misses(words)) {
            return Err(CompressError::BudgetExhausted);
        }
    }
    let (misses, hits, partial) = (counts.misses(words), counts.hits(), counts.partial());
    remaining -= misses as i64 * 4;
    // Only the last word can find both list ends in one entry. The miss index is
    // written second, so restore the low bits if they were what was needed.
    if lists.tags[words - 1] == 1 {
        let low = (input[words - 1] & 1023) as u16;
        lists.shared[(partial - 1) & (N - 1)] = low.to_le_bytes();
    }
    let Lists {
        tags,
        positions,
        shared,
    } = lists;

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
        let Some(output) = output.get_mut(..sparse_bytes) else {
            return Err(CompressError::OutputTooSmall {
                needed: sparse_bytes,
            });
        };
        write_word(output, 0, SPARSE_MAGIC);
        let mut records = output[4..].as_chunks_mut::<6>().0.iter_mut();
        for (group, tags) in tags.as_chunks::<8>().0.iter().enumerate() {
            // Nonzero tag bytes mark nonzero words, and most groups have none.
            let mut left = u64::from_le_bytes(*tags);
            while left != 0 {
                let lane = left.trailing_zeros() as usize / 8;
                left &= !(255 << (lane * 8));
                let index = group * 8 + lane;
                let Some(record) = records.next() else { break };
                let word = u64::from(input[index & (N - 1)]);
                let packed = (word | (index as u64 * 4) << 32).to_le_bytes();
                record.copy_from_slice(&packed[..6]);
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
    let Some(output) = output.get_mut(..bytes) else {
        return Err(CompressError::OutputTooSmall { needed: bytes });
    };
    let (header, output) = output.split_at_mut(12);
    write_word(header, 0, qpos_start as u32);
    write_word(header, 4, low_start as u32);
    write_word(header, 8, end as u32);
    let (tag_out, output) = output.split_at_mut(base - 12);
    let (miss_out, output) = output.split_at_mut(misses * 4);
    let (position_out, low_out) = output.split_at_mut(hits.div_ceil(8) * 4);

    // Tag/index order is byte-lane interleaved, not consecutive bit fields, so
    // four or eight lanes can be shifted into place with one word operation.
    for (packed, tags) in tag_out
        .as_chunks_mut::<4>()
        .0
        .iter_mut()
        .zip(tags.as_chunks::<16>().0)
    {
        let tags = u128::from_le_bytes(*tags);
        let (low, high) = (tags as u64, (tags >> 64) as u64);
        let pairs = (low | low >> 30) as u32 | ((high | high >> 30) as u32) << 4;
        *packed = pairs.to_le_bytes();
    }
    for (packed, index) in miss_out
        .as_chunks_mut::<4>()
        .0
        .iter_mut()
        .zip(shared.iter().rev())
    {
        let index = usize::from(u16::from_le_bytes(*index));
        *packed = input[index & (N - 1)].to_le_bytes();
    }
    // Clear what the unconditional writes left behind the last real entry.
    let used = hits.next_multiple_of(8);
    positions[hits..used].fill(0);
    for (packed, slots) in position_out
        .as_chunks_mut::<4>()
        .0
        .iter_mut()
        .zip(positions[..used].as_chunks::<8>().0)
    {
        let slots = u64::from_le_bytes(*slots);
        *packed = ((slots | slots >> 28) as u32).to_le_bytes();
    }
    let (full, rest) = shared[..partial].as_chunks::<3>();
    let (low_full, low_rest) = low_out.split_at_mut(full.len() * 4);
    for (packed, low) in low_full.as_chunks_mut::<4>().0.iter_mut().zip(full) {
        let [first, second, third] = low.map(|low| u32::from(u16::from_le_bytes(low)));
        *packed = (first | second << 10 | third << 20).to_le_bytes();
    }
    if let Some(packed) = low_rest.first_chunk_mut::<4>() {
        let mut word = 0;
        for (index, &low) in rest.iter().enumerate() {
            word |= u32::from(u16::from_le_bytes(low)) << (10 * index);
        }
        *packed = word.to_le_bytes();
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
        for record in input[4..].as_chunks::<6>().0 {
            let offset = u16::from_le_bytes([record[4], record[5]]) as usize;
            if offset >= profile.page_bytes() || !offset.is_multiple_of(4) {
                return Err(DecodeError::InvalidSparseOffset);
            }
        }
        output.fill(0);
        for record in input[4..].as_chunks::<6>().0 {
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
    let tag_bytes = &input[12..base];
    let TagCounts {
        misses,
        hits,
        partial,
    } = count_tags(tag_bytes);
    if qpos_start - base / 4 != misses
        || low_start - qpos_start != hits.div_ceil(8)
        || end - low_start != partial.div_ceil(3)
    {
        return Err(DecodeError::InconsistentSections);
    }
    let sections = Sections {
        tags: tag_bytes,
        misses: input[base..].as_chunks().0,
        slots: input[qpos_start * 4..].as_chunks().0,
        lows: input[low_start * 4..].as_chunks().0,
    };
    rebuild(sections, output);
    Ok(Format::Dictionary)
}

/// How many tags of each kind that has side data a stream holds.
struct TagCounts {
    misses: usize,
    hits: usize,
    partial: usize,
}

/// The low bit of every tag, set for the two kinds that name a dictionary slot.
const ODD_BITS: u64 = 0x5555_5555_5555_5555;

/// Add up fields of one bit in every two, over words that arrive in fours.
///
/// The kernel target has no population-count instruction without NEON, so the
/// words share the later and costlier steps of the usual bit-counting tree.
#[inline(always)]
fn count_pairs(words: [u64; 4]) -> usize {
    const PAIRS: u64 = 0x3333_3333_3333_3333;
    const NIBBLES: u64 = 0x0f0f_0f0f_0f0f_0f0f;
    let mut sums = 0;
    for word in words {
        sums += (word & PAIRS) + (word >> 2 & PAIRS);
    }
    let sums = (sums & NIBBLES) + (sums >> 4 & NIBBLES);
    (sums.wrapping_mul(0x0101_0101_0101_0101) >> 56) as usize
}

#[inline(always)]
fn tag_words(tags: &[u8; 32]) -> [u64; 4] {
    let mut words = [0; 4];
    for (word, tags) in words.iter_mut().zip(tags.as_chunks::<8>().0) {
        *word = u64::from_le_bytes(*tags);
    }
    words
}

fn count_tags(tags: &[u8]) -> TagCounts {
    let (mut hits, mut high, mut exact) = (0, 0, 0);
    for tags in tags.as_chunks::<32>().0 {
        let tags = tag_words(tags);
        hits += count_pairs(tags.map(|tags| tags & ODD_BITS));
        high += count_pairs(tags.map(|tags| tags >> 1 & ODD_BITS));
        exact += count_pairs(tags.map(|tags| tags & tags >> 1 & ODD_BITS));
    }
    TagCounts {
        misses: high - exact,
        hits,
        partial: hits - exact,
    }
}

/// The validated parts of a dictionary stream, as little-endian words. Each
/// slice runs on to the end of the stream, so fixed-size reads usually fit.
struct Sections<'a> {
    tags: &'a [u8],
    misses: &'a [[u8; 4]],
    slots: &'a [[u8; 4]],
    lows: &'a [[u8; 4]],
}

/// Words rebuilt per block. Slots and low bits are unpacked a block at a time,
/// which keeps the buffers small enough for a kernel stack.
const BLOCK: usize = 128;

/// Rebuild a page from validated sections.
///
/// Runs of four or more equal tags are common enough to be worth a branch. Other
/// tags are close to random, so those words are rebuilt without branching.
fn rebuild(sections: Sections<'_>, output: &mut [u32]) {
    let Sections {
        tags,
        misses,
        mut slots,
        mut lows,
    } = sections;
    // The 16 real entries come first. The rest absorb stores that must not count.
    let mut dictionary = [0u32; 32];
    let mut slot_buffer = [0u8; 2 * BLOCK];
    let mut low_buffer = [[0u8; 2]; 2 * BLOCK];
    let (mut hit, mut partial, mut miss) = (0usize, 0usize, 0usize);
    let blocks = tags.as_chunks::<{ BLOCK / 4 }>().0;
    for (tags, words) in blocks.iter().zip(output.as_chunks_mut::<BLOCK>().0) {
        // Up to seven slots of the first group belong to the block before. The
        // count is fixed because a varying one costs a misprediction per block.
        for (buffer, packed) in slot_buffer.as_chunks_mut::<8>().0[..BLOCK / 8 + 1]
            .iter_mut()
            .zip(slots)
        {
            let packed = u64::from(u32::from_le_bytes(*packed));
            *buffer = ((packed | packed << 28) & 0x0f0f_0f0f_0f0f_0f0f).to_le_bytes();
        }
        let mut partials = partial;
        for tags in tags.as_chunks::<32>().0 {
            partials += count_pairs(tag_words(tags).map(|tags| tags & !(tags >> 1) & ODD_BITS));
        }
        // Rounding up makes the length of this loop easier to predict.
        let groups = partials.div_ceil(3).next_multiple_of(8).min(lows.len());
        for (buffer, packed) in low_buffer
            .as_chunks_mut::<3>()
            .0
            .iter_mut()
            .zip(&lows[..groups])
        {
            let packed = u32::from_le_bytes(*packed);
            *buffer =
                [packed, packed >> 10, packed >> 20].map(|low| ((low & 1023) as u16).to_le_bytes());
        }

        for (tags, words) in tags
            .as_chunks::<4>()
            .0
            .iter()
            .zip(words.as_chunks_mut::<16>().0)
        {
            let tags = u32::from_le_bytes(*tags);
            if tags == 0 {
                *words = [0; 16];
                continue;
            }
            for (row, words) in words.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                // Tags are interleaved across the four bytes, a row at a time.
                let tags = tags >> (2 * row) & 0x0303_0303;
                if tags == 0 {
                    *words = [0; 4];
                    continue;
                }
                if tags == 0x0202_0202
                    && let Some(fulls) = misses.get(miss..).and_then(|rest| rest.first_chunk::<4>())
                {
                    for (word, full) in words.iter_mut().zip(fulls) {
                        *word = u32::from_le_bytes(*full);
                        dictionary[dictionary_index(*word) & 15] = *word;
                    }
                    miss += 4;
                    continue;
                }
                for (lane, word) in words.iter_mut().enumerate() {
                    let tag = tags >> (8 * lane) & 3;
                    let slot = usize::from(slot_buffer[hit % (2 * BLOCK)]) & 15;
                    let low = u16::from_le_bytes(low_buffer[partial % (2 * BLOCK)]);
                    let full = match misses.get(miss) {
                        Some(full) => u32::from_le_bytes(*full),
                        None => past_end(),
                    };
                    let old = dictionary[slot];
                    let merged = old & !1023 | u32::from(low) & 1023;
                    let missed = dictionary_index(full) & 15;
                    // One store would have to wait for the load of `old` even on
                    // a miss, and would hold up later loads of the same entry.
                    dictionary[select_unpredictable(tag == 1, slot, 16)] = merged;
                    dictionary[select_unpredictable(tag == 2, missed, 17)] = full;
                    let value = select_unpredictable(tag == 1, merged, old);
                    let value = select_unpredictable(tag == 2, full, value);
                    *word = select_unpredictable(tag == 0, 0, value);
                    hit += usize::from(tag & 1 != 0);
                    partial += usize::from(tag == 1);
                    miss += usize::from(tag == 2);
                }
            }
        }
        slots = slots.get(hit / 8..).unwrap_or(&[]);
        lows = lows.get(partial / 3..).unwrap_or(&[]);
        hit %= 8;
        partial %= 3;
    }
}

/// The value after the last miss of a stream that ends with one. The tags never
/// select it, and keeping it out of line keeps the check for it cheap.
#[cold]
fn past_end() -> u32 {
    0
}
