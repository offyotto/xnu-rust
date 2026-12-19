//! OSObject's distinct two-bucket lifetime protocol, not os_refcnt_t.
use core::sync::atomic::{compiler_fence, AtomicU32, Ordering};

// Supported target ABIs store OSObject::retainCount in a four-byte int.
const _: () = assert!(core::mem::size_of::<AtomicU32>() == 4);
const _: () = assert!(core::mem::align_of::<AtomicU32>() <= core::mem::align_of::<u32>());

pub const RETAIN_FREED: u32 = 0;
pub const RETAIN_OK: u32 = 1;
pub const RETAIN_PEGGED: u32 = 2;
pub const RELEASE_NONE: u32 = 0;
pub const RELEASE_FREE: u32 = 1;
pub const RELEASE_PEGGED: u32 = 2;
pub const RELEASE_CORRUPT: u32 = 3;

// os_atomic_cmpxchg also applies release/acquire compiler barriers even if
// the compare fails. Preserve those fences, not just its success ordering.
fn compare_and_swap(raw: &AtomicU32, old: u32, next: u32) -> Result<u32, u32> {
    compiler_fence(Ordering::Release);
    let result = raw.compare_exchange(old, next, Ordering::AcqRel, Ordering::Relaxed);
    compiler_fence(Ordering::Acquire);
    result
}

/// Opaque count observation, not evidence that the object remains alive.
pub fn count(raw: &AtomicU32) -> u32 {
    raw.load(Ordering::Relaxed) & 0xffff
}

/// Tries to retain; DEBUG pegging returns a panic request without modification.
/// The release build leaks a pegged object rather than permitting count wrap.
pub fn try_retain(raw: &AtomicU32, collection: bool, debug: bool) -> u32 {
    let increment = if collection { 0x1_0001 } else { 1 };
    let mut old = raw.load(Ordering::Relaxed);
    loop {
        match old & 0xffff {
            0xffff => return RETAIN_FREED,
            0xfffe => return if debug { RETAIN_PEGGED } else { RETAIN_OK },
            _ => {}
        }
        // Match UInt32 modular arithmetic, including the collection bucket.
        match compare_and_swap(raw, old, old.wrapping_add(increment)) {
            Ok(_) => return RETAIN_OK,
            Err(observed) => old = observed,
        }
    }
}

/// Returns the action for C++ after the successful CAS. Corruption is checked
/// AFTER publication and BEFORE virtual free, exactly as upstream. `when` is
/// signed because C++ promotes the low UInt16 count to int for its comparison.
#[must_use]
pub fn release(raw: &AtomicU32, collection: bool, when: i32, debug: bool) -> u32 {
    let decrement = if collection { 0x1_0001 } else { 1 };
    let mut old = raw.load(Ordering::Relaxed);
    loop {
        match old & 0xffff {
            0xffff => return RELEASE_NONE,
            0xfffe => return if debug { RELEASE_PEGGED } else { RELEASE_NONE },
            _ => {}
        }
        let actual = old.wrapping_sub(decrement);
        let next = if ((actual & 0xffff) as i32) < when {
            0xffff
        } else {
            actual
        };
        match compare_and_swap(raw, old, next) {
            Ok(_) => {
                if (actual & 0xffff) < (actual >> 16) {
                    return RELEASE_CORRUPT;
                }
                return if next == 0xffff {
                    RELEASE_FREE
                } else {
                    RELEASE_NONE
                };
            }
            Err(observed) => old = observed,
        }
    }
}

/// # Safety
/// `raw` must point to a live, aligned 32-bit counter in ordinary coherent
/// memory. It must remain live through this call, and concurrent accesses must
/// be atomic. This function does not acquire an object lifetime reference.
#[no_mangle]
pub unsafe extern "C" fn xnu_iokit_object_count(raw: *const u32) -> u32 {
    // SAFETY: caller guarantees AtomicU32 alignment, storage and atomic access.
    count(unsafe { &*raw.cast::<AtomicU32>() })
}

/// # Safety
/// Same storage/lifetime contract as `xnu_iokit_object_count`. A failed try
/// does not make a call on already deallocated memory safe.
#[no_mangle]
pub unsafe extern "C" fn xnu_iokit_object_try_retain(
    raw: *mut u32,
    collection: u32,
    debug: u32,
) -> u32 {
    // SAFETY: caller guarantees AtomicU32 alignment, storage and atomic access.
    try_retain(
        // SAFETY: the FFI caller guarantees raw is live aligned u32 storage,
        // initialized before publication and accessed only with compatible atomics;
        // the shared AtomicU32 view lasts only for this operation.
        unsafe { &*raw.cast::<AtomicU32>() },
        collection != 0,
        debug != 0,
    )
}

/// # Safety
/// Same storage/lifetime contract as `xnu_iokit_object_count`. On FREE the
/// caller must immediately invoke its single final-release action. CORRUPT
/// or PEGGED requests a nonreturning kernel panic, not a recoverable error.
#[no_mangle]
pub unsafe extern "C" fn xnu_iokit_object_release(
    raw: *mut u32,
    collection: u32,
    when: i32,
    debug: u32,
) -> u32 {
    // SAFETY: caller guarantees AtomicU32 alignment, storage and atomic access.
    release(
        // SAFETY: the FFI caller guarantees raw is live aligned u32 storage,
        // initialized before publication and accessed only with compatible atomics;
        // the shared AtomicU32 view lasts only for this operation.
        unsafe { &*raw.cast::<AtomicU32>() },
        collection != 0,
        when,
        debug != 0,
    )
}
