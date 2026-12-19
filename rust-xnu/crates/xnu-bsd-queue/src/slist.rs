//! SLIST primitives.
//!
//! # Safety (all unsafe functions)
//! Heads and nodes must be live, aligned and initialized. All reachable links
//! must form a finite, null-terminated list using A's entry, and must remain at
//! fixed addresses. Serialize accesses. Insert only a detached node whose entry
//! is exclusively owned; an insertion anchor must already be linked. Traversal
//! pointers do not keep nodes alive. Removed fields are stale unless documented.
use super::*;

#[repr(C)]
pub struct Head<T> {
    pub first: *mut T,
}
impl<T> Head<T> {
    pub const fn new() -> Self {
        Self {
            first: ptr::null_mut(),
        }
    }
    pub fn first(&self) -> *mut T {
        self.first
    }
    pub fn is_empty(&self) -> bool {
        self.first.is_null()
    }
}
impl<T> Default for Head<T> {
    fn default() -> Self {
        Self::new()
    }
}

/// Reset a head; does not unlink or free its prior nodes.
/// # Safety
/// The module contract applies. No prior membership may be used after reset.
pub unsafe fn init<T>(head: *mut Head<T>) {
    // SAFETY: the caller guarantees head is live, aligned, stationary and
    // exclusively writable per the module contract; initialization writes only
    // its own fields and installs pointers back into this same live head.
    unsafe {
        (*head).first = ptr::null_mut();
    }
}
/// # Safety
/// The module contract applies; node must not be null.
pub unsafe fn next<A: SingleAdapter>(node: *mut A::Node) -> *mut A::Node {
    // SAFETY: the unsafe caller guarantees all inspected head/node/slot
    // addresses are live, initialized and serialized per the module contract;
    // the unsafe Adapter maps each node to its actual aligned embedded link.
    // These structural checks do not establish validity of arbitrary pointers.
    unsafe { (*A::entry(node)).next }
}
/// # Safety
/// The module contract applies.
pub unsafe fn insert_head<A: SingleAdapter>(head: *mut Head<A::Node>, node: *mut A::Node) {
    // SAFETY: the unsafe caller supplies live stationary serialized heads
    // and nodes, detached insertion nodes and valid member anchors/removals;
    // the unsafe Adapter guarantees the embedded link offset/alignment.
    // The algorithm checks null/head cases before following optional links.
    unsafe {
        (*A::entry(node)).next = (*head).first;
        (*head).first = node;
    }
}
/// # Safety
/// The module contract applies; anchor must belong to the list.
pub unsafe fn insert_after<A: SingleAdapter>(anchor: *mut A::Node, node: *mut A::Node) {
    // SAFETY: the unsafe caller supplies live stationary serialized heads
    // and nodes, detached insertion nodes and valid member anchors/removals;
    // the unsafe Adapter guarantees the embedded link offset/alignment.
    // The algorithm checks null/head cases before following optional links.
    unsafe {
        (*A::entry(node)).next = next::<A>(anchor);
        (*A::entry(anchor)).next = node;
    }
}
/// Remove and return the first node, or null when empty. Leaves its link stale.
/// # Safety
/// The module contract applies.
pub unsafe fn remove_head<A: SingleAdapter>(head: *mut Head<A::Node>) -> *mut A::Node {
    // SAFETY: the unsafe caller supplies live stationary serialized heads
    // and nodes, detached insertion nodes and valid member anchors/removals;
    // the unsafe Adapter guarantees the embedded link offset/alignment.
    // The algorithm checks null/head cases before following optional links.
    unsafe {
        let node = (*head).first;
        if !node.is_null() {
            (*head).first = next::<A>(node);
        }
        node
    }
}
/// Remove the node after anchor, or return null when anchor is the tail.
/// # Safety
/// The module contract applies; anchor must belong to the list.
pub unsafe fn remove_after<A: SingleAdapter>(anchor: *mut A::Node) -> *mut A::Node {
    // SAFETY: the unsafe caller supplies live stationary serialized heads
    // and nodes, detached insertion nodes and valid member anchors/removals;
    // the unsafe Adapter guarantees the embedded link offset/alignment.
    // The algorithm checks null/head cases before following optional links.
    unsafe {
        let node = next::<A>(anchor);
        if !node.is_null() {
            (*A::entry(anchor)).next = next::<A>(node);
        }
        node
    }
}
/// Search for and remove a node. Only this removal poisons its link in debug.
/// # Safety
/// The module contract applies. Node may be absent; reachable nodes must be live.
pub unsafe fn remove<A: SingleAdapter>(
    head: *mut Head<A::Node>,
    node: *mut A::Node,
) -> Result<(), LinkError> {
    // SAFETY: the unsafe caller supplies live stationary serialized heads
    // and nodes, detached insertion nodes and valid member anchors/removals;
    // the unsafe Adapter guarantees the embedded link offset/alignment.
    // The algorithm checks null/head cases before following optional links.
    unsafe {
        let mut slot = ptr::addr_of_mut!((*head).first);
        while !(*slot).is_null() && *slot != node {
            slot = ptr::addr_of_mut!((*A::entry(*slot)).next);
        }
        if (*slot).is_null() {
            return Err(LinkError::NotFound);
        }
        *slot = next::<A>(node);
        #[cfg(feature = "queue-debug")]
        {
            (*A::entry(node)).next = poisoned();
        }
        Ok(())
    }
}

/// Forward traversal caching the successor before yielding the current node.
/// This corresponds to FOREACH_SAFE, not a lifetime-safe Rust Iterator.
pub struct Cursor<A: SingleAdapter> {
    current: *mut A::Node,
    _adapter: PhantomData<A>,
}
impl<A: SingleAdapter> Cursor<A> {
    /// # Safety
    /// The module contract applies.
    pub unsafe fn new(head: *const Head<A::Node>) -> Self {
        // SAFETY: the cursor caller guarantees the head, current/cached node and
        // stored slot remain live, stationary and serialized for this operation;
        // the Adapter identifies the actual embedded link, and null/head sentinels
        // are tested before traversing a node.
        unsafe { Self::from_first((*head).first) }
    }
    pub(crate) fn from_first(current: *mut A::Node) -> Self {
        Self {
            current,
            _adapter: PhantomData,
        }
    }
    /// The returned node may be unlinked/freed before the next call. Keep the
    /// cached successor live; inserting after a yielded node is not visited.
    /// # Safety
    /// The module contract applies on every call, including for cached links.
    pub unsafe fn advance(&mut self) -> Option<*mut A::Node> {
        // SAFETY: the cursor caller guarantees the head, current/cached node and
        // stored slot remain live, stationary and serialized for this operation;
        // the Adapter identifies the actual embedded link, and null/head sentinels
        // are tested before traversing a node.
        unsafe {
            let node = self.current;
            if node.is_null() {
                None
            } else {
                self.current = next::<A>(node);
                Some(node)
            }
        }
    }
}

/// FOREACH_PREVPTR counterpart exposing the slot containing the current node.
/// Unlike Cursor, advancing reads the current node and requires it still alive.
pub struct PrevCursor<A: SingleAdapter> {
    slot: *mut *mut A::Node,
    _adapter: PhantomData<A>,
}
impl<A: SingleAdapter> PrevCursor<A> {
    /// # Safety
    /// The head and each subsequently visited entry must remain stationary/live.
    pub unsafe fn new(head: *mut Head<A::Node>) -> Self {
        // SAFETY: the cursor caller guarantees the head, current/cached node and
        // stored slot remain live, stationary and serialized for this operation;
        // the Adapter identifies the actual embedded link, and null/head sentinels
        // are tested before traversing a node.
        unsafe {
            Self {
                slot: ptr::addr_of_mut!((*head).first),
                _adapter: PhantomData,
            }
        }
    }
    /// # Safety
    /// The stored slot must remain live and serialized.
    pub unsafe fn current(&self) -> Option<(*mut A::Node, *mut *mut A::Node)> {
        // SAFETY: the cursor caller guarantees the head, current/cached node and
        // stored slot remain live, stationary and serialized for this operation;
        // the Adapter identifies the actual embedded link, and null/head sentinels
        // are tested before traversing a node.
        unsafe {
            if (*self.slot).is_null() {
                None
            } else {
                Some((*self.slot, self.slot))
            }
        }
    }
    /// # Safety
    /// The current node and slot must remain live and serialized.
    pub unsafe fn advance(&mut self) {
        // SAFETY: the cursor caller guarantees the head, current/cached node and
        // stored slot remain live, stationary and serialized for this operation;
        // the Adapter identifies the actual embedded link, and null/head sentinels
        // are tested before traversing a node.
        unsafe {
            if !(*self.slot).is_null() {
                self.slot = ptr::addr_of_mut!((*A::entry(*self.slot)).next);
            }
        }
    }
}
