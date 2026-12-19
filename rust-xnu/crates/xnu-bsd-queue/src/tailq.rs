//! TAILQ primitives and KERNEL_PRIVATE structural checks.
//!
//! # Safety (all unsafe functions)
//! Follow LIST's stationary/live storage, exclusive membership and serialized
//! access contract. An initialized head must not move. Its last field addresses
//! the final null next slot (head.first when empty). Initialize at the final
//! address. Checks validate logical linkage only, never arbitrary addresses.
use super::*;

#[repr(C)]
pub struct Head<T> {
    pub first: *mut T,
    pub last: *mut *mut T,
    #[cfg(feature = "queue-debug")]
    pub trace: Trace,
}
impl<T> Head<T> {
    /// Storage only; call init once placed at its final address.
    pub const fn uninitialized() -> Self {
        Self {
            first: ptr::null_mut(),
            last: ptr::null_mut(),
            #[cfg(feature = "queue-debug")]
            trace: Trace::new(),
        }
    }
    pub fn first(&self) -> *mut T {
        self.first
    }
    pub fn is_empty(&self) -> bool {
        self.first.is_null()
    }
}
/// Initialize an empty head, recording its source location in debug mode.
/// # Safety
/// The module contract applies; prior membership is invalidated by reset.
#[track_caller]
pub unsafe fn init<T>(head: *mut Head<T>) {
    // SAFETY: the caller guarantees head is live, aligned, stationary and
    // exclusively writable per the module contract; initialization writes only
    // its own fields and installs pointers back into this same live head.
    unsafe {
        (*head).first = ptr::null_mut();
        (*head).last = ptr::addr_of_mut!((*head).first);
        #[cfg(feature = "queue-debug")]
        (*head).trace.record();
    }
}
/// Counterpart of TAILQ_INIT_AFTER_BZERO. Only sets last; does not trace.
/// # Safety
/// The module contract applies. First must already be null and all fields valid.
pub unsafe fn init_after_zero<T>(head: *mut Head<T>) {
    // SAFETY: the caller guarantees head is live, aligned, stationary and
    // exclusively writable per the module contract; initialization writes only
    // its own fields and installs pointers back into this same live head.
    unsafe {
        (*head).last = ptr::addr_of_mut!((*head).first);
    }
}
/// # Safety
/// The module contract applies; node is live and not null.
pub unsafe fn next<A: TailAdapter>(node: *mut A::Node) -> *mut A::Node {
    // SAFETY: the unsafe caller guarantees all inspected head/node/slot
    // addresses are live, initialized and serialized per the module contract;
    // the unsafe Adapter maps each node to its actual aligned embedded link.
    // These structural checks do not establish validity of arbitrary pointers.
    unsafe { (*A::entry(node)).next }
}
/// Last node, or null when empty; avoids C's fictitious-head aliasing trick.
/// # Safety
/// The module contract applies; head is initialized.
pub unsafe fn last<A: TailAdapter>(head: *const Head<A::Node>) -> *mut A::Node {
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
/// Previous node, or null at the first. Head is explicit instead of a C headname.
/// # Safety
/// The module contract applies; node belongs to this head.
pub unsafe fn previous<A: TailAdapter>(
    head: *mut Head<A::Node>,
    node: *mut A::Node,
) -> *mut A::Node {
    // SAFETY: the caller supplies an initialized stationary serialized queue;
    // non-head slots point to the first field of the adapter entry, whose
    // OFFSET is guaranteed by the unsafe Adapter. The empty/head case is
    // handled before subtracting OFFSET to recover the containing node.
    unsafe {
        let slot = (*A::entry(node)).previous;
        if slot == ptr::addr_of_mut!((*head).first) {
            ptr::null_mut()
        } else {
            slot.cast::<u8>().sub(A::OFFSET).cast()
        }
    }
}
/// # Safety
/// The module contract applies; inspected addresses remain valid.
pub unsafe fn check_head<A: TailAdapter>(head: *mut Head<A::Node>) -> Result<(), LinkError> {
    // SAFETY: the unsafe caller guarantees all inspected head/node/slot
    // addresses are live, initialized and serialized per the module contract;
    // the unsafe Adapter maps each node to its actual aligned embedded link.
    // These structural checks do not establish validity of arbitrary pointers.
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
/// The module contract applies; inspected addresses remain valid.
pub unsafe fn check_next<A: TailAdapter>(node: *mut A::Node) -> Result<(), LinkError> {
    // SAFETY: the unsafe caller guarantees all inspected head/node/slot
    // addresses are live, initialized and serialized per the module contract;
    // the unsafe Adapter maps each node to its actual aligned embedded link.
    // These structural checks do not establish validity of arbitrary pointers.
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
/// The module contract applies; previous addresses a valid readable slot.
pub unsafe fn check_previous<A: TailAdapter>(node: *mut A::Node) -> Result<(), LinkError> {
    // SAFETY: the unsafe caller guarantees all inspected head/node/slot
    // addresses are live, initialized and serialized per the module contract;
    // the unsafe Adapter maps each node to its actual aligned embedded link.
    // These structural checks do not establish validity of arbitrary pointers.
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
/// The module contract applies; node is detached.
#[track_caller]
pub unsafe fn insert_head<A: TailAdapter>(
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
        if !(*entry).next.is_null() {
            (*A::entry((*entry).next)).previous = ptr::addr_of_mut!((*entry).next);
        } else {
            (*head).last = ptr::addr_of_mut!((*entry).next);
        }
        (*head).first = node;
        (*entry).previous = ptr::addr_of_mut!((*head).first);
        #[cfg(feature = "queue-debug")]
        {
            (*head).trace.record();
            (*entry).trace.record();
        }
        Ok(())
    }
}
/// # Safety
/// The module contract applies; node is detached.
#[track_caller]
pub unsafe fn insert_tail<A: TailAdapter>(head: *mut Head<A::Node>, node: *mut A::Node) {
    // SAFETY: the unsafe caller supplies live stationary serialized heads
    // and nodes, detached insertion nodes and valid member anchors/removals;
    // the unsafe Adapter guarantees the embedded link offset/alignment.
    // The algorithm checks null/head cases before following optional links.
    unsafe {
        let entry = A::entry(node);
        (*entry).next = ptr::null_mut();
        (*entry).previous = (*head).last;
        *(*head).last = node;
        (*head).last = ptr::addr_of_mut!((*entry).next);
        #[cfg(feature = "queue-debug")]
        {
            (*head).trace.record();
            (*entry).trace.record();
        }
    }
}
/// # Safety
/// The module contract applies; anchor belongs to head and node is detached.
#[track_caller]
pub unsafe fn insert_after<A: TailAdapter>(
    head: *mut Head<A::Node>,
    anchor: *mut A::Node,
    node: *mut A::Node,
) -> Result<(), LinkError> {
    // SAFETY: the unsafe caller supplies live stationary serialized heads
    // and nodes, detached insertion nodes and valid member anchors/removals;
    // the unsafe Adapter guarantees the embedded link offset/alignment.
    // The algorithm checks null/head cases before following optional links.
    unsafe {
        check_next::<A>(anchor)?;
        let entry = A::entry(node);
        let at = A::entry(anchor);
        (*entry).next = (*at).next;
        if !(*entry).next.is_null() {
            (*A::entry((*entry).next)).previous = ptr::addr_of_mut!((*entry).next);
        } else {
            (*head).last = ptr::addr_of_mut!((*entry).next);
            #[cfg(feature = "queue-debug")]
            (*head).trace.record();
        }
        (*at).next = node;
        (*entry).previous = ptr::addr_of_mut!((*at).next);
        #[cfg(feature = "queue-debug")]
        {
            (*entry).trace.record();
            (*at).trace.record();
        }
        Ok(())
    }
}
/// # Safety
/// The module contract applies; anchor is linked and node detached.
#[track_caller]
pub unsafe fn insert_before<A: TailAdapter>(
    anchor: *mut A::Node,
    node: *mut A::Node,
) -> Result<(), LinkError> {
    // SAFETY: the unsafe caller supplies live stationary serialized heads
    // and nodes, detached insertion nodes and valid member anchors/removals;
    // the unsafe Adapter guarantees the embedded link offset/alignment.
    // The algorithm checks null/head cases before following optional links.
    unsafe {
        check_previous::<A>(anchor)?;
        let entry = A::entry(node);
        let at = A::entry(anchor);
        (*entry).previous = (*at).previous;
        (*entry).next = anchor;
        *(*at).previous = node;
        (*at).previous = ptr::addr_of_mut!((*entry).next);
        #[cfg(feature = "queue-debug")]
        {
            (*entry).trace.record();
            (*at).trace.record();
        }
        Ok(())
    }
}
/// # Safety
/// The module contract applies; node belongs to head.
#[track_caller]
pub unsafe fn remove<A: TailAdapter>(
    head: *mut Head<A::Node>,
    node: *mut A::Node,
) -> Result<(), LinkError> {
    // SAFETY: the unsafe caller supplies live stationary serialized heads
    // and nodes, detached insertion nodes and valid member anchors/removals;
    // the unsafe Adapter guarantees the embedded link offset/alignment.
    // The algorithm checks null/head cases before following optional links.
    unsafe {
        check_next::<A>(node)?;
        check_previous::<A>(node)?;
        let entry = A::entry(node);
        if !(*entry).next.is_null() {
            (*A::entry((*entry).next)).previous = (*entry).previous;
        } else {
            (*head).last = (*entry).previous;
            #[cfg(feature = "queue-debug")]
            (*head).trace.record();
        }
        *(*entry).previous = (*entry).next;
        #[cfg(feature = "queue-debug")]
        {
            (*entry).next = poisoned();
            (*entry).previous = poisoned();
            (*entry).trace.record();
        }
        Ok(())
    }
}
/// Append source, emptying and rebasing its head. Same-head transfer is rejected.
/// # Safety
/// The module contract applies to both heads; memberships are disjoint.
#[track_caller]
pub unsafe fn concat<A: TailAdapter>(
    destination: *mut Head<A::Node>,
    source: *mut Head<A::Node>,
) -> Result<(), LinkError> {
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
            (*A::entry((*source).first)).previous = (*destination).last;
            (*destination).last = (*source).last;
            init(source);
            #[cfg(feature = "queue-debug")]
            {
                (*destination).trace.record();
                (*source).trace.record();
            }
        }
        Ok(())
    }
}
/// Exchange queues, repairing first-node backpointers and empty-head last slots.
/// Like the C macro, this operation does not update trace metadata.
/// # Safety
/// The module contract applies to both heads; memberships are disjoint.
pub unsafe fn swap<A: TailAdapter>(a: *mut Head<A::Node>, b: *mut Head<A::Node>) {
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
        for head in [a, b] {
            if !(*head).first.is_null() {
                (*A::entry((*head).first)).previous = ptr::addr_of_mut!((*head).first);
            } else {
                (*head).last = ptr::addr_of_mut!((*head).first);
            }
        }
    }
}
/// Forward/reverse FOREACH_SAFE cursor. It caches the next node before yielding.
pub struct Cursor<A: TailAdapter> {
    current: *mut A::Node,
    head: *mut Head<A::Node>,
    reverse: bool,
    _adapter: PhantomData<A>,
}
impl<A: TailAdapter> Cursor<A> {
    /// # Safety
    /// The module contract applies, and head remains stationary for traversal.
    pub unsafe fn new(head: *mut Head<A::Node>, reverse: bool) -> Self {
        // SAFETY: the cursor caller guarantees the head, current/cached node and
        // stored slot remain live, stationary and serialized for this operation;
        // the Adapter identifies the actual embedded link, and null/head sentinels
        // are tested before traversing a node.
        unsafe {
            Self {
                current: if reverse {
                    last::<A>(head)
                } else {
                    (*head).first
                },
                head,
                reverse,
                _adapter: PhantomData,
            }
        }
    }
    /// # Safety
    /// The module contract applies on every call. Cached nodes must stay live.
    pub unsafe fn advance(&mut self) -> Option<*mut A::Node> {
        // SAFETY: the cursor caller guarantees the head, current/cached node and
        // stored slot remain live, stationary and serialized for this operation;
        // the Adapter identifies the actual embedded link, and null/head sentinels
        // are tested before traversing a node.
        unsafe {
            let node = self.current;
            if node.is_null() {
                return None;
            }
            self.current = if self.reverse {
                previous::<A>(self.head, node)
            } else {
                next::<A>(node)
            };
            Some(node)
        }
    }
}
