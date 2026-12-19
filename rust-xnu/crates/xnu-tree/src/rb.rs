//! Red-black trees retaining XNU's low-bit tagged parent representation.
//!
//! `augment` is invoked at precisely the upstream structural update points.
//! Those hooks do not inherently recompute every ancestor. An adapter that
//! needs transitive metadata maintenance must implement it, just as an upstream
//! `RB_AUGMENT` definition must; this module does not promise stronger behavior.

use crate::Compare;
use core::{cmp::Ordering, marker::PhantomData, ptr};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Color {
    Black,
    Red,
}

/// Exactly `RB_ENTRY(type)`: color is bit zero of the third pointer, not an
/// additional field. Tagged pointers are never dereferenced without masking.
#[repr(C)]
#[derive(Debug)]
pub struct Entry<T> {
    pub left: *mut T,
    pub right: *mut T,
    pub parent_color: *mut T,
}

impl<T> Entry<T> {
    pub const fn new() -> Self {
        Self {
            left: ptr::null_mut(),
            right: ptr::null_mut(),
            parent_color: ptr::null_mut(),
        }
    }
    pub fn parent(&self) -> *mut T {
        self.parent_color.map_addr(|address| address & !1)
    }
    pub fn color(&self) -> Color {
        if self.parent_color.addr() & 1 == 0 {
            Color::Black
        } else {
            Color::Red
        }
    }
    /// Preserve color while changing the parent, as `RB_SETPARENT` does.
    /// `parent` must be null or aligned to at least two bytes before tree use.
    pub fn set_parent(&mut self, parent: *mut T) -> *mut T {
        self.parent_color = parent.map_addr(|address| address | (self.parent_color.addr() & 1));
        self.parent()
    }
    /// Preserve the parent pointer's provenance, including the red null-root
    /// representation (address 1), without integer-to-pointer reconstruction.
    pub fn set_color(&mut self, color: Color) {
        self.parent_color = self
            .parent_color
            .map_addr(|address| (address & !1) | usize::from(color == Color::Red));
    }
}

impl<T> Default for Entry<T> {
    fn default() -> Self {
        Self::new()
    }
}

/// Projects an embedded red-black entry and supplies optional augmentation.
///
/// # Safety
/// Each live node must be aligned to at least two bytes, and `entry` must return
/// a unique initialized aligned `Entry` within it without making references to
/// unrelated fields. Keys and projection must stay fixed while linked.
/// `augment` may update auxiliary metadata, not links/keys. Both callbacks must
/// not unwind, free nodes, reenter tree operations, or violate the caller's
/// ownership. `Compare` must obey its total-order contract.
pub unsafe trait Adapter: Compare {
    /// # Safety
    /// `node` is live and aligned. The returned pointer grants only accesses
    /// allowed by the enclosing tree operation's ownership contract.
    unsafe fn entry(node: *mut Self::Node) -> *mut Entry<Self::Node>;

    /// Recompute auxiliary data at an upstream `RB_AUGMENT` update point.
    ///
    /// # Safety
    /// `node` is live and exclusively writable, and all child pointers at this
    /// update point are live or null. Intermediate structures need not yet be a
    /// fully balanced tree. The callback must not assume root/parent symmetry
    /// during a rotation, or change links, keys, lifetimes, or synchronization.
    unsafe fn augment(_node: *mut Self::Node) {}
}

/// Read the untagged parent of a live node.
///
/// # Safety
/// The node's initialized entry is readable with no concurrent mutation.
pub unsafe fn parent<A: Adapter>(node: *mut A::Node) -> *mut A::Node {
    // SAFETY: the caller supplies a live aligned initialized node with
    // read/exclusive-write access as appropriate; the unsafe Adapter returns
    // its actual entry. Parent pointers preserve provenance and are untagged
    // before dereference; black short-circuits for a null node.
    unsafe {
        (*A::entry(node))
            .parent_color
            .map_addr(|address| address & !1)
    }
}

/// Read a live node's color; a null node is not accepted here.
///
/// # Safety
/// The non-null node's initialized entry is readable without concurrent writes.
pub unsafe fn color<A: Adapter>(node: *mut A::Node) -> Color {
    // SAFETY: the caller supplies a live aligned initialized node with
    // read/exclusive-write access as appropriate; the unsafe Adapter returns
    // its actual entry. Parent pointers preserve provenance and are untagged
    // before dereference; black short-circuits for a null node.
    if unsafe { (*A::entry(node)).parent_color.addr() } & 1 == 0 {
        Color::Black
    } else {
        Color::Red
    }
}

/// Set parent preserving the color bit and pointer provenance; return new parent.
///
/// # Safety
/// `node`'s entry is live and exclusively writable; `new_parent` is null or an
/// aligned live node. Caller restores/maintains all tree invariants afterward.
pub unsafe fn set_parent<A: Adapter>(node: *mut A::Node, new_parent: *mut A::Node) -> *mut A::Node {
    // SAFETY: the caller supplies a live aligned initialized node with
    // read/exclusive-write access as appropriate; the unsafe Adapter returns
    // its actual entry. Parent pointers preserve provenance and are untagged
    // before dereference; black short-circuits for a null node.
    unsafe {
        let entry = A::entry(node);
        let bit = (*entry).parent_color.addr() & 1;
        (*entry).parent_color = new_parent.map_addr(|address| address | bit);
    }
    new_parent
}

/// Set color while preserving the parent pointer and its provenance.
///
/// # Safety
/// The node entry is live and exclusively writable. Caller maintains/restores
/// tree coloring invariants afterward.
pub unsafe fn set_color<A: Adapter>(node: *mut A::Node, value: Color) {
    // SAFETY: the caller supplies a live aligned initialized node with
    // read/exclusive-write access as appropriate; the unsafe Adapter returns
    // its actual entry. Parent pointers preserve provenance and are untagged
    // before dereference; black short-circuits for a null node.
    unsafe {
        let entry = A::entry(node);
        (*entry).parent_color = (*entry)
            .parent_color
            .map_addr(|address| (address & !1) | usize::from(value == Color::Red));
    }
}

unsafe fn left<A: Adapter>(node: *mut A::Node) -> *mut A::Node {
    // SAFETY: the caller supplies a live aligned initialized node with
    // read/exclusive-write access as appropriate; the unsafe Adapter returns
    // its actual entry. Parent pointers preserve provenance and are untagged
    // before dereference; black short-circuits for a null node.
    unsafe { (*A::entry(node)).left }
}
unsafe fn right<A: Adapter>(node: *mut A::Node) -> *mut A::Node {
    // SAFETY: the caller supplies a live aligned initialized node with
    // read/exclusive-write access as appropriate; the unsafe Adapter returns
    // its actual entry. Parent pointers preserve provenance and are untagged
    // before dereference; black short-circuits for a null node.
    unsafe { (*A::entry(node)).right }
}
unsafe fn put_left<A: Adapter>(node: *mut A::Node, child: *mut A::Node) {
    // SAFETY: the caller supplies a live aligned initialized node with
    // read/exclusive-write access as appropriate; the unsafe Adapter returns
    // its actual entry. Parent pointers preserve provenance and are untagged
    // before dereference; black short-circuits for a null node.
    unsafe {
        (*A::entry(node)).left = child;
    }
}
unsafe fn put_right<A: Adapter>(node: *mut A::Node, child: *mut A::Node) {
    // SAFETY: the caller supplies a live aligned initialized node with
    // read/exclusive-write access as appropriate; the unsafe Adapter returns
    // its actual entry. Parent pointers preserve provenance and are untagged
    // before dereference; black short-circuits for a null node.
    unsafe {
        (*A::entry(node)).right = child;
    }
}
unsafe fn black<A: Adapter>(node: *mut A::Node) -> bool {
    // SAFETY: the caller supplies a live aligned initialized node with
    // read/exclusive-write access as appropriate; the unsafe Adapter returns
    // its actual entry. Parent pointers preserve provenance and are untagged
    // before dereference; black short-circuits for a null node.
    node.is_null() || unsafe { color::<A>(node) } == Color::Black
}

/// `RB_HEAD`: exactly one root pointer plus a zero-sized adapter marker.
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
    /// Forget this head's links, as `RB_INIT` does. Does not free or clear nodes.
    pub fn initialize(&mut self) {
        self.root = ptr::null_mut();
    }

    /// Initialize the entry as a red leaf with the specified parent (`RB_SET`).
    ///
    /// # Safety
    /// Node entry is detached, live and exclusively writable. Parent is null or
    /// a live aligned node. Caller links it and restores balancing afterward.
    pub unsafe fn set(node: *mut A::Node, new_parent: *mut A::Node) {
        // SAFETY: the unsafe tree caller guarantees a live serialized tree,
        // stationary aligned nodes and the operation's membership/key contract;
        // Adapter/Compare guarantee real entry projections, stable total ordering
        // and non-reentrant non-freeing augmentation. Rotations preserve links,
        // and tagged parents are masked before traversal.
        unsafe {
            set_parent::<A>(node, new_parent);
            put_left::<A>(node, ptr::null_mut());
            put_right::<A>(node, ptr::null_mut());
            set_color::<A>(node, Color::Red);
        }
    }

    /// Rotate left, including the exact upstream augmentation calls.
    ///
    /// # Safety
    /// Exclusive intrusive ownership of the complete tree; `node` is a member
    /// with a non-null right child. Caller is responsible for coloring.
    pub unsafe fn rotate_left(&mut self, node: *mut A::Node) {
        // SAFETY: the unsafe tree caller guarantees a live serialized tree,
        // stationary aligned nodes and the operation's membership/key contract;
        // Adapter/Compare guarantee real entry projections, stable total ordering
        // and non-reentrant non-freeing augmentation. Rotations preserve links,
        // and tagged parents are masked before traversal.
        unsafe {
            let new = right::<A>(node);
            put_right::<A>(node, left::<A>(new));
            if !left::<A>(new).is_null() {
                set_parent::<A>(left::<A>(new), node);
            }
            A::augment(node);
            let old_parent = parent::<A>(node);
            set_parent::<A>(new, old_parent);
            if !old_parent.is_null() {
                if node == left::<A>(old_parent) {
                    put_left::<A>(old_parent, new);
                } else {
                    put_right::<A>(old_parent, new);
                }
            } else {
                self.root = new;
            }
            put_left::<A>(new, node);
            set_parent::<A>(node, new);
            A::augment(new);
            if !parent::<A>(new).is_null() {
                A::augment(parent::<A>(new));
            }
        }
    }

    /// Rotate right, including the exact upstream augmentation calls.
    ///
    /// # Safety
    /// As for `rotate_left`, with a non-null left child instead.
    pub unsafe fn rotate_right(&mut self, node: *mut A::Node) {
        // SAFETY: the unsafe tree caller guarantees a live serialized tree,
        // stationary aligned nodes and the operation's membership/key contract;
        // Adapter/Compare guarantee real entry projections, stable total ordering
        // and non-reentrant non-freeing augmentation. Rotations preserve links,
        // and tagged parents are masked before traversal.
        unsafe {
            let new = left::<A>(node);
            put_left::<A>(node, right::<A>(new));
            if !right::<A>(new).is_null() {
                set_parent::<A>(right::<A>(new), node);
            }
            A::augment(node);
            let old_parent = parent::<A>(node);
            set_parent::<A>(new, old_parent);
            if !old_parent.is_null() {
                if node == left::<A>(old_parent) {
                    put_left::<A>(old_parent, new);
                } else {
                    put_right::<A>(old_parent, new);
                }
            } else {
                self.root = new;
            }
            put_right::<A>(new, node);
            set_parent::<A>(node, new);
            A::augment(new);
            if !parent::<A>(new).is_null() {
                A::augment(parent::<A>(new));
            }
        }
    }

    /// Repair red-red violations after attaching a red leaf (`RB_INSERT_COLOR`).
    ///
    /// # Safety
    /// Exclusive intrusive ownership. Tree satisfied RB invariants before this
    /// live red leaf was inserted; all parent/child links are consistent.
    pub unsafe fn insert_color(&mut self, mut node: *mut A::Node) {
        // SAFETY: the unsafe tree caller guarantees a live serialized tree,
        // stationary aligned nodes and the operation's membership/key contract;
        // Adapter/Compare guarantee real entry projections, stable total ordering
        // and non-reentrant non-freeing augmentation. Rotations preserve links,
        // and tagged parents are masked before traversal.
        unsafe {
            loop {
                let mut par = parent::<A>(node);
                if par.is_null() || color::<A>(par) != Color::Red {
                    break;
                }
                let grand = parent::<A>(par);
                if par == left::<A>(grand) {
                    let uncle = right::<A>(grand);
                    if !uncle.is_null() && color::<A>(uncle) == Color::Red {
                        set_color::<A>(uncle, Color::Black);
                        set_color::<A>(par, Color::Black);
                        set_color::<A>(grand, Color::Red);
                        node = grand;
                        continue;
                    }
                    if right::<A>(par) == node {
                        self.rotate_left(par);
                        core::mem::swap(&mut par, &mut node);
                    }
                    set_color::<A>(par, Color::Black);
                    set_color::<A>(grand, Color::Red);
                    self.rotate_right(grand);
                } else {
                    let uncle = left::<A>(grand);
                    if !uncle.is_null() && color::<A>(uncle) == Color::Red {
                        set_color::<A>(uncle, Color::Black);
                        set_color::<A>(par, Color::Black);
                        set_color::<A>(grand, Color::Red);
                        node = grand;
                        continue;
                    }
                    if left::<A>(par) == node {
                        self.rotate_right(par);
                        core::mem::swap(&mut par, &mut node);
                    }
                    set_color::<A>(par, Color::Black);
                    set_color::<A>(grand, Color::Red);
                    self.rotate_left(grand);
                }
            }
            set_color::<A>(self.root, Color::Black);
        }
    }

    /// Repair the black-height deficit left by removing a black node.
    ///
    /// # Safety
    /// Exclusive intrusive ownership; tree was valid before removal. `node` is
    /// the replacement child (possibly null), `par` its parent (possibly null
    /// only at root); structural parent/child links have already been repaired.
    pub unsafe fn remove_color(&mut self, mut par: *mut A::Node, mut node: *mut A::Node) {
        // SAFETY: the unsafe tree caller guarantees a live serialized tree,
        // stationary aligned nodes and the operation's membership/key contract;
        // Adapter/Compare guarantee real entry projections, stable total ordering
        // and non-reentrant non-freeing augmentation. Rotations preserve links,
        // and tagged parents are masked before traversal.
        unsafe {
            while black::<A>(node) && node != self.root {
                if left::<A>(par) == node {
                    let mut sibling = right::<A>(par);
                    if color::<A>(sibling) == Color::Red {
                        set_color::<A>(sibling, Color::Black);
                        set_color::<A>(par, Color::Red);
                        self.rotate_left(par);
                        sibling = right::<A>(par);
                    }
                    if black::<A>(left::<A>(sibling)) && black::<A>(right::<A>(sibling)) {
                        set_color::<A>(sibling, Color::Red);
                        node = par;
                        par = parent::<A>(node);
                    } else {
                        if black::<A>(right::<A>(sibling)) {
                            let near = left::<A>(sibling);
                            if !near.is_null() {
                                set_color::<A>(near, Color::Black);
                            }
                            set_color::<A>(sibling, Color::Red);
                            self.rotate_right(sibling);
                            sibling = right::<A>(par);
                        }
                        set_color::<A>(sibling, color::<A>(par));
                        set_color::<A>(par, Color::Black);
                        if !right::<A>(sibling).is_null() {
                            set_color::<A>(right::<A>(sibling), Color::Black);
                        }
                        self.rotate_left(par);
                        node = self.root;
                        break;
                    }
                } else {
                    let mut sibling = left::<A>(par);
                    if color::<A>(sibling) == Color::Red {
                        set_color::<A>(sibling, Color::Black);
                        set_color::<A>(par, Color::Red);
                        self.rotate_right(par);
                        sibling = left::<A>(par);
                    }
                    if black::<A>(left::<A>(sibling)) && black::<A>(right::<A>(sibling)) {
                        set_color::<A>(sibling, Color::Red);
                        node = par;
                        par = parent::<A>(node);
                    } else {
                        if black::<A>(left::<A>(sibling)) {
                            let near = right::<A>(sibling);
                            if !near.is_null() {
                                set_color::<A>(near, Color::Black);
                            }
                            set_color::<A>(sibling, Color::Red);
                            self.rotate_left(sibling);
                            sibling = left::<A>(par);
                        }
                        set_color::<A>(sibling, color::<A>(par));
                        set_color::<A>(par, Color::Black);
                        if !left::<A>(sibling).is_null() {
                            set_color::<A>(left::<A>(sibling), Color::Black);
                        }
                        self.rotate_right(par);
                        node = self.root;
                        break;
                    }
                }
            }
            if !node.is_null() {
                set_color::<A>(node, Color::Black);
            }
        }
    }

    /// Insert a node; return null on success or the existing equal-key member.
    /// A rejected entry and all tree links remain unchanged.
    ///
    /// # Safety
    /// The tree meets the exclusive intrusive contract and RB invariants.
    /// `node` is live and writable; its entry is detached, or it is the actual
    /// already-linked matching node. Initialized entry storage is required.
    pub unsafe fn insert(&mut self, node: *mut A::Node) -> *mut A::Node {
        // SAFETY: the unsafe tree caller guarantees a live serialized tree,
        // stationary aligned nodes and the operation's membership/key contract;
        // Adapter/Compare guarantee real entry projections, stable total ordering
        // and non-reentrant non-freeing augmentation. Rotations preserve links,
        // and tagged parents are masked before traversal.
        unsafe {
            let mut current = self.root;
            let mut par = ptr::null_mut();
            let mut comparison = Ordering::Equal;
            while !current.is_null() {
                par = current;
                comparison = A::compare(node, par);
                current = match comparison {
                    Ordering::Less => left::<A>(par),
                    Ordering::Greater => right::<A>(par),
                    Ordering::Equal => return par,
                };
            }
            Self::set(node, par);
            if !par.is_null() {
                if comparison == Ordering::Less {
                    put_left::<A>(par, node);
                } else {
                    put_right::<A>(par, node);
                }
                A::augment(par);
            } else {
                self.root = node;
            }
            self.insert_color(node);
            ptr::null_mut()
        }
    }

    /// Remove this exact member without key search; return the input pointer.
    /// Remaining tree shape and removed entry's stale fields match upstream.
    ///
    /// # Safety
    /// The tree meets the exclusive intrusive contract and RB invariants.
    /// `node` is the actual currently linked member, never an equal-key query or
    /// a detached node. Caller retains responsibility for freeing detached data.
    pub unsafe fn remove(&mut self, mut node: *mut A::Node) -> *mut A::Node {
        // SAFETY: the unsafe tree caller guarantees a live serialized tree,
        // stationary aligned nodes and the operation's membership/key contract;
        // Adapter/Compare guarantee real entry projections, stable total ordering
        // and non-reentrant non-freeing augmentation. Rotations preserve links,
        // and tagged parents are masked before traversal.
        unsafe {
            let old = node;
            let child;
            let mut par;
            let removed_color;
            if !left::<A>(node).is_null() && !right::<A>(node).is_null() {
                node = right::<A>(node);
                while !left::<A>(node).is_null() {
                    node = left::<A>(node);
                }
                child = right::<A>(node);
                par = parent::<A>(node);
                removed_color = color::<A>(node);
                if !child.is_null() {
                    set_parent::<A>(child, par);
                }
                if !par.is_null() {
                    if left::<A>(par) == node {
                        put_left::<A>(par, child);
                    } else {
                        put_right::<A>(par, child);
                    }
                    A::augment(par);
                } else {
                    self.root = child;
                }
                if parent::<A>(node) == old {
                    par = node;
                }
                // Copy only the linkage field; neither data/key nor ownership
                // moves. Distinct live entries are guaranteed by the adapter.
                ptr::copy_nonoverlapping(A::entry(old), A::entry(node), 1);
                let old_parent = parent::<A>(old);
                if !old_parent.is_null() {
                    if left::<A>(old_parent) == old {
                        put_left::<A>(old_parent, node);
                    } else {
                        put_right::<A>(old_parent, node);
                    }
                    A::augment(old_parent);
                } else {
                    self.root = node;
                }
                set_parent::<A>(left::<A>(old), node);
                if !right::<A>(old).is_null() {
                    set_parent::<A>(right::<A>(old), node);
                }
                let mut ancestor = par;
                while !ancestor.is_null() {
                    A::augment(ancestor);
                    ancestor = parent::<A>(ancestor);
                }
            } else {
                child = if left::<A>(node).is_null() {
                    right::<A>(node)
                } else {
                    left::<A>(node)
                };
                par = parent::<A>(node);
                removed_color = color::<A>(node);
                if !child.is_null() {
                    set_parent::<A>(child, par);
                }
                if !par.is_null() {
                    if left::<A>(par) == node {
                        put_left::<A>(par, child);
                    } else {
                        put_right::<A>(par, child);
                    }
                    A::augment(par);
                } else {
                    self.root = child;
                }
            }
            if removed_color == Color::Black {
                self.remove_color(par, child);
            }
            old
        }
    }

    /// Exact-match read-only lookup. Query need not be a member.
    ///
    /// # Safety
    /// The ordered live tree and query key are readable without concurrent writes.
    pub unsafe fn find(&self, key: *const A::Node) -> *mut A::Node {
        let mut node = self.root;
        // SAFETY: the unsafe tree caller guarantees a live serialized tree,
        // stationary aligned nodes and the operation's membership/key contract;
        // Adapter/Compare guarantee real entry projections, stable total ordering
        // and non-reentrant non-freeing augmentation. Rotations preserve links,
        // and tagged parents are masked before traversal.
        unsafe {
            while !node.is_null() {
                node = match A::compare(key, node) {
                    Ordering::Less => left::<A>(node),
                    Ordering::Greater => right::<A>(node),
                    Ordering::Equal => return node,
                };
            }
        }
        ptr::null_mut()
    }

    /// First member greater than or equal to a query (`RB_NFIND`).
    ///
    /// # Safety
    /// Same read-only intrusive contract as `find`.
    pub unsafe fn nfind(&self, key: *const A::Node) -> *mut A::Node {
        let mut node = self.root;
        let mut result = ptr::null_mut();
        // SAFETY: the unsafe tree caller guarantees a live serialized tree,
        // stationary aligned nodes and the operation's membership/key contract;
        // Adapter/Compare guarantee real entry projections, stable total ordering
        // and non-reentrant non-freeing augmentation. Rotations preserve links,
        // and tagged parents are masked before traversal.
        unsafe {
            while !node.is_null() {
                match A::compare(key, node) {
                    Ordering::Less => {
                        result = node;
                        node = left::<A>(node);
                    }
                    Ordering::Greater => node = right::<A>(node),
                    Ordering::Equal => return node,
                }
            }
        }
        result
    }

    /// Return minimum or maximum without changing the tree.
    ///
    /// # Safety
    /// The ordered live tree is readable without concurrent writes.
    pub unsafe fn minmax(&self, maximum: bool) -> *mut A::Node {
        let mut node = self.root;
        let mut last = ptr::null_mut();
        // SAFETY: the unsafe tree caller guarantees a live serialized tree,
        // stationary aligned nodes and the operation's membership/key contract;
        // Adapter/Compare guarantee real entry projections, stable total ordering
        // and non-reentrant non-freeing augmentation. Rotations preserve links,
        // and tagged parents are masked before traversal.
        unsafe {
            while !node.is_null() {
                last = node;
                node = if maximum {
                    right::<A>(node)
                } else {
                    left::<A>(node)
                };
            }
        }
        last
    }

    /// # Safety
    /// The ordered live tree is readable without concurrent writes.
    pub unsafe fn minimum(&self) -> *mut A::Node {
        // SAFETY: the unsafe tree caller guarantees a live serialized tree,
        // stationary aligned nodes and the operation's membership/key contract;
        // Adapter/Compare guarantee real entry projections, stable total ordering
        // and non-reentrant non-freeing augmentation. Rotations preserve links,
        // and tagged parents are masked before traversal.
        unsafe { self.minmax(false) }
    }
    /// # Safety
    /// The ordered live tree is readable without concurrent writes.
    pub unsafe fn maximum(&self) -> *mut A::Node {
        // SAFETY: the unsafe tree caller guarantees a live serialized tree,
        // stationary aligned nodes and the operation's membership/key contract;
        // Adapter/Compare guarantee real entry projections, stable total ordering
        // and non-reentrant non-freeing augmentation. Rotations preserve links,
        // and tagged parents are masked before traversal.
        unsafe { self.minmax(true) }
    }

    /// Successor of the actual member, or null if none.
    ///
    /// # Safety
    /// `node` is a non-null live member of a structurally valid tree, whose
    /// links are readable without concurrent writes.
    pub unsafe fn next(node: *mut A::Node) -> *mut A::Node {
        // SAFETY: the unsafe tree caller guarantees a live serialized tree,
        // stationary aligned nodes and the operation's membership/key contract;
        // Adapter/Compare guarantee real entry projections, stable total ordering
        // and non-reentrant non-freeing augmentation. Rotations preserve links,
        // and tagged parents are masked before traversal.
        unsafe { Self::neighbor(node, false) }
    }

    /// Predecessor of the actual member, or null if none.
    ///
    /// # Safety
    /// Same as `next`.
    pub unsafe fn prev(node: *mut A::Node) -> *mut A::Node {
        // SAFETY: the unsafe tree caller guarantees a live serialized tree,
        // stationary aligned nodes and the operation's membership/key contract;
        // Adapter/Compare guarantee real entry projections, stable total ordering
        // and non-reentrant non-freeing augmentation. Rotations preserve links,
        // and tagged parents are masked before traversal.
        unsafe { Self::neighbor(node, true) }
    }

    unsafe fn neighbor(mut node: *mut A::Node, reverse: bool) -> *mut A::Node {
        // SAFETY: the unsafe tree caller guarantees a live serialized tree,
        // stationary aligned nodes and the operation's membership/key contract;
        // Adapter/Compare guarantee real entry projections, stable total ordering
        // and non-reentrant non-freeing augmentation. Rotations preserve links,
        // and tagged parents are masked before traversal.
        unsafe {
            let child = if reverse {
                left::<A>(node)
            } else {
                right::<A>(node)
            };
            if !child.is_null() {
                node = child;
                loop {
                    let next = if reverse {
                        right::<A>(node)
                    } else {
                        left::<A>(node)
                    };
                    if next.is_null() {
                        return node;
                    }
                    node = next;
                }
            }
            let mut par = parent::<A>(node);
            while !par.is_null()
                && node
                    == if reverse {
                        left::<A>(par)
                    } else {
                        right::<A>(par)
                    }
            {
                node = par;
                par = parent::<A>(node);
            }
            par
        }
    }
}

/// A raw deletion-tolerant cursor equivalent to the `RB_FOREACH_*` macros.
/// `advance` caches the next pointer before returning the current member, so
/// the caller may remove/free that returned member before the next call.
/// This is intentionally not a safe Rust `Iterator`.
pub struct Cursor<A: Adapter> {
    next: *mut A::Node,
    reverse: bool,
    adapter: PhantomData<A>,
}

impl<A: Adapter> Cursor<A> {
    /// Begin at a live node (inclusive), or null. `reverse` selects predecessors.
    ///
    /// # Safety
    /// `start` is null or a live member. Until traversed/invalidated, cached
    /// future members must remain in the same structurally valid tree and alive.
    pub unsafe fn from(start: *mut A::Node, reverse: bool) -> Self {
        Self {
            next: start,
            reverse,
            adapter: PhantomData,
        }
    }

    /// Return the current member and cache its successor/predecessor.
    ///
    /// # Safety
    /// The cached member and links reachable from it remain live/readable, with
    /// no concurrent mutation. Removing the previously returned member is okay;
    /// deleting a cached future member requires discarding/restarting the cursor.
    pub unsafe fn advance(&mut self) -> Option<*mut A::Node> {
        if self.next.is_null() {
            return None;
        }
        let node = self.next;
        // SAFETY: the cursor caller keeps the cached node and all links needed
        // for neighbor traversal live and serialized until this call returns;
        // the Adapter supplies real aligned entry fields, with parent tags masked.
        self.next = unsafe { Tree::<A>::neighbor(node, self.reverse) };
        Some(node)
    }
}
