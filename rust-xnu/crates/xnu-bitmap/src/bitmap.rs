/*
 * Copyright (c) 2015-2016 Apple Inc. All rights reserved.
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
 *
 * Bit manipulation functions
 */

//! 64-bit-word bitmap operations corresponding to `osfmk/kern/bits.h`.
//!
//! Bit indices start at the least significant bit of word zero. `first` and
//! `next` scan downwards; `lsb_first` and `lsb_next` scan upwards. Like the C
//! implementation, equality, emptiness, Boolean operations and searches inspect
//! the entire rounded final word, including padding. `full` and `not` clear
//! padding. Callers that require logical-bit-only scans must keep padding zero.
//!
//! Mutations validate all buffer sizes before writing, so a rejected operation
//! does not partially modify its destination. Safe Rust prevents overlapping
//! mutable and shared slices; explicit `_assign` variants support the C API's
//! in-place uses without aliasing references.
use crate::{bits, require_len, Error, Result};
use core::sync::atomic::{AtomicU64, Ordering};

pub type BitmapWord = u64;
pub const WORD_BITS: usize = 64;

/// Round to words without overflowing for `usize::MAX` bits.
pub const fn bitmap_len(nbits: usize) -> usize {
    nbits.div_ceil(WORD_BITS)
}

/// Rounded allocation size in bytes. This cannot overflow for a bit count.
pub const fn bitmap_size(nbits: usize) -> usize {
    bitmap_len(nbits) * 8
}
pub const fn bitmap_bit(index: usize) -> u32 {
    (index % WORD_BITS) as u32
}
pub const fn bitmap_index(index: usize) -> usize {
    index / WORD_BITS
}

fn words(map: &[u64], nbits: usize) -> Result<&[u64]> {
    let len = bitmap_len(nbits);
    require_len(map.len(), len)?;
    Ok(&map[..len])
}

fn words_mut(map: &mut [u64], nbits: usize) -> Result<&mut [u64]> {
    let len = bitmap_len(nbits);
    require_len(map.len(), len)?;
    Ok(&mut map[..len])
}

fn tail_mask(nbits: usize) -> u64 {
    if nbits.is_multiple_of(WORD_BITS) {
        u64::MAX
    } else {
        bits::mask((nbits % WORD_BITS) as u32)
    }
}

pub fn bitmap_zero(map: &mut [u64], nbits: usize) -> Result<()> {
    words_mut(map, nbits)?.fill(0);
    Ok(())
}

pub fn bitmap_full(map: &mut [u64], nbits: usize) -> Result<()> {
    let words = words_mut(map, nbits)?;
    words.fill(u64::MAX);
    if let Some(last) = words.last_mut() {
        *last &= tail_mask(nbits);
    }
    Ok(())
}

pub fn bitmap_is_empty(map: &[u64], nbits: usize) -> Result<bool> {
    Ok(words(map, nbits)?.iter().all(|&word| word == 0))
}

pub fn bitmap_is_full(map: &[u64], nbits: usize) -> Result<bool> {
    let words = words(map, nbits)?;
    if let Some((last, rest)) = words.split_last() {
        Ok(*last == tail_mask(nbits) && rest.iter().all(|&word| word == u64::MAX))
    } else {
        Ok(true)
    }
}

pub fn bitmap_set(map: &mut [u64], index: usize) -> Result<()> {
    let word = map
        .get_mut(bitmap_index(index))
        .ok_or(Error::IndexOutOfBounds)?;
    *word |= 1_u64 << bitmap_bit(index);
    Ok(())
}

pub fn bitmap_clear(map: &mut [u64], index: usize) -> Result<()> {
    let word = map
        .get_mut(bitmap_index(index))
        .ok_or(Error::IndexOutOfBounds)?;
    *word &= !(1_u64 << bitmap_bit(index));
    Ok(())
}

pub fn bitmap_test(map: &[u64], index: usize) -> Result<bool> {
    let word = map
        .get(bitmap_index(index))
        .ok_or(Error::IndexOutOfBounds)?;
    Ok(*word & (1_u64 << bitmap_bit(index)) != 0)
}

pub fn atomic_bitmap_set(map: &[AtomicU64], index: usize, order: Ordering) -> Result<bool> {
    let word = map
        .get(bitmap_index(index))
        .ok_or(Error::IndexOutOfBounds)?;
    bits::atomic_bit_set(word, bitmap_bit(index), order)
}

pub fn atomic_bitmap_clear(map: &[AtomicU64], index: usize, order: Ordering) -> Result<bool> {
    let word = map
        .get(bitmap_index(index))
        .ok_or(Error::IndexOutOfBounds)?;
    bits::atomic_bit_clear(word, bitmap_bit(index), order)
}

pub fn bitmap_first(map: &[u64], nbits: usize) -> Result<Option<usize>> {
    Ok(words(map, nbits)?
        .iter()
        .enumerate()
        .rev()
        .find_map(|(i, &word)| bits::bit_first(word).map(|bit| i * WORD_BITS + bit as usize)))
}

pub fn bitmap_lsb_first(map: &[u64], nbits: usize) -> Result<Option<usize>> {
    Ok(words(map, nbits)?
        .iter()
        .enumerate()
        .find_map(|(i, &word)| bits::lsb_first(word).map(|bit| i * WORD_BITS + bit as usize)))
}

pub fn bitmap_next(map: &[u64], previous: usize) -> Result<Option<usize>> {
    if previous == 0 {
        return Ok(None);
    }
    let index = bitmap_index(previous - 1);
    let word = *map.get(index).ok_or(Error::IndexOutOfBounds)?;
    let limit = bitmap_bit(previous);
    let masked = if limit == 0 {
        word
    } else {
        word & bits::mask(limit)
    };
    if let Some(bit) = bits::bit_first(masked) {
        return Ok(Some(index * WORD_BITS + bit as usize));
    }
    Ok(map[..index]
        .iter()
        .enumerate()
        .rev()
        .find_map(|(i, &word)| bits::bit_first(word).map(|bit| i * WORD_BITS + bit as usize)))
}

pub fn bitmap_lsb_next(map: &[u64], nbits: usize, previous: usize) -> Result<Option<usize>> {
    let map = words(map, nbits)?;
    let Some(start) = previous.checked_add(1).filter(|&next| next < nbits) else {
        return Ok(None);
    };
    let index = bitmap_index(start);
    let masked = map[index] & !bits::mask(bitmap_bit(start));
    if let Some(bit) = bits::lsb_first(masked) {
        return Ok(Some(index * WORD_BITS + bit as usize));
    }
    Ok(map
        .iter()
        .enumerate()
        .skip(index + 1)
        .find_map(|(i, &word)| bits::lsb_first(word).map(|bit| i * WORD_BITS + bit as usize)))
}

pub fn bitmap_not(out: &mut [u64], input: &[u64], nbits: usize) -> Result<()> {
    let input = words(input, nbits)?;
    let out = words_mut(out, nbits)?;
    for (dst, src) in out.iter_mut().zip(input) {
        *dst = !*src;
    }
    if let Some(last) = out.last_mut() {
        *last &= tail_mask(nbits);
    }
    Ok(())
}

pub fn bitmap_not_assign(map: &mut [u64], nbits: usize) -> Result<()> {
    let map = words_mut(map, nbits)?;
    for word in map.iter_mut() {
        *word = !*word;
    }
    if let Some(last) = map.last_mut() {
        *last &= tail_mask(nbits);
    }
    Ok(())
}

fn combine(
    out: &mut [u64],
    a: &[u64],
    b: &[u64],
    nbits: usize,
    op: fn(u64, u64) -> u64,
) -> Result<()> {
    let a = words(a, nbits)?;
    let b = words(b, nbits)?;
    let out = words_mut(out, nbits)?;
    for ((dst, &a), &b) in out.iter_mut().zip(a).zip(b) {
        *dst = op(a, b);
    }
    Ok(())
}

fn combine_assign(
    out: &mut [u64],
    rhs: &[u64],
    nbits: usize,
    op: fn(u64, u64) -> u64,
) -> Result<()> {
    let rhs = words(rhs, nbits)?;
    let out = words_mut(out, nbits)?;
    for (dst, &rhs) in out.iter_mut().zip(rhs) {
        *dst = op(*dst, rhs);
    }
    Ok(())
}

pub fn bitmap_and(out: &mut [u64], a: &[u64], b: &[u64], nbits: usize) -> Result<()> {
    combine(out, a, b, nbits, |a, b| a & b)
}
pub fn bitmap_and_not(out: &mut [u64], a: &[u64], b: &[u64], nbits: usize) -> Result<()> {
    combine(out, a, b, nbits, |a, b| a & !b)
}
pub fn bitmap_or(out: &mut [u64], a: &[u64], b: &[u64], nbits: usize) -> Result<()> {
    combine(out, a, b, nbits, |a, b| a | b)
}
pub fn bitmap_and_assign(out: &mut [u64], rhs: &[u64], nbits: usize) -> Result<()> {
    combine_assign(out, rhs, nbits, |a, b| a & b)
}
pub fn bitmap_and_not_assign(out: &mut [u64], rhs: &[u64], nbits: usize) -> Result<()> {
    combine_assign(out, rhs, nbits, |a, b| a & !b)
}
/// Compute `out = lhs & !out`, preserving the C operation's `out == in2` case.
pub fn bitmap_and_not_from(out: &mut [u64], lhs: &[u64], nbits: usize) -> Result<()> {
    combine_assign(out, lhs, nbits, |out, lhs| lhs & !out)
}
pub fn bitmap_or_assign(out: &mut [u64], rhs: &[u64], nbits: usize) -> Result<()> {
    combine_assign(out, rhs, nbits, |a, b| a | b)
}

pub fn bitmap_equal(a: &[u64], b: &[u64], nbits: usize) -> Result<bool> {
    Ok(words(a, nbits)? == words(b, nbits)?)
}

pub fn bitmap_and_not_mask_first(map: &[u64], mask: &[u64], nbits: usize) -> Result<Option<usize>> {
    let map = words(map, nbits)?;
    let mask = words(mask, nbits)?;
    Ok(map
        .iter()
        .zip(mask)
        .enumerate()
        .rev()
        .find_map(|(i, (&word, &mask))| {
            bits::bit_first(word & !mask).map(|bit| i * WORD_BITS + bit as usize)
        }))
}

/// Zero-initialized owned storage using the installed Rust allocator.
/// The XNU kernel allocator must be provided by the eventual kernel integration.
#[cfg(feature = "alloc")]
pub fn bitmap_alloc(
    nbits: usize,
) -> core::result::Result<alloc::vec::Vec<u64>, alloc::collections::TryReserveError> {
    let mut words = alloc::vec::Vec::new();
    words.try_reserve_exact(bitmap_len(nbits))?;
    words.resize(bitmap_len(nbits), 0);
    Ok(words)
}

/// Release owned storage through the same Rust allocator that created it.
#[cfg(feature = "alloc")]
pub fn bitmap_free(map: alloc::vec::Vec<u64>) {
    drop(map);
}
