#![allow(dead_code)]
use std::{array, mem::offset_of, ptr};
use xnu_bsd_queue::{circleq, legacy, list, slist, stailq, tailq, *};

pub const N: usize = 64;
pub const SNAPSHOT: usize = 4 + N * 2;
#[repr(C)]
pub struct Node {
    pub id: u64,
    pub s: SingleEntry<Node>,
    pub st: SingleEntry<Node>,
    pub l: ListEntry<Node>,
    pub t: TailEntry<Node>,
    pub c: CircleEntry<Node>,
    pub second: ListEntry<Node>,
}
impl Node {
    pub fn new(id: usize) -> Self {
        Self {
            id: id as u64,
            s: SingleEntry::new(),
            st: SingleEntry::new(),
            l: ListEntry::new(),
            t: TailEntry::new(),
            c: CircleEntry::new(),
            second: ListEntry::new(),
        }
    }
}
macro_rules! adapter {
    ($name:ident, $trait:ident, $field:ident) => {
        pub struct $name;
        // SAFETY: offset_of names an initialized entry of the required type.
        unsafe impl $trait for $name {
            type Node = Node;
            const OFFSET: usize = offset_of!(Node, $field);
        }
    };
}
adapter!(S, SingleAdapter, s);
adapter!(St, SingleAdapter, st);
adapter!(L, ListAdapter, l);
adapter!(T, TailAdapter, t);
adapter!(C, CircleAdapter, c);
adapter!(L2, ListAdapter, second);

/// Test storage stays at addresses obtained by Box::into_raw for its lifetime.
/// No subsequent Box/Vec borrow reborrows allocations containing active links.
pub struct Harness {
    pub nodes: *mut [Node; N],
    pub s: *mut [slist::Head<Node>; 2],
    pub st: *mut [stailq::Head<Node>; 2],
    pub l: *mut [list::Head<Node>; 2],
    pub t: *mut [tailq::Head<Node>; 2],
    pub c: *mut [circleq::Head<Node>; 2],
    pub old: *mut [legacy::QueHead; N],
    pub oh: *mut [legacy::QueHead; 2],
}
impl Harness {
    pub fn new() -> Self {
        let h = Self {
            nodes: Box::into_raw(Box::new(array::from_fn(Node::new))),
            s: Box::into_raw(Box::new(array::from_fn(|_| slist::Head::new()))),
            st: Box::into_raw(Box::new(array::from_fn(|_| stailq::Head::uninitialized()))),
            l: Box::into_raw(Box::new(array::from_fn(|_| list::Head::new()))),
            t: Box::into_raw(Box::new(array::from_fn(|_| tailq::Head::uninitialized()))),
            c: Box::into_raw(Box::new(array::from_fn(|_| circleq::Head::uninitialized()))),
            old: Box::into_raw(Box::new(array::from_fn(|_| {
                legacy::QueHead::uninitialized()
            }))),
            oh: Box::into_raw(Box::new(array::from_fn(|_| {
                legacy::QueHead::uninitialized()
            }))),
        };
        unsafe {
            for i in 0..2 {
                stailq::init(h.st.cast::<stailq::Head<Node>>().add(i));
                tailq::init_after_zero(h.t.cast::<tailq::Head<Node>>().add(i));
                circleq::init(h.c.cast::<circleq::Head<Node>>().add(i));
                legacy::init(h.oh.cast::<legacy::QueHead>().add(i));
            }
        }
        h
    }
    pub unsafe fn node(&self, i: usize) -> *mut Node {
        assert!(i < N);
        unsafe { self.nodes.cast::<Node>().add(i) }
    }
    pub unsafe fn apply(&mut self, kind: usize, o: Op) {
        unsafe {
            let node = self.node(o.node);
            let at = self.node(o.at);
            let s = self.s.cast::<slist::Head<Node>>().add(o.head);
            let st = self.st.cast::<stailq::Head<Node>>().add(o.head);
            let l = self.l.cast::<list::Head<Node>>().add(o.head);
            let t = self.t.cast::<tailq::Head<Node>>().add(o.head);
            let c = self.c.cast::<circleq::Head<Node>>().add(o.head);
            let other = 1 - o.head;
            match (kind, o.code) {
                (0, 0) => slist::insert_head::<S>(s, node),
                (0, 2) => slist::insert_after::<S>(at, node),
                (0, 4) => slist::remove::<S>(s, node).unwrap(),
                (0, 5) => {
                    assert_eq!(slist::remove_head::<S>(s), node);
                }
                (0, 6) => {
                    assert_eq!(slist::remove_after::<S>(at), node);
                }
                (1, 0) => stailq::insert_head::<St>(st, node),
                (1, 1) => stailq::insert_tail::<St>(st, node),
                (1, 2) => stailq::insert_after::<St>(st, at, node),
                (1, 4) => stailq::remove::<St>(st, node).unwrap(),
                (1, 5) => {
                    assert_eq!(stailq::remove_head::<St>(st), node);
                }
                (1, 6) => {
                    assert_eq!(stailq::remove_after::<St>(st, at), node);
                }
                (1, 7) => stailq::remove_head_until::<St>(st, node),
                (1, 8) => {
                    stailq::concat(st, self.st.cast::<stailq::Head<Node>>().add(other)).unwrap()
                }
                (1, 9) => stailq::swap(st, self.st.cast::<stailq::Head<Node>>().add(other)),
                (2, 0) => list::insert_head::<L>(l, node).unwrap(),
                (2, 2) => list::insert_after::<L>(at, node).unwrap(),
                (2, 3) => list::insert_before::<L>(at, node).unwrap(),
                (2, 4) => list::remove::<L>(node).unwrap(),
                (2, 9) => list::swap::<L>(l, self.l.cast::<list::Head<Node>>().add(other)),
                (3, 0) => tailq::insert_head::<T>(t, node).unwrap(),
                (3, 1) => tailq::insert_tail::<T>(t, node),
                (3, 2) => tailq::insert_after::<T>(t, at, node).unwrap(),
                (3, 3) => tailq::insert_before::<T>(at, node).unwrap(),
                (3, 4) => tailq::remove::<T>(t, node).unwrap(),
                (3, 8) => {
                    tailq::concat::<T>(t, self.t.cast::<tailq::Head<Node>>().add(other)).unwrap()
                }
                (3, 9) => tailq::swap::<T>(t, self.t.cast::<tailq::Head<Node>>().add(other)),
                (4, 0) => circleq::insert_head::<C>(c, node).unwrap(),
                (4, 1) => circleq::insert_tail::<C>(c, node),
                (4, 2) => circleq::insert_after::<C>(c, at, node).unwrap(),
                (4, 3) => circleq::insert_before::<C>(c, at, node).unwrap(),
                (4, 4) => circleq::remove::<C>(c, node).unwrap(),
                (5, 0) => legacy::insert_after(
                    self.oh.cast::<legacy::QueHead>().add(o.head),
                    self.old.cast::<legacy::QueHead>().add(o.node),
                )
                .unwrap(),
                (5, 2) => legacy::insert_after(
                    self.old.cast::<legacy::QueHead>().add(o.at),
                    self.old.cast::<legacy::QueHead>().add(o.node),
                )
                .unwrap(),
                (5, 4) => legacy::remove(self.old.cast::<legacy::QueHead>().add(o.node)).unwrap(),
                _ => panic!("unsupported operation {kind} {o:?}"),
            }
        }
    }
    unsafe fn node_id(&self, p: *const ()) -> i32 {
        if p.is_null() {
            return -1;
        }
        if p.addr() == usize::MAX {
            return -4;
        }
        unsafe {
            for i in 0..N {
                if p == self.node(i).cast() || p == self.old.cast::<legacy::QueHead>().add(i).cast()
                {
                    return i as i32;
                }
            }
            for i in 0..2 {
                if p == self.c.cast::<circleq::Head<Node>>().add(i).cast()
                    || p == self.oh.cast::<legacy::QueHead>().add(i).cast()
                {
                    return -2 - i as i32;
                }
            }
        }
        panic!("unknown node address {p:?}");
    }
    unsafe fn slot_id(&self, p: *mut *mut Node, kind: usize) -> i32 {
        if p.is_null() {
            return -1;
        }
        if p.addr() == usize::MAX {
            return -4;
        }
        unsafe {
            for i in 0..2 {
                let first = match kind {
                    1 => ptr::addr_of_mut!((*self.st.cast::<stailq::Head<Node>>().add(i)).first),
                    2 => ptr::addr_of_mut!((*self.l.cast::<list::Head<Node>>().add(i)).first),
                    3 => ptr::addr_of_mut!((*self.t.cast::<tailq::Head<Node>>().add(i)).first),
                    _ => unreachable!(),
                };
                if p == first {
                    return -2 - i as i32;
                }
            }
            for i in 0..N {
                let n = self.node(i);
                let slot = match kind {
                    1 => ptr::addr_of_mut!((*n).st.next),
                    2 => ptr::addr_of_mut!((*n).l.next),
                    3 => ptr::addr_of_mut!((*n).t.next),
                    _ => unreachable!(),
                };
                if p == slot {
                    return i as i32;
                }
            }
        }
        panic!("unknown slot address {p:?}");
    }
    pub unsafe fn snapshot(&self, kind: usize) -> [i32; SNAPSHOT] {
        unsafe {
            let mut out = [-999; SNAPSHOT];
            for i in 0..2 {
                let (first, last) = match kind {
                    0 => (
                        (*self.s.cast::<slist::Head<Node>>().add(i))
                            .first
                            .cast::<()>(),
                        -999,
                    ),
                    1 => {
                        let h = self.st.cast::<stailq::Head<Node>>().add(i);
                        ((*h).first.cast(), self.slot_id((*h).last, 1))
                    }
                    2 => (
                        (*self.l.cast::<list::Head<Node>>().add(i)).first.cast(),
                        -999,
                    ),
                    3 => {
                        let h = self.t.cast::<tailq::Head<Node>>().add(i);
                        ((*h).first.cast(), self.slot_id((*h).last, 3))
                    }
                    4 => {
                        let h = self.c.cast::<circleq::Head<Node>>().add(i);
                        ((*h).first.cast(), self.node_id((*h).last.cast()))
                    }
                    5 => {
                        let h = self.oh.cast::<legacy::QueHead>().add(i);
                        ((*h).next.cast(), self.node_id((*h).previous.cast()))
                    }
                    _ => unreachable!(),
                };
                out[i * 2] = self.node_id(first);
                out[i * 2 + 1] = last;
            }
            for i in 0..N {
                let n = self.node(i);
                let (next, previous) = match kind {
                    0 => ((*n).s.next.cast::<()>(), -999),
                    1 => ((*n).st.next.cast(), -999),
                    2 => ((*n).l.next.cast(), self.slot_id((*n).l.previous, 2)),
                    3 => ((*n).t.next.cast(), self.slot_id((*n).t.previous, 3)),
                    4 => ((*n).c.next.cast(), self.node_id((*n).c.previous.cast())),
                    5 => {
                        let n = self.old.cast::<legacy::QueHead>().add(i);
                        ((*n).next.cast(), self.node_id((*n).previous.cast()))
                    }
                    _ => unreachable!(),
                };
                out[4 + i * 2] = self.node_id(next);
                out[5 + i * 2] = previous;
            }
            out
        }
    }
    pub unsafe fn verify(&self, kind: usize, model: &[Vec<usize>; 2]) {
        unsafe {
            let snap = self.snapshot(kind);
            for (h, expected) in model.iter().enumerate() {
                let terminal = if kind >= 4 { -2 - h as i32 } else { -1 };
                let mut current = snap[h * 2];
                for (at, &id) in expected.iter().enumerate() {
                    assert_eq!(current, id as i32, "kind {kind} head {h} position {at}");
                    if kind >= 2 {
                        assert_eq!(
                            snap[5 + id * 2],
                            if at == 0 {
                                -2 - h as i32
                            } else {
                                expected[at - 1] as i32
                            }
                        );
                    }
                    current = snap[4 + id * 2];
                }
                assert_eq!(current, terminal, "kind {kind} head {h} terminator");
                if [1, 3, 4, 5].contains(&kind) {
                    assert_eq!(
                        snap[h * 2 + 1],
                        expected.last().map_or(-2 - h as i32, |i| *i as i32)
                    );
                }
                match kind {
                    1 => {
                        let head = self.st.cast::<stailq::Head<Node>>().add(h);
                        assert_eq!(
                            self.node_id(stailq::last::<St>(head).cast()),
                            expected.last().map_or(-1, |n| *n as i32)
                        );
                    }
                    2 => {
                        let head = self.l.cast::<list::Head<Node>>().add(h);
                        list::check_head::<L>(head).unwrap();
                        for &id in expected {
                            list::check_next::<L>(self.node(id)).unwrap();
                            list::check_previous::<L>(self.node(id)).unwrap();
                        }
                    }
                    3 => {
                        let head = self.t.cast::<tailq::Head<Node>>().add(h);
                        tailq::check_head::<T>(head).unwrap();
                        assert_eq!(
                            self.node_id(tailq::last::<T>(head).cast()),
                            expected.last().map_or(-1, |n| *n as i32)
                        );
                        let mut cursor = tailq::Cursor::<T>::new(head, true);
                        let actual: Vec<_> =
                            std::iter::from_fn(|| cursor.advance().map(|p| (*p).id as usize))
                                .collect();
                        assert_eq!(actual, expected.iter().rev().copied().collect::<Vec<_>>());
                    }
                    4 => {
                        let head = self.c.cast::<circleq::Head<Node>>().add(h);
                        circleq::check_head::<C>(head).unwrap();
                        let mut cursor = circleq::Cursor::<C>::new(head, true);
                        let actual: Vec<_> =
                            std::iter::from_fn(|| cursor.advance().map(|p| (*p).id as usize))
                                .collect();
                        assert_eq!(actual, expected.iter().rev().copied().collect::<Vec<_>>());
                    }
                    _ => {}
                }
            }
        }
    }
}
impl Drop for Harness {
    fn drop(&mut self) {
        unsafe {
            drop(Box::from_raw(self.nodes));
            drop(Box::from_raw(self.s));
            drop(Box::from_raw(self.st));
            drop(Box::from_raw(self.l));
            drop(Box::from_raw(self.t));
            drop(Box::from_raw(self.c));
            drop(Box::from_raw(self.old));
            drop(Box::from_raw(self.oh));
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Op {
    pub code: usize,
    pub head: usize,
    pub node: usize,
    pub at: usize,
}
pub struct Rng(pub u64);
impl Rng {
    pub fn next(&mut self) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 as usize
    }
}
/// Select only operations satisfying the original C macros' preconditions.
/// Vec sequence operations are an independent reference model.
pub fn generate(kind: usize, model: &mut [Vec<usize>; 2], rng: &mut Rng) -> Op {
    let valid: &[usize] = match kind {
        0 => &[0, 2, 4, 5, 6],
        1 => &[0, 1, 2, 4, 5, 6, 7, 8, 9],
        2 => &[0, 2, 3, 4, 9],
        3 => &[0, 1, 2, 3, 4, 8, 9],
        4 => &[0, 1, 2, 3, 4],
        5 => &[0, 2, 4],
        _ => unreachable!(),
    };
    loop {
        let head = rng.next() % 2;
        let code = valid[rng.next() % valid.len()];
        let len = model[head].len();
        let mut op = Op {
            code,
            head,
            node: 0,
            at: 0,
        };
        match code {
            0..=3 => {
                let free: Vec<_> = (0..N)
                    .filter(|n| !model[0].contains(n) && !model[1].contains(n))
                    .collect();
                if free.is_empty() || (code >= 2 && len == 0) {
                    continue;
                }
                op.node = free[rng.next() % free.len()];
                let at = if len == 0 { 0 } else { rng.next() % len };
                if len > 0 {
                    op.at = model[head][at];
                }
                let position = match code {
                    0 => 0,
                    1 => len,
                    2 => at + 1,
                    3 => at,
                    _ => unreachable!(),
                };
                model[head].insert(position, op.node);
            }
            4..=7 => {
                if len == 0 || (code == 6 && len < 2) {
                    continue;
                }
                let position = match code {
                    5 => 0,
                    6 => 1 + rng.next() % (len - 1),
                    _ => rng.next() % len,
                };
                op.node = model[head][position];
                if code == 6 {
                    op.at = model[head][position - 1];
                }
                if code == 7 {
                    model[head].drain(..=position);
                } else {
                    model[head].remove(position);
                }
            }
            8 => {
                let from = std::mem::take(&mut model[1 - head]);
                model[head].extend(from);
            }
            9 => model.swap(0, 1),
            _ => unreachable!(),
        }
        return op;
    }
}
