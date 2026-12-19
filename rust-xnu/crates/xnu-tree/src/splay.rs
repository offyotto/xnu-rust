//! Top-down splay trees, including non-mutating search and legacy removal.

use crate::Compare;
use core::{cmp::Ordering, marker::PhantomData, ptr};

/// Exactly the two object pointers stored by `SPLAY_ENTRY(type)`.
#[repr(C)]
#[derive(Debug)]
pub struct Entry<T> {
    pub left: *mut T,
    pub right: *mut T,
}

impl<T> Entry<T> {
    pub const fn new() -> Self {
        Self {
            left: ptr::null_mut(),
            right: ptr::null_mut(),
        }
    }
}

impl<T> Default for Entry<T> {
    fn default() -> Self {
        Self::new()
    }
}

/// Projects an embedded splay entry without creating aliased Rust references.
///
/// # Safety
/// `entry` must always return the same initialized, aligned `Entry` within the
/// given live node. Each node must have distinct entry storage. The projection
/// must not read/write unrelated data, unwind, or call tree operations. The
/// `Compare` ordering and callbacks must satisfy its contract.
pub unsafe trait Adapter: Compare {
    /// # Safety
    /// `node` must be a live aligned node. The returned pointer grants only the
    /// accesses already allowed by the enclosing operation's ownership contract.
    unsafe fn entry(node: *mut Self::Node) -> *mut Entry<Self::Node>;
}

/// `SPLAY_HEAD`: one root pointer; the adapter marker has no storage.
#[repr(C)]
pub struct Tree<A: Adapter> {
    pub root: *mut A::Node,
    adapter: PhantomData<A>,
}

impl<A: Adapter> Default for Tree<A> {
    fn default() -> Self {
        Self::new()
    }
}

impl<A: Adapter> Tree<A> {
    pub const fn new() -> Self {
        Self {
            root: ptr::null_mut(),
            adapter: PhantomData,
        }
    }
    pub fn is_empty(&self) -> bool {
        self.root.is_null()
    }

    /// Forget all links in this head, as `SPLAY_INIT` does. Nodes are not freed.
    pub fn initialize(&mut self) {
        self.root = ptr::null_mut();
    }

    /// Rotate the root left. Exposes the upstream primitive for specialized use.
    ///
    /// # Safety
    /// The complete tree must meet the crate's exclusive intrusive contract;
    /// its root and right child must be non-null live nodes.
    pub unsafe fn rotate_left(&mut self) {
        // SAFETY: the unsafe tree caller guarantees live stationary nodes,
        // exclusive tree mutation and the stated membership/key contract. The
        // unsafe Adapter supplies aligned embedded entries and Compare preserves
        // keys/lifetimes; null branches precede traversal and rotations keep links
        // within the caller-owned tree.
        unsafe {
            let old = self.root;
            let new = (*A::entry(old)).right;
            (*A::entry(old)).right = (*A::entry(new)).left;
            (*A::entry(new)).left = old;
            self.root = new;
        }
    }

    /// Rotate the root right.
    ///
    /// # Safety
    /// As for `rotate_left`, except the left child must be non-null.
    pub unsafe fn rotate_right(&mut self) {
        // SAFETY: the unsafe tree caller guarantees live stationary nodes,
        // exclusive tree mutation and the stated membership/key contract. The
        // unsafe Adapter supplies aligned embedded entries and Compare preserves
        // keys/lifetimes; null branches precede traversal and rotations keep links
        // within the caller-owned tree.
        unsafe {
            let old = self.root;
            let new = (*A::entry(old)).left;
            (*A::entry(old)).left = (*A::entry(new)).right;
            (*A::entry(new)).right = old;
            self.root = new;
        }
    }

    /// All temporary sentinel state is represented as pointer slots, never as an
    /// uninitialized fake `A::Node`. Slots point to local roots or live entries.
    unsafe fn splay_by(&mut self, mut cmp: impl FnMut(*mut A::Node) -> Ordering) {
        if self.is_empty() {
            return;
        }
        // SAFETY: the unsafe tree caller guarantees live stationary nodes,
        // exclusive tree mutation and the stated membership/key contract. The
        // unsafe Adapter supplies aligned embedded entries and Compare preserves
        // keys/lifetimes; null branches precede traversal and rotations keep links
        // within the caller-owned tree.
        unsafe {
            let mut left_root = ptr::null_mut();
            let mut right_root = ptr::null_mut();
            let mut left_tail = ptr::addr_of_mut!(left_root);
            let mut right_tail = ptr::addr_of_mut!(right_root);
            loop {
                match cmp(self.root) {
                    Ordering::Less => {
                        let child = (*A::entry(self.root)).left;
                        if child.is_null() {
                            break;
                        }
                        if cmp(child) == Ordering::Less {
                            self.rotate_right();
                            if (*A::entry(self.root)).left.is_null() {
                                break;
                            }
                        }
                        *right_tail = self.root;
                        right_tail = ptr::addr_of_mut!((*A::entry(self.root)).left);
                        self.root = *right_tail;
                    }
                    Ordering::Greater => {
                        let child = (*A::entry(self.root)).right;
                        if child.is_null() {
                            break;
                        }
                        if cmp(child) == Ordering::Greater {
                            self.rotate_left();
                            if (*A::entry(self.root)).right.is_null() {
                                break;
                            }
                        }
                        *left_tail = self.root;
                        left_tail = ptr::addr_of_mut!((*A::entry(self.root)).right);
                        self.root = *left_tail;
                    }
                    Ordering::Equal => break,
                }
            }
            *left_tail = (*A::entry(self.root)).left;
            *right_tail = (*A::entry(self.root)).right;
            (*A::entry(self.root)).left = left_root;
            (*A::entry(self.root)).right = right_root;
        }
    }

    /// Move the matching/nearest encountered node to the root. Empty is a no-op.
    ///
    /// # Safety
    /// The tree meets the exclusive intrusive contract and `key` is a live node
    /// whose key is readable. It need not itself be linked into the tree.
    pub unsafe fn splay(&mut self, key: *const A::Node) {
        // SAFETY: the unsafe tree caller guarantees live stationary nodes,
        // exclusive tree mutation and the stated membership/key contract. The
        // unsafe Adapter supplies aligned embedded entries and Compare preserves
        // keys/lifetimes; null branches precede traversal and rotations keep links
        // within the caller-owned tree.
        unsafe {
            self.splay_by(|node| A::compare(key, node));
        }
    }

    /// Splay the minimum (`maximum == false`) or maximum to the root.
    ///
    /// # Safety
    /// The tree meets the exclusive intrusive contract.
    pub unsafe fn minmax(&mut self, maximum: bool) -> *mut A::Node {
        // SAFETY: the unsafe tree caller guarantees live stationary nodes,
        // exclusive tree mutation and the stated membership/key contract. The
        // unsafe Adapter supplies aligned embedded entries and Compare preserves
        // keys/lifetimes; null branches precede traversal and rotations keep links
        // within the caller-owned tree.
        unsafe {
            self.splay_by(|_| {
                if maximum {
                    Ordering::Greater
                } else {
                    Ordering::Less
                }
            });
        }
        self.root
    }

    /// Return the least node and splay it to root, or null when empty.
    ///
    /// # Safety
    /// The tree meets the exclusive intrusive contract.
    pub unsafe fn minimum(&mut self) -> *mut A::Node {
        // SAFETY: the unsafe tree caller guarantees live stationary nodes,
        // exclusive tree mutation and the stated membership/key contract. The
        // unsafe Adapter supplies aligned embedded entries and Compare preserves
        // keys/lifetimes; null branches precede traversal and rotations keep links
        // within the caller-owned tree.
        unsafe { self.minmax(false) }
    }

    /// Return the greatest node and splay it to root, or null when empty.
    ///
    /// # Safety
    /// The tree meets the exclusive intrusive contract.
    pub unsafe fn maximum(&mut self) -> *mut A::Node {
        // SAFETY: the unsafe tree caller guarantees live stationary nodes,
        // exclusive tree mutation and the stated membership/key contract. The
        // unsafe Adapter supplies aligned embedded entries and Compare preserves
        // keys/lifetimes; null branches precede traversal and rotations keep links
        // within the caller-owned tree.
        unsafe { self.minmax(true) }
    }

    /// Insert a detached entry; null means success. An existing equal-key node
    /// is returned instead, leaving the rejected entry unchanged. Even a
    /// duplicate insertion splays the existing tree, as in the upstream macro.
    ///
    /// # Safety
    /// Exclusive intrusive contract; `node` is live, writable and its entry is
    /// detached from all trees. It may also be the existing matching tree node.
    pub unsafe fn insert(&mut self, node: *mut A::Node) -> *mut A::Node {
        // SAFETY: the unsafe tree caller guarantees live stationary nodes,
        // exclusive tree mutation and the stated membership/key contract. The
        // unsafe Adapter supplies aligned embedded entries and Compare preserves
        // keys/lifetimes; null branches precede traversal and rotations keep links
        // within the caller-owned tree.
        unsafe {
            if self.is_empty() {
                (*A::entry(node)).left = ptr::null_mut();
                (*A::entry(node)).right = ptr::null_mut();
            } else {
                self.splay(node);
                match A::compare(node, self.root) {
                    Ordering::Less => {
                        (*A::entry(node)).left = (*A::entry(self.root)).left;
                        (*A::entry(node)).right = self.root;
                        (*A::entry(self.root)).left = ptr::null_mut();
                    }
                    Ordering::Greater => {
                        (*A::entry(node)).right = (*A::entry(self.root)).right;
                        (*A::entry(node)).left = self.root;
                        (*A::entry(self.root)).right = ptr::null_mut();
                    }
                    Ordering::Equal => return self.root,
                }
            }
            self.root = node;
            ptr::null_mut()
        }
    }

    /// Remove a matching key, returning the actual detached node (or null).
    /// Removed entry fields remain unchanged, matching upstream storage behavior.
    ///
    /// # Safety
    /// Exclusive intrusive contract; `key` points to a live readable key object,
    /// which can be a linked node or a separate query object.
    pub unsafe fn remove_found(&mut self, key: *const A::Node) -> *mut A::Node {
        if self.is_empty() {
            return ptr::null_mut();
        }
        // SAFETY: the unsafe tree caller guarantees live stationary nodes,
        // exclusive tree mutation and the stated membership/key contract. The
        // unsafe Adapter supplies aligned embedded entries and Compare preserves
        // keys/lifetimes; null branches precede traversal and rotations keep links
        // within the caller-owned tree.
        unsafe {
            self.splay(key);
            if A::compare(key, self.root) != Ordering::Equal {
                return ptr::null_mut();
            }
            let found = self.root;
            if (*A::entry(self.root)).left.is_null() {
                self.root = (*A::entry(self.root)).right;
            } else {
                let right = (*A::entry(self.root)).right;
                self.root = (*A::entry(self.root)).left;
                self.splay(key);
                (*A::entry(self.root)).right = right;
            }
            found
        }
    }

    /// Exact legacy `SPLAY_REMOVE` contract: on a match, returns **the input
    /// pointer**, even if that is a separate query object rather than the removed
    /// node. Use `remove_found` when the detached node's identity is needed.
    ///
    /// # Safety
    /// Same as `remove_found`. The return pointer does not prove the input was
    /// linked, and the removed entry remains stale, not zeroed.
    pub unsafe fn remove(&mut self, key: *mut A::Node) -> *mut A::Node {
        // SAFETY: the unsafe tree caller guarantees live stationary nodes,
        // exclusive tree mutation and the stated membership/key contract. The
        // unsafe Adapter supplies aligned embedded entries and Compare preserves
        // keys/lifetimes; null branches precede traversal and rotations keep links
        // within the caller-owned tree.
        if unsafe { self.remove_found(key) }.is_null() {
            ptr::null_mut()
        } else {
            key
        }
    }

    /// Search and splay even on a miss.
    ///
    /// # Safety
    /// Exclusive intrusive contract; `key` is a live readable key object.
    pub unsafe fn find(&mut self, key: *const A::Node) -> *mut A::Node {
        if self.is_empty() {
            return ptr::null_mut();
        }
        // SAFETY: the unsafe tree caller guarantees live stationary nodes,
        // exclusive tree mutation and the stated membership/key contract. The
        // unsafe Adapter supplies aligned embedded entries and Compare preserves
        // keys/lifetimes; null branches precede traversal and rotations keep links
        // within the caller-owned tree.
        unsafe {
            self.splay(key);
            if A::compare(key, self.root) == Ordering::Equal {
                self.root
            } else {
                ptr::null_mut()
            }
        }
    }

    /// Search without changing any tree links or root.
    ///
    /// # Safety
    /// The live ordered tree and key are readable without concurrent mutation.
    pub unsafe fn search(&self, key: *const A::Node) -> *mut A::Node {
        let mut node = self.root;
        // SAFETY: the unsafe tree caller guarantees live stationary nodes,
        // exclusive tree mutation and the stated membership/key contract. The
        // unsafe Adapter supplies aligned embedded entries and Compare preserves
        // keys/lifetimes; null branches precede traversal and rotations keep links
        // within the caller-owned tree.
        unsafe {
            while !node.is_null() {
                match A::compare(key, node) {
                    Ordering::Less => node = (*A::entry(node)).left,
                    Ordering::Greater => node = (*A::entry(node)).right,
                    Ordering::Equal => break,
                }
            }
        }
        node
    }

    /// Splay a current member and return its successor, or null at the end.
    /// This is the `SPLAY_FOREACH` stepping operation.
    ///
    /// # Safety
    /// Exclusive intrusive contract; `node` must be the actual live current
    /// member, not a query object or previously removed/freed node.
    pub unsafe fn next(&mut self, node: *mut A::Node) -> *mut A::Node {
        // SAFETY: the unsafe tree caller guarantees live stationary nodes,
        // exclusive tree mutation and the stated membership/key contract. The
        // unsafe Adapter supplies aligned embedded entries and Compare preserves
        // keys/lifetimes; null branches precede traversal and rotations keep links
        // within the caller-owned tree.
        unsafe {
            self.splay(node);
            let mut next = (*A::entry(node)).right;
            if !next.is_null() {
                while !(*A::entry(next)).left.is_null() {
                    next = (*A::entry(next)).left;
                }
            }
            next
        }
    }
}
