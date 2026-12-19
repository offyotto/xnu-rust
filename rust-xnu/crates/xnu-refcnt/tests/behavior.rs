use std::sync::{
    atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering},
    Barrier, Condvar, Mutex,
};
use xnu_refcnt::{
    group::{Group, TrackedMaskedRefCount, TrackedRefCount},
    percpu::{PerCpu, Wait, INCREMENT, LIVE, WAITER},
    MaskedRefCount, RefCount, MAX_COUNT,
};

#[test]
fn regular_lifecycle_and_floor() {
    let mut rc = RefCount::new(2);
    assert!(!rc.retain_floor_try(3));
    assert_eq!(rc.count(), 2);
    rc.retain_floor(2);
    assert_eq!(rc.count(), 3);
    assert!(rc.retain_floor_try(3));
    rc.retain_locked();
    rc.retain_floor_locked(2);
    assert_eq!(rc.count(), 6);
    assert_eq!(rc.release_locked(), 5);
    rc.release_live_locked();
    assert_eq!(rc.release_relaxed(), 3);
    assert_eq!(rc.release_explicit(Ordering::SeqCst, Ordering::Acquire), 2);
    rc.release_live();
    rc.release_last();
    assert_eq!(rc.count(), 0);
    assert!(!rc.retain_try());
    assert!(!RefCount::zeroed().retain_try());
}

#[test]
fn old_value_guard_boundary_and_mask_flags() {
    let rc = RefCount::new(MAX_COUNT - 1);
    rc.retain();
    assert_eq!(rc.count(), MAX_COUNT);
    assert_eq!(rc.release(), MAX_COUNT - 1);
    let masked = MaskedRefCount::<26>::new(3, (1 << 26) - 2);
    masked.retain_acquire();
    assert_eq!(masked.count(), 4);
    assert_eq!(masked.release(), 3);
    let rc = MaskedRefCount::<3>::new(1, 5);
    assert_eq!(rc.retain_try(1), 0);
    assert!(!rc.retain_try_acquire(4));
    assert_eq!(rc.retain_try(2), 21);
    assert!(rc.retain_try_acquire(2));
    assert_eq!(rc.release_live_raw(), 21);
    assert_eq!(rc.release_relaxed(), 1);
    assert_eq!(rc.update_bits(4, 2, Ordering::AcqRel), 13);
    assert_eq!(rc.bits(), 3);
    assert_eq!(rc.release_last_raw(), 3);
    assert_eq!(rc.count(), 0);
    assert_eq!(rc.retain_try(0), 0);
}

#[test]
fn initialization_matches_defined_unsigned_shift_behavior() {
    let rc = MaskedRefCount::<3>::new(0x2000_0001, 2);
    assert_eq!(rc.raw(), 10); // The source's 32-bit shift truncates high bits.
    assert_eq!(RefCount::new(u32::MAX).count(), u32::MAX);
}

#[test]
fn invariant_violations_panic() {
    for action in [
        || {
            let _ = RefCount::new(0);
        },
        || {
            RefCount::zeroed().retain();
        },
        || {
            let _ = RefCount::zeroed().release();
        },
        || {
            RefCount::new(MAX_COUNT).retain();
        },
        || {
            let _ = RefCount::new(MAX_COUNT).retain_try();
        },
        || {
            RefCount::new(1).retain_floor(2);
        },
        || {
            RefCount::new(1).retain_floor(0);
        },
        || {
            RefCount::new(1).release_live();
        },
        || {
            RefCount::new(2).release_last();
        },
        #[cfg(xnu_mach_assert)]
        || {
            let _ = MaskedRefCount::<3>::new(1, 8);
        },
        || {
            let _ = MaskedRefCount::<3>::new(0, 1);
        },
        || {
            let _ = MaskedRefCount::<2>::new(1, 0).update_bits(4, 0, Ordering::Relaxed);
        },
        || {
            let _ = RefCount::new(1).release_explicit(Ordering::Release, Ordering::Release);
        },
    ] {
        assert!(std::panic::catch_unwind(action).is_err());
    }
}

#[test]
fn tracked_groups_and_masked_final_flags() {
    let enabled = AtomicBool::new(true);
    let root = Group::new("all", None, &enabled, false, None);
    let parent = Group::new("parent", Some(&root), &enabled, false, None);
    let leaf = Group::new("leaf", Some(&parent), &enabled, false, None);
    let mut rc = TrackedRefCount::new(2, leaf.tracker(42));
    rc.retain_locked();
    assert_eq!(rc.release_locked(), 2);
    assert!(rc.retain_try());
    assert!(!rc.retain_floor_try(4));
    rc.release_live();
    rc.release_live();
    rc.release_last();
    for g in [&leaf, &parent, &root] {
        let s = g.snapshot();
        assert_eq!(
            (s.children, s.count, s.retain_total, s.release_total),
            (0, 0, 4, 4)
        );
    }
    let flags = TrackedMaskedRefCount::<2>::new(1, 1, leaf.tracker(43));
    assert_eq!(flags.release_raw(), 1);
    for g in [&leaf, &parent, &root] {
        assert_eq!((g.snapshot().children, g.snapshot().count), (1, 0));
    }
}

#[test]
fn disabled_and_always_enabled_groups() {
    let enabled = AtomicBool::new(false);
    let root = Group::new("all", None, &enabled, false, None);
    let leaf = Group::new("leaf", Some(&root), &enabled, false, None);
    let rc = TrackedRefCount::new(1, leaf.tracker(1));
    rc.retain();
    rc.release_live();
    rc.release_last();
    assert_eq!(root.snapshot().retain_total, 0);
    let always = Group::new("always", Some(&root), &enabled, true, None);
    let rc = TrackedRefCount::new(1, always.tracker(2));
    rc.release_last();
    assert_eq!(root.snapshot().retain_total, 1);
    assert_eq!(root.snapshot().children, 0);
}

#[test]
fn atomic_concurrent_balance() {
    let rc = RefCount::new(1);
    std::thread::scope(|scope| {
        for _ in 0..8 {
            scope.spawn(|| {
                for _ in 0..30_000 {
                    rc.retain();
                    rc.release_live();
                }
            });
        }
    });
    assert_eq!(rc.count(), 1);
    rc.release_last();
}

#[test]
fn final_release_observes_prior_publication() {
    for _ in 0..50 {
        let rc = RefCount::new(9);
        let flags: [AtomicBool; 8] = std::array::from_fn(|_| AtomicBool::new(false));
        let finals = AtomicUsize::new(0);
        std::thread::scope(|scope| {
            for i in 0..8 {
                let r = &rc;
                let f = &flags;
                let n = &finals;
                scope.spawn(move || {
                    f[i].store(true, Ordering::Relaxed);
                    if r.release() == 0 {
                        assert!(f.iter().all(|x| x.load(Ordering::Relaxed)));
                        n.fetch_add(1, Ordering::Relaxed);
                    }
                });
            }
            if rc.release() == 0 {
                assert!(flags.iter().all(|x| x.load(Ordering::Relaxed)));
                finals.fetch_add(1, Ordering::Relaxed);
            }
        });
        assert_eq!(finals.load(Ordering::Relaxed), 1);
    }
}

#[test]
fn retain_try_races_final_release_without_resurrection() {
    for _ in 0..300 {
        let rc = RefCount::new(1);
        let barrier = Barrier::new(2);
        let finals = AtomicUsize::new(0);
        std::thread::scope(|scope| {
            scope.spawn(|| {
                barrier.wait();
                if rc.retain_try() && rc.release() == 0 {
                    finals.fetch_add(1, Ordering::Relaxed);
                }
            });
            barrier.wait();
            if rc.release() == 0 {
                finals.fetch_add(1, Ordering::Relaxed);
            }
        });
        assert_eq!(rc.count(), 0);
        assert_eq!(finals.load(Ordering::Relaxed), 1);
    }
}

#[test]
fn masked_concurrent_flags_and_references() {
    let rc = MaskedRefCount::<8>::new(1, 0);
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                for _ in 0..20_000 {
                    rc.retain_acquire();
                    rc.release_live();
                }
            });
        }
        for i in 0..4 {
            let r = &rc;
            scope.spawn(move || {
                for _ in 0..20_000 {
                    r.update_bits(0, 1 << i, Ordering::Release);
                    r.update_bits(1 << i, 0, Ordering::Relaxed);
                }
                r.update_bits(0, 1 << i, Ordering::Release);
            });
        }
    });
    assert_eq!(rc.count(), 1);
    assert_eq!(rc.bits(), 15);
    assert_eq!(rc.release_last_raw(), 15);
}

#[test]
fn percpu_cross_cpu_debt_consolidates() {
    let mut storage = std::array::from_fn::<_, 4, _>(|_| AtomicU64::new(0));
    let rc = PerCpu::new(&mut storage, None, None);
    assert_eq!(rc.count(), MAX_COUNT);
    rc.retain(1);
    rc.release_live(2);
    assert_eq!(rc.raw_slot(2), LIVE.wrapping_sub(INCREMENT));
    assert!(rc.retain_try(3));
    assert_eq!(rc.kill(), 1);
    for cpu in 1..4 {
        assert_eq!(rc.raw_slot(cpu), 0);
        assert!(!rc.retain_try(cpu));
    }
    assert!(!rc.retain_try(0));
    rc.retain(2);
    rc.release_live(1);
    assert_eq!(rc.release(3), 0);
    rc.wait_for_death();
    rc.destroy();
    let rc = PerCpu::new(&mut storage, None, None);
    rc.destroy();
}

#[test]
fn percpu_kill_races_balanced_cross_cpu_work() {
    for _ in 0..25 {
        let mut slots: [AtomicU64; 8] = std::array::from_fn(|_| AtomicU64::new(0));
        let rc = PerCpu::new(&mut slots, None, None);
        let barrier = Barrier::new(9);
        let finals = AtomicUsize::new(0);
        for cpu in 0..8 {
            rc.retain(cpu);
        }
        std::thread::scope(|scope| {
            for cpu in 0..8 {
                let r = &rc;
                let b = &barrier;
                let f = &finals;
                scope.spawn(move || {
                    b.wait();
                    for _ in 0..5000 {
                        r.retain(cpu);
                        r.release_live((cpu + 3) % 8);
                    }
                    if r.release(cpu) == 0 {
                        f.fetch_add(1, Ordering::Relaxed);
                    }
                });
            }
            barrier.wait();
            for _ in 0..100 {
                std::hint::spin_loop();
            }
            if rc.kill() == 0 {
                finals.fetch_add(1, Ordering::Relaxed);
            }
        });
        assert_eq!(rc.count(), 0);
        assert_eq!(finals.load(Ordering::Relaxed), 1);
        for cpu in 0..8 {
            assert_eq!(rc.raw_slot(cpu), 0);
        }
        rc.destroy();
    }
}

#[derive(Default)]
struct WaitState {
    prepared: bool,
    blocked: bool,
    woken: bool,
}
#[derive(Default)]
struct Scheduler {
    state: Mutex<WaitState>,
    signal: Condvar,
}
impl Wait for Scheduler {
    fn prepare(&self) {
        self.state.lock().unwrap().prepared = true;
    }
    fn cancel(&self) {
        self.state.lock().unwrap().prepared = false;
    }
    fn block(&self) {
        let mut state = self.state.lock().unwrap();
        state.blocked = true;
        self.signal.notify_all();
        while !state.woken {
            state = self.signal.wait(state).unwrap();
        }
        state.prepared = false;
    }
    fn wake(&self) {
        let mut state = self.state.lock().unwrap();
        state.woken = true;
        self.signal.notify_all();
    }
}
#[test]
fn percpu_waiter_enrollment_and_final_wake() {
    let mut slots = [AtomicU64::new(0), AtomicU64::new(0)];
    let waiter = Scheduler::default();
    let rc = PerCpu::new(&mut slots, Some(&waiter), None);
    rc.retain(1);
    assert_eq!(rc.kill(), 1);
    std::thread::scope(|scope| {
        scope.spawn(|| rc.wait_for_death());
        let mut state = waiter.state.lock().unwrap();
        while !state.blocked {
            state = waiter.signal.wait(state).unwrap();
        }
        drop(state);
        assert_eq!(rc.raw_slot(0), INCREMENT | WAITER);
        assert_eq!(rc.release(1), 0);
    });
    assert_eq!(rc.raw_slot(0), 0);
    assert!(waiter.state.lock().unwrap().woken);
    rc.destroy();
}

struct PausedPrepare {
    entered: Barrier,
    resume: Barrier,
    canceled: AtomicBool,
}
impl Wait for PausedPrepare {
    fn prepare(&self) {
        self.entered.wait();
        self.resume.wait();
    }
    fn cancel(&self) {
        self.canceled.store(true, Ordering::Relaxed);
    }
    fn block(&self) {
        panic!("must cancel instead of blocking");
    }
    fn wake(&self) {
        panic!("no waiter bit was published");
    }
}
#[test]
fn percpu_wait_cancels_when_death_precedes_enrollment() {
    let mut slots = [AtomicU64::new(0)];
    let waiter = PausedPrepare {
        entered: Barrier::new(2),
        resume: Barrier::new(2),
        canceled: AtomicBool::new(false),
    };
    let rc = PerCpu::new(&mut slots, Some(&waiter), None);
    rc.retain(0);
    assert_eq!(rc.kill(), 1);
    std::thread::scope(|scope| {
        scope.spawn(|| rc.wait_for_death());
        waiter.entered.wait();
        assert_eq!(rc.release(0), 0);
        waiter.resume.wait();
    });
    assert!(waiter.canceled.load(Ordering::Relaxed));
    rc.destroy();
}

#[test]
fn percpu_preserves_source_debug_child_accounting() {
    let enabled = AtomicBool::new(true);
    let group = Group::new("all", None, &enabled, false, None);
    let mut storage = [AtomicU64::new(0)];
    let rc = PerCpu::new(&mut storage, None, Some(group.tracker(1)));
    assert_eq!(group.snapshot().children, 0);
    assert_eq!(group.snapshot().count, 1);
    assert_eq!(rc.kill(), 0);
    assert_eq!(group.snapshot().children, u32::MAX);
    assert_eq!(group.snapshot().count, 0);
    rc.destroy();
}

// Native assert policy is independent of Cargo's debug_assertions/profile.
#[test]
fn native_mach_assert_policy() {
    let result = std::panic::catch_unwind(|| MaskedRefCount::<3>::new(1, 8).raw());
    #[cfg(xnu_mach_assert)]
    assert!(result.is_err());
    #[cfg(not(xnu_mach_assert))]
    assert_eq!(result.unwrap(), 8);
}
