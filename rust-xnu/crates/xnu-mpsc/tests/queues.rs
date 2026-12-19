use core::pin::Pin;
use core::ptr::NonNull;
use std::sync::atomic::{AtomicUsize, Ordering};
use xnu_mpsc::{Chain, Queue};

#[repr(C)]
struct Node {
    chain: Chain,
    producer: usize,
    sequence: usize,
    payload: [u64; 4],
}

fn node(producer: usize, sequence: usize) -> NonNull<Chain> {
    let payload = [
        producer as u64,
        sequence as u64,
        (producer ^ sequence) as u64,
        0xaaba_5511_ffff_2222,
    ];
    NonNull::new(
        Box::into_raw(Box::new(Node {
            chain: Chain::new(),
            producer,
            sequence,
            payload,
        }))
        .cast(),
    )
    .unwrap()
}

unsafe fn free_node(chain: NonNull<Chain>) -> (usize, usize) {
    // SAFETY: each returned node has exactly one owning allocation; Chain is
    // the first repr(C) field. Queue traversal saved next before returning it.
    let item = unsafe { Box::from_raw(chain.cast::<Node>().as_ptr()) };
    assert_eq!(
        item.payload,
        [
            item.producer as u64,
            item.sequence as u64,
            (item.producer ^ item.sequence) as u64,
            0xaaba_5511_ffff_2222
        ]
    );
    (item.producer, item.sequence)
}

fn queue() -> Pin<Box<Queue>> {
    let mut q = Box::pin(Queue::new());
    q.as_mut().initialize().unwrap();
    q
}

fn collect(q: Pin<&Queue>) -> Vec<usize> {
    let mut values = Vec::new();
    // SAFETY: tests call this as the sole consumer of valid allocated nodes.
    if let Some(batch) = unsafe { q.dequeue_batch() } {
        for n in batch {
            values.push(unsafe { free_node(n) }.1);
        }
    }
    values
}

#[test]
fn layouts_and_initialization() {
    assert_eq!(size_of::<Chain>(), size_of::<usize>());
    assert_eq!(align_of::<Chain>(), align_of::<usize>());
    assert_eq!(size_of::<Queue>(), 2 * size_of::<usize>());
    assert_eq!(align_of::<Queue>(), align_of::<usize>());
    let mut q = Box::pin(Queue::new());
    assert!(!q.is_initialized());
    assert!(q.is_empty());
    q.as_mut().initialize().unwrap();
    assert!(q.is_initialized());
    assert!(q.as_mut().initialize().is_err());
    assert!(unsafe { q.as_ref().dequeue_batch() }.is_none());
}

#[test]
fn fifo_and_empty_transition() {
    let q = queue();
    for i in 0..1000 {
        assert_eq!(unsafe { q.as_ref().append(node(0, i)) }, i == 0);
    }
    assert_eq!(collect(q.as_ref()), (0..1000).collect::<Vec<_>>());
    assert!(q.is_empty());
    assert!(unsafe { q.as_ref().append(node(0, 1000)) });
    assert_eq!(collect(q.as_ref()), [1000]);
}

#[test]
fn append_private_list_and_poison_reuse() {
    let q = queue();
    let a = node(0, 1);
    let b = node(0, 2);
    let c = node(0, 3);
    unsafe {
        a.as_ref().set_next(Some(b));
        b.as_ref().set_next(Some(c));
        assert!(q.as_ref().append_list(a, c));
        let mut batch = q.as_ref().dequeue_batch().unwrap();
        let first = batch.pop().unwrap();
        assert_eq!(first, a);
        first.as_ref().poison();
        assert!(first.as_ref().is_poisoned());
        assert!(q.as_ref().append(first));
        assert!(!first.as_ref().is_poisoned());
        assert_eq!(free_node(batch.pop().unwrap()).1, 2);
        assert_eq!(free_node(batch.pop().unwrap()).1, 3);
        assert!(batch.pop().is_none());
    }
    assert_eq!(collect(q.as_ref()), [1]);
}

#[test]
fn token_drop_completes_and_reports_empty() {
    let q = queue();
    let a = node(0, 0);
    let pending = unsafe { q.as_ref().begin_append(a, a) };
    assert!(pending.was_empty());
    assert!(!q.is_empty());
    drop(pending);
    assert_eq!(collect(q.as_ref()), [0]);
}

#[test]
fn head_publication_gap_is_waited_out() {
    let q = queue();
    let a = node(0, 7);
    let mut pending = Some(unsafe { q.as_ref().begin_append(a, a) });
    let mut waited = false;
    let batch = unsafe {
        q.as_ref().dequeue_batch_with_wait(|| {
            assert!(!waited);
            waited = true;
            pending.take().unwrap().complete();
        })
    }
    .unwrap();
    assert!(waited);
    assert_eq!(batch.first(), Some(a));
    assert_eq!(batch.tail(), Some(a));
    for n in batch {
        assert_eq!(unsafe { free_node(n) }.1, 7);
    }
}

#[test]
fn detached_interior_gap_and_tail_boundary() {
    let q = queue();
    let a = node(0, 1);
    let b = node(0, 2);
    let c = node(0, 3);
    unsafe {
        q.as_ref().append(a);
    }
    let mut pending = Some(unsafe { q.as_ref().begin_append(b, b) });
    assert!(!pending.as_ref().unwrap().was_empty());
    let mut batch = unsafe { q.as_ref().dequeue_batch() }.unwrap();
    // A subsequent append belongs to a different batch, despite the first
    // batch still waiting on an interior producer publication.
    assert!(unsafe { q.as_ref().append(c) });
    let mut waited = false;
    let first = batch
        .pop_with_wait(|| {
            waited = true;
            pending.take().unwrap().complete();
        })
        .unwrap();
    assert!(waited);
    assert_eq!(unsafe { free_node(first) }.1, 1);
    assert_eq!(unsafe { free_node(batch.pop().unwrap()) }.1, 2);
    assert!(batch.pop().is_none());
    assert_eq!(collect(q.as_ref()), [3]);
}

#[test]
fn restore_entire_and_partial_batches() {
    for append_after_detach in [false, true] {
        let q = queue();
        for i in 0..5 {
            unsafe {
                q.as_ref().append(node(0, i));
            }
        }
        let mut batch = unsafe { q.as_ref().dequeue_batch() }.unwrap();
        assert_eq!(unsafe { free_node(batch.pop().unwrap()) }.1, 0);
        if append_after_detach {
            unsafe {
                q.as_ref().append(node(0, 5));
            }
        }
        unsafe {
            q.as_ref().restore(batch);
        }
        let expected = if append_after_detach {
            vec![1, 2, 3, 4, 5]
        } else {
            vec![1, 2, 3, 4]
        };
        assert_eq!(collect(q.as_ref()), expected);
    }
    let q = queue();
    unsafe {
        q.as_ref().append(node(0, 1));
    }
    let mut empty = unsafe { q.as_ref().dequeue_batch() }.unwrap();
    unsafe {
        free_node(empty.pop().unwrap());
        q.as_ref().restore(empty);
    }
    assert!(q.is_empty());
}

#[test]
fn restore_waits_for_racing_producer() {
    let q = queue();
    unsafe {
        q.as_ref().append(node(0, 1));
    }
    let batch = unsafe { q.as_ref().dequeue_batch() }.unwrap();
    let b = node(0, 2);
    let mut pending = Some(unsafe { q.as_ref().begin_append(b, b) });
    let mut waited = false;
    unsafe {
        q.as_ref().restore_with_wait(batch, || {
            waited = true;
            pending.take().unwrap().complete();
        });
    }
    assert!(waited);
    assert_eq!(collect(q.as_ref()), [1, 2]);
}

#[test]
fn transfer_batch_between_queues() {
    let a = queue();
    let b = queue();
    for i in 0..500 {
        unsafe {
            a.as_ref().append(node(0, i));
        }
    }
    let batch = unsafe { a.as_ref().dequeue_batch() }.unwrap();
    unsafe {
        b.as_ref().restore(batch);
    }
    assert!(a.is_empty());
    assert_eq!(collect(b.as_ref()), (0..500).collect::<Vec<_>>());
}

fn concurrent(producers: usize, per_producer: usize, list_size: usize) {
    let q = queue();
    let finished = AtomicUsize::new(0);
    std::thread::scope(|s| {
        for producer in 0..producers {
            let q = q.as_ref();
            let finished = &finished;
            s.spawn(move || {
                for start in (0..per_producer).step_by(list_size) {
                    let first = node(producer, start);
                    let mut last = first;
                    for seq in start + 1..usize::min(start + list_size, per_producer) {
                        let next = node(producer, seq);
                        unsafe {
                            last.as_ref().set_next(Some(next));
                        }
                        last = next;
                    }
                    unsafe {
                        q.append_list(first, last);
                    }
                    if start % 311 == 0 {
                        std::thread::yield_now();
                    }
                }
                finished.fetch_add(1, Ordering::Release);
            });
        }
        let mut next = vec![0; producers];
        let mut total = 0;
        let mut list_in_progress: Option<(usize, usize)> = None;
        while total < producers * per_producer {
            if let Some(batch) = unsafe { q.as_ref().dequeue_batch() } {
                for item in batch {
                    let (producer, sequence) = unsafe { free_node(item) };
                    assert_eq!(sequence, next[producer], "producer ordering");
                    if let Some((list_producer, remaining)) = list_in_progress {
                        assert_eq!(producer, list_producer, "a private list cannot interleave");
                        list_in_progress = if remaining == 1 {
                            None
                        } else {
                            Some((producer, remaining - 1))
                        };
                    } else {
                        assert_eq!(sequence % list_size, 0, "new list starts at its first node");
                        let count = usize::min(list_size, per_producer - sequence);
                        if count > 1 {
                            list_in_progress = Some((producer, count - 1));
                        }
                    }
                    next[producer] += 1;
                    total += 1;
                }
            } else {
                std::thread::yield_now();
            }
        }
        assert_eq!(next, vec![per_producer; producers]);
        assert!(list_in_progress.is_none());
    });
    assert_eq!(finished.load(Ordering::Acquire), producers);
    assert!(q.is_empty());
}

#[test]
fn concurrent_producers_with_immediate_free_and_payload_visibility() {
    concurrent(8, 20_000, 1);
}

#[test]
fn concurrent_append_lists_are_contiguous_and_ordered() {
    concurrent(6, 12_000, 7);
}

#[test]
fn restore_under_concurrent_production() {
    const COUNT: usize = 20_000;
    let q = queue();
    std::thread::scope(|s| {
        let qp = q.as_ref();
        s.spawn(move || {
            for i in 0..COUNT {
                unsafe {
                    qp.append(node(0, i));
                }
                if i % 33 == 0 {
                    std::thread::yield_now();
                }
            }
        });
        let mut expected = 0;
        while expected < COUNT {
            if let Some(mut batch) = unsafe { q.as_ref().dequeue_batch() } {
                for _ in 0..3 {
                    let Some(n) = batch.pop() else { break };
                    assert_eq!(unsafe { free_node(n) }.1, expected);
                    expected += 1;
                }
                unsafe {
                    q.as_ref().restore(batch);
                }
            } else {
                std::thread::yield_now();
            }
        }
    });
    assert!(q.is_empty());
}

#[test]
fn mutable_payload_visibility_across_repeated_queue_hops() {
    use std::sync::atomic::AtomicBool;
    #[repr(C)]
    struct Token {
        chain: Chain,
        step: usize,
        complement: usize,
    }
    const HOPS: usize = 20_000;
    let a = queue();
    let b = queue();
    let token = Box::new(Token {
        chain: Chain::new(),
        step: 0,
        complement: usize::MAX,
    });
    let initial = NonNull::new(Box::into_raw(token).cast::<Chain>()).unwrap();
    unsafe {
        a.as_ref().append(initial);
    }
    let done = AtomicBool::new(false);
    std::thread::scope(|scope| {
        for (input, output, parity) in [(a.as_ref(), b.as_ref(), 0), (b.as_ref(), a.as_ref(), 1)] {
            let done = &done;
            scope.spawn(move || {
                loop {
                    if let Some(mut batch) = unsafe { input.dequeue_batch() } {
                        let item = batch.pop().unwrap();
                        assert!(batch.is_empty());
                        let raw = item.cast::<Token>().as_ptr();
                        // SAFETY: this is the sole token; queue ownership is its
                        // only handoff. Neither worker accesses the non-atomic
                        // payload after publication until it is dequeued again.
                        unsafe {
                            assert_eq!((*raw).complement, !(*raw).step);
                            assert_eq!((*raw).step & 1, parity);
                            if (*raw).step == HOPS {
                                drop(Box::from_raw(raw));
                                done.store(true, Ordering::Release);
                                return;
                            }
                            (*raw).step += 1;
                            (*raw).complement = !(*raw).step;
                            output.append(item);
                        }
                    } else if done.load(Ordering::Acquire) {
                        return;
                    } else {
                        std::thread::yield_now();
                    }
                }
            });
        }
    });
    assert!(a.is_empty());
    assert!(b.is_empty());
}
