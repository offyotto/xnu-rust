//! STAILQ primitives.
//!
//! # Safety (all unsafe functions)
//! Apply the SLIST lifetime, stability, exclusive-link and serialization rules.
//! Additionally the initialized head must never move: an empty head's last slot
//! points into itself. Its last slot must address the final null next field, or
//! its own first field when empty. Initialize only at the final address.
use super::*;

#[repr(C)]
pub struct Head<T> {
    pub first: *mut T,
    pub last: *mut *mut T,
}
impl<T> Head<T> {
    /// Storage only; call init at its final address before using as a queue.
    pub const fn uninitialized() -> Self {
        Self {
            first: ptr::null_mut(),
            last: ptr::null_mut(),
        }
    }
    pub fn first(&self) -> *mut T {
        self.first
    }
    pub fn is_empty(&self) -> bool {
        self.first.is_null()
    }
}
/// # Safety
/// The module contract applies. Prior membership must not be used after reset.
pub unsafe fn init<T>(head: *mut Head<T>) {
    // SAFETY: the caller guarantees head is live, aligned, stationary and
    // exclusively writable per the module contract; initialization writes only
    // its own fields and installs pointers back into this same live head.
    unsafe {
        (*head).first = ptr::null_mut();
        (*head).last = ptr::addr_of_mut!((*head).first);
    }
}
/// # Safety
/// The module contract applies; head must be initialized.
pub unsafe fn last<A: SingleAdapter>(head: *const Head<A::Node>) -> *mut A::Node {
    // SAFETY: the caller supplies an initialized stationary serialized queue;
    // non-head slots point to the first field of the adapter entry, whose
    // OFFSET is guaranteed by the unsafe Adapter. The empty/head case is
    // handled before subtracting OFFSET to recover the containing node.
    unsafe {
        if (*head).first.is_null() {
            ptr::null_mut()
        } else {
            (*head).last.cast::<u8>().sub(A::OFFSET).cast()
        }
    }
}
pub use slist::{Cursor, next};
/// # Safety
/// The module contract applies; node must be detached.
pub unsafe fn insert_head<A: SingleAdapter>(head: *mut Head<A::Node>, node: *mut A::Node) {
    // SAFETY: the unsafe caller supplies live stationary serialized heads
    // and nodes, detached insertion nodes and valid member anchors/removals;
    // the unsafe Adapter guarantees the embedded link offset/alignment.
    // The algorithm checks null/head cases before following optional links.
    unsafe {
        (*A::entry(node)).next = (*head).first;
        if (*head).first.is_null() {
            (*head).last = ptr::addr_of_mut!((*A::entry(node)).next);
        }
        (*head).first = node;
    }
}
/// # Safety
/// The module contract applies; node must be detached.
pub unsafe fn insert_tail<A: SingleAdapter>(head: *mut Head<A::Node>, node: *mut A::Node) {
    // SAFETY: the unsafe caller supplies live stationary serialized heads
    // and nodes, detached insertion nodes and valid member anchors/removals;
    // the unsafe Adapter guarantees the embedded link offset/alignment.
    // The algorithm checks null/head cases before following optional links.
    unsafe {
        (*A::entry(node)).next = ptr::null_mut();
        *(*head).last = node;
        (*head).last = ptr::addr_of_mut!((*A::entry(node)).next);
    }
}
/// # Safety
/// The module contract applies; anchor must belong to head, node be detached.
pub unsafe fn insert_after<A: SingleAdapter>(
    head: *mut Head<A::Node>,
    anchor: *mut A::Node,
    node: *mut A::Node,
) {
    // SAFETY: the unsafe caller supplies live stationary serialized heads
    // and nodes, detached insertion nodes and valid member anchors/removals;
    // the unsafe Adapter guarantees the embedded link offset/alignment.
    // The algorithm checks null/head cases before following optional links.
    unsafe {
        (*A::entry(node)).next = next::<A>(anchor);
        if next::<A>(node).is_null() {
            (*head).last = ptr::addr_of_mut!((*A::entry(node)).next);
        }
        (*A::entry(anchor)).next = node;
    }
}
/// Returns null when empty. Removed linkage remains stale even in debug.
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
            remove_head_until::<A>(head, node);
        }
        node
    }
}
/// Detach the prefix through node inclusively, preserving all detached links.
/// # Safety
/// The module contract applies; node must belong to head.
pub unsafe fn remove_head_until<A: SingleAdapter>(head: *mut Head<A::Node>, node: *mut A::Node) {
    // SAFETY: the unsafe caller supplies live stationary serialized heads
    // and nodes, detached insertion nodes and valid member anchors/removals;
    // the unsafe Adapter guarantees the embedded link offset/alignment.
    // The algorithm checks null/head cases before following optional links.
    unsafe {
        (*head).first = next::<A>(node);
        if (*head).first.is_null() {
            (*head).last = ptr::addr_of_mut!((*head).first);
        }
    }
}
/// Returns null when anchor is the tail. Removed linkage remains stale.
/// # Safety
/// The module contract applies; anchor must belong to head.
pub unsafe fn remove_after<A: SingleAdapter>(
    head: *mut Head<A::Node>,
    anchor: *mut A::Node,
) -> *mut A::Node {
    // SAFETY: the unsafe caller supplies live stationary serialized heads
    // and nodes, detached insertion nodes and valid member anchors/removals;
    // the unsafe Adapter guarantees the embedded link offset/alignment.
    // The algorithm checks null/head cases before following optional links.
    unsafe {
        let node = next::<A>(anchor);
        if !node.is_null() {
            (*A::entry(anchor)).next = next::<A>(node);
            if next::<A>(anchor).is_null() {
                (*head).last = ptr::addr_of_mut!((*A::entry(anchor)).next);
            }
        }
        node
    }
}
/// Search for and remove a node. Only this removal poisons its link in debug.
/// # Safety
/// The module contract applies. Node may be absent.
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
        if (*slot).is_null() {
            (*head).last = slot;
        }
        #[cfg(feature = "queue-debug")]
        {
            (*A::entry(node)).next = poisoned();
        }
        Ok(())
    }
}
/// Append source and reinitialize it. Both queues must have disjoint membership.
/// # Safety
/// The module contract applies to both heads.
pub unsafe fn concat<T>(destination: *mut Head<T>, source: *mut Head<T>) -> Result<(), LinkError> {
    // SAFETY: the unsafe caller supplies live stationary serialized heads
    // and nodes, detached insertion nodes and valid member anchors/removals;
    // the unsafe Adapter guarantees the embedded link offset/alignment.
    // The algorithm checks null/head cases before following optional links.
    unsafe {
        if destination == source {
            return Err(LinkError::SameHead);
        }
        if !(*source).first.is_null() {
            *(*destination).last = (*source).first;
            (*destination).last = (*source).last;
            init(source);
        }
        Ok(())
    }
}
/// Exchange membership while retaining the physical head addresses.
/// # Safety
/// The module contract applies to both heads; their memberships are disjoint.
pub unsafe fn swap<T>(a: *mut Head<T>, b: *mut Head<T>) {
    // SAFETY: the unsafe caller supplies live stationary serialized heads
    // and nodes, detached insertion nodes and valid member anchors/removals;
    // the unsafe Adapter guarantees the embedded link offset/alignment.
    // The algorithm checks null/head cases before following optional links.
    unsafe {
        if a == b {
            return;
        }
        ptr::swap(ptr::addr_of_mut!((*a).first), ptr::addr_of_mut!((*b).first));
        ptr::swap(ptr::addr_of_mut!((*a).last), ptr::addr_of_mut!((*b).last));
        if (*a).first.is_null() {
            (*a).last = ptr::addr_of_mut!((*a).first);
        }
        if (*b).first.is_null() {
            (*b).last = ptr::addr_of_mut!((*b).first);
        }
    }
}
/// Construct a deletion-tolerant forward cursor.
/// # Safety
/// The module contract applies; cached successors must stay live.
pub unsafe fn cursor<A: SingleAdapter>(head: *const Head<A::Node>) -> Cursor<A> {
    // SAFETY: the cursor caller guarantees the head, current/cached node and
    // stored slot remain live, stationary and serialized for this operation;
    // the Adapter identifies the actual embedded link, and null/head sentinels
    // are tested before traversing a node.
    unsafe { Cursor::from_first((*head).first) }
}
