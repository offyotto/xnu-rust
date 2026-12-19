//! Differential verification against the pinned original header, not a model
//! that restates the Rust implementation. Native host only; opt in explicitly.
#![cfg(feature = "c-oracle")]

mod common;

use common::{Adapter, Node, Rng, check_rb, check_splay, trace};
use std::{collections::BTreeSet, ffi::c_void, mem, ptr};
use xnu_tree::{rb, splay};

#[repr(C)]
struct Head {
    root: *mut Node,
}
impl Head {
    fn new() -> Self {
        Self {
            root: ptr::null_mut(),
        }
    }
    fn raw(&mut self) -> *mut c_void {
        (self as *mut Self).cast()
    }
}

unsafe extern "C" {
    fn tree_oracle_trace(out: *mut u64, capacity: usize) -> usize;
    fn tree_oracle_layout(index: usize) -> usize;
    fn tree_oracle_rb_insert(head: *mut c_void, node: *mut Node) -> *mut Node;
    fn tree_oracle_rb_remove(head: *mut c_void, node: *mut Node) -> *mut Node;
    fn tree_oracle_rb_find(head: *mut c_void, node: *mut Node) -> *mut Node;
    fn tree_oracle_rb_nfind(head: *mut c_void, node: *mut Node) -> *mut Node;
    fn tree_oracle_rb_next(node: *mut Node) -> *mut Node;
    fn tree_oracle_rb_prev(node: *mut Node) -> *mut Node;
    fn tree_oracle_rb_minmax(head: *mut c_void, maximum: i32) -> *mut Node;
    fn tree_oracle_sp_insert(head: *mut c_void, node: *mut Node) -> *mut Node;
    fn tree_oracle_sp_remove(head: *mut c_void, node: *mut Node) -> *mut Node;
    fn tree_oracle_sp_find(head: *mut c_void, node: *mut Node) -> *mut Node;
    fn tree_oracle_sp_search(head: *mut c_void, node: *mut Node) -> *mut Node;
    fn tree_oracle_sp_next(head: *mut c_void, node: *mut Node) -> *mut Node;
    fn tree_oracle_sp_minmax(head: *mut c_void, maximum: i32) -> *mut Node;
    fn tree_oracle_sp_splay(head: *mut c_void, node: *mut Node);
    fn tree_oracle_rb_set(node: *mut Node, parent: *mut Node);
    fn tree_oracle_rb_parent(node: *mut Node) -> *mut Node;
    fn tree_oracle_rb_color(node: *mut Node) -> i32;
    fn tree_oracle_rb_setparent(node: *mut Node, parent: *mut Node) -> *mut Node;
    fn tree_oracle_rb_setcolor(node: *mut Node, color: i32);
    fn tree_oracle_rb_insert_color(head: *mut c_void, node: *mut Node);
    fn tree_oracle_rb_remove_color(head: *mut c_void, parent: *mut Node, node: *mut Node);
    fn tree_oracle_rb_rotate(head: *mut c_void, node: *mut Node, right: i32);
    fn tree_oracle_sp_rotate(head: *mut c_void, right: i32);
}

fn c_trace() -> Vec<u64> {
    let mut events = [0u64; 8192];
    let count = unsafe { tree_oracle_trace(events.as_mut_ptr(), events.len()) };
    events[..count].to_vec()
}

fn reset_traces() {
    let _ = trace();
    let _ = c_trace();
}

fn check_trace() {
    assert_eq!(trace(), c_trace(), "comparison/augmentation event mismatch");
}

/// Validate raw link addresses before resolving them, without dereferencing a
/// potentially invalid pointer from an erroneous implementation.
fn index(pointer: *mut Node, pool: &[Node]) -> Option<usize> {
    if pointer.is_null() {
        return None;
    }
    let base = pool.as_ptr().addr();
    let address = pointer.addr();
    let width = mem::size_of::<Node>();
    assert!(
        address >= base && address - base < mem::size_of_val(pool),
        "out-of-pool node link"
    );
    assert_eq!((address - base) % width, 0, "misaligned node link");
    Some((address - base) / width)
}

#[derive(Debug, Eq, PartialEq)]
struct Snapshot {
    key: u64,
    id: u64,
    rb_left: Option<usize>,
    rb_right: Option<usize>,
    rb_parent: Option<usize>,
    rb_color: rb::Color,
    sp_left: Option<usize>,
    sp_right: Option<usize>,
    augmented: u64,
}

fn snapshot(node: &Node, pool: &[Node]) -> Snapshot {
    Snapshot {
        key: node.key,
        id: node.id,
        rb_left: index(node.rb.left, pool),
        rb_right: index(node.rb.right, pool),
        rb_parent: index(node.rb.parent(), pool),
        rb_color: node.rb.color(),
        sp_left: index(node.sp.left, pool),
        sp_right: index(node.sp.right, pool),
        augmented: node.augmented,
    }
}

fn check_pools(rust: &[Node], reference: &[Node]) {
    assert_eq!(rust.len(), reference.len());
    // Deliberately include detached nodes and the unused second linkage: XNU
    // leaves removal links stale, and operating on RB must not alter splay.
    for (i, (r, c)) in rust.iter().zip(reference).enumerate() {
        assert_eq!(
            snapshot(r, rust),
            snapshot(c, reference),
            "node {i} differs"
        );
    }
}

// Fixed-length Vec allocations are never resized or reallocated after linking.
// Vec::as_mut_ptr does not create an intermediate mutable slice reference that
// could invalidate previously retained intrusive raw-pointer provenance.
fn pools(keys: &[u64]) -> (Vec<Node>, Vec<Node>) {
    let make = || {
        keys.iter()
            .enumerate()
            .map(|(i, &key)| Node::new(key, i as u64))
            .collect()
    };
    (make(), make())
}

struct RbPair {
    rust: rb::Tree<Adapter>,
    c: Head,
    rn: Vec<Node>,
    cn: Vec<Node>,
    model: BTreeSet<u64>,
}
impl RbPair {
    fn new(keys: &[u64]) -> Self {
        let (rn, cn) = pools(keys);
        Self {
            rust: rb::Tree::new(),
            c: Head::new(),
            rn,
            cn,
            model: BTreeSet::new(),
        }
    }
    fn result(&self, r: *mut Node, c: *mut Node) -> Option<usize> {
        let ri = index(r, &self.rn);
        assert_eq!(ri, index(c, &self.cn), "RB return identity differs");
        ri
    }
    fn verify(&self) {
        self.result(self.rust.root, self.c.root);
        check_pools(&self.rn, &self.cn);
        check_trace();
        unsafe {
            check_rb(&self.rust, &self.model);
        }
    }
    fn insert(&mut self, i: usize) {
        let was_new = self.model.insert(self.rn[i].key);
        let (r, c) = unsafe {
            (
                self.rust.insert(self.rn.as_mut_ptr().add(i)),
                tree_oracle_rb_insert(self.c.raw(), self.cn.as_mut_ptr().add(i)),
            )
        };
        assert_eq!(self.result(r, c), if was_new { None } else { Some(i) });
        self.verify();
    }
    fn remove(&mut self, i: usize) {
        assert!(self.model.remove(&self.rn[i].key));
        let (r, c) = unsafe {
            (
                self.rust.remove(self.rn.as_mut_ptr().add(i)),
                tree_oracle_rb_remove(self.c.raw(), self.cn.as_mut_ptr().add(i)),
            )
        };
        assert_eq!(self.result(r, c), Some(i));
        self.verify();
    }
}

struct SplayPair {
    rust: splay::Tree<Adapter>,
    c: Head,
    rn: Vec<Node>,
    cn: Vec<Node>,
    model: BTreeSet<u64>,
}
impl SplayPair {
    fn new(keys: &[u64]) -> Self {
        let (rn, cn) = pools(keys);
        Self {
            rust: splay::Tree::new(),
            c: Head::new(),
            rn,
            cn,
            model: BTreeSet::new(),
        }
    }
    fn result(&self, r: *mut Node, c: *mut Node) -> Option<usize> {
        let ri = index(r, &self.rn);
        assert_eq!(ri, index(c, &self.cn), "splay return identity differs");
        ri
    }
    fn verify(&self) {
        self.result(self.rust.root, self.c.root);
        check_pools(&self.rn, &self.cn);
        check_trace();
        unsafe {
            check_splay(&self.rust, &self.model);
        }
    }
    fn insert(&mut self, i: usize) {
        let was_new = self.model.insert(self.rn[i].key);
        let (r, c) = unsafe {
            (
                self.rust.insert(self.rn.as_mut_ptr().add(i)),
                tree_oracle_sp_insert(self.c.raw(), self.cn.as_mut_ptr().add(i)),
            )
        };
        assert_eq!(self.result(r, c), if was_new { None } else { Some(i) });
        self.verify();
    }
    fn remove(&mut self, i: usize) {
        assert!(self.model.remove(&self.rn[i].key));
        let (r, c) = unsafe {
            (
                self.rust.remove(self.rn.as_mut_ptr().add(i)),
                tree_oracle_sp_remove(self.c.raw(), self.cn.as_mut_ptr().add(i)),
            )
        };
        assert_eq!(self.result(r, c), Some(i));
        self.verify();
    }
}

#[test]
fn c_node_entry_head_layouts_match_rust() {
    let layouts = [
        mem::size_of::<Node>(),
        mem::align_of::<Node>(),
        mem::offset_of!(Node, rb),
        mem::offset_of!(Node, sp),
        mem::offset_of!(Node, augmented),
        mem::size_of::<rb::Entry<Node>>(),
        mem::size_of::<splay::Entry<Node>>(),
        mem::size_of::<rb::Tree<Adapter>>(),
        mem::size_of::<splay::Tree<Adapter>>(),
    ];
    for (i, rust) in layouts.into_iter().enumerate() {
        assert_eq!(rust, unsafe { tree_oracle_layout(i) }, "layout entry {i}");
    }
    assert_eq!(mem::size_of::<Head>(), layouts[7]);
    assert_eq!(
        mem::align_of::<Head>(),
        mem::align_of::<rb::Tree<Adapter>>()
    );
    assert_eq!(
        mem::align_of::<Head>(),
        mem::align_of::<splay::Tree<Adapter>>()
    );
    assert_ne!(
        mem::offset_of!(Node, rb),
        0,
        "exercise enclosing-node pointers"
    );
    assert_ne!(mem::offset_of!(Node, sp), 0);
}

#[test]
fn upstream_sysctl_fixture_matches_all_nodes_and_callbacks() {
    reset_traces();
    // bsd/tests/tree_tests_sysctl.c: insert these seven, remove in array order.
    let mut pair = RbPair::new(&[88, 66, 44, 22, 0, 77, 55]);
    for i in 0..7 {
        pair.insert(i);
    }
    for i in 0..7 {
        pair.remove(i);
    }
    assert!(pair.rust.is_empty());
}

fn permutations(count: usize) -> Vec<Vec<usize>> {
    fn visit(current: &mut [usize], offset: usize, out: &mut Vec<Vec<usize>>) {
        if offset == current.len() {
            out.push(current.to_vec());
            return;
        }
        for i in offset..current.len() {
            current.swap(offset, i);
            visit(current, offset + 1, out);
            current.swap(offset, i);
        }
    }
    let mut out = Vec::new();
    visit(&mut (0..count).collect::<Vec<_>>(), 0, &mut out);
    out
}

#[test]
fn rb_all_five_node_insertion_and_deletion_orders_match_c() {
    reset_traces();
    let orders = permutations(5);
    for insertion in &orders {
        for deletion in &orders {
            let mut pair = RbPair::new(&[0, 2, 4, 6, u64::MAX]);
            for &i in insertion {
                pair.insert(i);
            }
            for &i in deletion {
                pair.remove(i);
            }
            assert!(pair.rust.is_empty());
        }
    }
}

#[test]
fn splay_all_five_node_insertion_and_deletion_orders_match_c() {
    reset_traces();
    let orders = permutations(5);
    for insertion in &orders {
        for deletion in &orders {
            let mut pair = SplayPair::new(&[0, 2, 4, 6, u64::MAX]);
            for &i in insertion {
                pair.insert(i);
            }
            for &i in deletion {
                pair.remove(i);
            }
            assert!(pair.rust.is_empty());
        }
    }
}

#[test]
fn randomized_rb_operations_preserve_exact_upstream_shape_and_trace() {
    reset_traces();
    const COUNT: usize = 127;
    for seed in [1, 17, 1024, 0x5219_b33b, 0x9876_1234_abcd] {
        let mut rng = Rng(seed);
        let mut pair = RbPair::new(&(0..COUNT).map(|i| i as u64 * 2).collect::<Vec<_>>());
        for step in 0..6000 {
            let i = rng.draw() as usize % COUNT;
            let key = if step % 97 == 0 {
                u64::MAX
            } else {
                rng.draw() % (2 * COUNT + 2) as u64
            };
            let mut rq = Node::new(key, 10_000);
            let mut cq = Node::new(key, 10_000);
            let active = pair.model.contains(&pair.rn[i].key);
            match rng.draw() % 12 {
                0 | 1 => {
                    pair.insert(i);
                    continue;
                }
                2 if active => {
                    pair.remove(i);
                    continue;
                }
                3 => unsafe {
                    let r = pair.rust.find(&rq);
                    let c = tree_oracle_rb_find(pair.c.raw(), &raw mut cq);
                    pair.result(r, c);
                    assert_eq!(common::key(r), pair.model.get(&key).copied());
                },
                4 => unsafe {
                    let r = pair.rust.nfind(&rq);
                    let c = tree_oracle_rb_nfind(pair.c.raw(), &raw mut cq);
                    pair.result(r, c);
                    assert_eq!(common::key(r), pair.model.range(key..).next().copied());
                },
                5 | 6 => unsafe {
                    let maximum = rng.draw() & 1 != 0;
                    let r = pair.rust.minmax(maximum);
                    let c = tree_oracle_rb_minmax(pair.c.raw(), i32::from(maximum));
                    pair.result(r, c);
                    assert_eq!(
                        common::key(r),
                        if maximum {
                            pair.model.last().copied()
                        } else {
                            pair.model.first().copied()
                        }
                    );
                },
                7 if active => unsafe {
                    let r = rb::Tree::<Adapter>::next(pair.rn.as_mut_ptr().add(i));
                    let c = tree_oracle_rb_next(pair.cn.as_mut_ptr().add(i));
                    pair.result(r, c);
                },
                8 if active => unsafe {
                    let r = rb::Tree::<Adapter>::prev(pair.rn.as_mut_ptr().add(i));
                    let c = tree_oracle_rb_prev(pair.cn.as_mut_ptr().add(i));
                    pair.result(r, c);
                },
                9 if active => unsafe {
                    rq.key = pair.rn[i].key;
                    cq.key = pair.cn[i].key;
                    // Detached equal-key objects must not be linked or modified.
                    let r = pair.rust.insert(&raw mut rq);
                    let c = tree_oracle_rb_insert(pair.c.raw(), &raw mut cq);
                    assert_eq!(pair.result(r, c), Some(i));
                    assert!(
                        rq.rb.left.is_null()
                            && rq.rb.right.is_null()
                            && rq.rb.parent_color.is_null()
                    );
                    assert!(
                        cq.rb.left.is_null()
                            && cq.rb.right.is_null()
                            && cq.rb.parent_color.is_null()
                    );
                },
                10 if !pair.rust.is_empty() => {
                    let root = index(pair.rust.root, &pair.rn).unwrap();
                    pair.remove(root);
                    continue;
                }
                _ => {}
            }
            pair.verify();
        }
        while let Some(i) = index(pair.rust.root, &pair.rn) {
            pair.remove(i);
        }
    }
}

#[test]
fn randomized_splay_queries_insertions_removals_match_c() {
    reset_traces();
    const COUNT: usize = 127;
    for seed in [3, 42, 1027, 0x0bad_5eed, 0xff12_1234_abcd] {
        let mut rng = Rng(seed);
        let mut pair = SplayPair::new(&(0..COUNT).map(|i| i as u64 * 2).collect::<Vec<_>>());
        for step in 0..6000 {
            let i = rng.draw() as usize % COUNT;
            let key = if step % 97 == 0 {
                u64::MAX
            } else {
                rng.draw() % (2 * COUNT + 2) as u64
            };
            let mut rq = Node::new(key, 10_000);
            let mut cq = Node::new(key, 10_000);
            let active = pair.model.contains(&pair.rn[i].key);
            match rng.draw() % 12 {
                0 | 1 => {
                    pair.insert(i);
                    continue;
                }
                2 if active => {
                    pair.remove(i);
                    continue;
                }
                3 => unsafe {
                    let r = pair.rust.find(&rq);
                    let c = tree_oracle_sp_find(pair.c.raw(), &raw mut cq);
                    pair.result(r, c);
                    assert_eq!(common::key(r), pair.model.get(&key).copied());
                },
                4 => unsafe {
                    let before = index(pair.rust.root, &pair.rn);
                    let r = pair.rust.search(&rq);
                    let c = tree_oracle_sp_search(pair.c.raw(), &raw mut cq);
                    pair.result(r, c);
                    assert_eq!(common::key(r), pair.model.get(&key).copied());
                    assert_eq!(before, index(pair.rust.root, &pair.rn));
                },
                5 | 6 => unsafe {
                    let maximum = rng.draw() & 1 != 0;
                    let r = pair.rust.minmax(maximum);
                    let c = tree_oracle_sp_minmax(pair.c.raw(), i32::from(maximum));
                    pair.result(r, c);
                    assert_eq!(
                        common::key(r),
                        if maximum {
                            pair.model.last().copied()
                        } else {
                            pair.model.first().copied()
                        }
                    );
                },
                7 if active => unsafe {
                    let r = pair.rust.next(pair.rn.as_mut_ptr().add(i));
                    let c = tree_oracle_sp_next(pair.c.raw(), pair.cn.as_mut_ptr().add(i));
                    pair.result(r, c);
                },
                8 if !pair.rust.is_empty() => unsafe {
                    pair.rust.splay(&rq);
                    tree_oracle_sp_splay(pair.c.raw(), &raw mut cq);
                },
                9 if active => unsafe {
                    rq.key = pair.rn[i].key;
                    cq.key = pair.cn[i].key;
                    let r = pair.rust.insert(&raw mut rq);
                    let c = tree_oracle_sp_insert(pair.c.raw(), &raw mut cq);
                    assert_eq!(pair.result(r, c), Some(i));
                    assert!(rq.sp.left.is_null() && rq.sp.right.is_null());
                    assert!(cq.sp.left.is_null() && cq.sp.right.is_null());
                },
                10 => unsafe {
                    // Exact historical contract returns the query, not the
                    // detached node. Exercise both present and missing keys.
                    let existed = pair.model.remove(&key);
                    let r = pair.rust.remove(&raw mut rq);
                    let c = tree_oracle_sp_remove(pair.c.raw(), &raw mut cq);
                    assert_eq!(
                        r,
                        if existed {
                            &raw mut rq
                        } else {
                            ptr::null_mut()
                        }
                    );
                    assert_eq!(
                        c,
                        if existed {
                            &raw mut cq
                        } else {
                            ptr::null_mut()
                        }
                    );
                },
                11 if !pair.rust.is_empty() => {
                    let root = index(pair.rust.root, &pair.rn).unwrap();
                    pair.remove(root);
                    continue;
                }
                _ => {}
            }
            pair.verify();
        }
        while let Some(i) = index(pair.rust.root, &pair.rn) {
            pair.remove(i);
        }
    }
}

#[test]
fn splay_remove_found_returns_actual_member_with_upstream_link_mutations() {
    reset_traces();
    let mut pair = SplayPair::new(&[3, 7, 2, 9, 12, 8, 4]);
    for i in 0..7 {
        pair.insert(i);
    }
    for i in [4, 0, 3, 6, 1, 5, 2] {
        let rq = Node::new(pair.rn[i].key, 10_001);
        let mut cq = Node::new(pair.cn[i].key, 10_001);
        unsafe {
            let r = pair.rust.remove_found(&rq);
            let c = tree_oracle_sp_remove(pair.c.raw(), &raw mut cq);
            assert_eq!(index(r, &pair.rn), Some(i));
            assert_eq!(c, &raw mut cq);
        }
        pair.model.remove(&rq.key);
        pair.verify();
    }
}

#[test]
fn traversal_in_both_directions_matches_upstream() {
    reset_traces();
    let mut rb_pair = RbPair::new(&[88, 66, 44, 22, 0, 77, 55]);
    let mut sp_pair = SplayPair::new(&[88, 66, 44, 22, 0, 77, 55]);
    for i in [2, 4, 6, 0, 3, 1, 5] {
        rb_pair.insert(i);
        sp_pair.insert(i);
    }
    unsafe {
        for reverse in [false, true] {
            let mut r = rb_pair.rust.minmax(reverse);
            let mut c = tree_oracle_rb_minmax(rb_pair.c.raw(), i32::from(reverse));
            while !r.is_null() {
                rb_pair.result(r, c);
                r = if reverse {
                    rb::Tree::<Adapter>::prev(r)
                } else {
                    rb::Tree::<Adapter>::next(r)
                };
                c = if reverse {
                    tree_oracle_rb_prev(c)
                } else {
                    tree_oracle_rb_next(c)
                };
            }
            assert!(c.is_null());
            rb_pair.verify();
        }
        let mut r = sp_pair.rust.minimum();
        let mut c = tree_oracle_sp_minmax(sp_pair.c.raw(), 0);
        sp_pair.verify();
        while !r.is_null() {
            sp_pair.result(r, c);
            r = sp_pair.rust.next(r);
            c = tree_oracle_sp_next(sp_pair.c.raw(), c);
            sp_pair.verify();
        }
        assert!(c.is_null());
    }
}

#[test]
fn packed_parent_and_color_operations_match_c() {
    reset_traces();
    let (mut rn, mut cn) = pools(&[0, 2, 4]);
    for color in [rb::Color::Black, rb::Color::Red] {
        for parent_i in [None, Some(1usize), Some(2usize), None] {
            unsafe {
                let rp = parent_i.map_or(ptr::null_mut(), |i| rn.as_mut_ptr().add(i));
                let cp = parent_i.map_or(ptr::null_mut(), |i| cn.as_mut_ptr().add(i));
                rb::set_color::<Adapter>(rn.as_mut_ptr(), color);
                tree_oracle_rb_setcolor(cn.as_mut_ptr(), i32::from(color == rb::Color::Red));
                assert_eq!(rb::set_parent::<Adapter>(rn.as_mut_ptr(), rp), rp);
                assert_eq!(tree_oracle_rb_setparent(cn.as_mut_ptr(), cp), cp);
                assert_eq!(rb::parent::<Adapter>(rn.as_mut_ptr()), rp);
                assert_eq!(tree_oracle_rb_parent(cn.as_mut_ptr()), cp);
                assert_eq!(rb::color::<Adapter>(rn.as_mut_ptr()), color);
                assert_eq!(
                    tree_oracle_rb_color(cn.as_mut_ptr()),
                    i32::from(color == rb::Color::Red)
                );
            }
            check_pools(&rn, &cn);
            check_trace();
        }
    }
    unsafe {
        rb::Tree::<Adapter>::set(rn.as_mut_ptr(), rn.as_mut_ptr().add(1));
        tree_oracle_rb_set(cn.as_mut_ptr(), cn.as_mut_ptr().add(1));
    }
    check_pools(&rn, &cn);
    check_trace();
}

#[test]
fn explicit_rotations_match_pointer_updates_and_augmentation_order() {
    reset_traces();
    let mut rb_pair = RbPair::new(&[20, 10, 30, 5, 15, 25, 35]);
    let mut sp_pair = SplayPair::new(&[20, 10, 30, 5, 15, 25, 35]);
    for i in 0..7 {
        rb_pair.insert(i);
        sp_pair.insert(i);
    }
    unsafe {
        // Rotating without recoloring temporarily breaks red-black balance;
        // compare raw structures/callbacks before inverse rotation restores it.
        let r = rb_pair.rust.root;
        let c = rb_pair.c.root;
        rb_pair.rust.rotate_left(r);
        tree_oracle_rb_rotate(rb_pair.c.raw(), c, 0);
        rb_pair.result(rb_pair.rust.root, rb_pair.c.root);
        check_pools(&rb_pair.rn, &rb_pair.cn);
        check_trace();
        let r = rb_pair.rust.root;
        let c = rb_pair.c.root;
        rb_pair.rust.rotate_right(r);
        tree_oracle_rb_rotate(rb_pair.c.raw(), c, 1);
        rb_pair.verify();

        // Also rotate a non-root subtree so the grandparent linkage branch is
        // checked, then undo it without requiring a red-black-valid midpoint.
        let r = (*rb_pair.rust.root).rb.left;
        let c = (*rb_pair.c.root).rb.left;
        rb_pair.rust.rotate_right(r);
        tree_oracle_rb_rotate(rb_pair.c.raw(), c, 1);
        check_pools(&rb_pair.rn, &rb_pair.cn);
        check_trace();
        let r = (*rb_pair.rust.root).rb.left;
        let c = (*rb_pair.c.root).rb.left;
        rb_pair.rust.rotate_left(r);
        tree_oracle_rb_rotate(rb_pair.c.raw(), c, 0);
        rb_pair.verify();

        let rq = Node::new(20, 10_002);
        let mut cq = Node::new(20, 10_002);
        sp_pair.rust.splay(&rq);
        tree_oracle_sp_splay(sp_pair.c.raw(), &raw mut cq);
        sp_pair.verify();
        sp_pair.rust.rotate_left();
        tree_oracle_sp_rotate(sp_pair.c.raw(), 0);
        sp_pair.verify();
        sp_pair.rust.rotate_right();
        tree_oracle_sp_rotate(sp_pair.c.raw(), 1);
        sp_pair.verify();
    }
}

#[test]
fn standalone_color_fixups_match_c_intermediate_states() {
    reset_traces();
    let mut pair = RbPair::new(&[10, 5, 15]);
    unsafe {
        // RB_SET plus INSERT_COLOR on a root is a valid low-level insertion.
        rb::Tree::<Adapter>::set(pair.rn.as_mut_ptr(), ptr::null_mut());
        tree_oracle_rb_set(pair.cn.as_mut_ptr(), ptr::null_mut());
        pair.rust.root = pair.rn.as_mut_ptr();
        pair.c.root = pair.cn.as_mut_ptr();
        pair.rust.insert_color(pair.rn.as_mut_ptr());
        tree_oracle_rb_insert_color(pair.c.raw(), pair.cn.as_mut_ptr());
    }
    pair.model.insert(10);
    pair.verify();
    pair.insert(1);
    pair.insert(2);
    unsafe {
        // Construct the one-node red-root intermediate state produced by
        // removing a black root with one red child. The fixup blackens that
        // replacement. Detached old nodes stay live for stale-link comparison.
        let r = pair.rn.as_mut_ptr().add(1);
        let c = pair.cn.as_mut_ptr().add(1);
        rb::Tree::<Adapter>::set(r, ptr::null_mut());
        tree_oracle_rb_set(c, ptr::null_mut());
        pair.rust.root = r;
        pair.c.root = c;
        pair.rust.remove_color(ptr::null_mut(), r);
        tree_oracle_rb_remove_color(pair.c.raw(), ptr::null_mut(), c);
    }
    pair.model = BTreeSet::from([5]);
    pair.verify();
    unsafe {
        pair.rust.root = ptr::null_mut();
        pair.c.root = ptr::null_mut();
        pair.rust.remove_color(ptr::null_mut(), ptr::null_mut());
        tree_oracle_rb_remove_color(pair.c.raw(), ptr::null_mut(), ptr::null_mut());
    }
    pair.model.clear();
    pair.verify();
}
