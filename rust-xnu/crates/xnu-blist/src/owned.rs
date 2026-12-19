//! Optional allocation boundary. A kernel must supply a suitable global
//! allocator and decide whether growth is permitted in the current context.
use crate::{Blist, Error, Layout, Metadata, MAX_ALLOC, MAX_BLOCKS};
use alloc::vec::Vec;

pub type OwnedBlist = Blist<Vec<Metadata>>;

fn storage(blocks: u32) -> Result<Vec<Metadata>, Error> {
    let count = Layout::new(blocks)?.metadata_len();
    let mut data = Vec::new();
    data.try_reserve_exact(count)
        .map_err(|_| Error::BackingAllocationFailed)?;
    data.resize(count, Metadata::ZERO);
    Ok(data)
}

impl OwnedBlist {
    /// Allocate all backing storage up front, with a recoverable allocation error.
    pub fn try_new(blocks: u32) -> Result<Self, Error> {
        Self::new(blocks, storage(blocks)?)
    }

    /// Allocate replacement metadata, copy the map and release the old backing.
    /// An allocation/layout failure leaves this list and its metadata unchanged.
    pub fn try_resize(&mut self, blocks: u32, free_new: bool) -> Result<(), Error> {
        let new = self.resized_into(blocks, storage(blocks)?, free_new)?;
        *self = new;
        Ok(())
    }
}

/// DTrace's `vmem_*` identifier allocation policy, not a general slab allocator.
///
/// Preserves the initial 128-block cap and a single doubling on exhaustion.
/// Identifiers are integers, not pointers. `base` reserves the initial IDs in
/// one leaf allocation, so it must fit 0..=32 and the initial list size.
/// No pool-internal locking is supplied; growth can allocate or deallocate.
pub struct Identifiers {
    list: OwnedBlist,
    base: u32,
}

impl Identifiers {
    pub fn try_new(requested_blocks: u32, base: u32) -> Result<Self, Error> {
        // Source asserts size <= INT32_MAX even though its initial size is small.
        if requested_blocks == 0 || requested_blocks > i32::MAX as u32 {
            return Err(Error::InvalidBlocks);
        }
        let blocks = requested_blocks.min(128);
        if base > MAX_ALLOC || base > blocks {
            return Err(Error::InvalidIdentifierBase);
        }
        let mut list = OwnedBlist::try_new(blocks)?;
        list.free(0, blocks)?;
        if base != 0 {
            let reserved = list.allocate(base)?;
            if reserved != Some(0) {
                return Err(Error::Exhausted);
            }
        }
        Ok(Self { list, base })
    }

    pub fn blocks(&self) -> u32 {
        self.list.blocks()
    }
    pub fn free_blocks(&self) -> u32 {
        self.list.free_blocks()
    }
    pub fn base(&self) -> u32 {
        self.base
    }
    pub fn list(&self) -> &OwnedBlist {
        &self.list
    }

    /// Allocate, double once if necessary, and retry. Failure to fit even after
    /// one growth is reported as `Exhausted` rather than panicking.
    pub fn allocate(&mut self, count: u32) -> Result<u32, Error> {
        if let Some(id) = self.list.allocate(count)? {
            return Ok(id);
        }
        let new_blocks = self
            .blocks()
            .checked_mul(2)
            .filter(|n| *n <= MAX_BLOCKS)
            .ok_or(Error::Exhausted)?;
        self.list.try_resize(new_blocks, true)?;
        self.list.allocate(count)?.ok_or(Error::Exhausted)
    }

    /// Return allocated identifiers. The initially reserved prefix remains
    /// reserved, unlike an unchecked C caller that erroneously frees it.
    pub fn free(&mut self, first: u32, count: u32) -> Result<(), Error> {
        if first < self.base {
            return Err(Error::InvalidIdentifierBase);
        }
        self.list.free(first, count)
    }
}
