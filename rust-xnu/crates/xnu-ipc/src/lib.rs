// Copyright (c) 2000-2004 Apple Computer, Inc. All rights reserved.
// Copyright (c) 1991,1990,1989 Carnegie Mellon University. All rights reserved.
// Derived from osfmk/ipc/ipc_entry.c. See LICENSES.

//! Locked IPC namespace-entry lifecycle, not a complete Mach IPC subsystem.
//!
//! The native adapter preserves the real C entry/PAC/SMR layout, object-lock
//! checks, entropy source, resource notifications and growth/lock handoffs.
//! The independent right-ffi module ports selected rights lifecycle paths while
//! preserving native guards, pinned-right policy and ownership handoffs.
//! Claim/allocation only reserve an entry: the caller still initializes its
//! right and marks it modified before unlocking, exactly as in XNU.

#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]

use xnu_ipc_hash::{
    GENERATION_MASK, ROLLOVER_MASK, TYPE_MASK, entry_generation, make_name, name_generation,
    name_index,
};

#[cfg(feature = "kernel-ffi")]
pub mod ffi;

pub mod circle;
pub mod kmsg;
#[cfg(feature = "kmsg-ffi")]
pub mod kmsg_ffi;
#[cfg(feature = "notify-ffi")]
pub mod notify_ffi;
#[cfg(feature = "right-ffi")]
pub mod right_ffi;

pub const KERN_SUCCESS: i32 = 0;
pub const KERN_NO_SPACE: i32 = 3;
pub const KERN_FAILURE: i32 = 5;
pub const KERN_RESOURCE_SHORTAGE: i32 = 6;
pub const KERN_INVALID_TASK: i32 = 16;
pub const KERN_INVALID_VALUE: i32 = 18;
pub const GROW_DEFAULT: u32 = u32::MAX;
const GENERATION_ONE: u32 = 0x0400_0000;

/// Copy of only the capability fields, never the reverse-hash or SMR fields.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Entry<O> {
    pub object: O,
    pub bits: u32,
    pub request: u32,
}

/// Space metadata read while the caller holds the original space lock.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct State {
    pub count: u32,
    pub free: u32,
    pub hashed: u32,
    pub low_mod: u32,
    pub high_mod: u32,
}

/// A reserved entry. Its right is still the caller's responsibility.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Claimed {
    pub name: u32,
    pub index: u32,
}

/// Internal invariant failure; the native adapter panics, it never returns an
/// invented Mach error or continues after an inconsistent kernel state.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Invariant {
    MissingEntry = 1,
    FreeEntryHasObject,
    EmptyFreelist,
    InvalidNext,
    InvalidName,
    WrongObject,
    RequestOutstanding,
    GenerationMismatch,
    InvalidModifiedBounds,
    InvalidEntropy,
    FreelistCycle,
}

/// Boundary to native IPC state. Implementations must enforce the documented
/// kernel synchronization requirements. Safe models can use ordinary values;
/// implementations using raw kernel memory must establish their own safety.
///
/// No reference or table snapshot is retained across `grow`: that operation
/// may unlock, sleep, replace/retire the table, or observe space termination.
/// `grow` returns locked on success (even if inactive), unlocked on failure.
/// `check_object_*` must retain the native waitq/object lock assertions.
pub trait Space {
    type Object: Copy + Eq;
    fn null_object() -> Self::Object;
    fn lock(&mut self);
    fn unlock(&mut self);
    fn active(&self) -> bool;
    fn state(&self) -> State;
    fn maximum_count(&self) -> u32;
    fn entry(&self, index: u32) -> Option<Entry<Self::Object>>;
    fn set_bits(&mut self, index: u32, bits: u32);
    fn set_request(&mut self, index: u32, request: u32);
    fn set_object(&mut self, index: u32, object: Self::Object);
    fn set_free(&mut self, free: u32);
    fn set_modified_bounds(&mut self, low: u32, high: u32);
    /// Return exactly two bits from the existing per-space random generator.
    fn random_roll_bits(&mut self) -> u32;
    fn check_object_claim_lock(&mut self, object: Self::Object);
    fn check_object_dealloc_lock(&mut self, object: Self::Object);
    fn check_limit_exceeded(&mut self);
    fn trace_modified(&mut self, name: u32, bits: u32);
    fn grow(&mut self, target: u32) -> i32;
    fn invariant_failure(&self, reason: Invariant) -> !;
}

fn require<S: Space>(space: &S, condition: bool, reason: Invariant) {
    if !condition {
        space.invariant_failure(reason);
    }
}

fn entry<S: Space>(space: &S, index: u32) -> Entry<S::Object> {
    match space.entry(index) {
        Some(entry) => entry,
        None => space.invariant_failure(Invariant::MissingEntry),
    }
}

/// The generation normalization used by user-visible Mach port names.
pub const fn name_mask(name: u32) -> u32 {
    name | make_name(0, ROLLOVER_MASK)
}

fn make_generation<S: Space>(space: &mut S, bits: u32) -> u32 {
    let roll = space.random_roll_bits();
    require(space, roll < 4, Invariant::InvalidEntropy);
    (bits & GENERATION_MASK) | (roll << 24)
}

fn next_generation<S: Space>(space: &mut S, old: u32) -> u32 {
    let roll = old & ROLLOVER_MASK;
    let delta = GENERATION_ONE + (roll << 2);
    match old.checked_add(delta) {
        Some(new) => new,
        None => make_generation(space, 0),
    }
}

/// Caller holds a read or write lock and the space is active throughout.
/// Generation bits are not normalized here: invalid names must still miss.
pub fn lookup<S: Space>(space: &S, name: u32) -> Option<u32> {
    let index = name_index(name);
    if index == 0 {
        return None;
    }
    let entry = space.entry(index)?;
    if entry_generation(entry.bits) != name_generation(name) || entry.bits & TYPE_MASK == 0 {
        return None;
    }
    Some(index)
}

/// Check availability without allocation. Caller holds the active space's
/// write lock; an object may also be locked. This does not reserve anything.
pub fn hold<S: Space>(space: &mut S, needed: u32) -> i32 {
    let state = space.state();
    // Preserve the unsigned 32-bit C expressions, including their ABI width.
    if state.hashed.wrapping_add(needed) > state.count.wrapping_mul(7) / 8 {
        return KERN_NO_SPACE;
    }
    let mut current = entry(space, 0);
    for _ in 0..needed {
        if current.request == 0 {
            return KERN_NO_SPACE;
        }
        current = entry(space, current.request);
        require(
            space,
            current.object == S::null_object(),
            Invariant::FreeEntryHasObject,
        );
    }
    space.check_limit_exceeded();
    KERN_SUCCESS
}

/// Consume a held entry under the active space's write lock. The object must
/// be null, locked, or not yet initialized. Caller must initialize the right
/// and call `modified` before unlocking. Hash buckets are never overwritten.
pub fn claim<S: Space>(space: &mut S, object: S::Object) -> Claimed {
    let first = entry(space, 0).request;
    require(space, first != 0, Invariant::EmptyFreelist);
    let free = entry(space, first);
    require(
        space,
        free.request < space.state().count,
        Invariant::InvalidNext,
    );
    require(
        space,
        free.object == S::null_object(),
        Invariant::FreeEntryHasObject,
    );
    space.set_request(0, free.request);
    space.set_free(space.state().free.wrapping_sub(1));
    space.check_object_claim_lock(object);
    let generation = next_generation(space, free.bits);
    space.set_bits(first, generation);
    space.set_request(first, 0);
    space.set_object(first, object);
    let name = make_name(first, entry_generation(generation));
    require(space, name != 0 && name != u32::MAX, Invariant::InvalidName);
    Claimed { name, index: first }
}

/// Acquire the space lock and reserve an entry, retrying after growth.
/// Success leaves the lock held; all errors leave it unlocked.
pub fn allocate<S: Space>(space: &mut S, object: S::Object) -> Result<Claimed, i32> {
    space.lock();
    loop {
        if !space.active() {
            space.unlock();
            return Err(KERN_INVALID_TASK);
        }
        if hold(space, 1) == KERN_SUCCESS {
            return Ok(claim(space, object));
        }
        let result = space.grow(GROW_DEFAULT);
        if result != KERN_SUCCESS {
            return Err(result);
        }
    }
}

/// Reserve or find a specific name. Existing entries are returned unchanged
/// only if the generation matches. A newly reserved entry has no right yet.
/// Success leaves the space locked; errors leave it unlocked or never lock.
pub fn allocate_name<S: Space>(space: &mut S, name: u32) -> Result<u32, i32> {
    require(space, name != 0 && name != u32::MAX, Invariant::InvalidName);
    let index = name_index(name);
    let generation = name_generation(name);
    if index > space.maximum_count() {
        return Err(KERN_NO_SPACE);
    }
    if name != name_mask(name) {
        return Err(KERN_INVALID_VALUE);
    }
    if index == 0 {
        return Err(KERN_FAILURE);
    }
    space.lock();
    loop {
        if !space.active() {
            space.unlock();
            return Err(KERN_INVALID_TASK);
        }
        let Some(found) = space.entry(index) else {
            let result = space.grow(index + 1);
            if result != KERN_SUCCESS {
                return Err(result);
            }
            continue;
        };
        if found.bits & TYPE_MASK == 0 {
            let mut previous = 0;
            // The pinned C requires a valid free list. The bound traps corrupt
            // internal state rather than looping forever; valid traces agree.
            let mut remaining = space.state().count;
            while entry(space, previous).request != index {
                require(space, remaining != 0, Invariant::FreelistCycle);
                remaining -= 1;
                previous = entry(space, previous).request;
            }
            space.set_request(previous, found.request);
            space.set_free(space.state().free.wrapping_sub(1));
            if previous > 0 {
                let previous_name =
                    make_name(previous, entry_generation(entry(space, previous).bits));
                modified(space, previous_name);
            }
            let generation = make_generation(space, generation);
            space.set_bits(index, generation);
            space.set_request(index, 0);
            require(
                space,
                found.object == S::null_object(),
                Invariant::FreeEntryHasObject,
            );
            return Ok(index);
        }
        if entry_generation(found.bits) == generation {
            return Ok(index);
        }
        space.unlock();
        return Err(KERN_FAILURE);
    }
}

/// Caller has removed reverse mappings/requests and holds the active space's
/// write lock plus the object's lock (if any). Does not destroy a Mach right.
pub fn deallocate<S: Space>(space: &mut S, object: S::Object, name: u32) {
    let index = name_index(name);
    let old = entry(space, index);
    require(space, old.object == object, Invariant::WrongObject);
    require(space, old.request == 0, Invariant::RequestOutstanding);
    space.check_object_dealloc_lock(object);
    require(space, index > 0, Invariant::InvalidName);
    require(
        space,
        entry_generation(old.bits) == name_generation(name),
        Invariant::GenerationMismatch,
    );
    space.set_bits(index, old.bits & (GENERATION_MASK | ROLLOVER_MASK));
    space.set_request(index, entry(space, 0).request);
    space.set_object(index, S::null_object());
    space.set_request(0, index);
    space.set_free(space.state().free.wrapping_add(1));
    modified(space, name);
}

/// Track a modification for the concurrent grow/rescan protocol. Requires
/// exclusive write access by the lock holder or inactive-space cleaner.
pub fn modified<S: Space>(space: &mut S, name: u32) {
    let index = name_index(name);
    let state = space.state();
    let bits = entry(space, index).bits;
    require(
        space,
        state.low_mod <= state.count && state.high_mod < state.count,
        Invariant::InvalidModifiedBounds,
    );
    space.set_modified_bounds(state.low_mod.min(index), state.high_mod.max(index));
    space.trace_modified(name, bits);
}
