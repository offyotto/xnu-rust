// Copyright (c) 2024 Apple Inc. All rights reserved.
// Rust adaptation: see NOTICE and the repository APPLE_LICENSE (APSL-2.0).
#![no_std]
#![forbid(unsafe_code)]
//! XNU's bounded multi-producer/single-consumer byte ring.
//!
//! A write reserves its entire span before copying, then publishes it by
//! releasing the writer's hold. A read scans holds to find a safe prefix;
//! only explicitly committed cursor advancement is consumed. One byte is
//! always kept unused, matching XNU's strict full-buffer test.
//!
//! Caller-owned atomic backing avoids allocation and unsafe aliases. The
//! optional `alloc` feature provides fallibly allocated backing, not a kernel
//! allocator. Exclusive writer handles and a single consumer handle enforce
//! the original external writer-ID/consumer-serialization requirements.
//!
//! Unlike the original representation, holds have a separate empty value
//! outside the 32-bit position domain, and ordering is sequentially consistent.
//! Positions are compared by modular distance from the current tail. These
//! choices make the safe Rust API independent of C mixed-width atomic access,
//! dependency-order assumptions and position rollover. See README.md.
//!
//! ```
//! use xnu_mpsc_ring::Storage;
//! let mut storage = Storage::<64, 2>::new();
//! let ring = storage.ring().unwrap();
//! let mut writer = ring.producer(0).unwrap();
//! let mut reader = ring.consumer().unwrap();
//! writer.write(b"record").unwrap();
//! let mut cursor = reader.read();
//! let mut data = [0; 6];
//! assert!(cursor.advance(&mut data));
//! assert_eq!(&data, b"record");
//! cursor.commit();
//! assert_eq!(cursor.finish(), 6);
//! assert_eq!(ring.available(), 64);
//! ```

use core::fmt;
use core::sync::atomic::{AtomicBool, AtomicU8, AtomicU64, Ordering};

#[cfg(feature = "alloc")]
extern crate alloc;
#[cfg(feature = "alloc")]
pub mod owned;

const EMPTY: u64 = u64::MAX;
const ORDER: Ordering = Ordering::SeqCst;
const MAX_CAPACITY: usize = 1 << 29;

/// Constructor failures, checked before any backing memory is changed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InitError {
    /// Capacity must be a power of two from 2 through 2^29 inclusive.
    Capacity,
    /// There must be between 1 and 255 writer slots.
    WriterCount,
}

/// An exclusive endpoint is already held or an index is invalid.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ClaimError {
    InvalidWriter,
    WriterInUse,
    ConsumerInUse,
}

/// A write failed without reserving or changing its payload bytes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WriteError {
    /// Space before the final attempt, including the always-unused byte.
    /// A write needs `data.len() < available_before`, NOT `<=`.
    Full { available_before: u32 },
    /// A previously forgotten pending write still owns this writer's hold.
    ReservationOutstanding,
    /// Slice length does not fit the source's 32-bit size domain.
    TooLarge,
}

/// A successful write's source-compatible space observation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct WriteReport {
    pub available_before: u32,
    pub written: u32,
}

/// A caller-owned writer slot. Do not reuse its storage while a ring borrows it.
///
/// This is not the original single-u32 C layout; the out-of-domain empty value
/// and endpoint ownership flag are intentional parts of the safe Rust API.
/// Aligned to a full cache line (128B on Apple Silicon / AArch64, 64B elsewhere)
/// to eliminate false sharing across concurrent producer cores.
#[cfg_attr(target_arch = "aarch64", repr(align(128)))]
#[cfg_attr(not(target_arch = "aarch64"), repr(align(64)))]
#[derive(Debug)]
pub struct WriterSlot {
    hold: AtomicU64,
    claimed: AtomicBool,
}

impl WriterSlot {
    pub const fn new() -> Self {
        Self {
            hold: AtomicU64::new(EMPTY),
            claimed: AtomicBool::new(false),
        }
    }
}
impl Default for WriterSlot {
    fn default() -> Self {
        Self::new()
    }
}

/// Fixed-size backing, suitable for static or stack-owned kernel storage.
/// Constructing a ring borrows it exclusively for the ring's entire lifetime.
pub struct Storage<const CAPACITY: usize, const WRITERS: usize> {
    bytes: [AtomicU8; CAPACITY],
    writers: [WriterSlot; WRITERS],
}
impl<const C: usize, const W: usize> fmt::Debug for Storage<C, W> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Storage")
            .field("capacity", &C)
            .field("writer_count", &W)
            .finish_non_exhaustive()
    }
}
impl<const C: usize, const W: usize> Storage<C, W> {
    pub const fn new() -> Self {
        Self {
            bytes: [const { AtomicU8::new(0) }; C],
            writers: [const { WriterSlot::new() }; W],
        }
    }
    /// Start a fresh, zero-filled ring, discarding previous contents.
    pub fn ring(&mut self) -> Result<Ring<'_>, InitError> {
        Ring::new(&mut self.bytes, &mut self.writers)
    }
}
impl<const C: usize, const W: usize> Default for Storage<C, W> {
    fn default() -> Self {
        Self::new()
    }
}

/// Immutable backing references plus atomic head/tail and endpoint ownership.
/// All shared access is synchronized. There is no lock, heap allocation,
/// scheduler call, preemption operation, or original C ABI symbol in this type.
pub struct Ring<'storage> {
    bytes: &'storage [AtomicU8],
    writers: &'storage [WriterSlot],
    head_tail: AtomicU64,
    consumer_claimed: AtomicBool,
}

#[inline(always)]
const fn packed(head: u32, tail: u32) -> u64 {
    ((tail as u64) << 32) | (head as u64)
}
#[inline(always)]
const fn positions(value: u64) -> (u32, u32) {
    (value as u32, (value >> 32) as u32)
}

impl fmt::Debug for Ring<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Ring")
            .field("capacity", &self.capacity())
            .field("writer_count", &self.writer_count())
            .field("available", &self.available())
            .finish_non_exhaustive()
    }
}
impl<'storage> Ring<'storage> {
    /// Initialize an externally allocated power-of-two byte buffer and slots.
    /// Both buffers are reset, but only after all dimensions are checked.
    pub fn new(
        bytes: &'storage mut [AtomicU8],
        writers: &'storage mut [WriterSlot],
    ) -> Result<Self, InitError> {
        if bytes.len() < 2 || bytes.len() > MAX_CAPACITY || !bytes.len().is_power_of_two() {
            return Err(InitError::Capacity);
        }
        if writers.is_empty() || writers.len() > u8::MAX as usize {
            return Err(InitError::WriterCount);
        }
        for byte in bytes.iter_mut() {
            *byte.get_mut() = 0;
        }
        for writer in writers.iter_mut() {
            *writer.hold.get_mut() = EMPTY;
            *writer.claimed.get_mut() = false;
        }
        Ok(Self {
            bytes,
            writers,
            head_tail: AtomicU64::new(0),
            consumer_claimed: AtomicBool::new(false),
        })
    }

    pub fn capacity(&self) -> u32 {
        self.bytes.len() as u32
    }
    pub fn writer_count(&self) -> u8 {
        self.writers.len() as u8
    }
    /// A momentary observation, not a reservation. Includes the unused byte.
    pub fn available(&self) -> u32 {
        let (head, tail) = positions(self.head_tail.load(ORDER));
        self.capacity() - head.wrapping_sub(tail)
    }

    /// Claim an original writer-ID slot. Write calls require `&mut Producer`.
    pub fn producer(&self, writer_id: u8) -> Result<Producer<'_, 'storage>, ClaimError> {
        let slot = self
            .writers
            .get(writer_id as usize)
            .ok_or(ClaimError::InvalidWriter)?;
        slot.claimed
            .compare_exchange(false, true, ORDER, ORDER)
            .map_err(|_| ClaimError::WriterInUse)?;
        Ok(Producer {
            ring: self,
            writer_id,
        })
    }

    /// Claim the sole consumer. Dropping it releases the claim; it does not
    /// consume any data that a cursor has not explicitly finished.
    pub fn consumer(&self) -> Result<Consumer<'_, 'storage>, ClaimError> {
        self.consumer_claimed
            .compare_exchange(false, true, ORDER, ORDER)
            .map_err(|_| ClaimError::ConsumerInUse)?;
        Ok(Consumer { ring: self })
    }

    fn snapshot(&self) -> CursorState {
        let (head, tail) = positions(self.head_tail.load(ORDER));
        let mut readable = head.wrapping_sub(tail);
        for writer in self.writers {
            let hold = writer.hold.load(ORDER);
            if hold != EMPTY {
                let distance = (hold as u32).wrapping_sub(tail);
                // Ignore speculative holds before this tail or beyond the
                // snapshot head. Those reservations are not part of the view.
                readable = readable.min(distance);
            }
        }
        CursorState {
            commit_position: tail,
            position: tail,
            limit: tail.wrapping_add(readable),
        }
    }

    fn copy_in(&self, offset: u32, data: &[u8]) {
        let start = (offset & (self.capacity() - 1)) as usize;
        let first = data.len().min(self.bytes.len() - start);
        for (target, &byte) in self.bytes[start..start + first].iter().zip(&data[..first]) {
            target.store(byte, Ordering::Relaxed);
        }
        for (target, &byte) in self.bytes[..data.len() - first].iter().zip(&data[first..]) {
            target.store(byte, Ordering::Relaxed);
        }
    }

    fn copy_out(&self, offset: u32, data: &mut [u8]) {
        let start = (offset & (self.capacity() - 1)) as usize;
        let first = data.len().min(self.bytes.len() - start);
        for (target, byte) in data[..first]
            .iter_mut()
            .zip(&self.bytes[start..start + first])
        {
            *target = byte.load(Ordering::Relaxed);
        }
        let remaining = data.len() - first;
        for (target, byte) in data[first..].iter_mut().zip(&self.bytes[..remaining]) {
            *target = byte.load(Ordering::Relaxed);
        }
    }

    fn consume_to(&self, tail: u32) {
        let mut current = self.head_tail.load(ORDER);
        loop {
            let (head, _) = positions(current);
            match self
                .head_tail
                .compare_exchange_weak(current, packed(head, tail), ORDER, ORDER)
            {
                Ok(_) => return,
                Err(observed) => current = observed,
            }
        }
    }
}

/// An exclusive writer-ID claim, transferable between threads but not clonable.
#[derive(Debug)]
pub struct Producer<'ring, 'storage> {
    ring: &'ring Ring<'storage>,
    writer_id: u8,
}
impl<'ring, 'storage> Producer<'ring, 'storage> {
    pub fn writer_id(&self) -> u8 {
        self.writer_id
    }

    /// Reserve an entire write. Normal drop of the returned token completes
    /// the copy and publication, even while unwinding. Forgetting it can stall
    /// the ring permanently but cannot publish uninitialized payload bytes.
    /// The source must remain borrowed until the token is consumed.
    pub fn begin_write<'pending, 'data>(
        &'pending mut self,
        data: &'data [u8],
    ) -> Result<PendingWrite<'pending, 'data, 'ring, 'storage>, WriteError> {
        let size = u32::try_from(data.len()).map_err(|_| WriteError::TooLarge)?;
        let hold = &self.ring.writers[self.writer_id as usize].hold;
        if hold.load(ORDER) != EMPTY {
            return Err(WriteError::ReservationOutstanding);
        }
        let mut current = self.ring.head_tail.load(ORDER);
        loop {
            let (head, tail) = positions(current);
            let available = self.ring.capacity() - head.wrapping_sub(tail);
            if size >= available {
                // May have published a speculative hold before an unsuccessful
                // CAS. Clear it on all exits, as the source does.
                hold.store(EMPTY, ORDER);
                return Err(WriteError::Full {
                    available_before: available,
                });
            }
            hold.store(u64::from(head), ORDER);
            let next = packed(head.wrapping_add(size), tail);
            match self
                .ring
                .head_tail
                .compare_exchange_weak(current, next, ORDER, ORDER)
            {
                Ok(_) => {
                    return Ok(PendingWrite {
                        producer: self,
                        data,
                        offset: head,
                        report: WriteReport {
                            available_before: available,
                            written: size,
                        },
                        completed: false,
                    });
                }
                Err(observed) => current = observed,
            }
        }
    }

    /// Reserve this entire slice with an atomic CAS, then copy and publish,
    /// or return Full. An older pending reservation can still delay visibility.
    pub fn write(&mut self, data: &[u8]) -> Result<WriteReport, WriteError> {
        Ok(self.begin_write(data)?.publish())
    }
}
impl Drop for Producer<'_, '_> {
    fn drop(&mut self) {
        let slot = &self.ring.writers[self.writer_id as usize];
        // A safely forgotten PendingWrite may leave a live reservation. Never
        // let a replacement producer overwrite that protective hold.
        if slot.hold.load(ORDER) == EMPTY {
            slot.claimed.store(false, ORDER);
        }
    }
}

/// A reserved source-backed write. Publishing releases the hold only after the
/// whole payload is copied. There is intentionally no cancellation operation:
/// later producers may already have reserved spans behind this write.
#[must_use = "dropping a pending write publishes it; call publish to get its report"]
pub struct PendingWrite<'pending, 'data, 'ring, 'storage> {
    producer: &'pending mut Producer<'ring, 'storage>,
    data: &'data [u8],
    offset: u32,
    report: WriteReport,
    completed: bool,
}
impl fmt::Debug for PendingWrite<'_, '_, '_, '_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PendingWrite")
            .field("writer_id", &self.producer.writer_id)
            .field("report", &self.report)
            .field("completed", &self.completed)
            .finish_non_exhaustive()
    }
}
impl PendingWrite<'_, '_, '_, '_> {
    pub fn report(&self) -> WriteReport {
        self.report
    }
    pub fn publish(mut self) -> WriteReport {
        self.complete();
        self.report
    }
    fn complete(&mut self) {
        if !self.completed {
            self.producer.ring.copy_in(self.offset, self.data);
            self.producer.ring.writers[self.producer.writer_id as usize]
                .hold
                .store(EMPTY, ORDER);
            self.completed = true;
        }
    }
}
impl Drop for PendingWrite<'_, '_, '_, '_> {
    fn drop(&mut self) {
        self.complete();
    }
}

/// Original cursor's three-u32 value layout, exposed as read-only snapshots.
/// Numeric field values are wrapping positions, not indices into backing.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct CursorState {
    pub commit_position: u32,
    pub position: u32,
    pub limit: u32,
}

#[derive(Debug)]
pub struct Consumer<'ring, 'storage> {
    ring: &'ring Ring<'storage>,
}
impl<'ring, 'storage> Consumer<'ring, 'storage> {
    /// Start a conservative snapshot transaction. A head load followed by
    /// individual hold scans determines a safe prefix, not an atomic snapshot
    /// of all writers. Only one cursor from this consumer can exist at once.
    /// Later writes do not expand its limit.
    pub fn read(&mut self) -> ReadCursor<'_, 'ring, 'storage> {
        let state = self.ring.snapshot();
        ReadCursor {
            consumer: self,
            start: state.position,
            state,
        }
    }
}
impl Drop for Consumer<'_, '_> {
    fn drop(&mut self) {
        self.ring.consumer_claimed.store(false, ORDER);
    }
}

/// A read transaction. Dropping it cancels, even after a local commit. Call
/// `finish` to publish the last commit position to producers.
#[derive(Debug)]
#[must_use = "finish consumes committed bytes; dropping a cursor cancels"]
pub struct ReadCursor<'cursor, 'ring, 'storage> {
    consumer: &'cursor mut Consumer<'ring, 'storage>,
    start: u32,
    state: CursorState,
}
impl ReadCursor<'_, '_, '_> {
    pub fn state(&self) -> CursorState {
        self.state
    }
    pub fn remaining(&self) -> u32 {
        self.state.limit.wrapping_sub(self.state.position)
    }
    /// Copy exactly the requested amount, including across physical wrap.
    /// Failure changes neither the cursor nor destination.
    pub fn advance(&mut self, destination: &mut [u8]) -> bool {
        let Ok(size) = u32::try_from(destination.len()) else {
            return false;
        };
        if size > self.remaining() {
            return false;
        }
        self.consumer
            .ring
            .copy_out(self.state.position, destination);
        self.state.position = self.state.position.wrapping_add(size);
        true
    }
    /// Record the current cursor position for a future `finish`.
    pub fn commit(&mut self) {
        self.state.commit_position = self.state.position;
    }
    /// Consume only the committed prefix. Returns its byte count.
    pub fn finish(self) -> u32 {
        self.consumer.ring.consume_to(self.state.commit_position);
        self.state.commit_position.wrapping_sub(self.start)
    }
    /// Explicitly cancel, preserving all ring contents regardless of commits.
    pub fn cancel(self) {}
}

#[cfg(test)]
mod tests;
