//! Allocation-free intrusive trees derived from XNU `libkern/libkern/tree.h`.
//!
//! Both trees retain the upstream shape, duplicate and removal behavior. Nodes
//! belong to their caller, not to the tree; no allocation or locking is hidden
//! here. Entry/head representations match the corresponding upstream macros.
//! See `NOTICE.md` for the original APSL and BSD notices.
//!
//! # Intrusive ownership
//!
//! Every traversing or mutating operation is unsafe. Reachable nodes must remain
//! live, initialized, address-stable and exclusively accessible for mutation;
//! there must be no conflicting references or C aliases. Read-only operations
//! prohibit concurrent writes. A node can use several distinct entry fields in
//! independent trees, but an entry may belong to only one tree. Keys must not
//! change while linked. Callers provide synchronization, allocation and lifetime
//! management, and must not unwind or reenter a tree from adapter callbacks.
//!
//! A returned raw pointer carries no ownership or lifetime guarantee. An empty
//! head may be moved; a nonempty head may also be moved because no node points
//! to it, provided nothing else holds an alias to that head.

//! A minimal example of adapting caller-owned, address-stable storage.
//!
//! ```
//! use core::{cmp::Ordering, ptr};
//! use xnu_tree::{Compare, rb};
//!
//! #[repr(C)]
//! struct Node { key: u64, links: rb::Entry<Node> }
//! struct ByKey;
//! unsafe impl Compare for ByKey {
//!     type Node = Node;
//!     unsafe fn compare(a: *const Node, b: *const Node) -> Ordering {
//!         unsafe { (*a).key.cmp(&(*b).key) }
//!     }
//! }
//! unsafe impl rb::Adapter for ByKey {
//!     unsafe fn entry(node: *mut Node) -> *mut rb::Entry<Node> {
//!         unsafe { ptr::addr_of_mut!((*node).links) }
//!     }
//! }
//! let mut node = Node { key: 17, links: rb::Entry::new() };
//! let node_ptr = ptr::addr_of_mut!(node);
//! let mut tree = rb::Tree::<ByKey>::new();
//! // The node stays in this stack slot and has no conflicting references or
//! // concurrent users until it is removed. A kernel owns storage separately.
//! unsafe {
//!     assert!(tree.insert(node_ptr).is_null());
//!     assert_eq!(tree.find(node_ptr), node_ptr);
//!     assert_eq!(tree.remove(node_ptr), node_ptr);
//! }
//! assert!(tree.is_empty());
//! ```

#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]

use core::cmp::Ordering;

pub mod rb;
pub mod splay;

/// Supplies the total ordering for one node type and one tree instantiation.
///
/// # Safety
/// `compare` must be a deterministic total ordering on the keys, including query
/// nodes not in the tree. It may read live node data, but must not mutate tree
/// links or keys, panic/unwind, free nodes or reenter a tree operation. Every
/// implementation must also obey the safety requirements of its entry adapter.
pub unsafe trait Compare {
    type Node;

    /// Compare a live query/node's key to a live tree node's key.
    ///
    /// # Safety
    /// Both pointers must refer to initialized, aligned `Node` objects whose
    /// key data can be read for this call without conflicting mutation.
    unsafe fn compare(key: *const Self::Node, node: *const Self::Node) -> Ordering;
}
