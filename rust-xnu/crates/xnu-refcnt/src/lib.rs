//! Allocation-free reference-count mechanisms corresponding to XNU's
//! `libkern/os/refcnt.c`. These counters do not themselves own or free objects.
//! The caller must keep the counter and all associated resources alive through
//! every operation, including unsuccessful `retain_try` calls.
//!
//! Explicit C panic paths remain fatal; the masked initializer C assert follows
//! MACH_ASSERT through cfg(xnu_mach_assert), not Cargo debug_assertions. Production integration
//! requires panic=abort / a kernel panic handler. Some violations are checked
//! after an atomic modification, exactly as in C; do not catch a panic and reuse
//! that counter. Locked operations require `&mut self`, excluding atomic users.
#![no_std]
#![forbid(unsafe_code)]

use core::sync::atomic::{AtomicU32, Ordering};

pub mod group;
pub mod percpu;

/// Guard-bit boundary checked against the *old raw value* on every retain.
pub const MAX_COUNT: u32 = 0x0fff_ffff;

fn check_retain(value: u32, floor: u32) {
    assert!(value < MAX_COUNT, "os_refcnt: overflow");
    assert!(value >= floor, "os_refcnt: attempted resurrection");
}

/// A four-byte C-layout atomic reference count. Zeroed counters can be inspected
/// or tried, but must not be retained unconditionally or released.
#[repr(transparent)]
pub struct RefCount(AtomicU32);

impl RefCount {
    /// Creates an initialized count. Like XNU, this checks nonzero but does not
    /// reject counts at or above the retain guard boundary.
    pub const fn new(count: u32) -> Self {
        assert!(count != 0, "os_refcnt: underflow");
        Self(AtomicU32::new(count))
    }

    pub const fn zeroed() -> Self {
        Self(AtomicU32::new(0))
    }

    /// An observation only; it is not a synchronization or liveness guarantee.
    pub fn count(&self) -> u32 {
        self.0.load(Ordering::Relaxed)
    }

    pub fn retain(&self) {
        self.retain_floor(1);
    }

    pub fn retain_floor(&self, floor: u32) {
        assert!(floor != 0, "refcount floor must be >= 1");
        let old = self.0.fetch_add(1, Ordering::Relaxed);
        check_retain(old, floor);
    }

    pub fn retain_try(&self) -> bool {
        self.retain_floor_try(1)
    }

    pub fn retain_floor_try(&self, floor: u32) -> bool {
        assert!(floor != 0, "refcount floor must be >= 1");
        try_retain(&self.0, 1, floor, 0, Ordering::Relaxed).is_some()
    }

    /// Release publication followed by an acquire load on the final decrement.
    /// Only a returned zero authorizes the caller's final-reference path.
    #[must_use]
    pub fn release(&self) -> u32 {
        release(&self.0, 1, Ordering::Release, Ordering::Acquire)
    }

    #[must_use]
    pub fn release_relaxed(&self) -> u32 {
        release(&self.0, 1, Ordering::Relaxed, Ordering::Relaxed)
    }

    /// Legacy explicit ordering. Invalid load orderings panic before mutation.
    #[must_use]
    pub fn release_explicit(&self, decrement: Ordering, final_load: Ordering) -> u32 {
        validate_load_order(final_load);
        release(&self.0, 1, decrement, final_load)
    }

    pub fn release_live(&self) {
        assert!(self.release() != 0, "os_refcnt: unexpected final release");
    }

    pub fn release_last(&self) {
        assert!(self.release() == 0, "os_refcnt: expected final release");
    }

    pub fn retain_locked(&mut self) {
        self.retain_floor_locked(1);
    }

    pub fn retain_floor_locked(&mut self, floor: u32) {
        assert!(floor != 0, "refcount floor must be >= 1");
        let value = self.0.get_mut();
        check_retain(*value, floor);
        *value += 1;
    }

    #[must_use]
    pub fn release_locked(&mut self) -> u32 {
        let value = self.0.get_mut();
        assert!(*value >= 1, "os_refcnt: underflow");
        *value -= 1;
        *value
    }

    pub fn release_live_locked(&mut self) {
        assert!(
            self.release_locked() != 0,
            "os_refcnt: unexpected final release"
        );
    }
}

fn validate_load_order(order: Ordering) {
    assert!(
        matches!(
            order,
            Ordering::Relaxed | Ordering::Acquire | Ordering::SeqCst
        ),
        "final load requires Relaxed, Acquire or SeqCst ordering"
    );
}

fn release(atomic: &AtomicU32, n: u32, order: Ordering, final_order: Ordering) -> u32 {
    let old = atomic.fetch_sub(n, order);
    assert!(old >= n, "os_refcnt: underflow");
    let next = old - n;
    if next < n {
        // The source uses a load, not merely a compiler fence. This is required
        // even when the masked counter's final value contains reserved flags.
        let _ = atomic.load(final_order);
    }
    next
}

fn try_retain(atomic: &AtomicU32, n: u32, floor: u32, reject: u32, order: Ordering) -> Option<u32> {
    let mut old = atomic.load(Ordering::Relaxed);
    loop {
        if old < floor || old & reject != 0 {
            return None;
        }
        let next = old.wrapping_add(n);
        match atomic.compare_exchange_weak(old, next, order, Ordering::Relaxed) {
            Ok(_) => {
                assert!(old < MAX_COUNT, "os_refcnt: overflow");
                return Some(next);
            }
            Err(observed) => old = observed,
        }
    }
}

/// Raw reference count with B low bits reserved for independently atomic flags.
/// All references to the same storage must use the same B. The type encodes
/// that invariant and keeps the layout exactly one atomic u32.
#[repr(transparent)]
pub struct MaskedRefCount<const B: u32>(AtomicU32);

impl<const B: u32> MaskedRefCount<B> {
    const VALID_BITS: () = assert!(B <= 26, "bitwise reference count limited to 26 bits");
    pub const INCREMENT: u32 = {
        let () = Self::VALID_BITS;
        1u32 << B
    };
    pub const FLAGS: u32 = Self::INCREMENT - 1;

    pub const fn new(count: u32, bits: u32) -> Self {
        let n = Self::INCREMENT;
        // C assert: follows MACH_ASSERT, not the Rust optimization profile.
        #[cfg(xnu_mach_assert)]
        assert!(bits < n, "bits out of range");
        // Preserve unsigned 32-bit shift/truncation of the source initializer.
        let shifted = count << B;
        assert!(shifted >= n, "os_refcnt: underflow");
        Self(AtomicU32::new(shifted | bits))
    }

    pub fn raw(&self) -> u32 {
        self.0.load(Ordering::Relaxed)
    }
    pub fn count(&self) -> u32 {
        self.raw() >> B
    }
    pub fn bits(&self) -> u32 {
        self.raw() & Self::FLAGS
    }

    pub fn retain(&self) {
        self.retain_ordered(Ordering::Relaxed);
    }
    pub fn retain_acquire(&self) {
        self.retain_ordered(Ordering::Acquire);
    }

    fn retain_ordered(&self, order: Ordering) {
        let old = self.0.fetch_add(Self::INCREMENT, order);
        check_retain(old, Self::INCREMENT);
    }

    /// Returns the new raw word, or zero when the reference is dead or any
    /// reject bit is set. Reject masks may intentionally include count bits.
    #[must_use]
    pub fn retain_try(&self, reject_mask: u32) -> u32 {
        try_retain(
            &self.0,
            Self::INCREMENT,
            Self::INCREMENT,
            reject_mask,
            Ordering::Relaxed,
        )
        .unwrap_or(0)
    }

    pub fn retain_try_acquire(&self, reject_mask: u32) -> bool {
        try_retain(
            &self.0,
            Self::INCREMENT,
            Self::INCREMENT,
            reject_mask,
            Ordering::Acquire,
        )
        .is_some()
    }

    #[must_use]
    pub fn release_raw(&self) -> u32 {
        release(
            &self.0,
            Self::INCREMENT,
            Ordering::Release,
            Ordering::Acquire,
        )
    }
    #[must_use]
    pub fn release_raw_relaxed(&self) -> u32 {
        release(
            &self.0,
            Self::INCREMENT,
            Ordering::Relaxed,
            Ordering::Relaxed,
        )
    }
    #[must_use]
    pub fn release(&self) -> u32 {
        self.release_raw() >> B
    }
    #[must_use]
    pub fn release_relaxed(&self) -> u32 {
        self.release_raw_relaxed() >> B
    }

    #[must_use]
    pub fn release_live_raw(&self) -> u32 {
        let raw = self.release_raw();
        assert!(
            raw >= Self::INCREMENT,
            "os_refcnt: unexpected final release"
        );
        raw
    }
    pub fn release_live(&self) {
        let _ = self.release_live_raw();
    }

    #[must_use]
    pub fn release_last_raw(&self) -> u32 {
        let raw = self.release_raw();
        assert!(raw >> B == 0, "os_refcnt: expected final release");
        raw
    }
    pub fn release_last(&self) {
        let _ = self.release_last_raw();
    }

    /// Atomically clear and then set reserved bits only; return the old raw
    /// word. This is a bounded alternative to exposing mutable atomic storage.
    pub fn update_bits(&self, clear: u32, set: u32, order: Ordering) -> u32 {
        assert!((clear | set) & !Self::FLAGS == 0, "bits out of range");
        self.0
            .fetch_update(order, Ordering::Relaxed, |old| Some((old & !clear) | set))
            .expect("unconditional update")
    }
}
