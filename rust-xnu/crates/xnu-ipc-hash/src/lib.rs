// Copyright (c) 2000-2004 Apple Computer, Inc. All rights reserved.
// Copyright (c) 1991,1990,1989 Carnegie Mellon University. All rights reserved.
// Derived from osfmk/ipc/ipc_hash.c and its associated headers. See LICENSES.

//! XNU's IPC reverse table: trusted object address -> Mach name/entry index.
//!
//! A single caller-owned entry array carries both capability data and separate
//! Robin Hood hash buckets. Bucket zero is usable, but **entry index zero** is
//! reserved. At most `capacity - 1` mappings can exist. Displacements saturate
//! at 4095; deletion recalculates saturated distances as in pinned XNU.
//!
//! Exclusive borrowing supplies the source's table read/write consistency
//! requirement inside this crate. Integrating callers must still hold the IPC
//! space lock and coordinate actual rights, objects, SMR reclamation and PAC.
//! The object addresses are opaque integer identities, never dereferenced.
//! Entry data intentionally cannot be changed behind the table's back.
//!
//! This is a real reverse-table algorithm, not an IPC subsystem or replacement
//! of the kernel's allocator-backed `ipc_entry_table_t` ABI. No C symbols are
//! exported and no Mach right is acquired, granted, revoked or released.

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

use xnu_hash::os_hash_kernel_pointer;

/// Saturation point from `IPC_ENTRY_DIST_MAX`.
pub const DISTANCE_MAX: u32 = (1 << 12) - 1;
/// Bits carrying user references in a capability entry.
pub const UREFS_MASK: u32 = 0x0000_ffff;
/// Bits carrying the five capability types.
pub const TYPE_MASK: u32 = 0x001f_0000;
/// Entry generation bits.
pub const GENERATION_MASK: u32 = 0xfc00_0000;
/// Internal rollover bits, always set in externally visible names.
pub const ROLLOVER_MASK: u32 = 0x0300_0000;
/// Largest entry index representable in a 32-bit Mach name.
pub const INDEX_MAX: u32 = 0x00ff_ffff;

/// Extract `MACH_PORT_INDEX(name)`.
pub const fn name_index(name: u32) -> u32 {
    name >> 8
}

/// Extract `MACH_PORT_GEN(name)` in entry-bits position.
pub const fn name_generation(name: u32) -> u32 {
    (name & 0xff) << 24
}

/// Compose `MACH_PORT_MAKE(index, gen)`, including C's 32-bit truncation.
pub const fn make_name(index: u32, generation: u32) -> u32 {
    (index << 8) | (generation >> 24)
}

/// Compute `IE_BITS_GEN(bits)`, forcing both rollover bits to one.
pub const fn entry_generation(bits: u32) -> u32 {
    (bits & GENERATION_MASK) | ROLLOVER_MASK
}

/// Data fields and reverse-hash bucket fields sharing one entry.
///
/// Natural C field order is retained for testing and future adapters. This is
/// **not** a complete `ipc_entry` ABI promise: its signed-pointer and SMR unions
/// are absent. The `request` word also represents `ie_next` for free entries.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[repr(C)]
pub struct Entry {
    object: usize,
    bits: u32,
    request: u32,
    distance: u32,
    index: u32,
}

impl Entry {
    /// Initialize capability data with an empty bucket.
    pub const fn new(object: usize, bits: u32, request: u32) -> Self {
        Self {
            object,
            bits,
            request,
            distance: 0,
            index: 0,
        }
    }

    /// Construct a serialized entry for checked import with [`ReverseTable::from_entries`].
    ///
    /// This does not certify its bucket fields or grant kernel capabilities.
    pub const fn from_parts(
        object: usize,
        bits: u32,
        request: u32,
        distance: u32,
        index: u32,
    ) -> Self {
        Self {
            object,
            bits,
            request,
            distance,
            index,
        }
    }

    /// Trusted internal object identity, or zero for an empty capability.
    pub const fn object(&self) -> usize {
        self.object
    }
    /// Original capability bits, including generation and user-reference fields.
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    /// Original notification-request or free-list-next word.
    pub const fn request(&self) -> u32 {
        self.request
    }
    /// Entry index referenced by this independent hash bucket, zero if empty.
    pub const fn bucket_index(&self) -> u32 {
        self.index
    }
    /// Saturated distance of this bucket's mapping from its ideal bucket.
    pub const fn bucket_distance(&self) -> u32 {
        self.distance
    }
    /// Externally visible generation value for this capability.
    pub const fn generation(&self) -> u32 {
        entry_generation(self.bits)
    }
}

/// A successful object-to-name lookup. The index remains stable while the table is borrowed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Found {
    /// Capability entry index, never zero.
    pub index: u32,
    /// Index and generation encoded as a Mach port name.
    pub name: u32,
}

/// Input/invariant errors. Failed public mutations leave the complete array unchanged.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    /// Zero entries, or more than the Mach name's index range.
    InvalidCapacity,
    /// Index zero is reserved or the requested index is outside the array.
    InvalidIndex,
    /// Null objects cannot be entered in the reverse map.
    NullObject,
    /// An object already has a reverse mapping; it must be removed first.
    ObjectAlreadyHashed,
    /// Changing a hashed entry's object would invalidate the table.
    EntryAlreadyHashed,
    /// Deletion requires the entry to be present in the reverse table.
    EntryNotHashed,
    /// The reserved free slot would be consumed.
    Full,
    /// Serialized bucket data is inconsistent with its entries or probe paths.
    InvalidBuckets,
    /// Rehash destination cannot hold all original entry indices.
    DestinationTooSmall,
}

/// An exclusive, allocation-free view of an IPC reverse table.
///
/// The retained count corresponds to `ipc_space.is_table_hashed`. It changes
/// only after a successful mutation (unlike C's unchecked pre-increment).
#[derive(Debug)]
pub struct ReverseTable<'a> {
    entries: &'a mut [Entry],
    hashed: usize,
}

fn valid_capacity(length: usize) -> Result<(), Error> {
    if length == 0 || length - 1 > INDEX_MAX as usize {
        Err(Error::InvalidCapacity)
    } else {
        Ok(())
    }
}

fn next(index: usize, size: usize) -> usize {
    if index + 1 == size { 0 } else { index + 1 }
}

fn home(object: usize, size: usize) -> usize {
    (os_hash_kernel_pointer(object) as usize) % size
}

fn distance(bucket: usize, desired: usize, size: usize) -> u32 {
    let distance = if bucket >= desired {
        bucket - desired
    } else {
        size - desired + bucket
    };
    (distance as u32).min(DISTANCE_MAX)
}

fn lookup(entries: &[Entry], object: usize) -> Option<Found> {
    if object == 0 {
        return None;
    }
    let mut bucket = home(object, entries.len());
    let mut displaced = 0;
    // The bound also makes checked-import validation terminate on malformed data.
    for _ in 0..entries.len() {
        let slot = entries[bucket];
        if slot.index == 0 || displaced > slot.distance {
            return None;
        }
        if displaced == slot.distance {
            let entry = entries.get(slot.index as usize)?;
            if entry.object == object {
                return Some(Found {
                    index: slot.index,
                    name: make_name(slot.index, entry.generation()),
                });
            }
        }
        displaced = (displaced + 1).min(DISTANCE_MAX);
        bucket = next(bucket, entries.len());
    }
    None
}

fn validate_entries(entries: &[Entry]) -> Result<usize, Error> {
    valid_capacity(entries.len())?;
    let mut hashed = 0;
    for (bucket, slot) in entries.iter().enumerate() {
        if slot.index == 0 {
            if slot.distance != 0 {
                return Err(Error::InvalidBuckets);
            }
            continue;
        }
        let entry = entries
            .get(slot.index as usize)
            .ok_or(Error::InvalidBuckets)?;
        if entry.object == 0
            || slot.distance != distance(bucket, home(entry.object, entries.len()), entries.len())
        {
            return Err(Error::InvalidBuckets);
        }
        // This rejects broken probe paths, repeated objects and repeated indices.
        if lookup(entries, entry.object).map(|found| found.index) != Some(slot.index) {
            return Err(Error::InvalidBuckets);
        }
        hashed += 1;
    }
    if hashed >= entries.len() {
        return Err(Error::InvalidBuckets);
    }
    // Two buckets pointing at one entry can both pass lookup's index test.
    // A second probe count catches those without needing allocation.
    for slot in entries {
        if slot.index != 0
            && entries
                .iter()
                .filter(|other| other.index == slot.index)
                .count()
                != 1
        {
            return Err(Error::InvalidBuckets);
        }
    }
    Ok(hashed)
}

impl<'a> ReverseTable<'a> {
    /// Clear every bucket, retain capability data, and start an empty reverse map.
    pub fn empty(entries: &'a mut [Entry]) -> Result<Self, Error> {
        valid_capacity(entries.len())?;
        for entry in entries.iter_mut() {
            entry.index = 0;
            entry.distance = 0;
        }
        Ok(Self { entries, hashed: 0 })
    }

    /// Import existing table state after complete, allocation-free validation.
    ///
    /// Validation is O(n²) in the worst case and belongs at a trusted migration
    /// or serialization boundary, not on every kernel lookup. No data is changed.
    pub fn from_entries(entries: &'a mut [Entry]) -> Result<Self, Error> {
        let hashed = validate_entries(entries)?;
        Ok(Self { entries, hashed })
    }

    /// Number of physical entries/buckets, including reserved entry zero.
    pub fn capacity(&self) -> usize {
        self.entries.len()
    }
    /// Number of active reverse mappings, matching `is_table_hashed`.
    pub const fn len(&self) -> usize {
        self.hashed
    }
    /// Whether no reverse mappings exist.
    pub const fn is_empty(&self) -> bool {
        self.hashed == 0
    }
    /// Immutable view of all data and bucket fields, suitable for snapshots.
    pub fn entries(&self) -> &[Entry] {
        self.entries
    }
    /// Read an entry, including entry zero for free-list bookkeeping.
    pub fn entry(&self, index: u32) -> Option<&Entry> {
        self.entries.get(index as usize)
    }
    /// End the table borrow, returning storage without clearing either field set.
    pub fn into_entries(self) -> &'a mut [Entry] {
        self.entries
    }

    /// Locate an object, corresponding to both `ipc_hash_lookup` functions.
    pub fn lookup(&self, object: usize) -> Option<Found> {
        lookup(self.entries, object)
    }

    fn checked_index(&self, index: u32) -> Result<usize, Error> {
        if index == 0 || index as usize >= self.entries.len() {
            Err(Error::InvalidIndex)
        } else {
            Ok(index as usize)
        }
    }

    fn bucket_for_index(&self, index: u32) -> Option<usize> {
        let entry = self.entries.get(index as usize)?;
        if entry.object == 0 {
            return None;
        }
        let mut bucket = home(entry.object, self.entries.len());
        for _ in 0..self.entries.len() {
            if self.entries[bucket].index == 0 {
                return None;
            }
            if self.entries[bucket].index == index {
                return Some(bucket);
            }
            bucket = next(bucket, self.entries.len());
        }
        None
    }

    /// Replace un-hashed entry data, preserving the bucket stored at that same index.
    pub fn set_entry(
        &mut self,
        index: u32,
        object: usize,
        bits: u32,
        request: u32,
    ) -> Result<(), Error> {
        let position = self.checked_index(index)?;
        if self.bucket_for_index(index).is_some() {
            return Err(Error::EntryAlreadyHashed);
        }
        let entry = &mut self.entries[position];
        entry.object = object;
        entry.bits = bits;
        entry.request = request;
        Ok(())
    }

    /// Change generation/rights metadata without changing object identity or buckets.
    ///
    /// Caller remains responsible for removing mappings when an entry is no
    /// longer a pure send right; this is a mechanism, not a rights policy engine.
    pub fn set_metadata(&mut self, index: u32, bits: u32, request: u32) -> Result<(), Error> {
        let position = self.checked_index(index)?;
        self.entries[position].bits = bits;
        self.entries[position].request = request;
        Ok(())
    }

    /// Insert one entry using the source's exact Robin Hood swap rule.
    ///
    /// The entry must have a nonnull unique object. At most `capacity - 1`
    /// entries can be inserted. Whether its rights permit reverse mapping is
    /// intentionally the IPC caller's responsibility, as in the original.
    pub fn insert(&mut self, index: u32) -> Result<Found, Error> {
        let position = self.checked_index(index)?;
        let entry = self.entries[position];
        if entry.object == 0 {
            return Err(Error::NullObject);
        }
        if self.lookup(entry.object).is_some() {
            return Err(Error::ObjectAlreadyHashed);
        }
        if self.hashed >= self.entries.len() - 1 {
            return Err(Error::Full);
        }
        let mut bucket = home(entry.object, self.entries.len());
        let mut displaced = 0;
        let mut inserted = index;
        while self.entries[bucket].index != 0 {
            if self.entries[bucket].distance < displaced {
                core::mem::swap(&mut displaced, &mut self.entries[bucket].distance);
                core::mem::swap(&mut inserted, &mut self.entries[bucket].index);
            }
            displaced = (displaced + 1).min(DISTANCE_MAX);
            bucket = next(bucket, self.entries.len());
        }
        self.entries[bucket].index = inserted;
        self.entries[bucket].distance = displaced;
        self.hashed += 1;
        Ok(Found {
            index,
            name: make_name(index, entry.generation()),
        })
    }

    /// Remove a mapped entry with exact backshift deletion; retain its capability data.
    pub fn remove(&mut self, index: u32) -> Result<Found, Error> {
        let position = self.checked_index(index)?;
        let entry = self.entries[position];
        if entry.object == 0 {
            return Err(Error::NullObject);
        }
        let mut hole = self.bucket_for_index(index).ok_or(Error::EntryNotHashed)?;
        loop {
            let following = next(hole, self.entries.len());
            let slot = self.entries[following];
            if slot.index == 0 || slot.distance == 0 {
                self.entries[hole].index = 0;
                self.entries[hole].distance = 0;
                break;
            }
            let displaced = if slot.distance == DISTANCE_MAX {
                distance(
                    hole,
                    home(self.entries[slot.index as usize].object, self.entries.len()),
                    self.entries.len(),
                )
            } else {
                slot.distance - 1
            };
            self.entries[hole].index = slot.index;
            self.entries[hole].distance = displaced;
            hole = following;
        }
        self.hashed -= 1;
        Ok(Found {
            index,
            name: make_name(index, entry.generation()),
        })
    }

    /// Validate every mapping, distance, lookup path and retained count without mutation.
    pub fn validate(&self) -> Result<(), Error> {
        if validate_entries(self.entries)? != self.hashed {
            return Err(Error::InvalidBuckets);
        }
        Ok(())
    }

    /// Rehash a consistent snapshot into equal/larger caller-owned storage.
    ///
    /// All capability fields and entry indices are retained; extra entries are
    /// zeroed. Mappings are inserted in old bucket order. This does not implement
    /// the concurrent `ipc_entry_grow_table` retry/SMR/free-list protocol.
    pub fn rehash_into<'b>(&self, destination: &'b mut [Entry]) -> Result<ReverseTable<'b>, Error> {
        valid_capacity(destination.len())?;
        if destination.len() < self.entries.len() {
            return Err(Error::DestinationTooSmall);
        }
        destination.fill(Entry::default());
        destination[..self.entries.len()].copy_from_slice(self.entries);
        let mut table = ReverseTable::empty(destination)?;
        for slot in self.entries.iter().filter(|entry| entry.index != 0) {
            // Unique source mappings and a non-smaller destination guarantee success.
            table
                .insert(slot.index)
                .expect("validated table rehash invariant");
        }
        Ok(table)
    }
}
