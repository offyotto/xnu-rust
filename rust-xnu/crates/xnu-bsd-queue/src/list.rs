//! LIST primitives, including the KERNEL_PRIVATE consistency checks.
//!
//! # Safety (all unsafe functions)
//! All heads, nodes and referenced slots must be live, aligned and initialized;
//! keep their addresses stable and serialize access. A reachable next chain is
//! finite/null-terminated. Each linked node's previous field addresses the slot
//! containing it (head.first or predecessor.next). Insert only detached entries.
//! Anchors/removals must belong to the relevant list. Checks detect logical
//! inconsistencies among valid addresses; they cannot make invalid pointers safe.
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
/// # Safety
/// The module contract applies. Prior membership must not be reused after reset.
pub unsafe fn init<T>(head: *mut Head<T>) {
    unsafe {
        (*head).first = ptr::null_mut();
    }
}
/// # Safety
/// The module contract applies; node must not be null.
pub unsafe fn next<A: ListAdapter>(node: *mut A::Node) -> *mut A::Node {
    unsafe { (*A::entry(node)).next }
}
/// # Safety
/// The module contract applies; inspected addresses must remain valid.
pub unsafe fn check_head<A: ListAdapter>(head: *mut Head<A::Node>) -> Result<(), LinkError> {
    unsafe {
        let first = (*head).first;
        if !first.is_null() && (*A::entry(first)).previous != ptr::addr_of_mut!((*head).first) {
            Err(LinkError::Head)
        } else {
            Ok(())
        }
    }
}
/// # Safety
/// The module contract applies; inspected addresses must remain valid.
pub unsafe fn check_next<A: ListAdapter>(node: *mut A::Node) -> Result<(), LinkError> {
    unsafe {
        let after = next::<A>(node);
        if !after.is_null()
            && (*A::entry(after)).previous != ptr::addr_of_mut!((*A::entry(node)).next)
        {
            Err(LinkError::Next)
        } else {
            Ok(())
        }
    }
}
/// # Safety
/// The module contract applies; previous must address a valid readable slot.
pub unsafe fn check_previous<A: ListAdapter>(node: *mut A::Node) -> Result<(), LinkError> {
    unsafe {
        let slot = (*A::entry(node)).previous;
        if slot.is_null() || *slot != node {
            Err(LinkError::Previous)
        } else {
            Ok(())
        }
    }
}
/// # Safety
/// The module contract applies; node must be detached.
pub unsafe fn insert_head<A: ListAdapter>(
    head: *mut Head<A::Node>,
    node: *mut A::Node,
) -> Result<(), LinkError> {
    unsafe {
        check_head::<A>(head)?;
        let entry = A::entry(node);
        (*entry).next = (*head).first;
        if !(*entry).next.is_null() {
            (*A::entry((*entry).next)).previous = ptr::addr_of_mut!((*entry).next);
        }
        (*head).first = node;
        (*entry).previous = ptr::addr_of_mut!((*head).first);
        Ok(())
    }
}
/// # Safety
/// The module contract applies; anchor is linked and node detached.
pub unsafe fn insert_after<A: ListAdapter>(
    anchor: *mut A::Node,
    node: *mut A::Node,
) -> Result<(), LinkError> {
    unsafe {
        check_next::<A>(anchor)?;
        let entry = A::entry(node);
        let at = A::entry(anchor);
        (*entry).next = (*at).next;
        if !(*entry).next.is_null() {
            (*A::entry((*entry).next)).previous = ptr::addr_of_mut!((*entry).next);
        }
        (*at).next = node;
        (*entry).previous = ptr::addr_of_mut!((*at).next);
        Ok(())
    }
}
/// # Safety
/// The module contract applies; anchor is linked and node detached.
pub unsafe fn insert_before<A: ListAdapter>(
    anchor: *mut A::Node,
    node: *mut A::Node,
) -> Result<(), LinkError> {
    unsafe {
        check_previous::<A>(anchor)?;
        let entry = A::entry(node);
        let at = A::entry(anchor);
        (*entry).previous = (*at).previous;
        (*entry).next = anchor;
        *(*at).previous = node;
        (*at).previous = ptr::addr_of_mut!((*entry).next);
        Ok(())
    }
}
/// Remove a linked node. Links remain stale without queue-debug; both are
/// poisoned with queue-debug. Checks finish before any mutation.
/// # Safety
/// The module contract applies; node must be linked.
pub unsafe fn remove<A: ListAdapter>(node: *mut A::Node) -> Result<(), LinkError> {
    unsafe {
        check_next::<A>(node)?;
        check_previous::<A>(node)?;
        let entry = A::entry(node);
        if !(*entry).next.is_null() {
            (*A::entry((*entry).next)).previous = (*entry).previous;
        }
        *(*entry).previous = (*entry).next;
        #[cfg(feature = "queue-debug")]
        {
            (*entry).next = poisoned();
            (*entry).previous = poisoned();
        }
        Ok(())
    }
}
/// Exchange two lists and rebase first-node backpointers to their new heads.
/// # Safety
/// The module contract applies to both heads; memberships must be disjoint.
pub unsafe fn swap<A: ListAdapter>(a: *mut Head<A::Node>, b: *mut Head<A::Node>) {
    unsafe {
        if a == b {
            return;
        }
        ptr::swap(ptr::addr_of_mut!((*a).first), ptr::addr_of_mut!((*b).first));
        if !(*a).first.is_null() {
            (*A::entry((*a).first)).previous = ptr::addr_of_mut!((*a).first);
        }
        if !(*b).first.is_null() {
            (*A::entry((*b).first)).previous = ptr::addr_of_mut!((*b).first);
        }
    }
}
/// Deletion-tolerant FOREACH_SAFE cursor; not an owning or lifetime-safe iterator.
pub struct Cursor<A: ListAdapter> {
    current: *mut A::Node,
    _adapter: PhantomData<A>,
}
impl<A: ListAdapter> Cursor<A> {
    /// # Safety
    /// The module contract applies.
    pub unsafe fn new(head: *const Head<A::Node>) -> Self {
        unsafe {
            Self {
                current: (*head).first,
                _adapter: PhantomData,
            }
        }
    }
    /// # Safety
    /// The module contract applies on each call. The cached successor is live.
    pub unsafe fn advance(&mut self) -> Option<*mut A::Node> {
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
