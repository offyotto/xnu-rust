use std::sync::{
    atomic::{AtomicU32, Ordering},
    Arc, Barrier,
};
use std::thread;
use xnu_iokit_runtime::object::*;

#[test]
fn tagged_buckets_and_final_free() {
    let raw = AtomicU32::new(1);
    assert_eq!(try_retain(&raw, true, false), RETAIN_OK);
    assert_eq!(raw.load(Ordering::Relaxed), 0x1_0002);
    assert_eq!(release(&raw, false, 1, false), RELEASE_NONE);
    assert_eq!(raw.load(Ordering::Relaxed), 0x1_0001);
    assert_eq!(release(&raw, true, 1, false), RELEASE_FREE);
    assert_eq!(raw.load(Ordering::Relaxed), 0xffff);
    assert_eq!(try_retain(&raw, false, false), RETAIN_FREED);
    assert_eq!(release(&raw, true, 1, false), RELEASE_NONE);
}

#[test]
fn saturation_never_wraps_to_a_live_small_count() {
    for debug in [false, true] {
        let raw = AtomicU32::new(0x3_fffd);
        assert_eq!(try_retain(&raw, true, debug), RETAIN_OK);
        assert_eq!(raw.load(Ordering::Relaxed), 0x4_fffe);
        assert_eq!(
            try_retain(&raw, true, debug),
            if debug { RETAIN_PEGGED } else { RETAIN_OK }
        );
        assert_eq!(
            release(&raw, true, 1, debug),
            if debug { RELEASE_PEGGED } else { RELEASE_NONE }
        );
        assert_eq!(raw.load(Ordering::Relaxed), 0x4_fffe);
    }
}

#[test]
fn corruption_is_checked_after_cas_and_before_free() {
    let raw = AtomicU32::new(0x2_0002);
    assert_eq!(release(&raw, false, 1, false), RELEASE_CORRUPT);
    assert_eq!(raw.load(Ordering::Relaxed), 0x2_0001);
    let raw = AtomicU32::new(0x1_0001);
    assert_eq!(release(&raw, false, 1, false), RELEASE_CORRUPT);
    assert_eq!(raw.load(Ordering::Relaxed), 0xffff);
}

#[test]
fn signed_release_threshold_and_zero_count_match_source() {
    let raw = AtomicU32::new(1);
    assert_eq!(release(&raw, false, -1, false), RELEASE_NONE);
    assert_eq!(count(&raw), 0);
    // OSObject does not have os_refcnt's zero-resurrection check. Its freeing
    // sentinel is ffff, and changing this would silently change the contract.
    assert_eq!(try_retain(&raw, false, false), RETAIN_OK);
    assert_eq!(release(&raw, false, 65536, false), RELEASE_FREE);
}

#[test]
fn concurrent_tagged_retain_release_balances_both_buckets() {
    let raw = Arc::new(AtomicU32::new(1));
    thread::scope(|scope| {
        for index in 0..8 {
            let raw = &raw;
            scope.spawn(move || {
                for n in 0..30_000 {
                    let tagged = (n + index) & 1 == 0;
                    assert_eq!(try_retain(raw, tagged, false), RETAIN_OK);
                    assert_eq!(release(raw, tagged, 1, false), RELEASE_NONE);
                }
            });
        }
    });
    assert_eq!(raw.load(Ordering::Relaxed), 1);
    assert_eq!(release(&raw, false, 1, false), RELEASE_FREE);
}

#[test]
fn only_final_releaser_frees_and_observes_preceding_writes() {
    for _ in 0..100 {
        let raw = AtomicU32::new(8);
        let freed = AtomicU32::new(0);
        let values: [AtomicU32; 8] = core::array::from_fn(|_| AtomicU32::new(0));
        let barrier = Barrier::new(8);
        thread::scope(|scope| {
            for index in 0..8 {
                let (raw, freed, values, barrier) = (&raw, &freed, &values, &barrier);
                scope.spawn(move || {
                    barrier.wait();
                    values[index].store(1, Ordering::Relaxed);
                    match release(raw, false, 1, false) {
                        RELEASE_NONE => {}
                        RELEASE_FREE => {
                            freed.fetch_add(1, Ordering::Relaxed);
                            for value in values {
                                assert_eq!(value.load(Ordering::Relaxed), 1);
                            }
                        }
                        _ => panic!("unexpected release action"),
                    }
                });
            }
        });
        assert_eq!(freed.load(Ordering::Relaxed), 1);
        assert_eq!(raw.load(Ordering::Relaxed), 0xffff);
    }
}

#[test]
fn try_retain_racing_final_drop_cannot_resurrect() {
    for _ in 0..200 {
        let raw = AtomicU32::new(1);
        let freed = AtomicU32::new(0);
        let barrier = Barrier::new(2);
        thread::scope(|scope| {
            scope.spawn(|| {
                barrier.wait();
                if try_retain(&raw, false, false) == RETAIN_OK
                    && release(&raw, false, 1, false) == RELEASE_FREE
                {
                    freed.fetch_add(1, Ordering::Relaxed);
                }
            });
            scope.spawn(|| {
                barrier.wait();
                if release(&raw, false, 1, false) == RELEASE_FREE {
                    freed.fetch_add(1, Ordering::Relaxed);
                }
            });
        });
        assert_eq!(freed.load(Ordering::Relaxed), 1);
        assert_eq!(raw.load(Ordering::Relaxed), 0xffff);
    }
}

#[test]
fn private_c_callback_layout() {
    use core::mem::{align_of, offset_of, size_of};
    use xnu_iokit_runtime::matching::{PropertiesOps, PropertyOps};
    let pointer = size_of::<unsafe extern "C" fn()>();
    assert_eq!(size_of::<PropertyOps>(), 4 * pointer);
    assert_eq!(size_of::<PropertiesOps>(), 4 * pointer);
    assert_eq!(
        align_of::<PropertyOps>(),
        align_of::<unsafe extern "C" fn()>()
    );
    assert_eq!(offset_of!(PropertyOps, copy_property), pointer);
    assert_eq!(offset_of!(PropertyOps, release), 3 * pointer);
    assert_eq!(offset_of!(PropertiesOps, compare), 2 * pointer);
}
