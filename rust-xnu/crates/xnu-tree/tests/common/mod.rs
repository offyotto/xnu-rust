#![allow(dead_code)]

use std::{cell::RefCell, cmp::Ordering, collections::BTreeSet, ptr};
use xnu_tree::{Compare, rb, splay};

#[repr(C)]
pub struct Node {
    pub key: u64,
    pub id: u64,
    pub rb: rb::Entry<Node>,
    pub sp: splay::Entry<Node>,
    pub augmented: u64,
}

impl Node {
    pub fn new(key: u64, id: u64) -> Self {
        Self {
            key,
            id,
            rb: rb::Entry::new(),
            sp: splay::Entry::new(),
            augmented: 1,
        }
    }
}

thread_local! {
    static TRACE: RefCell<Vec<u64>> = const { RefCell::new(Vec::new()) };
}

pub fn trace() -> Vec<u64> {
    TRACE.with(|trace| std::mem::take(&mut *trace.borrow_mut()))
}

pub struct Adapter;
unsafe impl Compare for Adapter {
    type Node = Node;
    unsafe fn compare(key: *const Node, node: *const Node) -> Ordering {
        unsafe {
            TRACE.with(|trace| {
                trace
                    .borrow_mut()
                    .push(0x1000_0000_0000_0000 | ((*key).id << 32) | (*node).id)
            });
            (*key).key.cmp(&(*node).key)
        }
    }
}
unsafe impl rb::Adapter for Adapter {
    unsafe fn entry(node: *mut Node) -> *mut rb::Entry<Node> {
        unsafe { ptr::addr_of_mut!((*node).rb) }
    }
    unsafe fn augment(node: *mut Node) {
        unsafe {
            TRACE.with(|trace| trace.borrow_mut().push(0x2000_0000_0000_0000 | (*node).id));
            let left = (*node).rb.left;
            let right = (*node).rb.right;
            (*node).augmented = 1u64
                .wrapping_add(if left.is_null() { 0 } else { (*left).augmented })
                .wrapping_add(if right.is_null() {
                    0
                } else {
                    (*right).augmented
                });
        }
    }
}
unsafe impl splay::Adapter for Adapter {
    unsafe fn entry(node: *mut Node) -> *mut splay::Entry<Node> {
        unsafe { ptr::addr_of_mut!((*node).sp) }
    }
}

pub fn nodes(count: usize) -> Box<[Node]> {
    (0..count)
        .map(|i| Node::new((i * 2) as u64, i as u64))
        .collect()
}

pub struct Rng(pub u64);
impl Rng {
    pub fn draw(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
}

pub unsafe fn key(node: *mut Node) -> Option<u64> {
    if node.is_null() {
        None
    } else {
        Some(unsafe { (*node).key })
    }
}

pub unsafe fn identity(node: *mut Node) -> Option<u64> {
    if node.is_null() {
        None
    } else {
        Some(unsafe { (*node).id })
    }
}

pub unsafe fn check_rb(tree: &rb::Tree<Adapter>, model: &BTreeSet<u64>) {
    unsafe fn walk(
        node: *mut Node,
        parent: *mut Node,
        low: Option<u64>,
        high: Option<u64>,
        seen: &mut BTreeSet<u64>,
        depth: usize,
    ) -> usize {
        if node.is_null() {
            return 1;
        }
        assert!(depth < 64, "cycle/excessive red-black depth");
        unsafe {
            assert_eq!(rb::parent::<Adapter>(node), parent);
            let value = (*node).key;
            assert!(low.is_none_or(|low| low < value));
            assert!(high.is_none_or(|high| value < high));
            assert!(seen.insert(value), "duplicate/cycle");
            let color = rb::color::<Adapter>(node);
            if color == rb::Color::Red {
                for child in [(*node).rb.left, (*node).rb.right] {
                    assert!(child.is_null() || rb::color::<Adapter>(child) == rb::Color::Black);
                }
            }
            let left = walk((*node).rb.left, node, low, Some(value), seen, depth + 1);
            let right = walk((*node).rb.right, node, Some(value), high, seen, depth + 1);
            assert_eq!(left, right, "black-height mismatch at {value}");
            left + usize::from(color == rb::Color::Black)
        }
    }
    let mut seen = BTreeSet::new();
    unsafe {
        if !tree.root.is_null() {
            assert_eq!(rb::color::<Adapter>(tree.root), rb::Color::Black);
        }
        walk(tree.root, ptr::null_mut(), None, None, &mut seen, 0);
        assert_eq!(&seen, model);
        let mut node = tree.minimum();
        for &value in model {
            assert_eq!(key(node), Some(value));
            node = rb::Tree::<Adapter>::next(node);
        }
        assert!(node.is_null());
        node = tree.maximum();
        for &value in model.iter().rev() {
            assert_eq!(key(node), Some(value));
            node = rb::Tree::<Adapter>::prev(node);
        }
        assert!(node.is_null());
    }
}

pub unsafe fn check_splay(tree: &splay::Tree<Adapter>, model: &BTreeSet<u64>) {
    unsafe fn walk(
        node: *mut Node,
        low: Option<u64>,
        high: Option<u64>,
        seen: &mut BTreeSet<u64>,
        depth: usize,
    ) {
        if node.is_null() {
            return;
        }
        assert!(depth < 1024, "cycle/excessive splay depth");
        unsafe {
            let value = (*node).key;
            assert!(low.is_none_or(|low| low < value));
            assert!(high.is_none_or(|high| value < high));
            assert!(seen.insert(value));
            walk((*node).sp.left, low, Some(value), seen, depth + 1);
            walk((*node).sp.right, Some(value), high, seen, depth + 1);
        }
    }
    let mut seen = BTreeSet::new();
    unsafe {
        walk(tree.root, None, None, &mut seen, 0);
    }
    assert_eq!(&seen, model);
}
