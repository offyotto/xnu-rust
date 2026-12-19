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

//! Scalar operations corresponding to `osfmk/kern/bits.h`.
use crate::{Error, Result};
use core::sync::atomic::{AtomicU64, Ordering};

/// A mask of the lowest `width` bits; widths at least 64 produce all ones.
pub const fn mask(width: u32) -> u64 {
    if width >= 64 {
        u64::MAX
    } else {
        (1_u64 << width) - 1
    }
}

pub const fn bit(bit: u32) -> Result<u64> {
    if bit < 64 {
        Ok(1_u64 << bit)
    } else {
        Err(Error::IndexOutOfBounds)
    }
}

pub const fn extract(value: u64, shift: u32, width: u32) -> Result<u64> {
    if shift < 64 {
        Ok((value >> shift) & mask(width))
    } else {
        Err(Error::IndexOutOfBounds)
    }
}

/// Extract the inclusive field `[lo, hi]`.
pub const fn bits(value: u64, hi: u32, lo: u32) -> Result<u64> {
    if hi >= 64 || lo > hi {
        Err(Error::InvalidRange)
    } else {
        extract(value, lo, hi - lo + 1)
    }
}

pub fn bit_assign(value: &mut u64, index: u32, set: bool) -> Result<()> {
    let bit = bit(index)?;
    *value = (*value & !bit) | if set { bit } else { 0 };
    Ok(())
}

pub fn bit_set(value: &mut u64, index: u32) -> Result<()> {
    *value |= bit(index)?;
    Ok(())
}

pub fn bit_clear(value: &mut u64, index: u32) -> Result<()> {
    *value &= !bit(index)?;
    Ok(())
}

pub fn bit_test(value: u64, index: u32) -> Result<bool> {
    Ok(value & bit(index)? != 0)
}

pub const fn bit_ror64(value: u64, count: u32) -> u64 {
    value.rotate_right(count)
}
pub const fn bit_rol64(value: u64, count: u32) -> u64 {
    value.rotate_left(count)
}

/// Return whether the value changed, unlike [`atomic_bit_set`].
pub fn bit_set_if_clear(value: &mut u64, index: u32) -> Result<bool> {
    let bit = bit(index)?;
    let changed = *value & bit == 0;
    *value |= bit;
    Ok(changed)
}

/// Return whether the value changed.
pub fn bit_clear_if_set(value: &mut u64, index: u32) -> Result<bool> {
    let bit = bit(index)?;
    let changed = *value & bit != 0;
    *value &= !bit;
    Ok(changed)
}

/// The highest set bit index; `None` represents the C `-1` sentinel.
pub const fn bit_first(value: u64) -> Option<u32> {
    if value == 0 {
        None
    } else {
        Some(63 - value.leading_zeros())
    }
}

/// The highest set bit strictly below `previous`. The bound may be 64.
pub const fn bit_next(value: u64, previous: u32) -> Option<u32> {
    bit_first(value & mask(previous))
}

pub const fn lsb_first(value: u64) -> Option<u32> {
    if value == 0 {
        None
    } else {
        Some(value.trailing_zeros())
    }
}

/// The lowest set bit above `previous`; `-1` starts the scan.
pub const fn lsb_next(value: u64, previous: i32) -> Result<Option<u32>> {
    if previous < -1 {
        return Err(Error::IndexOutOfBounds);
    }
    if previous >= 63 {
        return Ok(None);
    }
    Ok(lsb_first(value & !mask((previous + 1) as u32)))
}

pub const fn bit_count(value: u64) -> u32 {
    value.count_ones()
}

/// The exponent of the largest power of two not greater than `value`.
/// The upstream name returns an exponent, not the power itself.
pub const fn bit_floor(value: u64) -> Option<u32> {
    bit_first(value)
}
pub const fn bit_log2(value: u64) -> Option<u32> {
    bit_floor(value)
}

/// The exponent of the smallest power of two not less than `value`.
/// This can return 64 even though 2^64 cannot be represented in `u64`.
pub const fn bit_ceiling(value: u64) -> Option<u32> {
    if value == 0 {
        None
    } else {
        Some(64 - (value - 1).leading_zeros())
    }
}

/// Atomically set a bit and return its **previous** value, not whether it changed.
pub fn atomic_bit_set(value: &AtomicU64, index: u32, order: Ordering) -> Result<bool> {
    let bit = bit(index)?;
    Ok(value.fetch_or(bit, order) & bit != 0)
}

/// Atomically clear a bit and return its **previous** value.
pub fn atomic_bit_clear(value: &AtomicU64, index: u32, order: Ordering) -> Result<bool> {
    let bit = bit(index)?;
    Ok(value.fetch_and(!bit, order) & bit != 0)
}
