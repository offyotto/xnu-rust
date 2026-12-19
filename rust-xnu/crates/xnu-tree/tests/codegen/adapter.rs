//! Cross-codegeneration fixture, not a kernel ABI or a production caller.
//! Compiles concrete instantiations so checks exercise machine code, not only
//! generic rmeta. None of these raw functions is executed by this fixture.
#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]

use core::{cmp::Ordering, mem::size_of, ptr};
use xnu_tree::{Compare, rb, splay};

#[repr(C)]
pub struct Node {
    key: u64,
    rb: rb::Entry<Node>,
    sp: splay::Entry<Node>,
    augmented: u64,
}
pub struct Key;
unsafe impl Compare for Key {
    type Node = Node;
    unsafe fn compare(a: *const Node, b: *const Node) -> Ordering {
        unsafe { (*a).key.cmp(&(*b).key) }
    }
}
unsafe impl rb::Adapter for Key {
    unsafe fn entry(node: *mut Node) -> *mut rb::Entry<Node> {
        unsafe { ptr::addr_of_mut!((*node).rb) }
    }
    unsafe fn augment(node: *mut Node) {
        unsafe {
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
unsafe impl splay::Adapter for Key {
    unsafe fn entry(node: *mut Node) -> *mut splay::Entry<Node> {
        unsafe { ptr::addr_of_mut!((*node).sp) }
    }
}
const _: () = {
    assert!(size_of::<rb::Tree<Key>>() == size_of::<*mut Node>());
    assert!(size_of::<splay::Tree<Key>>() == size_of::<*mut Node>());
    assert!(size_of::<rb::Entry<Node>>() == 3 * size_of::<*mut Node>());
    assert!(size_of::<splay::Entry<Node>>() == 2 * size_of::<*mut Node>());
};

#[unsafe(no_mangle)]
pub unsafe extern "C" fn xnu_tree_codegen_rb(
    tree: *mut rb::Tree<Key>,
    node: *mut Node,
    parent: *mut Node,
    operation: u32,
) -> *mut Node {
    unsafe {
        match operation {
            0 => (*tree).insert(node),
            1 => (*tree).remove(node),
            2 => (*tree).find(node),
            3 => (*tree).nfind(node),
            4 => (*tree).minimum(),
            5 => (*tree).maximum(),
            6 => rb::Tree::<Key>::next(node),
            7 => rb::Tree::<Key>::prev(node),
            8 => {
                (*tree).rotate_left(node);
                (*tree).root
            }
            9 => {
                (*tree).rotate_right(node);
                (*tree).root
            }
            10 => {
                (*tree).insert_color(node);
                (*tree).root
            }
            11 => {
                (*tree).remove_color(parent, node);
                (*tree).root
            }
            12 => {
                rb::Tree::<Key>::set(node, parent);
                node
            }
            13 => rb::parent::<Key>(node),
            14 => rb::set_parent::<Key>(node, parent),
            15 => {
                rb::set_color::<Key>(node, rb::Color::Red);
                node
            }
            16 => {
                let mut cursor = rb::Cursor::<Key>::from(node, false);
                cursor.advance();
                cursor.advance().unwrap_or(ptr::null_mut())
            }
            17 => {
                let mut cursor = rb::Cursor::<Key>::from(node, true);
                cursor.advance();
                cursor.advance().unwrap_or(ptr::null_mut())
            }
            _ => ptr::null_mut(),
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn xnu_tree_codegen_splay(
    tree: *mut splay::Tree<Key>,
    node: *mut Node,
    operation: u32,
) -> *mut Node {
    unsafe {
        match operation {
            0 => (*tree).insert(node),
            1 => (*tree).remove(node),
            2 => (*tree).find(node),
            3 => (*tree).search(node),
            4 => (*tree).minimum(),
            5 => (*tree).maximum(),
            6 => (*tree).next(node),
            7 => (*tree).remove_found(node),
            8 => {
                (*tree).rotate_left();
                (*tree).root
            }
            9 => {
                (*tree).rotate_right();
                (*tree).root
            }
            _ => {
                (*tree).splay(node);
                (*tree).root
            }
        }
    }
}
