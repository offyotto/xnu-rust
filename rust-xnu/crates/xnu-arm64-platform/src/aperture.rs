// Portions derived from Apple XNU; see ../NOTICE and root APPLE_LICENSE.
//! `arm_vm_init.c` bootstrap physical-aperture translation.
//!
//! Order, zero-length terminator and unsigned wrap semantics match pinned XNU.
//! Not an address-authorisation API: the C caller panics on `InvalidAddress`.

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Entry {
    pub pa: u64,
    pub va: u64,
    pub len: u64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct LinearMap {
    pub physical_base: u64,
    pub virtual_base: u64,
    /// real_phys_size for PA translation; gPhysSize for VA translation.
    pub size: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct InvalidAddress;

fn lookup(entries: &[Entry], address: u64, physical: bool) -> Option<(u64, u64)> {
    for entry in entries {
        if entry.len == 0 {
            break;
        }
        let (base, target) = if physical {
            (entry.pa, entry.va)
        } else {
            (entry.va, entry.pa)
        };
        // Do NOT replace with address-base < len: that changes the behavior
        // of a wrapping upper bound compared with the original C expression.
        if address >= base && address < base.wrapping_add(entry.len) {
            let offset = address.wrapping_sub(base);
            return Some((target.wrapping_add(offset), entry.len.wrapping_sub(offset)));
        }
    }
    None
}

pub fn physical_to_virtual(
    entries: &[Entry],
    linear: LinearMap,
    pa: u64,
) -> Result<u64, InvalidAddress> {
    if let Some((va, _)) = lookup(entries, pa, true) {
        return Ok(va);
    }
    if pa < linear.physical_base || pa.wrapping_sub(linear.physical_base) >= linear.size {
        return Err(InvalidAddress);
    }
    Ok(pa
        .wrapping_sub(linear.physical_base)
        .wrapping_add(linear.virtual_base))
}

/// `page_size` is the existing configured power of two (4096 or 16384).
/// max_len is updated even on an invalid fallback address, before C panics.
pub fn physical_to_virtual_range(
    entries: &[Entry],
    linear: LinearMap,
    pa: u64,
    page_size: u64,
    max_len: &mut u64,
) -> Result<u64, InvalidAddress> {
    if let Some((va, remaining)) = lookup(entries, pa, true) {
        *max_len = (*max_len).min(remaining);
        return Ok(va);
    }
    let remaining = page_size.wrapping_sub(pa & page_size.wrapping_sub(1));
    *max_len = (*max_len).min(remaining);
    physical_to_virtual(&[], linear, pa)
}

pub fn virtual_to_physical(
    entries: &[Entry],
    linear: LinearMap,
    va: u64,
) -> Result<u64, InvalidAddress> {
    if let Some((pa, _)) = lookup(entries, va, false) {
        return Ok(pa);
    }
    if va < linear.virtual_base || va.wrapping_sub(linear.virtual_base) >= linear.size {
        return Err(InvalidAddress);
    }
    Ok(va
        .wrapping_sub(linear.virtual_base)
        .wrapping_add(linear.physical_base))
}
