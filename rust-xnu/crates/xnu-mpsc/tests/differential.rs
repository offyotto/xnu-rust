#![cfg(feature = "upstream-reference")]
use core::ffi::c_void;
use core::pin::Pin;
use core::ptr::{self, NonNull};
use xnu_mpsc::{Chain, Queue};

extern "C" {
    fn reference_init(q: *mut c_void);
    fn reference_append_list(q: *mut c_void, first: *mut Chain, last: *mut Chain) -> bool;
    fn reference_dequeue(q: *mut c_void, last: *mut *mut Chain) -> *mut Chain;
    fn reference_next(cur: *mut Chain, last: *mut Chain) -> *mut Chain;
    fn reference_restore(q: *mut c_void, first: *mut Chain, last: *mut Chain);
    fn reference_queue_size() -> usize;
    fn reference_chain_size() -> usize;
    fn reference_tail_offset() -> usize;
}

#[repr(C)]
struct Node {
    chain: Chain,
    id: usize,
}

fn pool() -> Box<[Node]> {
    (0..256)
        .map(|id| Node {
            chain: Chain::new(),
            id,
        })
        .collect()
}
fn node(pool: &[Node], id: usize) -> NonNull<Chain> {
    NonNull::from(&pool[id].chain)
}
fn id(chain: *mut Chain) -> Option<usize> {
    if chain.is_null() {
        None
    } else {
        Some(unsafe { (*chain.cast::<Node>()).id })
    }
}
fn qptr(q: Pin<&Queue>) -> *mut c_void {
    (q.get_ref() as *const Queue).cast_mut().cast()
}
fn random(seed: &mut u64) -> u64 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    *seed
}

#[test]
fn abi_layout_matches_the_c_reference() {
    unsafe {
        assert_eq!(reference_queue_size(), size_of::<Queue>());
        assert_eq!(reference_chain_size(), size_of::<Chain>());
        assert_eq!(reference_tail_offset(), size_of::<Chain>());
    }
}

#[test]
fn randomized_actual_upstream_differential() {
    for initial_seed in [1, 0x9e37_79b9_7f4a_7c15, 0xdead_beef_fade_face, u64::MAX] {
        let mut seed = initial_seed;
        let mut rq = [Box::pin(Queue::new()), Box::pin(Queue::new())];
        let cq = [Box::pin(Queue::new()), Box::pin(Queue::new())];
        for i in 0..2 {
            rq[i].as_mut().initialize().unwrap();
            unsafe {
                reference_init(qptr(cq[i].as_ref()));
            }
        }
        let rn = pool();
        let cn = pool();
        let mut enqueued = [false; 256];
        let mut appended = 0;
        let mut consumed = 0;
        for step in 0..50_000 {
            let which = (random(&mut seed) & 1) as usize;
            if !random(&mut seed).is_multiple_of(3) {
                let desired = (random(&mut seed) % 13 + 1) as usize;
                let start = (random(&mut seed) & 255) as usize;
                let ids: Vec<_> = (start..start + 256)
                    .map(|i| i & 255)
                    .filter(|&i| !enqueued[i])
                    .take(desired)
                    .collect();
                if ids.is_empty() {
                    continue;
                }
                for pair in ids.windows(2) {
                    unsafe {
                        node(&rn, pair[0])
                            .as_ref()
                            .set_next(Some(node(&rn, pair[1])));
                        node(&cn, pair[0])
                            .as_ref()
                            .set_next(Some(node(&cn, pair[1])));
                    }
                }
                let first = ids[0];
                let last = *ids.last().unwrap();
                let expected = unsafe {
                    reference_append_list(
                        qptr(cq[which].as_ref()),
                        node(&cn, first).as_ptr(),
                        node(&cn, last).as_ptr(),
                    )
                };
                let actual = unsafe {
                    rq[which]
                        .as_ref()
                        .append_list(node(&rn, first), node(&rn, last))
                };
                assert_eq!(actual, expected, "seed {initial_seed:x} step {step}");
                for i in ids {
                    assert!(!enqueued[i]);
                    enqueued[i] = true;
                    appended += 1;
                }
            } else {
                let mut ctail = ptr::null_mut();
                let mut current =
                    unsafe { reference_dequeue(qptr(cq[which].as_ref()), &mut ctail) };
                let batch = unsafe { rq[which].as_ref().dequeue_batch() };
                assert_eq!(batch.is_none(), current.is_null());
                let Some(mut batch) = batch else {
                    assert!(ctail.is_null());
                    continue;
                };
                assert_eq!(id(batch.first().unwrap().as_ptr()), id(current));
                assert_eq!(id(batch.tail().unwrap().as_ptr()), id(ctail));
                let consume_limit = if random(&mut seed).is_multiple_of(4) {
                    256
                } else {
                    (random(&mut seed) % 19) as usize
                };
                for _ in 0..consume_limit {
                    let Some(actual) = batch.pop() else {
                        assert!(current.is_null());
                        break;
                    };
                    let next = unsafe { reference_next(current, ctail) };
                    let item = id(actual.as_ptr()).unwrap();
                    assert_eq!(Some(item), id(current), "seed {initial_seed:x} step {step}");
                    assert!(enqueued[item], "no duplicate returns");
                    enqueued[item] = false;
                    consumed += 1;
                    current = next;
                }
                let dest = (random(&mut seed) & 1) as usize;
                assert_eq!(batch.is_empty(), current.is_null());
                if !current.is_null() {
                    unsafe {
                        reference_restore(qptr(cq[dest].as_ref()), current, ctail);
                    }
                }
                unsafe {
                    rq[dest].as_ref().restore(batch);
                }
            }
        }
        for which in 0..2 {
            let mut ctail = ptr::null_mut();
            let mut current = unsafe { reference_dequeue(qptr(cq[which].as_ref()), &mut ctail) };
            let batch = unsafe { rq[which].as_ref().dequeue_batch() };
            assert_eq!(batch.is_none(), current.is_null());
            if let Some(batch) = batch {
                for actual in batch {
                    let item = id(actual.as_ptr()).unwrap();
                    assert_eq!(Some(item), id(current));
                    current = unsafe { reference_next(current, ctail) };
                    assert!(enqueued[item]);
                    enqueued[item] = false;
                    consumed += 1;
                }
            }
            assert!(current.is_null());
            assert!(rq[which].is_empty());
        }
        assert_eq!(appended, consumed);
        assert!(enqueued.iter().all(|b| !b));
    }
}
