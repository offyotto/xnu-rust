//! Deprecated CIRCLEQ, retained for complete existing-caller migration.
//!
//! # Safety (all unsafe functions)
//! Keep initialized heads and nodes live, stationary, aligned and serialized.
//! Next/previous pointers address nodes or this head cast to a node pointer.
//! Never dereference that sentinel. Membership is finite and exclusive to each
//! adapter entry. Insertion nodes are detached; anchors/removals belong to head.
//! Checks only inspect live addresses, and do not validate arbitrary pointers.
use super::*;

#[repr(C)]
pub struct Head<T> {
    pub first: *mut T,
    pub last: *mut T,
}
impl<T> Head<T> {
    /// Storage only. Call init once placed at the final address.
    pub const fn uninitialized() -> Self {
        Self {
            first: ptr::null_mut(),
            last: ptr::null_mut(),
        }
    }
    /// May be the head sentinel when empty, not null.
    pub fn first(&self) -> *mut T {
        self.first
    }
    /// May be the head sentinel when empty, not null.
    pub fn last(&self) -> *mut T {
        self.last
    }
    pub fn is_empty(&self) -> bool {
        self.first.cast_const() == ptr::from_ref(self).cast()
    }
}
/// # Safety
/// The module contract applies; prior membership is invalidated by reset.
pub unsafe fn init<T>(head: *mut Head<T>) {
    // SAFETY: the caller guarantees head is live, aligned, stationary and
    // exclusively writable per the module contract; initialization writes only
    // its own fields and installs pointers back into this same live head.
    unsafe {
        (*head).first = head.cast();
        (*head).last = head.cast();
    }
}
/// # Safety
/// Node must be live and not the head sentinel; the module contract applies.
pub unsafe fn next<A: CircleAdapter>(node: *mut A::Node) -> *mut A::Node {
    // SAFETY: the unsafe caller guarantees all inspected head/node/slot
    // addresses are live, initialized and serialized per the module contract;
    // the unsafe Adapter maps each node to its actual aligned embedded link.
    // These structural checks do not establish validity of arbitrary pointers.
    unsafe { (*A::entry(node)).next }
}
/// # Safety
/// Node must be live and not the head sentinel; the module contract applies.
pub unsafe fn previous<A: CircleAdapter>(node: *mut A::Node) -> *mut A::Node {
    // SAFETY: the unsafe caller guarantees all inspected head/node/slot
    // addresses are live, initialized and serialized per the module contract;
    // the unsafe Adapter maps each node to its actual aligned embedded link.
    // These structural checks do not establish validity of arbitrary pointers.
    unsafe { (*A::entry(node)).previous }
}
/// # Safety
/// The module contract applies, including valid inspected addresses.
pub unsafe fn check_head<A: CircleAdapter>(head: *mut Head<A::Node>) -> Result<(), LinkError> {
    // SAFETY: the unsafe caller guarantees all inspected head/node/slot
    // addresses are live, initialized and serialized per the module contract;
    // the unsafe Adapter maps each node to its actual aligned embedded link.
    // These structural checks do not establish validity of arbitrary pointers.
    unsafe {
        let first = (*head).first;
        if first != head.cast() && previous::<A>(first) != head.cast() {
            Err(LinkError::Head)
        } else {
            Ok(())
        }
    }
}
/// # Safety
/// The module contract applies, including valid inspected addresses.
pub unsafe fn check_next<A: CircleAdapter>(
    head: *mut Head<A::Node>,
    node: *mut A::Node,
) -> Result<(), LinkError> {
    // SAFETY: the unsafe caller guarantees all inspected head/node/slot
    // addresses are live, initialized and serialized per the module contract;
    // the unsafe Adapter maps each node to its actual aligned embedded link.
    // These structural checks do not establish validity of arbitrary pointers.
    unsafe {
        let after = next::<A>(node);
        if after != head.cast() && previous::<A>(after) != node {
            Err(LinkError::Next)
        } else {
            Ok(())
        }
    }
}
/// # Safety
/// The module contract applies, including valid inspected addresses.
pub unsafe fn check_previous<A: CircleAdapter>(
    head: *mut Head<A::Node>,
    node: *mut A::Node,
) -> Result<(), LinkError> {
    // SAFETY: the unsafe caller guarantees all inspected head/node/slot
    // addresses are live, initialized and serialized per the module contract;
    // the unsafe Adapter maps each node to its actual aligned embedded link.
    // These structural checks do not establish validity of arbitrary pointers.
    unsafe {
        let before = previous::<A>(node);
        if before != head.cast() && next::<A>(before) != node {
            Err(LinkError::Previous)
        } else {
            Ok(())
        }
    }
}
/// # Safety
/// The module contract applies; node is detached.
pub unsafe fn insert_head<A: CircleAdapter>(
    head: *mut Head<A::Node>,
    node: *mut A::Node,
) -> Result<(), LinkError> {
    // SAFETY: the unsafe caller supplies live stationary serialized heads
    // and nodes, detached insertion nodes and valid member anchors/removals;
    // the unsafe Adapter guarantees the embedded link offset/alignment.
    // The algorithm checks null/head cases before following optional links.
    unsafe {
        check_head::<A>(head)?;
        let entry = A::entry(node);
        (*entry).next = (*head).first;
        (*entry).previous = head.cast();
        if (*head).last == head.cast() {
            (*head).last = node;
        } else {
            (*A::entry((*head).first)).previous = node;
        }
        (*head).first = node;
        Ok(())
    }
}
/// # Safety
/// The module contract applies; node is detached.
pub unsafe fn insert_tail<A: CircleAdapter>(head: *mut Head<A::Node>, node: *mut A::Node) {
    // SAFETY: the unsafe caller supplies live stationary serialized heads
    // and nodes, detached insertion nodes and valid member anchors/removals;
    // the unsafe Adapter guarantees the embedded link offset/alignment.
    // The algorithm checks null/head cases before following optional links.
    unsafe {
        let entry = A::entry(node);
        (*entry).next = head.cast();
        (*entry).previous = (*head).last;
        if (*head).first == head.cast() {
            (*head).first = node;
        } else {
            (*A::entry((*head).last)).next = node;
        }
        (*head).last = node;
    }
}
/// # Safety
/// The module contract applies; anchor belongs to head and node is detached.
pub unsafe fn insert_after<A: CircleAdapter>(
    head: *mut Head<A::Node>,
    anchor: *mut A::Node,
    node: *mut A::Node,
) -> Result<(), LinkError> {
    // SAFETY: the unsafe caller supplies live stationary serialized heads
    // and nodes, detached insertion nodes and valid member anchors/removals;
    // the unsafe Adapter guarantees the embedded link offset/alignment.
    // The algorithm checks null/head cases before following optional links.
    unsafe {
        check_next::<A>(head, anchor)?;
        let entry = A::entry(node);
        let at = A::entry(anchor);
        (*entry).next = (*at).next;
        (*entry).previous = anchor;
        if (*at).next == head.cast() {
            (*head).last = node;
        } else {
            (*A::entry((*at).next)).previous = node;
        }
        (*at).next = node;
        Ok(())
    }
}
/// # Safety
/// The module contract applies; anchor belongs to head and node is detached.
pub unsafe fn insert_before<A: CircleAdapter>(
    head: *mut Head<A::Node>,
    anchor: *mut A::Node,
    node: *mut A::Node,
) -> Result<(), LinkError> {
    // SAFETY: the unsafe caller supplies live stationary serialized heads
    // and nodes, detached insertion nodes and valid member anchors/removals;
    // the unsafe Adapter guarantees the embedded link offset/alignment.
    // The algorithm checks null/head cases before following optional links.
    unsafe {
        check_previous::<A>(head, anchor)?;
        let entry = A::entry(node);
        let at = A::entry(anchor);
        (*entry).next = anchor;
        (*entry).previous = (*at).previous;
        if (*at).previous == head.cast() {
            (*head).first = node;
        } else {
            (*A::entry((*at).previous)).next = node;
        }
        (*at).previous = node;
        Ok(())
    }
}
/// Remove a linked node. Both detached links remain stale, even in debug.
/// # Safety
/// The module contract applies; node belongs to head.
pub unsafe fn remove<A: CircleAdapter>(
    head: *mut Head<A::Node>,
    node: *mut A::Node,
) -> Result<(), LinkError> {
    // SAFETY: the unsafe caller supplies live stationary serialized heads
    // and nodes, detached insertion nodes and valid member anchors/removals;
    // the unsafe Adapter guarantees the embedded link offset/alignment.
    // The algorithm checks null/head cases before following optional links.
    unsafe {
        check_next::<A>(head, node)?;
        check_previous::<A>(head, node)?;
        let entry = A::entry(node);
        if (*entry).next == head.cast() {
            (*head).last = (*entry).previous;
        } else {
            (*A::entry((*entry).next)).previous = (*entry).previous;
        }
        if (*entry).previous == head.cast() {
            (*head).first = (*entry).next;
        } else {
            (*A::entry((*entry).previous)).next = (*entry).next;
        }
        Ok(())
    }
}
/// Sentinel-aware forward/reverse deletion-tolerant cursor.
/// Reverse/safe traversal extend the original header's single FOREACH macro.
pub struct Cursor<A: CircleAdapter> {
    current: *mut A::Node,
    sentinel: *mut A::Node,
    reverse: bool,
    _adapter: PhantomData<A>,
}
impl<A: CircleAdapter> Cursor<A> {
    /// # Safety
    /// The module contract applies; head remains stationary and live.
    pub unsafe fn new(head: *mut Head<A::Node>, reverse: bool) -> Self {
        // SAFETY: the cursor caller guarantees the head, current/cached node and
        // stored slot remain live, stationary and serialized for this operation;
        // the Adapter identifies the actual embedded link, and null/head sentinels
        // are tested before traversing a node.
        unsafe {
            Self {
                current: if reverse { (*head).last } else { (*head).first },
                sentinel: head.cast(),
                reverse,
                _adapter: PhantomData,
            }
        }
    }
    /// # Safety
    /// The module contract applies on every call; cached nodes stay live.
    pub unsafe fn advance(&mut self) -> Option<*mut A::Node> {
        // SAFETY: the cursor caller guarantees the head, current/cached node and
        // stored slot remain live, stationary and serialized for this operation;
        // the Adapter identifies the actual embedded link, and null/head sentinels
        // are tested before traversing a node.
        unsafe {
            let node = self.current;
            if node == self.sentinel {
                return None;
            }
            self.current = if self.reverse {
                previous::<A>(node)
            } else {
                next::<A>(node)
            };
            Some(node)
        }
    }
}
