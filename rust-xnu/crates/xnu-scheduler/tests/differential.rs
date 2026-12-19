#![cfg(feature = "c-reference")]
use core::mem::{align_of, offset_of, size_of};
use xnu_libkern::queue::QueueEntry;
use xnu_scheduler::{
    accounting::{RunQueueStats, Timer},
    run_queue::RunQueue,
};
extern "C" {
    fn scheduler_reference_run(seed: u64, steps: u32, enabled: i32) -> i32;
    fn scheduler_accounting_reference(seed: u64, steps: u32) -> i32;
    fn scheduler_layout(index: u32) -> usize;
    #[cfg(not(feature = "kernel-tagging"))]
    fn scheduler_clutch_reference(seed: u64, steps: u32) -> i32;
}
// C fixture globals intentionally serialize the whole oracle; use one test.
#[test]
fn actual_c_callers_match_pinned_source() {
    let layout = [
        size_of::<RunQueue>(),
        align_of::<RunQueue>(),
        offset_of!(RunQueue, bitmap),
        offset_of!(RunQueue, queues),
        offset_of!(RunQueue, stats),
        size_of::<Timer>(),
        size_of::<RunQueueStats>(),
        size_of::<QueueEntry>(),
    ];
    for (n, expected) in layout.into_iter().enumerate() {
        assert_eq!(unsafe { scheduler_layout(n as u32) }, expected);
    }
    for seed in [1, 7, 0xa1b2_c3d4, 0x1234_5678_9abc_def1, u64::MAX] {
        for active in [0, 1] {
            assert_eq!(unsafe { scheduler_reference_run(seed, 20_000, active) }, 0);
        }
        assert_eq!(unsafe { scheduler_accounting_reference(seed, 20_000) }, 0);
        #[cfg(not(feature = "kernel-tagging"))]
        assert_eq!(unsafe { scheduler_clutch_reference(seed, 20_000) }, 0);
    }
}

#[test]
fn native_atomic_timer_grab_can_race_rust_writer() {
    use std::{
        cell::UnsafeCell,
        sync::{
            atomic::{AtomicBool, Ordering},
            Arc,
        },
        thread,
    };
    struct Shared(UnsafeCell<Timer>);
    // Exactly one writer and only C relaxed atomic readers after publication.
    unsafe impl Sync for Shared {}
    let timer = Arc::new(Shared(UnsafeCell::new(Timer::new())));
    let done = Arc::new(AtomicBool::new(false));
    let rt = Arc::clone(&timer);
    let rd = Arc::clone(&done);
    extern "C" {
        fn candidate_timer_grab(timer: *mut Timer) -> u64;
    }
    let reader = thread::spawn(move || {
        let mut last = 0;
        while !rd.load(Ordering::Acquire) {
            let value = unsafe { candidate_timer_grab(rt.0.get()) };
            assert!(value >= last);
            last = value;
        }
        assert_eq!(unsafe { candidate_timer_grab(rt.0.get()) }, 100_000);
    });
    for time in 1..=100_000 {
        unsafe {
            xnu_scheduler::abi::xnu_sched_timer_update(timer.0.get(), time);
        }
    }
    done.store(true, Ordering::Release);
    reader.join().unwrap();
}

#[test]
fn native_wait_wake_handoff_matches_all_configuration_branches() {
    extern "C" {
        fn scheduler_wait_reference(seed: u64, steps: u32) -> i32;
    }
    for seed in [1, 0x1234_5678_9abc_def1, u64::MAX] {
        assert_eq!(unsafe { scheduler_wait_reference(seed, 2048) }, 0);
    }
}
