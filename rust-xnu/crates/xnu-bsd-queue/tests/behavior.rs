mod common;
use common::*;
use std::ptr;
use xnu_bsd_queue::{circleq, legacy, list, slist, stailq, tailq, *};

#[test]
fn all_families_against_independent_sequence_and_link_invariants() {
    for kind in 0..6 {
        let mut harness = Harness::new();
        let mut model = [Vec::new(), Vec::new()];
        let mut rng = Rng(0xfeb231d54ab97273 ^ kind as u64);
        unsafe {
            harness.verify(kind, &model);
        }
        for _ in 0..20_000 {
            let op = generate(kind, &mut model, &mut rng);
            unsafe {
                harness.apply(kind, op);
                harness.verify(kind, &model);
            }
        }
    }
}

#[test]
fn empty_extensions_same_head_and_absent_node_errors() {
    let harness = Harness::new();
    unsafe {
        let s = harness.s.cast();
        let st = harness.st.cast();
        let l = harness.l.cast();
        let t = harness.t.cast();
        assert!(slist::remove_head::<S>(s).is_null());
        assert!(stailq::remove_head::<St>(st).is_null());
        assert_eq!(
            slist::remove::<S>(s, harness.node(0)),
            Err(LinkError::NotFound)
        );
        assert_eq!(
            stailq::remove::<St>(st, harness.node(0)),
            Err(LinkError::NotFound)
        );
        assert_eq!(stailq::concat(st, st), Err(LinkError::SameHead));
        assert_eq!(tailq::concat::<T>(t, t), Err(LinkError::SameHead));
        stailq::swap(st, st);
        list::swap::<L>(l, l);
        tailq::swap::<T>(t, t);
        slist::insert_head::<S>(s, harness.node(0));
        stailq::insert_head::<St>(st, harness.node(0));
        assert!(slist::remove_after::<S>(harness.node(0)).is_null());
        assert!(stailq::remove_after::<St>(st, harness.node(0)).is_null());
    }
}

#[test]
fn independent_embedded_memberships_and_prevpointer_cursor() {
    let h = Harness::new();
    let second = Box::into_raw(Box::new(list::Head::new()));
    unsafe {
        for i in 0..8 {
            list::insert_head::<L>(h.l.cast(), h.node(i)).unwrap();
            list::insert_head::<L2>(second, h.node(i)).unwrap();
            slist::insert_head::<S>(h.s.cast(), h.node(i));
        }
        let mut cur = slist::PrevCursor::<S>::new(h.s.cast());
        let mut last_slot = ptr::addr_of_mut!((*h.s.cast::<slist::Head<Node>>()).first);
        for i in (0..8).rev() {
            let (node, slot) = cur.current().unwrap();
            assert_eq!(node, h.node(i));
            assert_eq!(slot, last_slot);
            assert_eq!(*slot, node);
            last_slot = ptr::addr_of_mut!((*node).s.next);
            cur.advance();
        }
        assert!(cur.current().is_none());
        cur.advance();
        assert!(cur.current().is_none());
        let mut cur = list::Cursor::<L>::new(h.l.cast());
        while let Some(node) = cur.advance() {
            list::remove::<L>(node).unwrap();
        }
        let mut cur = list::Cursor::<L2>::new(second);
        for i in (0..8).rev() {
            assert_eq!(cur.advance(), Some(h.node(i)));
        }
        assert_eq!(cur.advance(), None);
        drop(Box::from_raw(second));
    }
}

#[test]
fn deletion_tolerant_forward_and_reverse_cursors() {
    for kind in 0..5 {
        for reverse in [false, true] {
            if reverse && kind < 3 {
                continue;
            }
            let mut h = Harness::new();
            for i in 0..12 {
                unsafe {
                    h.apply(
                        kind,
                        Op {
                            code: 0,
                            head: 0,
                            node: i,
                            at: 0,
                        },
                    );
                }
            }
            unsafe {
                let mut got = Vec::new();
                match kind {
                    0 => {
                        let mut c = slist::Cursor::<S>::new(h.s.cast());
                        while let Some(p) = c.advance() {
                            got.push((*p).id);
                            slist::remove::<S>(h.s.cast(), p).unwrap();
                        }
                    }
                    1 => {
                        let mut c = stailq::cursor::<St>(h.st.cast());
                        while let Some(p) = c.advance() {
                            got.push((*p).id);
                            stailq::remove::<St>(h.st.cast(), p).unwrap();
                        }
                    }
                    2 => {
                        let mut c = list::Cursor::<L>::new(h.l.cast());
                        while let Some(p) = c.advance() {
                            got.push((*p).id);
                            list::remove::<L>(p).unwrap();
                        }
                    }
                    3 => {
                        let mut c = tailq::Cursor::<T>::new(h.t.cast(), reverse);
                        while let Some(p) = c.advance() {
                            got.push((*p).id);
                            tailq::remove::<T>(h.t.cast(), p).unwrap();
                        }
                    }
                    4 => {
                        let mut c = circleq::Cursor::<C>::new(h.c.cast(), reverse);
                        while let Some(p) = c.advance() {
                            got.push((*p).id);
                            circleq::remove::<C>(h.c.cast(), p).unwrap();
                        }
                    }
                    _ => unreachable!(),
                }
                let mut expected: Vec<_> = (0..12u64).rev().collect();
                if reverse {
                    expected.reverse();
                }
                assert_eq!(got, expected);
                h.verify(kind, &[Vec::new(), Vec::new()]);
            }
        }
    }
}

#[test]
fn live_address_consistency_errors_are_transactional() {
    let mut h = Harness::new();
    for kind in [2, 3, 4] {
        unsafe {
            h.apply(
                kind,
                Op {
                    code: 0,
                    head: 0,
                    node: 0,
                    at: 0,
                },
            );
            h.apply(
                kind,
                Op {
                    code: 2,
                    head: 0,
                    node: 1,
                    at: 0,
                },
            );
            match kind {
                2 => {
                    let correct = (*h.node(1)).l.previous;
                    (*h.node(1)).l.previous = ptr::addr_of_mut!((*h.node(2)).l.next);
                    let unchanged = h.snapshot(kind);
                    assert_eq!(
                        list::insert_after::<L>(h.node(0), h.node(2)),
                        Err(LinkError::Next)
                    );
                    assert_eq!(list::remove::<L>(h.node(0)), Err(LinkError::Next));
                    assert_eq!(h.snapshot(kind), unchanged);
                    (*h.node(1)).l.previous = correct;
                    let correct = (*h.node(0)).l.previous;
                    (*h.node(0)).l.previous = ptr::addr_of_mut!((*h.node(2)).l.next);
                    let unchanged = h.snapshot(kind);
                    assert_eq!(
                        list::insert_head::<L>(h.l.cast(), h.node(2)),
                        Err(LinkError::Head)
                    );
                    assert_eq!(
                        list::insert_before::<L>(h.node(0), h.node(2)),
                        Err(LinkError::Previous)
                    );
                    assert_eq!(h.snapshot(kind), unchanged);
                    (*h.node(0)).l.previous = correct;
                }
                3 => {
                    let correct = (*h.node(1)).t.previous;
                    (*h.node(1)).t.previous = ptr::addr_of_mut!((*h.node(2)).t.next);
                    let unchanged = h.snapshot(kind);
                    assert_eq!(
                        tailq::insert_after::<T>(h.t.cast(), h.node(0), h.node(2)),
                        Err(LinkError::Next)
                    );
                    assert_eq!(
                        tailq::remove::<T>(h.t.cast(), h.node(0)),
                        Err(LinkError::Next)
                    );
                    assert_eq!(h.snapshot(kind), unchanged);
                    (*h.node(1)).t.previous = correct;
                    let correct = (*h.node(0)).t.previous;
                    (*h.node(0)).t.previous = ptr::addr_of_mut!((*h.node(2)).t.next);
                    let unchanged = h.snapshot(kind);
                    assert_eq!(
                        tailq::insert_head::<T>(h.t.cast(), h.node(2)),
                        Err(LinkError::Head)
                    );
                    assert_eq!(
                        tailq::insert_before::<T>(h.node(0), h.node(2)),
                        Err(LinkError::Previous)
                    );
                    assert_eq!(h.snapshot(kind), unchanged);
                    (*h.node(0)).t.previous = correct;
                }
                4 => {
                    let correct = (*h.node(1)).c.previous;
                    (*h.node(1)).c.previous = h.node(2);
                    let unchanged = h.snapshot(kind);
                    assert_eq!(
                        circleq::insert_after::<C>(h.c.cast(), h.node(0), h.node(2)),
                        Err(LinkError::Next)
                    );
                    assert_eq!(
                        circleq::remove::<C>(h.c.cast(), h.node(0)),
                        Err(LinkError::Next)
                    );
                    assert_eq!(h.snapshot(kind), unchanged);
                    (*h.node(1)).c.previous = correct;
                    let correct = (*h.node(0)).c.previous;
                    (*h.node(0)).c.previous = h.node(2);
                    let unchanged = h.snapshot(kind);
                    assert_eq!(
                        circleq::insert_head::<C>(h.c.cast(), h.node(2)),
                        Err(LinkError::Head)
                    );
                    assert_eq!(
                        circleq::insert_before::<C>(h.c.cast(), h.node(0), h.node(2)),
                        Err(LinkError::Previous)
                    );
                    assert_eq!(h.snapshot(kind), unchanged);
                    (*h.node(0)).c.previous = correct;
                }
                _ => unreachable!(),
            }
            h.verify(kind, &[vec![0, 1], vec![]]);
        }
    }
}

#[test]
fn legacy_remove_clears_only_previous() {
    let h = Harness::new();
    unsafe {
        let head = h.oh.cast();
        let a = h.old.cast::<legacy::QueHead>();
        let b = a.add(1);
        legacy::insert_after(head, a).unwrap();
        legacy::insert_after(a, b).unwrap();
        legacy::remove(a).unwrap();
        assert!((*a).previous.is_null());
        assert_eq!((*a).next, b);
        assert_eq!((*head).next, b);
        assert_eq!((*b).previous, head);
        legacy::remove(b).unwrap();
        assert_eq!((*head).next, head);
        assert_eq!((*head).previous, head);
    }
}

#[cfg(feature = "queue-debug")]
#[test]
fn tail_debug_traces_record_callers_without_changing_swap_or_zero_init() {
    let h = Harness::new();
    unsafe {
        let head = h.t.cast::<tailq::Head<Node>>();
        let other = head.add(1);
        let node = h.node(0);
        assert!((*head).trace.last.is_none());
        let init_line = line!() + 1;
        tailq::init(head);
        assert_eq!((*head).trace.last.unwrap().line(), init_line);
        let insert_line = line!() + 1;
        tailq::insert_tail::<T>(head, node);
        assert_eq!((*head).trace.last.unwrap().line(), insert_line);
        assert_eq!((*head).trace.previous.unwrap().line(), init_line);
        assert_eq!((*node).t.trace.last.unwrap().line(), insert_line);
        tailq::swap::<T>(head, other);
        assert_eq!((*head).trace.last.unwrap().line(), insert_line);
        assert!((*other).trace.last.is_none());
        let concat_line = line!() + 1;
        tailq::concat::<T>(head, other).unwrap();
        assert_eq!((*other).trace.last.unwrap().line(), concat_line);
        assert_eq!((*other).trace.previous.unwrap().line(), concat_line);
        tailq::remove::<T>(head, node).unwrap();
        assert_eq!((*node).t.next.addr(), usize::MAX);
        assert_eq!((*node).t.previous.addr(), usize::MAX);
    }
}

#[path = "target-consumer/routine.rs"]
mod target_consumer;

#[test]
fn target_consumer_entry_point_runs_on_host() {
    let mut a = target_consumer::Work::new();
    let mut b = target_consumer::Work::new();
    for _ in 0..100 {
        // SAFETY: a/b are distinct, initialized, stationary and exclusively used.
        assert_eq!(
            unsafe { target_consumer::xnu_bsd_queue_target_consumer(&raw mut a, &raw mut b) },
            0
        );
    }
}
