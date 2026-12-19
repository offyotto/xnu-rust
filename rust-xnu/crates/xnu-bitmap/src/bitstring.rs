/*
 * Copyright (c) 2013-2016 Apple Inc. All rights reserved.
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

/*-
 * Copyright (c) 1989, 1993
 *	The Regents of the University of California.  All rights reserved.
 *
 * This code is derived from software contributed to Berkeley by
 * Paul Vixie.
 *
 * Redistribution and use in source and binary forms, with or without
 * modification, are permitted provided that the following conditions
 * are met:
 * 1. Redistributions of source code must retain the above copyright
 *    notice, this list of conditions and the following disclaimer.
 * 2. Redistributions in binary form must reproduce the above copyright
 *    notice, this list of conditions and the following disclaimer in the
 *    documentation and/or other materials provided with the distribution.
 * 4. Neither the name of the University nor the names of its contributors
 *    may be used to endorse or promote products derived from this software
 *    without specific prior written permission.
 *
 * THIS SOFTWARE IS PROVIDED BY THE REGENTS AND CONTRIBUTORS ``AS IS'' AND
 * ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
 * IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE
 * ARE DISCLAIMED.  IN NO EVENT SHALL THE REGENTS OR CONTRIBUTORS BE LIABLE
 * FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL
 * DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS
 * OR SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION)
 * HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT
 * LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY
 * OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF
 * SUCH DAMAGE.
 */

//! Byte-backed bit strings corresponding to `bsd/sys/bitstring.h`.
//!
//! Ranges include both endpoints. Searches respect `nbits` and ignore final
//! byte padding, unlike the word bitmap searches. Atomic mutation is relaxed,
//! matching the upstream macros; it does not publish other memory accesses.
use crate::{require_len, Error, Result};
use core::sync::atomic::{AtomicU8, Ordering};

pub type BitStringByte = u8;
pub const fn bitstr_size(nbits: usize) -> usize {
    nbits.div_ceil(8)
}
pub const fn bitstr_byte(bit: usize) -> usize {
    bit / 8
}
pub const fn bitstr_mask(bit: usize) -> u8 {
    1_u8 << (bit % 8)
}

pub fn bitstr_test(map: &[u8], bit: usize) -> Result<bool> {
    Ok(*map.get(bitstr_byte(bit)).ok_or(Error::IndexOutOfBounds)? & bitstr_mask(bit) != 0)
}
pub fn bitstr_set(map: &mut [u8], bit: usize) -> Result<()> {
    *map.get_mut(bitstr_byte(bit))
        .ok_or(Error::IndexOutOfBounds)? |= bitstr_mask(bit);
    Ok(())
}
pub fn bitstr_clear(map: &mut [u8], bit: usize) -> Result<()> {
    *map.get_mut(bitstr_byte(bit))
        .ok_or(Error::IndexOutOfBounds)? &= !bitstr_mask(bit);
    Ok(())
}
pub fn bitstr_set_atomic(map: &[AtomicU8], bit: usize) -> Result<()> {
    map.get(bitstr_byte(bit))
        .ok_or(Error::IndexOutOfBounds)?
        .fetch_or(bitstr_mask(bit), Ordering::Relaxed);
    Ok(())
}
pub fn bitstr_clear_atomic(map: &[AtomicU8], bit: usize) -> Result<()> {
    map.get(bitstr_byte(bit))
        .ok_or(Error::IndexOutOfBounds)?
        .fetch_and(!bitstr_mask(bit), Ordering::Relaxed);
    Ok(())
}

fn range(map: &mut [u8], start: usize, stop: usize, set: bool) -> Result<()> {
    if stop < start {
        return Err(Error::InvalidRange);
    }
    let first = bitstr_byte(start);
    let last = bitstr_byte(stop);
    if last >= map.len() {
        return Err(Error::IndexOutOfBounds);
    }
    let left_mask = u8::MAX << (start % 8);
    let right_mask = u8::MAX >> (7 - stop % 8);
    let change = |byte: &mut u8, mask: u8| {
        if set {
            *byte |= mask;
        } else {
            *byte &= !mask;
        }
    };
    if first == last {
        change(&mut map[first], left_mask & right_mask);
    } else {
        change(&mut map[first], left_mask);
        map[first + 1..last].fill(if set { u8::MAX } else { 0 });
        change(&mut map[last], right_mask);
    }
    Ok(())
}

pub fn bitstr_nset(map: &mut [u8], start: usize, stop: usize) -> Result<()> {
    range(map, start, stop, true)
}
pub fn bitstr_nclear(map: &mut [u8], start: usize, stop: usize) -> Result<()> {
    range(map, start, stop, false)
}

fn first(map: &[u8], nbits: usize, set: bool) -> Result<Option<usize>> {
    let len = bitstr_size(nbits);
    require_len(map.len(), len)?;
    for (index, &byte) in map[..len].iter().enumerate() {
        let byte = if set { byte } else { !byte };
        if byte != 0 {
            let bit = index * 8 + byte.trailing_zeros() as usize;
            return Ok((bit < nbits).then_some(bit));
        }
    }
    Ok(None)
}

pub fn bitstr_ffs(map: &[u8], nbits: usize) -> Result<Option<usize>> {
    first(map, nbits, true)
}
pub fn bitstr_ffc(map: &[u8], nbits: usize) -> Result<Option<usize>> {
    first(map, nbits, false)
}
