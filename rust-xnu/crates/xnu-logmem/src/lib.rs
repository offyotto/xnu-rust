/*
 * Copyright (c) 2020-2022 Apple Inc. All rights reserved.
 *
 * @APPLE_LICENSE_HEADER_START@
 *
 * This file contains Original Code and/or Modifications of Original Code
 * as defined in and that are subject to the Apple Public Source License
 * Version 2.0 (the 'License'). You may not use this file except in
 * compliance with the License. Please obtain a copy of the License at
 * http://www.opensource.apple.com/apsl/ and read it before using this
 * file.
 *
 * The Original Code and all software distributed under the License are
 * distributed on an 'AS IS' basis, WITHOUT WARRANTY OF ANY KIND, EITHER
 * EXPRESS OR IMPLIED, AND APPLE HEREBY DISCLAIMS ALL SUCH WARRANTIES,
 * INCLUDING WITHOUT LIMITATION, ANY WARRANTIES OF MERCHANTABILITY,
 * FITNESS FOR A PARTICULAR PURPOSE, QUIET ENJOYMENT OR NON-INFRINGEMENT.
 * Please see the License for the specific language governing rights and
 * limitations under the License.
 *
 * @APPLE_LICENSE_HEADER_END@
 */

//! The XNU logging allocator, with caller-owned storage and checked handles.
//!
//! This ports `libkern/os/log_mem.c`'s buddy-tree representation, first-fit
//! selection, size rounding, coalescing and counter conventions. No allocation,
//! raw pointer dereference, platform SDK, or global runtime is needed. Exclusive
//! `&mut` access supplies the core's synchronization requirement. A kernel
//! spinlock adapter is still required for the original locked entry points.
#![no_std]
#![forbid(unsafe_code)]

use core::marker::PhantomData;
use xnu_bitmap::bitstring::{bitstr_clear, bitstr_set, bitstr_size, bitstr_test};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    InvalidOrders,
    InvalidPageSize,
    SizeOverflow,
    StorageTooSmall { required: usize, actual: usize },
    Disabled,
    InvalidSize,
    Full,
    WrongAllocator,
}

pub type Result<T> = core::result::Result<T, Error>;

/// Layout of a power-of-two arena and the complete buddy tree that follows it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Layout {
    capacity_order: u32,
    minimum_order: u32,
    maximum_order: u32,
    capacity: usize,
    bitmap_offset: usize,
    bitmap_bytes: usize,
    required: usize,
}

impl Layout {
    /// `page_size` is the platform's page-rounding quantum, not an assumed 4 KiB.
    /// The 32-bit free-byte counter restricts capacities to orders below 32.
    pub fn new(
        capacity_order: u32,
        minimum_order: u32,
        maximum_order: u32,
        page_size: usize,
    ) -> Result<Self> {
        if minimum_order > maximum_order
            || maximum_order > capacity_order
            || capacity_order >= 32
            || capacity_order >= usize::BITS
        {
            return Err(Error::InvalidOrders);
        }
        if !page_size.is_power_of_two() {
            return Err(Error::InvalidPageSize);
        }
        let capacity = 1_usize << capacity_order;
        let leaves = 1_usize << (capacity_order - minimum_order);
        let nodes = leaves.checked_add(leaves - 1).ok_or(Error::SizeOverflow)?;
        let bitmap_bytes = bitstr_size(nodes);
        let round = |size: usize| -> Result<usize> {
            size.checked_add(page_size - 1)
                .map(|n| n & !(page_size - 1))
                .ok_or(Error::SizeOverflow)
        };
        let bitmap_offset = round(capacity)?;
        let required = bitmap_offset
            .checked_add(round(bitmap_bytes)?)
            .ok_or(Error::SizeOverflow)?;
        Ok(Self {
            capacity_order,
            minimum_order,
            maximum_order,
            capacity,
            bitmap_offset,
            bitmap_bytes,
            required,
        })
    }

    pub const fn capacity_order(self) -> u32 {
        self.capacity_order
    }
    pub const fn minimum_order(self) -> u32 {
        self.minimum_order
    }
    pub const fn maximum_order(self) -> u32 {
        self.maximum_order
    }
    pub const fn capacity(self) -> usize {
        self.capacity
    }
    pub const fn minimum_size(self) -> usize {
        1_usize << self.minimum_order
    }
    pub const fn maximum_size(self) -> usize {
        1_usize << self.maximum_order
    }
    pub const fn bitmap_offset(self) -> usize {
        self.bitmap_offset
    }
    pub const fn bitmap_bytes(self) -> usize {
        self.bitmap_bytes
    }
    pub const fn required_size(self) -> usize {
        self.required
    }
}

/// `logmem_required_size`, with checked arithmetic and an explicit page size.
pub fn logmem_required_size(
    capacity_order: u32,
    minimum_order: u32,
    page_size: usize,
) -> Result<usize> {
    Ok(Layout::new(capacity_order, minimum_order, capacity_order, page_size)?.required_size())
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Statistics {
    pub allocations: u32,
    pub failed_size: u32,
    pub failed_full: u32,
    pub failed_disabled: u32,
    pub free_bytes: u32,
}

/// Compile-time ownership guards prevent stale handles after arena reinitialization:
///
/// ```compile_fail
/// use xnu_logmem::{Layout, LogMemory};
/// let layout = Layout::new(4, 0, 3, 16).unwrap();
/// let mut backing = [0_u8; 64];
/// let mut first = LogMemory::new(&mut backing, layout).unwrap();
/// let handle = first.allocate(4).unwrap();
/// drop(first);
/// let mut second = LogMemory::new(&mut backing, layout).unwrap();
/// second.free(handle).unwrap();
/// ```
///
/// A consumed handle cannot be freed twice:
///
/// ```compile_fail
/// use xnu_logmem::{Layout, LogMemory};
/// let layout = Layout::new(4, 0, 3, 16).unwrap();
/// let mut backing = [0_u8; 64];
/// let mut arena = LogMemory::new(&mut backing, layout).unwrap();
/// let handle = arena.allocate(4).unwrap();
/// arena.free(handle).unwrap();
/// arena.free(handle).unwrap();
/// ```
///
/// An allocation from exactly one arena. Not `Copy` or `Clone`; freeing consumes
/// the handle. Its lifetime keeps the underlying backing storage borrowed even
/// if the allocator is dropped first, preventing stale handles after re-init.
#[derive(Debug)]
#[must_use = "free this handle explicitly or its reservation remains allocated"]
pub struct Allocation<'storage> {
    offset: usize,
    size: usize,
    owner: usize,
    _storage: PhantomData<&'storage mut [u8]>,
}

impl Allocation<'_> {
    pub const fn offset(&self) -> usize {
        self.offset
    }
    pub const fn size(&self) -> usize {
        self.size
    }
}

/// Allocator over a caller-owned buffer, with no heap or platform lock dependency.
/// A dropped allocation handle leaks its reservation until the arena is dropped;
/// it never implicitly frees while a borrowed slice could still be in use.
pub struct LogMemory<'storage> {
    layout: Option<Layout>,
    backing_size: usize,
    data: &'storage mut [u8],
    bitmap: &'storage mut [u8],
    statistics: Statistics,
}

impl<'storage> LogMemory<'storage> {
    /// An uninitialized allocator, matching a zeroed upstream `logmem_t`.
    pub fn disabled() -> Self {
        Self {
            layout: None,
            backing_size: 0,
            data: &mut [],
            bitmap: &mut [],
            statistics: Statistics::default(),
        }
    }

    /// Zero the entire supplied backing slice and initialize the exact buddy map.
    pub fn new(storage: &'storage mut [u8], layout: Layout) -> Result<Self> {
        if storage.len() < layout.required {
            return Err(Error::StorageTooSmall {
                required: layout.required,
                actual: storage.len(),
            });
        }
        let backing_size = storage.len();
        storage.fill(0);
        let (data, tail) = storage.split_at_mut(layout.bitmap_offset);
        Ok(Self {
            layout: Some(layout),
            backing_size,
            data: &mut data[..layout.capacity],
            bitmap: &mut tail[..layout.bitmap_bytes],
            statistics: Statistics {
                free_bytes: layout.capacity as u32,
                ..Statistics::default()
            },
        })
    }

    /// Original `lm_mem_size`, including caller-supplied surplus/padding storage.
    pub const fn backing_size(&self) -> usize {
        self.backing_size
    }
    pub const fn layout(&self) -> Option<Layout> {
        self.layout
    }
    pub const fn is_ready(&self) -> bool {
        self.layout.is_some()
    }
    pub fn is_empty(&self) -> bool {
        self.is_ready() && self.statistics.free_bytes as usize == self.data.len()
    }
    /// Like a zeroed C descriptor, a disabled allocator reports a one-byte maximum.
    pub fn maximum_size(&self) -> usize {
        self.layout.map(Layout::maximum_size).unwrap_or(1)
    }
    pub const fn statistics(&self) -> Statistics {
        self.statistics
    }
    /// The upstream MSB-first tree bytes, useful for compatibility verification.
    pub fn bitmap(&self) -> &[u8] {
        self.bitmap
    }

    fn marked(&self, block: usize) -> bool {
        // `^ 7` converts the upstream MSB-first position within each byte to the
        // LSB-first bitstring API without changing the byte index.
        bitstr_test(self.bitmap, block ^ 7).expect("validated buddy-tree node")
    }

    fn mark(&mut self, block: usize, allocated: bool) {
        let result = if allocated {
            bitstr_set(self.bitmap, block ^ 7)
        } else {
            bitstr_clear(self.bitmap, block ^ 7)
        };
        result.expect("validated buddy-tree node");
    }

    fn parent(block: usize) -> Option<usize> {
        block.checked_sub(1).map(|n| n / 2)
    }
    fn level_base(level: u32) -> usize {
        (1_usize << level) - 1
    }

    fn update_subtree(&mut self, level: u32, mut block: usize, allocated: bool, layout: Layout) {
        let levels = layout.capacity_order - layout.minimum_order - level + 1;
        let mut count = 1;
        for depth in 0..levels {
            for node in block..block + count {
                self.mark(node, allocated);
            }
            if depth + 1 < levels {
                block = block * 2 + 1;
                count *= 2;
            }
        }
    }

    fn reserve_root(&mut self, block: usize, layout: Layout) {
        let top = Self::level_base(layout.capacity_order - layout.maximum_order);
        let mut next = Self::parent(block);
        while let Some(node) = next.filter(|&node| node >= top) {
            if self.marked(node) {
                break;
            }
            self.mark(node, true);
            next = Self::parent(node);
        }
    }

    fn release_root(&mut self, mut block: usize, layout: Layout) {
        let top = Self::level_base(layout.capacity_order - layout.maximum_order);
        while block > top {
            let buddy = if block & 1 == 1 { block + 1 } else { block - 1 };
            let buddy_allocated = self.marked(buddy);
            block = Self::parent(block).expect("nonroot buddy node");
            if buddy_allocated {
                break;
            }
            self.mark(block, false);
        }
    }

    /// Allocate at least `amount`, choosing the lowest free block at its level.
    /// Failures do not alter the tree. Attempt and failure counters wrap as u32.
    pub fn allocate(&mut self, amount: usize) -> Result<Allocation<'storage>> {
        self.statistics.allocations = self.statistics.allocations.wrapping_add(1);
        let Some(layout) = self.layout else {
            self.statistics.failed_disabled = self.statistics.failed_disabled.wrapping_add(1);
            return Err(Error::Disabled);
        };
        if amount == 0 || amount > layout.maximum_size() {
            self.statistics.failed_size = self.statistics.failed_size.wrapping_add(1);
            return Err(Error::InvalidSize);
        }
        let size_order = amount
            .next_power_of_two()
            .trailing_zeros()
            .max(layout.minimum_order);
        let size = 1_usize << size_order;
        let level = layout.capacity_order - size_order;
        let base = Self::level_base(level);
        let end = base + (1_usize << level);
        let Some(block) = (base..end).find(|&block| !self.marked(block)) else {
            self.statistics.failed_full = self.statistics.failed_full.wrapping_add(1);
            return Err(Error::Full);
        };
        self.reserve_root(block, layout);
        self.update_subtree(level, block, true, layout);
        self.statistics.free_bytes = self.statistics.free_bytes.wrapping_sub(size as u32);
        Ok(Allocation {
            offset: (block - base) * size,
            size,
            owner: self.data.as_ptr() as usize,
            _storage: PhantomData,
        })
    }

    fn check_owner(&self, allocation: &Allocation<'_>) -> Result<()> {
        if !self.is_ready() || self.data.as_ptr() as usize != allocation.owner {
            Err(Error::WrongAllocator)
        } else {
            Ok(())
        }
    }

    /// Read the full rounded allocation. Freeing or writing requires exclusive
    /// allocator access, so any outstanding slice borrow must end first.
    pub fn get<'view>(&'view self, allocation: &Allocation<'_>) -> Result<&'view [u8]> {
        self.check_owner(allocation)?;
        Ok(&self.data[allocation.offset..allocation.offset + allocation.size])
    }

    pub fn get_mut<'view>(&'view mut self, allocation: &Allocation<'_>) -> Result<&'view mut [u8]> {
        self.check_owner(allocation)?;
        Ok(&mut self.data[allocation.offset..allocation.offset + allocation.size])
    }

    /// Free exactly the allocation represented by the handle. On wrong-owner
    /// rejection the handle is returned intact, allowing the correct arena to
    /// free it. Freed memory is not zeroed, matching upstream behavior.
    pub fn free(
        &mut self,
        allocation: Allocation<'storage>,
    ) -> core::result::Result<(), (Error, Allocation<'storage>)> {
        if let Err(error) = self.check_owner(&allocation) {
            return Err((error, allocation));
        }
        let layout = self.layout.expect("validated initialized arena");
        let level = layout.capacity_order - allocation.size.trailing_zeros();
        let block = Self::level_base(level) + allocation.offset / allocation.size;
        self.release_root(block, layout);
        self.update_subtree(level, block, false, layout);
        self.statistics.free_bytes = self
            .statistics
            .free_bytes
            .wrapping_add(allocation.size as u32);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counters_retain_upstream_unsigned_wrap_semantics() {
        let mut disabled = LogMemory::disabled();
        disabled.statistics.allocations = u32::MAX;
        disabled.statistics.failed_disabled = u32::MAX;
        assert!(matches!(disabled.allocate(1), Err(Error::Disabled)));
        assert_eq!(disabled.statistics.allocations, 0);
        assert_eq!(disabled.statistics.failed_disabled, 0);

        let layout = Layout::new(4, 0, 3, 16).unwrap();
        let mut backing = [0_u8; 64];
        let mut arena = LogMemory::new(&mut backing, layout).unwrap();
        arena.statistics.failed_size = u32::MAX;
        assert!(matches!(arena.allocate(0), Err(Error::InvalidSize)));
        assert_eq!(arena.statistics.failed_size, 0);
        let a = arena.allocate(8).unwrap();
        let b = arena.allocate(8).unwrap();
        arena.statistics.failed_full = u32::MAX;
        assert!(matches!(arena.allocate(1), Err(Error::Full)));
        assert_eq!(arena.statistics.failed_full, 0);
        arena.free(a).unwrap();
        arena.free(b).unwrap();
        assert_eq!(arena.statistics.free_bytes, 16);
    }
}
