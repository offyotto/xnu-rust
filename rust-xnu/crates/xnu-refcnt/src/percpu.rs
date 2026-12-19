//! Scalable per-CPU reference counts. The original per-CPU allocation and
//! current-CPU selection are explicit caller-owned storage / CPU indices here.
//! The live-to-dead consolidation protocol is preserved, including cross-CPU
//! negative balances, racing delta rollback, and the single-waiter handshake.

use crate::{group::Tracker, MAX_COUNT};
use core::sync::atomic::{fence, AtomicU64, Ordering};

pub const LIVE: u64 = 1;
pub const WAITER: u64 = 2;
pub const INCREMENT: u64 = 4;

/// Kernel scheduler bridge. `prepare` must register the current thread before
/// the waiter bit is installed. `block` must consume a wake that happened after
/// preparation, even if it happened before block; `cancel` removes enrollment.
/// Spurious returns from block are not allowed. All methods may race with wake.
pub trait Wait: Sync {
    fn prepare(&self);
    fn cancel(&self);
    fn block(&self);
    fn wake(&self);
}

pub struct PerCpu<'a> {
    slots: &'a [AtomicU64],
    waiter: Option<&'a dyn Wait>,
    tracker: Option<Tracker<'a>>,
}

impl<'a> PerCpu<'a> {
    /// Exclusively initializes every slot; the slice must be nonempty and its
    /// indices must remain stable for the lifetime of this counter. `cpu` on
    /// operations is the CPU sampled once by the platform at method entry.
    pub fn new(
        slots: &'a mut [AtomicU64],
        waiter: Option<&'a dyn Wait>,
        tracker: Option<Tracker<'a>>,
    ) -> Self {
        assert!(!slots.is_empty(), "per-CPU refcount needs CPU zero");
        for (cpu, value) in slots.iter_mut().enumerate() {
            *value.get_mut() = LIVE + if cpu == 0 { INCREMENT } else { 0 };
        }
        // Intentionally retain, not initialize/attach: this is what the pinned
        // per-CPU C path does, including its separate child accounting behavior.
        if let Some(t) = tracker {
            t.retain();
        }
        Self {
            slots,
            waiter,
            tracker,
        }
    }

    pub fn cpu_count(&self) -> usize {
        self.slots.len()
    }
    pub fn raw_slot(&self, cpu: usize) -> u64 {
        self.slots[cpu].load(Ordering::Relaxed)
    }
    pub fn count(&self) -> u32 {
        let value = self.raw_slot(0);
        if value & LIVE != 0 {
            MAX_COUNT
        } else {
            (value / INCREMENT) as u32
        }
    }

    // None means no local modification was attempted. Some(cpu) means fetch
    // already happened, and may need correction if kill won the intervening race.
    fn delta(&self, cpu: usize, retain: bool) -> (u64, Option<usize>) {
        let slot = &self.slots[cpu];
        let value = slot.load(Ordering::Relaxed);
        if value & LIVE == 0 {
            return (value, None);
        }
        let previous = if retain {
            slot.fetch_add(INCREMENT, Ordering::Relaxed)
        } else {
            slot.fetch_sub(INCREMENT, Ordering::Release)
        };
        (previous, Some(cpu))
    }

    pub fn retain(&self, cpu: usize) {
        let (previous, changed) = self.delta(cpu, true);
        if previous & LIVE == 0 {
            self.retain_slow(previous, changed);
        }
        if let Some(t) = self.tracker {
            t.retain();
        }
    }

    fn retain_slow(&self, mut previous: u64, changed: Option<usize>) {
        if let Some(c) = changed.filter(|c| *c > 0) {
            self.slots[c].fetch_sub(INCREMENT, Ordering::Relaxed);
        }
        if changed != Some(0) {
            previous = self.slots[0].fetch_add(INCREMENT, Ordering::Relaxed);
            if previous & LIVE != 0 {
                return;
            }
        }
        assert!(previous != 0, "os_pcpu_ref: attempted resurrection");
        assert!(
            previous < u64::from(MAX_COUNT) * INCREMENT,
            "os_pcpu_ref: overflow"
        );
    }

    /// Unlike ordinary retain_try, this fails as soon as this CPU's live flag
    /// is cleared by kill, even while outstanding dead references remain.
    pub fn retain_try(&self, cpu: usize) -> bool {
        let slot = &self.slots[cpu];
        let mut old = slot.load(Ordering::Relaxed);
        loop {
            if old & LIVE == 0 {
                return false;
            }
            match slot.compare_exchange_weak(
                old,
                old.wrapping_add(INCREMENT),
                Ordering::Relaxed,
                Ordering::Relaxed,
            ) {
                Ok(_) => {
                    if let Some(t) = self.tracker {
                        t.retain();
                    }
                    return true;
                }
                Err(observed) => old = observed,
            }
        }
    }

    /// Release a reference guaranteed not to be final. No wake/final acquire
    /// path is used, matching the separate source fast path.
    pub fn release_live(&self, cpu: usize) {
        if let Some(t) = self.tracker {
            t.release();
        }
        let (previous, changed) = self.delta(cpu, false);
        if previous & LIVE == 0 {
            self.release_live_slow(previous, changed);
        }
    }

    fn release_live_slow(&self, mut previous: u64, changed: Option<usize>) {
        if let Some(c) = changed.filter(|c| *c > 0) {
            self.slots[c].fetch_add(INCREMENT, Ordering::Relaxed);
        }
        if changed != Some(0) {
            previous = self.slots[0].fetch_sub(INCREMENT, Ordering::Release);
            if previous & LIVE != 0 {
                return;
            }
        }
        assert!(
            previous >= 2 * INCREMENT,
            "os_pcpu_ref: unexpected final release"
        );
    }

    #[must_use]
    pub fn release(&self, cpu: usize) -> u32 {
        let tracker = self.tracker;
        if let Some(t) = tracker {
            t.release();
        }
        let (previous, changed) = self.delta(cpu, false);
        if previous & LIVE != 0 {
            return MAX_COUNT;
        }
        self.release_slow(previous, changed, tracker)
    }

    fn release_slow(
        &self,
        mut previous: u64,
        changed: Option<usize>,
        tracker: Option<Tracker<'_>>,
    ) -> u32 {
        if let Some(c) = changed.filter(|c| *c > 0) {
            self.slots[c].fetch_add(INCREMENT, Ordering::Relaxed);
        }
        let root = &self.slots[0];
        if changed != Some(0) {
            previous = root.fetch_sub(INCREMENT, Ordering::Release);
            if previous & LIVE != 0 {
                return MAX_COUNT;
            }
        }
        let mut next = previous
            .checked_sub(INCREMENT)
            .expect("os_pcpu_ref: over-release");
        fence(Ordering::Acquire);
        if next == WAITER {
            root.fetch_and(!WAITER, Ordering::Release);
            self.waiter
                .expect("missing scheduler for enrolled waiter")
                .wake();
            next = 0;
        }
        if next == 0 {
            if let Some(t) = tracker {
                t.drop_count();
            }
        }
        (next / INCREMENT) as u32
    }

    /// Consolidates every secondary CPU into CPU zero, marks the counter dead
    /// and drops its creation reference. Exactly one kill is permitted.
    #[must_use]
    pub fn kill(&self) -> u32 {
        let tracker = self.tracker;
        if let Some(t) = tracker {
            t.release();
        }
        let mut total = 0u64;
        for cpu in (1..self.slots.len()).rev() {
            let previous = self.slots[cpu].swap(0, Ordering::Relaxed);
            assert!(previous & LIVE != 0, "os_pcpu_ref: double-kill");
            total = total.wrapping_add(previous.wrapping_sub(LIVE));
        }
        total = total.wrapping_sub(LIVE + INCREMENT);
        let next = self.slots[0]
            .fetch_add(total, Ordering::AcqRel)
            .wrapping_add(total);
        assert!(next & LIVE == 0, "os_pcpu_ref: double-kill");
        assert!(
            next < u64::from(MAX_COUNT) * INCREMENT,
            "os_pcpu_ref: overflow"
        );
        if next == 0 {
            if let Some(t) = tracker {
                t.drop_count();
            }
        }
        (next / INCREMENT) as u32
    }

    /// Wait on the provided scheduler bridge after kill. The source's fast
    /// zero path requires no scheduler. Only one outstanding waiter is legal.
    pub fn wait_for_death(&self) {
        let root = &self.slots[0];
        let mut old = root.load(Ordering::Relaxed);
        if old == 0 {
            fence(Ordering::Acquire);
            return;
        }
        let waiter = self
            .waiter
            .expect("wait_for_death needs a scheduler bridge");
        waiter.prepare();
        old = root.load(Ordering::Relaxed);
        loop {
            assert!(
                old & (WAITER | LIVE) == 0,
                "os_pcpu_ref: invalid wait (live or already waiting)"
            );
            if old == 0 {
                fence(Ordering::Acquire);
                waiter.cancel();
                return;
            }
            match root.compare_exchange_weak(
                old,
                old | WAITER,
                Ordering::Relaxed,
                Ordering::Relaxed,
            ) {
                Ok(_) => {
                    waiter.block();
                    return;
                }
                Err(observed) => old = observed,
            }
        }
    }

    /// Validate that storage can be reclaimed. Consuming self rules out live
    /// Rust borrows; the platform still owns the actual per-CPU allocation.
    /// As in C, destruction may implicitly kill a never-used live count.
    pub fn destroy(self) {
        let mut value = self.raw_slot(0);
        if value & LIVE != 0 {
            value = u64::from(self.kill());
        } else {
            for cpu in (1..self.slots.len()).rev() {
                value |= self.raw_slot(cpu);
            }
        }
        assert!(
            value == 0,
            "os_pcpu_ref: destroying live/nonzero/waited counter"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Explicitly split the source delta between its initial live load and its
    // RMW, then drive the same production slow paths after an intervening kill.
    // This deterministically covers rollback paths that a stress test may miss.
    #[test]
    fn kill_between_live_load_and_retain_rmw() {
        for cpu in 0..3 {
            let mut slots = [const { AtomicU64::new(0) }; 3];
            let rc = PerCpu::new(&mut slots, None, None);
            rc.retain(0);
            assert_ne!(rc.raw_slot(cpu) & LIVE, 0); // delta's first load
            assert_eq!(rc.kill(), 1);
            let previous = rc.slots[cpu].fetch_add(INCREMENT, Ordering::Relaxed);
            assert_eq!(previous & LIVE, 0);
            rc.retain_slow(previous, Some(cpu));
            assert_eq!(rc.count(), 2);
            for c in 1..3 {
                assert_eq!(rc.raw_slot(c), 0);
            }
            rc.release_live(0);
            assert_eq!(rc.release(0), 0);
            rc.destroy();
        }
    }

    #[test]
    fn kill_between_live_load_and_release_rmw() {
        for cpu in 0..3 {
            let mut slots = [const { AtomicU64::new(0) }; 3];
            let rc = PerCpu::new(&mut slots, None, None);
            rc.retain(0);
            assert_ne!(rc.raw_slot(cpu) & LIVE, 0);
            assert_eq!(rc.kill(), 1);
            let previous = rc.slots[cpu].fetch_sub(INCREMENT, Ordering::Release);
            assert_eq!(rc.release_slow(previous, Some(cpu), None), 0);
            for c in 0..3 {
                assert_eq!(rc.raw_slot(c), 0);
            }
            rc.destroy();
        }
    }

    #[test]
    fn kill_between_live_load_and_live_release_rmw() {
        for cpu in 0..3 {
            let mut slots = [const { AtomicU64::new(0) }; 3];
            let rc = PerCpu::new(&mut slots, None, None);
            rc.retain(0);
            rc.retain(0);
            assert_ne!(rc.raw_slot(cpu) & LIVE, 0);
            assert_eq!(rc.kill(), 2);
            let previous = rc.slots[cpu].fetch_sub(INCREMENT, Ordering::Release);
            rc.release_live_slow(previous, Some(cpu));
            assert_eq!(rc.count(), 1);
            for c in 1..3 {
                assert_eq!(rc.raw_slot(c), 0);
            }
            assert_eq!(rc.release(0), 0);
            rc.destroy();
        }
    }

    #[test]
    fn redirect_to_root_during_partially_completed_kill() {
        for operation in 0..3 {
            let mut slots = [const { AtomicU64::new(0) }; 2];
            let rc = PerCpu::new(&mut slots, None, None);
            if operation != 0 {
                rc.retain(0);
            }
            if operation == 2 {
                rc.retain(0);
            }
            // First half of the two-CPU kill: secondary cleared, root still live.
            assert_eq!(rc.slots[1].swap(0, Ordering::Relaxed), LIVE);
            match operation {
                0 => rc.retain(1),
                1 => assert_eq!(rc.release(1), MAX_COUNT),
                2 => rc.release_live(1),
                _ => unreachable!(),
            }
            // Second half: consolidate the saved zero secondary balance and
            // release creation reference. This is kill's exact root RMW.
            rc.slots[0].fetch_sub(LIVE + INCREMENT, Ordering::AcqRel);
            let expected = if operation == 1 { 0 } else { 1 };
            assert_eq!(rc.count(), expected);
            if expected != 0 {
                assert_eq!(rc.release(0), 0);
            }
            rc.destroy();
        }
    }
}
