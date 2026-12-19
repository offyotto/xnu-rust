// Portions derived from Apple XNU; see ../NOTICE and root APPLE_LICENSE.
//! Value-only operations from `pmap_pt_geometry.h`; no page-table writes.

pub const PTE_VALID: u32 = 1;
pub const TTE_VALID_TABLE: u32 = 2;
pub const TTE_VALID_BLOCK: u32 = 4;
pub const TTE_TABLE: u32 = 8;
pub const TTE_BLOCK: u32 = 16;

/// Existing pmap geometry guarantees shift < 64. The mask/shift order and final
/// unsigned-int truncation are preserved; high VA tag bits are masked first.
pub const fn index(address: u64, va_mask: u64, index_mask: u64, shift: u64) -> u32 {
    ((address & va_mask & index_mask).wrapping_shr(shift as u32)) as u32
}

/// Distinguishes valid leaf pages, valid non-leaf blocks/tables, and type alone.
/// No access, execute, cache, ownership or physical-address bits are altered.
pub const fn descriptor_flags(entry: u64) -> u32 {
    let mut flags = 0;
    if entry & 3 == 3 {
        flags |= PTE_VALID | TTE_VALID_TABLE;
    }
    if entry & 3 == 1 {
        flags |= TTE_VALID_BLOCK;
    }
    if entry & 2 == 2 {
        flags |= TTE_TABLE;
    } else {
        flags |= TTE_BLOCK;
    }
    flags
}
