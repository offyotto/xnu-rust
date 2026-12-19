//! Hierarchical development/debug accounting. Parent links are immutable Rust
//! references, preventing safe construction of cyclic group trees. Pass an
//! explicit root instead of XNU's lazy write to a global parent pointer.
//!
//! The log hook is the boundary for the kernel's boot-argument parser,
//! backtrace capture and btlog allocator. No fake kernel logger is provided.

use crate::{MaskedRefCount, RefCount};
use core::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operation {
    Retain = 1,
    Release = 2,
}

/// Implementations must be safe for concurrent, potentially reentrant calls.
/// `initialize` corresponds to the first child transition; `finalize` is only
/// called explicitly, not automatically on the last child transition.
pub trait Log: Sync {
    fn initialize(&self, name: &str);
    fn record(&self, identity: usize, operation: Operation);
    fn erase(&self, identity: usize);
    fn finalize(&self);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Snapshot {
    pub children: u32,
    pub count: u32,
    pub retain_total: u64,
    pub release_total: u64,
}

pub struct Group<'a> {
    pub name: &'a str,
    parent: Option<&'a Group<'a>>,
    enabled: &'a AtomicBool,
    always_enabled: bool,
    log: Option<&'a dyn Log>,
    log_active: AtomicBool,
    children: AtomicU32,
    count: AtomicU32,
    retain_total: AtomicU64,
    release_total: AtomicU64,
}

impl<'a> Group<'a> {
    pub const fn new(
        name: &'a str,
        parent: Option<&'a Group<'a>>,
        enabled: &'a AtomicBool,
        always_enabled: bool,
        log: Option<&'a dyn Log>,
    ) -> Self {
        Self {
            name,
            parent,
            enabled,
            always_enabled,
            log,
            log_active: AtomicBool::new(false),
            children: AtomicU32::new(0),
            count: AtomicU32::new(0),
            retain_total: AtomicU64::new(0),
            release_total: AtomicU64::new(0),
        }
    }

    pub fn enabled(&self) -> bool {
        self.always_enabled || self.enabled.load(Ordering::Relaxed)
    }

    /// Independent relaxed observations, not a transactional snapshot.
    pub fn snapshot(&self) -> Snapshot {
        Snapshot {
            children: self.children.load(Ordering::Relaxed),
            count: self.count.load(Ordering::Relaxed),
            retain_total: self.retain_total.load(Ordering::Relaxed),
            release_total: self.release_total.load(Ordering::Relaxed),
        }
    }

    pub fn tracker(&'a self, identity: usize) -> Tracker<'a> {
        Tracker {
            group: self,
            identity,
        }
    }

    /// Explicitly install the configured log, as with os_ref_log_init. The
    /// platform selects eligible logs from boot arguments before construction.
    pub fn initialize_log(&self) {
        if !self.log_active.load(Ordering::Acquire) {
            if let Some(log) = self.log {
                log.initialize(self.name);
                self.log_active.store(true, Ordering::Release);
            }
        }
    }
    pub fn finalize_log(&self) {
        if self.log_active.swap(false, Ordering::AcqRel) {
            if let Some(log) = self.log {
                log.finalize();
            }
        }
    }

    fn ancestors(&self, mut f: impl FnMut(&Self)) {
        let mut current = Some(self);
        while let Some(group) = current {
            f(group);
            current = group.parent;
        }
    }

    fn record(&self, identity: usize, operation: Operation) {
        let mut current = Some(self);
        while let Some(group) = current {
            if group.log_active.load(Ordering::Acquire) {
                if let Some(log) = group.log {
                    log.record(identity, operation);
                    return;
                }
            }
            current = group.parent;
        }
    }

    fn erase(&self, identity: usize) {
        let mut current = Some(self);
        while let Some(group) = current {
            if !group.enabled() {
                return;
            }
            if group.log_active.load(Ordering::Acquire) {
                if let Some(log) = group.log {
                    log.erase(identity);
                    return;
                }
            }
            current = group.parent;
        }
    }
}

/// Explicit stable identity avoids using an address that changes when a Rust
/// counter is moved. Use the same tracker throughout a counter's lifetime.
#[derive(Clone, Copy)]
pub struct Tracker<'a> {
    group: &'a Group<'a>,
    identity: usize,
}

impl Tracker<'_> {
    pub(crate) fn initialize(self, count: u32) {
        if !self.group.enabled() {
            return;
        }
        self.group.ancestors(|g| {
            if g.children.fetch_add(1, Ordering::Relaxed) == 0 {
                g.initialize_log();
            }
            g.count.fetch_add(count, Ordering::Relaxed);
            g.retain_total.fetch_add(count as u64, Ordering::Relaxed);
        });
        for _ in 0..count {
            self.group.record(self.identity, Operation::Retain);
        }
    }
    pub(crate) fn retain(self) {
        if !self.group.enabled() {
            return;
        }
        self.group.ancestors(|g| {
            g.count.fetch_add(1, Ordering::Relaxed);
            g.retain_total.fetch_add(1, Ordering::Relaxed);
        });
        self.group.record(self.identity, Operation::Retain);
    }
    pub(crate) fn release(self) {
        if !self.group.enabled() {
            return;
        }
        self.group.record(self.identity, Operation::Release);
        self.group.ancestors(|g| {
            g.count.fetch_sub(1, Ordering::Relaxed);
            g.release_total.fetch_add(1, Ordering::Relaxed);
        });
    }
    pub(crate) fn drop_count(self) {
        if !self.group.enabled() {
            return;
        }
        self.group.erase(self.identity);
        self.group.ancestors(|g| {
            g.children.fetch_sub(1, Ordering::Relaxed);
        });
    }
}

/// Tracked ordinary count. Tracking does not implement Drop: release is manual,
/// and merely moving/dropping this wrapper must not invent reference changes.
pub struct TrackedRefCount<'a> {
    counter: RefCount,
    tracker: Tracker<'a>,
}
impl<'a> TrackedRefCount<'a> {
    pub fn new(count: u32, tracker: Tracker<'a>) -> Self {
        let counter = RefCount::new(count);
        tracker.initialize(count);
        Self { counter, tracker }
    }
    pub fn count(&self) -> u32 {
        self.counter.count()
    }
    pub fn retain(&self) {
        self.retain_floor(1);
    }
    pub fn retain_floor(&self, floor: u32) {
        self.counter.retain_floor(floor);
        self.tracker.retain();
    }
    pub fn retain_try(&self) -> bool {
        self.retain_floor_try(1)
    }
    pub fn retain_floor_try(&self, floor: u32) -> bool {
        if !self.counter.retain_floor_try(floor) {
            return false;
        }
        self.tracker.retain();
        true
    }
    #[must_use]
    pub fn release(&self) -> u32 {
        self.release_explicit(Ordering::Release, Ordering::Acquire)
    }
    #[must_use]
    pub fn release_relaxed(&self) -> u32 {
        self.release_explicit(Ordering::Relaxed, Ordering::Relaxed)
    }
    #[must_use]
    pub fn release_explicit(&self, decrement: Ordering, final_load: Ordering) -> u32 {
        crate::validate_load_order(final_load);
        let tracker = self.tracker;
        tracker.release();
        let value = self.counter.release_explicit(decrement, final_load);
        if value == 0 {
            tracker.drop_count();
        }
        value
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
        self.counter.retain_floor_locked(floor);
        self.tracker.retain();
    }
    #[must_use]
    pub fn release_locked(&mut self) -> u32 {
        let tracker = self.tracker;
        tracker.release();
        let value = self.counter.release_locked();
        if value == 0 {
            tracker.drop_count();
        }
        value
    }
}

/// Tracked bitwise count. The source drops group membership only when the *raw
/// word* reaches zero, not when the normalized reference count reaches zero.
/// Nonzero remaining flag bits deliberately retain that accounting distinction.
pub struct TrackedMaskedRefCount<'a, const B: u32> {
    counter: MaskedRefCount<B>,
    tracker: Tracker<'a>,
}
impl<'a, const B: u32> TrackedMaskedRefCount<'a, B> {
    pub fn new(count: u32, bits: u32, tracker: Tracker<'a>) -> Self {
        let counter = MaskedRefCount::new(count, bits);
        tracker.initialize(count);
        Self { counter, tracker }
    }
    pub fn raw(&self) -> u32 {
        self.counter.raw()
    }
    pub fn count(&self) -> u32 {
        self.counter.count()
    }
    pub fn bits(&self) -> u32 {
        self.counter.bits()
    }
    pub fn retain(&self) {
        self.counter.retain();
        self.tracker.retain();
    }
    pub fn retain_acquire(&self) {
        self.counter.retain_acquire();
        self.tracker.retain();
    }
    #[must_use]
    pub fn retain_try(&self, reject: u32) -> u32 {
        let value = self.counter.retain_try(reject);
        if value != 0 {
            self.tracker.retain();
        }
        value
    }
    pub fn retain_try_acquire(&self, reject: u32) -> bool {
        if !self.counter.retain_try_acquire(reject) {
            return false;
        }
        self.tracker.retain();
        true
    }
    #[must_use]
    pub fn release_raw(&self) -> u32 {
        self.release_with(false)
    }
    #[must_use]
    pub fn release_raw_relaxed(&self) -> u32 {
        self.release_with(true)
    }
    fn release_with(&self, relaxed: bool) -> u32 {
        let tracker = self.tracker;
        tracker.release();
        let value = if relaxed {
            self.counter.release_raw_relaxed()
        } else {
            self.counter.release_raw()
        };
        if value == 0 {
            tracker.drop_count();
        }
        value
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
            raw >= MaskedRefCount::<B>::INCREMENT,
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
    pub fn update_bits(&self, clear: u32, set: u32, order: Ordering) -> u32 {
        self.counter.update_bits(clear, set, order)
    }
}
