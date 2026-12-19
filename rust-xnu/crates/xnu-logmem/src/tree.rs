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

//! Shared metadata-only buddy tree. Payload memory is never borrowed here.
use crate::{Error, Layout, Result};
use xnu_bitmap::bitstring::{bitstr_clear, bitstr_set, bitstr_test};

/// Low-level tree protocol for callers that supply their own lifetime and lock
/// discipline. This API owns no payload and does not create allocation handles.
/// Releasing a block not returned by `reserve` violates allocator semantics but
/// cannot cause out-of-bounds memory access within this safe metadata interface.
pub struct BuddyTree<'map> {
    bitmap: &'map mut [u8],
    layout: Layout,
}

impl<'map> BuddyTree<'map> {
    /// Borrow exactly the metadata bytes while the caller's lock is held.
    /// Existing state is preserved; this does not zero the tree on each call.
    pub fn new(bitmap: &'map mut [u8], layout: Layout) -> Result<Self> {
        if bitmap.len() < layout.bitmap_bytes {
            return Err(Error::StorageTooSmall {
                required: layout.bitmap_bytes,
                actual: bitmap.len(),
            });
        }
        Ok(Self {
            bitmap: &mut bitmap[..layout.bitmap_bytes],
            layout,
        })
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
            // block > top >= 0 proves this node is nonroot.
            block = (block - 1) / 2;
            if buddy_allocated {
                break;
            }
            self.mark(block, false);
        }
    }

    /// Reserve the lowest suitable block, returning its payload offset and
    /// rounded size. Errors leave every tree byte unchanged.
    pub fn reserve(&mut self, amount: usize) -> Result<(usize, usize)> {
        let layout = self.layout;
        if amount == 0 || amount > layout.maximum_size() {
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
        let block = (base..end)
            .find(|&block| !self.marked(block))
            .ok_or(Error::Full)?;
        self.reserve_root(block, layout);
        self.update_subtree(level, block, true, layout);
        Ok(((block - base) * size, size))
    }

    /// Release exactly an offset/size pair obtained from `reserve`. Basic
    /// geometry errors are rejected before mutation, but this is not an
    /// allocation ownership tracker and cannot detect every double free.
    pub fn release(&mut self, offset: usize, amount: usize) -> Result<()> {
        let layout = self.layout;
        if !amount.is_power_of_two()
            || amount < layout.minimum_size()
            || amount > layout.maximum_size()
            || !offset.is_multiple_of(amount)
            || offset
                .checked_add(amount)
                .is_none_or(|end| end > layout.capacity)
        {
            return Err(Error::InvalidSize);
        }
        let level = layout.capacity_order - amount.trailing_zeros();
        let block = Self::level_base(level) + offset / amount;
        self.release_root(block, layout);
        self.update_subtree(level, block, false, layout);
        Ok(())
    }
}
