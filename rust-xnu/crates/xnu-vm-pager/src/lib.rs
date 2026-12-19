// Copyright (c) 2013-2023 Apple Inc. All rights reserved. See ../NOTICE.
#![no_std]
#![cfg_attr(not(feature = "ffi"), forbid(unsafe_code))]
//! Compressor pager control flow. The kernel adapter keeps C layouts opaque and
//! retains allocation, locks, memory tagging, slot publication and pmap work.
//! Operations require the same VM-object/page ownership as the original caller.
#[cfg(feature = "ffi")]
pub mod ffi;

pub const KERN_SUCCESS: i32 = 0;
pub const KERN_FAILURE: i32 = 5;
pub const KERN_MEMORY_FAILURE: i32 = 9;
pub const KERN_MEMORY_ERROR: i32 = 10;
pub const DECOMPRESS_SUCCESS_SWAPPEDIN: i32 = 1;
pub const DECOMPRESS_NEED_BLOCK: i32 = -2;
pub const DECOMPRESS_FIRST_FAIL_CODE: i32 = -3;
pub const C_DONT_BLOCK: u32 = 1;
pub const C_KEEP: u32 = 2;
pub const C_PAGE_UNMODIFIED: u32 = 8;
pub const DBG_COMPRESSOR_FAULT: i32 = 9;
pub const DBG_COMPRESSOR_SWAPIN_FAULT: i32 = 10;

#[repr(u32)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Triage {
    OutOfRange = 0,
    NoPage = 1,
    DecompressFailed = 2,
}

/// Only the C kernel adapter knows the layout of a pager, slot word, physical
/// page or compressor segment. Handles are short-lived and cannot outlive the
/// owning call. A backend must retain/revalidate slot lifetime under the
/// original VM object and segment locking protocol; `&mut self` is not a
/// substitute for that protocol. The C backend does no new locking here.
pub trait Pager {
    type Slot: Copy;
    fn lookup(&mut self, allocate: bool, offset: u64) -> Option<Self::Slot>;
    fn slot_count(&mut self) -> u32;
    fn occupied(&mut self, slot: Self::Slot) -> bool;
    fn compressed(&mut self, slot: Self::Slot) -> bool;
    fn read(&mut self, page: u32, slot: Self::Slot, flags: u32) -> i32;
    fn write(&mut self, page: u32, slot: Self::Slot, flags: u32) -> i32;
    fn free(&mut self, slot: Self::Slot, flags: u32) -> i32;
    fn triage(&mut self, event: Triage, result: i32);
    /// Preserve the kernel's configuration-dependent `assert(flags & C_DONT_BLOCK)`.
    /// The backend decides whether assertions are enabled; this is not a new
    /// unconditional panic in release builds.
    fn assert_dont_block(&mut self, flags: u32);
}

/// Validated offset conversion. Original wrappers retain their panic strings,
/// alignment checks and overflow return codes. Rounding DOWN unaligned offsets
/// here is intentional: get/put/slot lookup do not require alignment upstream.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Address {
    offset: u64,
    page_index: u32,
}
impl Address {
    pub const fn offset(self) -> u64 {
        self.offset
    }
    pub const fn page_index(self) -> u32 {
        self.page_index
    }
    pub fn new(offset: u64, page_size: u32) -> Option<Self> {
        if page_size == 0 {
            return None;
        }
        let index = offset / u64::from(page_size);
        Some(Self {
            offset,
            page_index: u32::try_from(index).ok()?,
        })
    }
}

/// Presence-only branch of compressor_memory_object_data_request. Kernel
/// wrapper checks alignment, offset overflow and length==0 before entering.
pub fn query(pager: &mut impl Pager, address: Address) -> i32 {
    let slot = pager.lookup(false, address.offset);
    if address.page_index >= pager.slot_count() {
        return KERN_FAILURE;
    }
    match slot {
        Some(slot) if pager.occupied(slot) => KERN_SUCCESS,
        _ => KERN_FAILURE,
    }
}

/// vm_compressor_pager_get after its unchanged C statistics/offset guard.
/// The order of lookup, range/presence checks, fault publication, backend read,
/// tracing and final slot inspection matches the pinned implementation.
pub fn get(
    pager: &mut impl Pager,
    address: Address,
    page: u32,
    flags: u32,
    fault: &mut i32,
    delta: &mut i32,
) -> i32 {
    *delta = 0;
    let slot = pager.lookup(false, address.offset);
    let mut result = if address.page_index >= pager.slot_count() {
        pager.triage(Triage::OutOfRange, 0);
        KERN_MEMORY_FAILURE
    } else if slot.is_none_or(|slot| !pager.occupied(slot)) {
        pager.triage(Triage::NoPage, 0);
        KERN_MEMORY_ERROR
    } else {
        KERN_SUCCESS
    };
    *fault = DBG_COMPRESSOR_FAULT;
    if result == KERN_SUCCESS {
        // Presence was established above; no unchecked pointer is dereferenced.
        if let Some(slot) = slot {
            let read_flags = if pager.compressed(slot) {
                flags
            } else {
                flags | C_PAGE_UNMODIFIED
            };
            let decoded = pager.read(page, slot, read_flags);
            if decoded <= DECOMPRESS_FIRST_FAIL_CODE {
                pager.triage(Triage::DecompressFailed, decoded);
                result = KERN_MEMORY_FAILURE;
            } else if decoded == DECOMPRESS_SUCCESS_SWAPPEDIN {
                *fault = DBG_COMPRESSOR_SWAPIN_FAULT;
            } else if decoded == DECOMPRESS_NEED_BLOCK {
                pager.assert_dont_block(flags);
                result = KERN_FAILURE;
            }
            if result == KERN_SUCCESS && !pager.occupied(slot) {
                *delta -= 1;
            }
        }
    }
    result
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PutOutOfRange;

/// vm_compressor_pager_put after its unchanged C statistics/offset guard.
/// The original ignores the old free result, decrements for the old page even
/// when replacement fails, and increments ONLY when vm_compressor_put succeeds.
/// A missing slot is an invariant failure: the C caller retains the old panic.
pub fn put(
    pager: &mut impl Pager,
    address: Address,
    page: u32,
    flags: u32,
    delta: &mut i32,
) -> Result<i32, PutOutOfRange> {
    *delta = 0;
    let slot = pager.lookup(true, address.offset).ok_or(PutOutOfRange)?;
    if pager.occupied(slot) {
        let _ = pager.free(slot, flags);
        *delta -= 1;
    }
    let result = pager.write(page, slot, flags);
    if result == KERN_SUCCESS {
        *delta += 1;
    }
    Ok(result)
}
