mod common;

use common::*;
use std::{
    cmp::Ordering,
    collections::BTreeSet,
    mem::{align_of, offset_of, size_of},
    ptr,
};
use xnu_tree::{Compare, rb, splay};

fn permutations(values: &mut [usize], start: usize, output: &mut Vec<Vec<usize>>) {
    if start == values.len() {
        output.push(values.to_vec());
        return;
    }
    for index in start..values.len() {
        values.swap(start, index);
        permutations(values, start + 1, output);
        values.swap(start, index);
    }
}

#[test]
fn entry_layout_and_tagged_parent_preserve_identity() {
    assert_eq!(size_of::<rb::Entry<Node>>(), 3 * size_of::<*mut Node>());
    assert_eq!(size_of::<splay::Entry<Node>>(), 2 * size_of::<*mut Node>());
    assert_eq!(size_of::<rb::Tree<Adapter>>(), size_of::<*mut Node>());
    assert_eq!(size_of::<splay::Tree<Adapter>>(), size_of::<*mut Node>());
    assert_eq!(align_of::<rb::Tree<Adapter>>(), align_of::<*mut Node>());
    assert_eq!(
        offset_of!(rb::Entry<Node>, parent_color),
        2 * size_of::<*mut Node>()
    );
    let mut parent = Node::new(1, 1);
    let parent = ptr::addr_of_mut!(parent);
    let mut entry = rb::Entry::<Node>::new();
    assert!(entry.parent().is_null());
    assert_eq!(entry.color(), rb::Color::Black);
    entry.set_color(rb::Color::Red);
    assert_eq!(entry.parent_color.addr(), 1);
    assert!(entry.parent().is_null());
    assert_eq!(entry.set_parent(parent), parent);
    assert_eq!(entry.parent(), parent);
    assert_eq!(entry.color(), rb::Color::Red);
    entry.set_color(rb::Color::Black);
    assert_eq!(entry.parent_color, parent);
    entry.set_color(rb::Color::Red);
    entry.set_parent(ptr::null_mut());
    assert_eq!(entry.parent_color.addr(), 1);
    entry.set_color(rb::Color::Black);
    assert!(entry.parent_color.is_null());
}

#[test]
fn empty_heads_and_explicit_splay_extensions() {
    let rb = rb::Tree::<Adapter>::new();
    let mut sp = splay::Tree::<Adapter>::new();
    let mut query = Node::new(4, 2);
    let q = ptr::addr_of_mut!(query);
    unsafe {
        assert!(rb.minimum().is_null());
        assert!(rb.maximum().is_null());
        assert!(rb.find(q).is_null());
        assert!(rb.nfind(q).is_null());
        assert!(sp.minimum().is_null());
        assert!(sp.maximum().is_null());
        sp.splay(q); // Defined extension: C's primitive requires nonempty.
        assert!(sp.search(q).is_null());
        assert!(sp.find(q).is_null());
        assert!(sp.remove(q).is_null());
        assert!(sp.remove_found(q).is_null());
        let mut cursor = rb::Cursor::<Adapter>::from(ptr::null_mut(), false);
        assert!(cursor.advance().is_none());
    }
    assert!(trace().is_empty());
}

#[test]
fn rb_exhaustive_five_node_insertion_and_removal_orders() {
    let mut orders = Vec::new();
    permutations(&mut [0, 1, 2, 3, 4], 0, &mut orders);
    assert_eq!(orders.len(), 120);
    for insertion in &orders {
        for removal in &orders {
            let mut storage = nodes(5);
            let base = storage.as_mut_ptr();
            let mut tree = rb::Tree::<Adapter>::new();
            let mut model = BTreeSet::new();
            unsafe {
                for &index in insertion {
                    assert!(tree.insert(base.add(index)).is_null());
                    model.insert((index * 2) as u64);
                    check_rb(&tree, &model);
                }
                for &index in removal {
                    assert_eq!(tree.remove(base.add(index)), base.add(index));
                    model.remove(&((index * 2) as u64));
                    check_rb(&tree, &model);
                }
            }
            trace();
        }
    }
}

#[test]
fn rb_randomized_model_and_bounds() {
    const N: usize = 257;
    for seed in [1, 0x4_7953_02ab, 0xabc0_2100_efda, 0x1234_5678_9abc_def0] {
        let mut rng = Rng(seed);
        let mut storage = nodes(N);
        let base = storage.as_mut_ptr();
        let mut tree = rb::Tree::<Adapter>::new();
        let mut model = BTreeSet::new();
        for _ in 0..10_000 {
            let index = rng.draw() as usize % N;
            let value = (index * 2) as u64;
            unsafe {
                match rng.draw() % 5 {
                    0 | 1 => {
                        let existing = !model.insert(value);
                        let result = tree.insert(base.add(index));
                        assert_eq!(
                            result,
                            if existing {
                                base.add(index)
                            } else {
                                ptr::null_mut()
                            }
                        );
                    }
                    2 if model.remove(&value) => {
                        assert_eq!(tree.remove(base.add(index)), base.add(index));
                    }
                    3 if model.contains(&value) => {
                        let mut duplicate = Node::new(value, N as u64 + 1);
                        let duplicate = ptr::addr_of_mut!(duplicate);
                        assert_eq!(tree.insert(duplicate), base.add(index));
                        assert!((*duplicate).rb.left.is_null());
                        assert!((*duplicate).rb.right.is_null());
                        assert!((*duplicate).rb.parent_color.is_null());
                    }
                    _ => {}
                }
                let query_value = rng.draw() % (N as u64 * 2 + 2);
                let query = Node::new(query_value, N as u64 + 2);
                let query = ptr::addr_of!(query);
                assert_eq!(key(tree.find(query)), model.get(&query_value).copied());
                assert_eq!(
                    key(tree.nfind(query)),
                    model.range(query_value..).next().copied()
                );
                check_rb(&tree, &model);
            }
            trace();
        }
    }
}

#[test]
fn splay_exhaustive_five_node_insertion_and_removal_orders() {
    let mut orders = Vec::new();
    permutations(&mut [0, 1, 2, 3, 4], 0, &mut orders);
    for insertion in &orders {
        for removal in &orders {
            let mut storage = nodes(5);
            let base = storage.as_mut_ptr();
            let mut tree = splay::Tree::<Adapter>::new();
            let mut model = BTreeSet::new();
            unsafe {
                for &index in insertion {
                    assert!(tree.insert(base.add(index)).is_null());
                    assert_eq!(tree.root, base.add(index));
                    model.insert((index * 2) as u64);
                    check_splay(&tree, &model);
                }
                for &index in removal {
                    assert_eq!(tree.remove(base.add(index)), base.add(index));
                    model.remove(&((index * 2) as u64));
                    check_splay(&tree, &model);
                }
            }
            trace();
        }
    }
}

#[test]
fn splay_randomized_model_with_legacy_remove_and_read_only_search() {
    const N: usize = 193;
    for seed in [1, 2, 0x4_7953_02ab, 0x42f0_12ab_ef37] {
        let mut rng = Rng(seed);
        let mut storage = nodes(N);
        let base = storage.as_mut_ptr();
        let mut tree = splay::Tree::<Adapter>::new();
        let mut model = BTreeSet::new();
        for _ in 0..12_000 {
            let index = rng.draw() as usize % N;
            let value = (index * 2) as u64;
            let mut query = Node::new(value, N as u64 + 1);
            let query = ptr::addr_of_mut!(query);
            unsafe {
                match rng.draw() % 7 {
                    0 | 1 => {
                        let existing = !model.insert(value);
                        let result = tree.insert(base.add(index));
                        assert_eq!(
                            result,
                            if existing {
                                base.add(index)
                            } else {
                                ptr::null_mut()
                            }
                        );
                        assert_eq!(tree.root, base.add(index));
                    }
                    2 => {
                        let exists = model.remove(&value);
                        assert_eq!(
                            tree.remove(query),
                            if exists { query } else { ptr::null_mut() }
                        );
                    }
                    3 => {
                        let exists = model.remove(&value);
                        assert_eq!(
                            tree.remove_found(query),
                            if exists {
                                base.add(index)
                            } else {
                                ptr::null_mut()
                            }
                        );
                    }
                    4 => {
                        let result = tree.find(query);
                        assert_eq!(key(result), model.get(&value).copied());
                        if !result.is_null() {
                            assert_eq!(tree.root, result);
                        }
                    }
                    5 => {
                        assert_eq!(key(tree.minimum()), model.first().copied());
                        assert_eq!(key(tree.maximum()), model.last().copied());
                    }
                    _ => {
                        if model.contains(&value) {
                            let result = tree.next(base.add(index));
                            assert_eq!(key(result), model.range((value + 1)..).next().copied());
                            assert_eq!(tree.root, base.add(index));
                        }
                    }
                }
                let root_before = tree.root;
                let before: Vec<_> = (0..N)
                    .map(|i| ((*base.add(i)).sp.left, (*base.add(i)).sp.right))
                    .collect();
                assert_eq!(key(tree.search(query)), model.get(&value).copied());
                assert_eq!(tree.root, root_before);
                for (i, pair) in before.into_iter().enumerate() {
                    assert_eq!(pair, ((*base.add(i)).sp.left, (*base.add(i)).sp.right));
                }
                check_splay(&tree, &model);
            }
            trace();
        }
    }
}

#[test]
fn cursor_allows_remove_and_free_current_in_both_directions() {
    for reverse in [false, true] {
        let mut tree = rb::Tree::<Adapter>::new();
        let mut model = BTreeSet::new();
        let mut pointers: Vec<_> = (0..63)
            .map(|i| Box::into_raw(Box::new(Node::new(i, i))))
            .collect();
        let mut rng = Rng(917);
        for i in (1..pointers.len()).rev() {
            pointers.swap(i, rng.draw() as usize % (i + 1));
        }
        unsafe {
            for &node in &pointers {
                assert!(tree.insert(node).is_null());
                model.insert((*node).key);
            }
            let start = if reverse {
                tree.maximum()
            } else {
                tree.minimum()
            };
            let mut cursor = rb::Cursor::<Adapter>::from(start, reverse);
            let mut expected: Vec<_> = model.iter().copied().collect();
            if reverse {
                expected.reverse();
            }
            for value in expected {
                let node = cursor.advance().unwrap();
                assert_eq!((*node).key, value);
                assert_eq!(tree.remove(node), node);
                drop(Box::from_raw(node));
                model.remove(&value);
                check_rb(&tree, &model);
            }
            assert!(cursor.advance().is_none());
            assert!(tree.is_empty());
        }
        trace();
    }
}

#[test]
fn rb_and_splay_can_share_objects_through_distinct_entries() {
    let mut storage = nodes(129);
    let base = storage.as_mut_ptr();
    let mut rb = rb::Tree::<Adapter>::new();
    let mut sp = splay::Tree::<Adapter>::new();
    let mut rb_model = BTreeSet::new();
    let mut sp_model = BTreeSet::new();
    unsafe {
        for i in 0..129 {
            rb.insert(base.add(i));
            sp.insert(base.add(128 - i));
            rb_model.insert((i * 2) as u64);
            sp_model.insert((i * 2) as u64);
        }
        for i in 0..129 {
            if i % 2 == 0 {
                rb.remove(base.add(i));
                rb_model.remove(&((i * 2) as u64));
            }
            if i % 3 == 0 {
                sp.remove(base.add(i));
                sp_model.remove(&((i * 2) as u64));
            }
            check_rb(&rb, &rb_model);
            check_splay(&sp, &sp_model);
        }
    }
    trace();
}

#[repr(C)]
struct DualNode {
    key: u64,
    first: rb::Entry<DualNode>,
    second: rb::Entry<DualNode>,
}
struct Dual<const SECOND: bool>;
unsafe impl<const SECOND: bool> Compare for Dual<SECOND> {
    type Node = DualNode;
    unsafe fn compare(a: *const DualNode, b: *const DualNode) -> Ordering {
        let result = unsafe { (*a).key.cmp(&(*b).key) };
        if SECOND { result.reverse() } else { result }
    }
}
unsafe impl<const SECOND: bool> rb::Adapter for Dual<SECOND> {
    unsafe fn entry(node: *mut DualNode) -> *mut rb::Entry<DualNode> {
        unsafe {
            if SECOND {
                ptr::addr_of_mut!((*node).second)
            } else {
                ptr::addr_of_mut!((*node).first)
            }
        }
    }
}

#[test]
fn multiple_rb_fields_and_reverse_comparator_are_independent() {
    let mut storage: Box<[_]> = (0..63)
        .map(|key| DualNode {
            key,
            first: rb::Entry::new(),
            second: rb::Entry::new(),
        })
        .collect();
    let base = storage.as_mut_ptr();
    let mut first = rb::Tree::<Dual<false>>::new();
    let mut second = rb::Tree::<Dual<true>>::new();
    unsafe {
        for i in 0..63 {
            first.insert(base.add(i));
            second.insert(base.add(i));
        }
        for i in 0..63 {
            assert_eq!(first.minimum(), base.add(i));
            assert_eq!(second.minimum(), base.add(62 - i));
            first.remove(base.add(i));
            second.remove(base.add(62 - i));
        }
    }
    assert!(first.is_empty());
    assert!(second.is_empty());
}

#[test]
fn explicit_link_and_rebalance_primitives() {
    let mut storage = nodes(3);
    let base = storage.as_mut_ptr();
    let mut tree = rb::Tree::<Adapter>::new();
    let mut model = BTreeSet::new();
    unsafe {
        tree.insert(base);
        rb::Tree::<Adapter>::set(base.add(1), base);
        (*base).rb.right = base.add(1);
        tree.insert_color(base.add(1));
        rb::Tree::<Adapter>::set(base.add(2), base.add(1));
        (*base.add(1)).rb.right = base.add(2);
        tree.insert_color(base.add(2));
        model.extend([0, 2, 4]);
        check_rb(&tree, &model);
        // Reversible rotations without pretending the intermediate colors are balanced.
        let root = tree.root;
        tree.rotate_left(root);
        tree.rotate_right(tree.root);
        assert_eq!(tree.root, root);
        check_rb(&tree, &model);
    }
    trace();
}
