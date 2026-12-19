//! Optional fallibly allocated backing. The embedding kernel must provide its
//! own global allocator; this module does not install one or make zone claims.
use crate::{InitError, Ring, WriterSlot};
use alloc::collections::TryReserveError;
use alloc::vec::Vec;
use core::{fmt, sync::atomic::AtomicU8};

#[derive(Debug)]
pub enum AllocationError {
    Dimensions(InitError),
    Allocation(TryReserveError),
}

pub struct OwnedStorage {
    bytes: Vec<AtomicU8>,
    writers: Vec<WriterSlot>,
}
impl fmt::Debug for OwnedStorage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OwnedStorage")
            .field("capacity", &self.bytes.len())
            .field("writer_count", &self.writers.len())
            .finish_non_exhaustive()
    }
}
impl OwnedStorage {
    /// Source-compatible power-of-two argument and writer limit. Allocation
    /// errors return normally and release any partially allocated storage.
    pub fn new(capacity_pow_2: u8, writers_max: u8) -> Result<Self, AllocationError> {
        if !(1..30).contains(&capacity_pow_2) {
            return Err(AllocationError::Dimensions(InitError::Capacity));
        }
        if writers_max == 0 {
            return Err(AllocationError::Dimensions(InitError::WriterCount));
        }
        let capacity = 1usize << capacity_pow_2;
        let mut bytes = Vec::new();
        bytes
            .try_reserve_exact(capacity)
            .map_err(AllocationError::Allocation)?;
        bytes.resize_with(capacity, || AtomicU8::new(0));
        let mut writers = Vec::new();
        writers
            .try_reserve_exact(writers_max as usize)
            .map_err(AllocationError::Allocation)?;
        writers.resize_with(writers_max as usize, WriterSlot::new);
        Ok(Self { bytes, writers })
    }

    /// Borrow and reset the complete backing for a new ring lifetime.
    pub fn ring(&mut self) -> Ring<'_> {
        Ring::new(&mut self.bytes, &mut self.writers)
            .expect("OwnedStorage construction validated invariant dimensions")
    }
}
