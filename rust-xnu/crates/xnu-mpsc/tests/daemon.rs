use core::pin::Pin;
use core::ptr::NonNull;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{mpsc, Condvar, Mutex};
use std::time::Duration;
use xnu_mpsc::daemon::*;
use xnu_mpsc::Chain;

fn queue(kind: Kind, inactive: bool, batches: bool) -> Pin<Box<DaemonQueue>> {
    let mut q = Box::pin(DaemonQueue::new(kind, inactive, batches));
    q.as_mut().initialize().unwrap();
    q
}

#[derive(Default)]
struct Recorder {
    items: Vec<NonNull<Chain>>,
    batches: usize,
    waits: usize,
    clears: usize,
}
impl DrainHooks for Recorder {
    fn invoke(&mut self, e: Event) {
        match e {
            Event::Item(n) => {
                assert!(unsafe { n.as_ref() }.is_poisoned());
                self.items.push(n);
            }
            Event::BatchEnd => self.batches += 1,
        }
    }
    fn prepare_wait(&mut self) {
        self.waits += 1;
    }
    fn clear_wait(&mut self) {
        self.clears += 1;
    }
}

#[test]
fn state_wakeup_suppression_and_late_work() {
    let s = State::new(false);
    assert_eq!(s.on_empty_to_nonempty(), Ok(WakeAction::Wake));
    assert_eq!(s.on_empty_to_nonempty(), Ok(WakeAction::None));
    assert_eq!(s.snapshot(), WAKEUP);
    s.begin_drain().unwrap();
    assert_eq!(s.snapshot(), DRAINING);
    assert_eq!(s.on_empty_to_nonempty(), Ok(WakeAction::None));
    assert_eq!(s.snapshot(), DRAINING | WAKEUP);
    assert_eq!(s.finish_drain(), Ok(DrainStep::Again));
    s.begin_drain().unwrap();
    assert_eq!(s.finish_drain(), Ok(DrainStep::Idle));
    assert_eq!(s.snapshot(), 0);
    assert_eq!(s.on_empty_to_nonempty(), Ok(WakeAction::Wake));
}

#[test]
fn state_activation_and_cancellation_contracts() {
    let s = State::new(true);
    assert_eq!(
        s.request_cancel(Kind::Thread),
        Err(StateError::CancelWhileInactive)
    );
    assert_eq!(s.snapshot(), INACTIVE);
    assert_eq!(s.begin_drain(), Err(StateError::DrainWhileInactive));
    assert_eq!(s.on_empty_to_nonempty(), Ok(WakeAction::None));
    assert_eq!(s.activate(), WakeAction::Wake);
    assert_eq!(s.activate(), WakeAction::None);
    assert_eq!(
        s.request_cancel(Kind::Thread),
        Ok(CancelAction::WakeAndWait)
    );
    s.begin_drain().unwrap();
    assert_eq!(s.finish_drain(), Ok(DrainStep::Canceled));
    assert_eq!(s.snapshot(), CANCELED);
    assert_eq!(
        s.request_cancel(Kind::Thread),
        Err(StateError::CanceledTwice)
    );
    assert_eq!(
        s.on_empty_to_nonempty(),
        Err(StateError::EnqueueAfterCancellation)
    );
    assert_eq!(s.snapshot(), CANCELED);
}

#[test]
fn cancellation_only_wake_is_not_an_infinite_redrain() {
    let s = State::new(false);
    assert_eq!(
        s.request_cancel(Kind::ThreadCall),
        Ok(CancelAction::WakeAndWait)
    );
    assert_eq!(s.snapshot(), CANCELED);
    s.begin_drain().unwrap();
    assert_eq!(s.snapshot(), CANCELED | DRAINING);
    assert_eq!(s.finish_drain(), Ok(DrainStep::Canceled));
    let nested = State::new(false);
    assert_eq!(
        nested.request_cancel(Kind::Nested),
        Ok(CancelAction::CompleteImmediately)
    );
}

#[test]
fn invalid_transition_does_not_change_state() {
    let s = State::new(false);
    assert_eq!(s.begin_drain(), Err(StateError::DrainWithoutWakeup));
    assert_eq!(s.finish_drain(), Err(StateError::FinishWithoutDrain));
    assert_eq!(s.snapshot(), 0);
    s.on_empty_to_nonempty().unwrap();
    s.begin_drain().unwrap();
    assert_eq!(s.begin_drain(), Err(StateError::ConcurrentDrain));
    assert_eq!(s.snapshot(), DRAINING);
}

#[test]
fn inactive_daemon_batches_and_thread_waits() {
    for kind in [
        Kind::Nested,
        Kind::Thread,
        Kind::CriticalThread,
        Kind::ThreadCall,
    ] {
        let q = queue(kind, true, true);
        let nodes: Vec<_> = (0..10).map(|_| Box::new(Chain::new())).collect();
        for n in &nodes {
            assert_eq!(
                unsafe { q.as_ref().enqueue(NonNull::from(n.as_ref())) },
                Ok(WakeAction::None)
            );
        }
        assert_eq!(q.activate(), WakeAction::Wake);
        let mut hooks = Recorder::default();
        assert_eq!(
            unsafe { q.as_ref().drain(&mut hooks) },
            Ok(DrainResult::Idle)
        );
        assert_eq!(hooks.items.len(), 10);
        assert_eq!(hooks.batches, 1);
        assert_eq!(hooks.waits, usize::from(kind.dedicated_thread()));
        assert_eq!(hooks.clears, 0);
        assert!(q.is_empty());
        let expected = if kind == Kind::Nested {
            CancelAction::CompleteImmediately
        } else {
            CancelAction::WakeAndWait
        };
        assert_eq!(q.request_cancel(), Ok(expected));
        if expected == CancelAction::WakeAndWait {
            assert_eq!(
                unsafe { q.as_ref().drain(&mut hooks) },
                Ok(DrainResult::Canceled)
            );
            assert_eq!(hooks.batches, 1); // no callback for an empty drain
        }
    }
}

struct Reenqueue<'a> {
    queue: Pin<&'a DaemonQueue>,
    node: &'a Chain,
    record: Recorder,
    reenqueue_at_end: bool,
    reenqueue_once: bool,
}
impl DrainHooks for Reenqueue<'_> {
    fn invoke(&mut self, event: Event) {
        self.record.invoke(event);
        let should_enqueue = if self.reenqueue_at_end {
            matches!(event, Event::BatchEnd)
        } else {
            matches!(event, Event::Item(_))
        };
        if should_enqueue && !self.reenqueue_once {
            self.reenqueue_once = true;
            assert_eq!(
                unsafe { self.queue.enqueue(NonNull::from(self.node)) },
                Ok(WakeAction::None)
            );
        }
    }
    fn prepare_wait(&mut self) {
        self.record.prepare_wait();
    }
    fn clear_wait(&mut self) {
        self.record.clear_wait();
    }
}

#[test]
fn enqueue_during_invoke_redrains_even_after_work_already_consumed() {
    let q = queue(Kind::Thread, false, true);
    let node = Chain::new();
    assert_eq!(
        unsafe { q.as_ref().enqueue(NonNull::from(&node)) },
        Ok(WakeAction::Wake)
    );
    let mut hooks = Reenqueue {
        queue: q.as_ref(),
        node: &node,
        record: Recorder::default(),
        reenqueue_at_end: false,
        reenqueue_once: false,
    };
    assert_eq!(
        unsafe { q.as_ref().drain(&mut hooks) },
        Ok(DrainResult::Idle)
    );
    assert_eq!(hooks.record.items.len(), 2);
    assert_eq!(hooks.record.batches, 1);
    assert_eq!(hooks.record.waits, 2);
    assert_eq!(hooks.record.clears, 1);
    assert_eq!(q.state(), 0);
}

#[test]
fn batch_end_callback_can_append_new_work() {
    let q = queue(Kind::ThreadCall, false, true);
    let node = Chain::new();
    unsafe {
        q.as_ref().enqueue(NonNull::from(&node)).unwrap();
    }
    let mut hooks = Reenqueue {
        queue: q.as_ref(),
        node: &node,
        record: Recorder::default(),
        reenqueue_at_end: true,
        reenqueue_once: false,
    };
    assert_eq!(
        unsafe { q.as_ref().drain(&mut hooks) },
        Ok(DrainResult::Idle)
    );
    assert_eq!(hooks.record.items.len(), 2);
    assert_eq!(hooks.record.batches, 2);
    assert_eq!(hooks.record.waits, 0);
    assert_eq!(hooks.record.clears, 0);
}

#[test]
fn cancel_during_wait_installation() {
    struct CancelOnWait<'a> {
        queue: Pin<&'a DaemonQueue>,
        record: Recorder,
    }
    impl DrainHooks for CancelOnWait<'_> {
        fn invoke(&mut self, event: Event) {
            self.record.invoke(event);
        }
        fn prepare_wait(&mut self) {
            self.record.prepare_wait();
            assert_eq!(self.queue.request_cancel(), Ok(CancelAction::WakeAndWait));
        }
        fn clear_wait(&mut self) {
            self.record.clear_wait();
        }
    }
    let q = queue(Kind::Thread, false, false);
    let node = Chain::new();
    unsafe {
        q.as_ref().enqueue(NonNull::from(&node)).unwrap();
    }
    let mut hooks = CancelOnWait {
        queue: q.as_ref(),
        record: Recorder::default(),
    };
    assert_eq!(
        unsafe { q.as_ref().drain(&mut hooks) },
        Ok(DrainResult::Canceled)
    );
    assert_eq!(hooks.record.waits, 1);
    assert_eq!(hooks.record.clears, 0); // final wait clear is the backend's job
    assert_eq!(
        unsafe { q.as_ref().enqueue(NonNull::from(&node)) },
        Err(StateError::EnqueueAfterCancellation)
    );
    assert!(q.is_empty());
}

#[derive(Default)]
struct Gate {
    pending: Mutex<bool>,
    ready: Condvar,
}
impl Gate {
    fn wake(&self) {
        *self.pending.lock().unwrap() = true;
        self.ready.notify_one();
    }
    fn wait(&self) {
        let flag = self.pending.lock().unwrap();
        let (mut flag, timeout) = self
            .ready
            .wait_timeout_while(flag, Duration::from_secs(10), |pending| !*pending)
            .unwrap();
        assert!(!timeout.timed_out(), "lost daemon wakeup");
        *flag = false;
    }
}

#[test]
fn two_real_worker_pingpong_and_synchronous_cancel() {
    const COUNT: usize = 20_000;
    let ping = queue(Kind::Thread, false, false);
    let pong = queue(Kind::Thread, false, false);
    let ping_node = Chain::new();
    let pong_node = Chain::new();
    let ping_gate = Gate::default();
    let pong_gate = Gate::default();
    let count = AtomicUsize::new(0);
    let (done_tx, done_rx) = mpsc::channel();
    let (exit_tx, exit_rx) = mpsc::channel();

    struct PingPong<'a> {
        own: &'a Chain,
        target: Pin<&'a DaemonQueue>,
        target_node: &'a Chain,
        gate: &'a Gate,
        count: &'a AtomicUsize,
        done: &'a mpsc::Sender<()>,
    }
    impl DrainHooks for PingPong<'_> {
        fn invoke(&mut self, event: Event) {
            let Event::Item(node) = event else {
                panic!("no batch callbacks requested")
            };
            assert_eq!(node, NonNull::from(self.own));
            assert!(self.own.is_poisoned());
            let n = self.count.fetch_add(1, Ordering::SeqCst) + 1;
            if n < COUNT {
                if unsafe { self.target.enqueue(NonNull::from(self.target_node)) }.unwrap()
                    == WakeAction::Wake
                {
                    self.gate.wake();
                }
            } else {
                assert_eq!(n, COUNT);
                self.done.send(()).unwrap();
            }
        }
        fn prepare_wait(&mut self) {}
        fn clear_wait(&mut self) {}
    }
    std::thread::scope(|scope| {
        for (own_queue, own_node, own_gate, target, target_node, target_gate) in [
            (
                ping.as_ref(),
                &ping_node,
                &ping_gate,
                pong.as_ref(),
                &pong_node,
                &pong_gate,
            ),
            (
                pong.as_ref(),
                &pong_node,
                &pong_gate,
                ping.as_ref(),
                &ping_node,
                &ping_gate,
            ),
        ] {
            let count = &count;
            let done = &done_tx;
            let exited = &exit_tx;
            scope.spawn(move || {
                let mut hooks = PingPong {
                    own: own_node,
                    target,
                    target_node,
                    gate: target_gate,
                    count,
                    done,
                };
                loop {
                    own_gate.wait();
                    let result = unsafe { own_queue.drain(&mut hooks) }.unwrap();
                    if result == DrainResult::Canceled {
                        // Acknowledge only after drain returned. The scope join
                        // provides the final worker-lifetime barrier.
                        exited.send(()).unwrap();
                        return;
                    }
                }
            });
        }
        assert_eq!(
            unsafe { ping.as_ref().enqueue(NonNull::from(&ping_node)) }.unwrap(),
            WakeAction::Wake
        );
        ping_gate.wake();
        done_rx.recv_timeout(Duration::from_secs(15)).unwrap();
        for (q, gate) in [(ping.as_ref(), &ping_gate), (pong.as_ref(), &pong_gate)] {
            assert_eq!(q.request_cancel(), Ok(CancelAction::WakeAndWait));
            gate.wake();
        }
        for _ in 0..2 {
            exit_rx.recv_timeout(Duration::from_secs(5)).unwrap();
        }
    });
    assert_eq!(count.load(Ordering::SeqCst), COUNT);
    assert_eq!(ping.state(), CANCELED);
    assert_eq!(pong.state(), CANCELED);
}
