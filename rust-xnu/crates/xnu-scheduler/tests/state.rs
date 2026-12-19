use core::mem::offset_of;
use std::{
    cell::RefCell,
    sync::{Arc, Mutex},
};
use xnu_libkern::queue::{QueueEntry, QueueError};
use xnu_scheduler::{
    accounting::{RunQueueStats, Timer},
    run_queue::{self as rq, Error, Hooks, RunQueue, Thread},
};

#[repr(C)]
struct TestThread {
    unrelated: [u64; 4],
    link: QueueEntry,
    priority: i32,
    linked: bool,
    mutate: bool,
}
impl TestThread {
    fn new(priority: i32) -> Self {
        Self {
            unrelated: [0; 4],
            link: QueueEntry::detached(),
            priority,
            linked: true,
            mutate: false,
        }
    }
    fn raw(&mut self) -> *mut Thread {
        (self as *mut Self).cast()
    }
}
thread_local! { static EVENTS: RefCell<Vec<(u32,i32)>> = const { RefCell::new(Vec::new()) }; }
struct Host;
unsafe impl Hooks for Host {
    unsafe fn priority(t: *mut Thread) -> i32 {
        unsafe { (*t.cast::<TestThread>()).priority }
    }
    unsafe fn links(t: *mut Thread) -> *mut QueueEntry {
        unsafe { &raw mut (*t.cast::<TestThread>()).link }
    }
    unsafe fn thread(e: *mut QueueEntry) -> *mut Thread {
        unsafe { e.cast::<u8>().sub(offset_of!(TestThread, link)).cast() }
    }
    unsafe fn validate(_: *mut Thread) {
        EVENTS.with(|e| e.borrow_mut().push((1, 0)));
    }
    unsafe fn assert_runq_nonnull(t: *mut Thread) {
        unsafe {
            assert!((*t.cast::<TestThread>()).linked);
        }
    }
    unsafe fn clear_runq(t: *mut Thread) {
        unsafe {
            let t = &mut *t.cast::<TestThread>();
            assert!(t.linked);
            t.linked = false;
            if t.mutate {
                t.priority = -999;
            }
        }
        EVENTS.with(|e| e.borrow_mut().push((2, 0)));
    }
    fn urgent(priority: i32) -> bool {
        assert!((0..96).contains(&priority));
        priority >= 80
    }
    unsafe fn stats_change(s: *mut RunQueueStats, n: i32) {
        unsafe {
            (*s).change((*s).last_change_timestamp.wrapping_add(10), n);
        }
        EVENTS.with(|e| e.borrow_mut().push((3, n)));
    }
}
fn empty_events() {
    EVENTS.with(|e| e.borrow_mut().clear());
}

#[test]
fn initialize_preserves_statistics_and_clears_every_priority() {
    let mut q = RunQueue {
        highq: 95,
        bitmap: [u64::MAX; 2],
        count: 17,
        urgency: 11,
        stats: RunQueueStats {
            count_sum: 99,
            last_change_timestamp: 777,
        },
        ..RunQueue::default()
    };
    unsafe {
        rq::initialize(&raw mut q);
    }
    assert_eq!((q.highq, q.count, q.urgency), (-1, 0, 0));
    assert_eq!(q.bitmap, [0; 2]);
    assert!(q.queues.iter().all(|h| h.head.is_null()));
    assert_eq!(q.stats.count_sum, 99);
    assert_eq!(q.stats.last_change_timestamp, 777);
}
#[test]
fn all_priorities_options_and_reinsertion() {
    for options in 0..32 {
        let mut q = RunQueue::default();
        let mut threads: Vec<_> = (0..96).map(TestThread::new).collect();
        let qptr = &raw mut q;
        for t in &mut threads {
            unsafe {
                assert!(rq::enqueue::<Host>(qptr, t.raw(), options).unwrap());
            }
        }
        assert_eq!(q.count, 96);
        assert_eq!(q.urgency, 16);
        assert_eq!(q.bitmap, [u64::MAX, u32::MAX as u64]);
        for expected in (0..96).rev() {
            let t = unsafe { rq::dequeue::<Host>(qptr, options).unwrap() }.cast::<TestThread>();
            assert_eq!(unsafe { (*t).priority }, expected);
            assert!(unsafe { (*t).link.next.is_null() && (*t).link.prev.is_null() });
        }
        assert_eq!((q.highq, q.count, q.urgency), (-1, 0, 0));
        assert!(unsafe { rq::peek::<Host>(qptr).unwrap() }.is_null());
        for t in &mut threads {
            t.linked = true;
            unsafe {
                rq::enqueue::<Host>(qptr, t.raw(), options).unwrap();
            }
        }
        for t in &mut threads {
            unsafe {
                rq::remove::<Host>(qptr, t.raw()).unwrap();
            }
        }
        assert_eq!(q.count, 0);
    }
}
#[test]
fn head_and_tail_have_different_default_semantics() {
    for insert in 0..4 {
        for dequeue in 0..4 {
            let mut q = RunQueue::default();
            let qp = &raw mut q;
            let mut threads = [
                TestThread::new(20),
                TestThread::new(20),
                TestThread::new(20),
            ];
            let ids: Vec<_> = threads.iter_mut().map(TestThread::raw).collect();
            for &t in &ids {
                unsafe {
                    rq::enqueue::<Host>(qp, t, insert).unwrap();
                }
            }
            let mut order = vec![0, 1, 2];
            if insert & rq::TAILQ == 0 {
                order.reverse();
            }
            assert_eq!(unsafe { rq::peek::<Host>(qp).unwrap() }, ids[order[0]]);
            if dequeue & rq::HEADQ == 0 {
                order.reverse();
            }
            for n in order {
                assert_eq!(unsafe { rq::dequeue::<Host>(qp, dequeue).unwrap() }, ids[n]);
            }
        }
    }
}
#[test]
fn clear_runq_releases_priority_ownership_before_accounting() {
    let mut q = RunQueue::default();
    let mut t = TestThread::new(95);
    t.mutate = true;
    unsafe {
        rq::enqueue::<Host>(&raw mut q, t.raw(), 0).unwrap();
    }
    empty_events();
    unsafe {
        rq::dequeue::<Host>(&raw mut q, rq::HEADQ).unwrap();
    }
    assert_eq!(t.priority, -999);
    assert_eq!(q.urgency, 0);
    assert_eq!(
        EVENTS.with(|e| e.borrow().clone()),
        vec![(1, 0), (2, 0), (3, 1)]
    );
}
#[test]
fn arbitrary_remove_accounts_before_releasing_priority() {
    let mut q = RunQueue::default();
    let mut t = TestThread::new(95);
    t.mutate = true;
    unsafe {
        rq::enqueue::<Host>(&raw mut q, t.raw(), 0).unwrap();
    }
    empty_events();
    unsafe {
        rq::remove::<Host>(&raw mut q, t.raw()).unwrap();
    }
    assert_eq!(t.priority, -999);
    assert_eq!(q.urgency, 0);
    assert_eq!(
        EVENTS.with(|e| e.borrow().clone()),
        vec![(1, 0), (3, 1), (2, 0)]
    );
}
#[test]
fn empty_and_invalid_priority_do_not_mutate() {
    let mut q = RunQueue::default();
    let mut t = TestThread::new(96);
    unsafe {
        assert_eq!(rq::dequeue::<Host>(&raw mut q, 0), Err(Error::Empty));
        assert_eq!(
            rq::enqueue::<Host>(&raw mut q, t.raw(), 0),
            Err(Error::Priority)
        );
    }
    assert_eq!(q.highq, -1);
    assert_eq!(q.count, 0);
    assert_eq!(q.stats, RunQueueStats::default());
}
#[test]
fn live_link_corruption_is_detected_not_silently_unlinked() {
    let mut q = RunQueue::default();
    let mut ts = [TestThread::new(10), TestThread::new(10)];
    let t0 = ts[0].raw();
    let t1 = ts[1].raw();
    unsafe {
        rq::enqueue::<Host>(&raw mut q, t0, rq::TAILQ).unwrap();
        rq::enqueue::<Host>(&raw mut q, t1, rq::TAILQ).unwrap();
        let e0 = Host::links(t0);
        let e1 = Host::links(t1);
        (*e1).next = e1;
        assert_eq!(
            rq::remove::<Host>(&raw mut q, t0),
            Err(Error::Link {
                error: QueueError::InconsistentLink,
                entry: e0
            })
        );
        assert_eq!(q.count, 2);
        assert!(ts[0].linked);
        (*e1).next = e0;
        rq::remove::<Host>(&raw mut q, t0).unwrap();
        rq::remove::<Host>(&raw mut q, t1).unwrap();
    }
}
#[test]
fn timer_preserves_stop_and_wrap_contract() {
    let mut t = Timer::new();
    t.start(u64::MAX - 4);
    t.stop(5);
    assert_eq!(t.grab(), 10);
    assert_eq!(t.tstamp, u64::MAX - 4);
    t.stop(5);
    assert_eq!(t.grab(), 20);
    t.update(15);
    assert_eq!((t.tstamp, t.grab()), (15, 40));
    t.start(1);
    assert_eq!(t.grab(), 40);
    let mut s = RunQueueStats {
        count_sum: u64::MAX - 3,
        last_change_timestamp: u64::MAX - 9,
    };
    s.change(0, 2);
    assert_eq!(s.count_sum, 16);
}

// A host mutex represents the existing exclusive pset lock, NOT a newly
// implemented spinlock. This tests serialization of the actual Rust mechanism.
struct LockedQueue(RunQueue);
unsafe impl Send for LockedQueue {}
#[test]
fn externally_locked_cross_thread_enqueue_remove() {
    let shared = Arc::new(Mutex::new(LockedQueue(RunQueue::default())));
    let handles: Vec<_> = (0..4)
        .map(|worker| {
            let shared = Arc::clone(&shared);
            std::thread::spawn(move || {
                let mut t = Box::new(TestThread::new(worker * 25));
                let raw = t.raw();
                for n in 0..4_000 {
                    t.linked = true;
                    {
                        let mut guard = shared.lock().unwrap();
                        unsafe {
                            rq::enqueue::<Host>(&raw mut guard.0, raw, (n & 1) as u32).unwrap();
                        }
                    }
                    std::thread::yield_now();
                    {
                        let mut guard = shared.lock().unwrap();
                        unsafe {
                            rq::remove::<Host>(&raw mut guard.0, raw).unwrap();
                        }
                    }
                    assert!(t.link.next.is_null() && !t.linked);
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    let g = shared.lock().unwrap();
    assert_eq!((g.0.count, g.0.urgency, g.0.highq), (0, 0, -1));
    assert_eq!(g.0.bitmap, [0; 2]);
}
