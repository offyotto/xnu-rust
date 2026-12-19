//! Intrusive queues from `osfmk/kern/queue.h`; see `NOTICE.md` for licenses.
//!
//! XNU has two incompatible linkage conventions. `linkage` pointers identify
//! embedded `QueueEntry` objects; `elements` pointers identify enclosing objects.
//! Neither convention owns memory or supplies synchronization. All reachable
//! entries and the head must be live, initialized and stationary while linked.
//! Mutation requires exclusive access to the entire affected queue(s), including
//! aliases from C. The compiler fences are not hardware synchronization.
//!
//! Failed live-link consistency checks return `QueueError` before mutation;
//! integration must map those failures to the platform's invalid-linkage trap.
//! This does not validate arbitrary addresses. A bad/dangling non-null pointer
//! violates the unsafe preconditions before any consistency check can help.

use core::ptr;
use core::sync::atomic::{compiler_fence, Ordering};

#[repr(C)]
#[derive(Debug)]
pub struct QueueEntry {
    pub next: *mut QueueEntry,
    pub prev: *mut QueueEntry,
}

impl QueueEntry {
    /// Detached entry, not an initialized queue head. Initialize a head only
    /// after placing it at its permanent address.
    pub const fn detached() -> Self {
        Self {
            next: ptr::null_mut(),
            prev: ptr::null_mut(),
        }
    }
}

impl Default for QueueEntry {
    fn default() -> Self {
        Self::detached()
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum QueueError {
    NullLink,
    InconsistentLink,
    HeadIsElement,
    SameHead,
    EmptySource,
}

/// Initialize a head (or self-linked chain) at its final address.
///
/// # Safety
/// `head` must be valid, aligned and exclusively writable. Reinitializing a
/// nonempty queue abandons its contents, just as the C macro does.
pub unsafe fn initialize(head: *mut QueueEntry) {
    // SAFETY: the unsafe caller guarantees a live aligned stationary head
    // or embedded link field at the documented offset and the required shared
    // read/exclusive-write access; these raw field accesses remain in it.
    unsafe {
        (*head).next = head;
        (*head).prev = head;
    }
}

/// Return whether next points to head; common to both linkage conventions.
///
/// # Safety
/// `head` must be a live, initialized queue head, with no concurrent mutation.
pub unsafe fn is_empty(head: *const QueueEntry) -> bool {
    // SAFETY: caller provides a live immutable head.
    unsafe { ptr::eq((*head).next, head) }
}

/// Return the first link/element, or head itself when empty.
///
/// # Safety
/// `head` must be a live initialized queue head, without concurrent mutation.
pub unsafe fn first(head: *const QueueEntry) -> *mut QueueEntry {
    // SAFETY: the caller supplies a live initialized aligned queue head
    // and excludes concurrent mutation, so reading this pointer field is valid.
    unsafe { (*head).next }
}

/// Return the last link/element, or head itself when empty.
///
/// # Safety
/// `head` must be a live initialized queue head, without concurrent mutation.
pub unsafe fn last(head: *const QueueEntry) -> *mut QueueEntry {
    // SAFETY: the caller supplies a live initialized aligned queue head
    // and excludes concurrent mutation, so reading this pointer field is valid.
    unsafe { (*head).prev }
}

unsafe fn field(
    head: *mut QueueEntry,
    object: *mut QueueEntry,
    offset: usize,
) -> Result<*mut QueueEntry, QueueError> {
    if object.is_null() {
        return Err(QueueError::NullLink);
    }
    if object == head {
        return Ok(head);
    }
    // SAFETY: caller guarantees every non-head pointer identifies an object
    // with a live QueueEntry field at offset.
    Ok(unsafe { object.cast::<u8>().add(offset).cast::<QueueEntry>() })
}

unsafe fn validate(
    head: *mut QueueEntry,
    object: *mut QueueEntry,
    offset: usize,
) -> Result<(), QueueError> {
    // SAFETY: the unsafe entry caller guarantees live stationary aligned
    // heads/member objects, exclusive queue mutation and the real embedded
    // link offset (zero for linkage pointers). field handles the head sentinel
    // and rejects null; consistency checks run on caller-valid live neighbors.
    unsafe {
        let entry = field(head, object, offset)?;
        let next = field(head, (*entry).next, offset)?;
        let prev = field(head, (*entry).prev, offset)?;
        if (*next).prev != object || (*prev).next != object {
            return Err(QueueError::InconsistentLink);
        }
    }
    Ok(())
}

unsafe fn insert_before(
    head: *mut QueueEntry,
    object: *mut QueueEntry,
    current: *mut QueueEntry,
    offset: usize,
) -> Result<(), QueueError> {
    if object == head || object == current {
        return Err(QueueError::HeadIsElement);
    }
    // SAFETY: the unsafe entry caller guarantees live stationary aligned
    // heads/member objects, exclusive queue mutation and the real embedded
    // link offset (zero for linkage pointers). field handles the head sentinel
    // and rejects null; consistency checks run on caller-valid live neighbors.
    unsafe {
        let entry = field(head, object, offset)?;
        let current_link = field(head, current, offset)?;
        let prev = (*current_link).prev;
        let prev_link = field(head, prev, offset)?;
        if (*prev_link).next != current {
            return Err(QueueError::InconsistentLink);
        }
        (*entry).prev = prev;
        (*entry).next = current;
        compiler_fence(Ordering::SeqCst);
        (*prev_link).next = object;
        (*current_link).prev = object;
    }
    Ok(())
}

unsafe fn insert_after(
    head: *mut QueueEntry,
    object: *mut QueueEntry,
    current: *mut QueueEntry,
    offset: usize,
) -> Result<(), QueueError> {
    if object == head || object == current {
        return Err(QueueError::HeadIsElement);
    }
    // SAFETY: the unsafe entry caller guarantees live stationary aligned
    // heads/member objects, exclusive queue mutation and the real embedded
    // link offset (zero for linkage pointers). field handles the head sentinel
    // and rejects null; consistency checks run on caller-valid live neighbors.
    unsafe {
        let entry = field(head, object, offset)?;
        let current_link = field(head, current, offset)?;
        let next = (*current_link).next;
        let next_link = field(head, next, offset)?;
        if (*next_link).prev != current {
            return Err(QueueError::InconsistentLink);
        }
        (*entry).prev = current;
        (*entry).next = next;
        compiler_fence(Ordering::SeqCst);
        (*current_link).next = object;
        (*next_link).prev = object;
    }
    Ok(())
}

unsafe fn remove(
    head: *mut QueueEntry,
    object: *mut QueueEntry,
    offset: usize,
) -> Result<(), QueueError> {
    if object == head {
        return Err(QueueError::HeadIsElement);
    }
    // SAFETY: the unsafe entry caller guarantees live stationary aligned
    // heads/member objects, exclusive queue mutation and the real embedded
    // link offset (zero for linkage pointers). field handles the head sentinel
    // and rejects null; consistency checks run on caller-valid live neighbors.
    unsafe {
        validate(head, object, offset)?;
        let entry = field(head, object, offset)?;
        let next = (*entry).next;
        let prev = (*entry).prev;
        (*field(head, next, offset)?).prev = prev;
        (*field(head, prev, offset)?).next = next;
        compiler_fence(Ordering::SeqCst);
        (*entry).next = ptr::null_mut();
        (*entry).prev = ptr::null_mut();
    }
    Ok(())
}

unsafe fn rebase(
    old: *mut QueueEntry,
    new: *mut QueueEntry,
    offset: usize,
    reset_old: bool,
) -> Result<(), QueueError> {
    if old == new {
        return Err(QueueError::SameHead);
    }
    if new.is_null() {
        return Err(QueueError::NullLink);
    }
    // SAFETY: the unsafe entry caller guarantees live stationary aligned
    // heads/member objects, exclusive queue mutation and the real embedded
    // link offset (zero for linkage pointers). field handles the head sentinel
    // and rejects null; consistency checks run on caller-valid live neighbors.
    unsafe {
        validate(old, old, offset)?;
        let next = (*old).next;
        let prev = (*old).prev;
        if next == old {
            initialize(new);
        } else {
            (*new).next = next;
            (*new).prev = prev;
            (*field(old, next, offset)?).prev = new;
            (*field(old, prev, offset)?).next = new;
        }
        if reset_old {
            initialize(old);
        }
    }
    Ok(())
}

/// Method 1: pointers name QueueEntry links, not the enclosing objects.
pub mod linkage {
    use super::*;

    /// Validate both neighboring backlinks.
    ///
    /// # Safety
    /// Entry and its non-null neighbors must be live QueueEntry objects with
    /// no concurrent mutation. Null neighbor pointers are returned as errors.
    pub unsafe fn validate(entry: *mut QueueEntry) -> Result<(), QueueError> {
        // SAFETY: the unsafe entry caller guarantees live stationary aligned
        // heads/member objects, exclusive queue mutation and the real embedded
        // link offset (zero for linkage pointers). field handles the head sentinel
        // and rejects null; consistency checks run on caller-valid live neighbors.
        unsafe { super::validate(entry, entry, 0) }
    }

    /// Insert a detached entry at the front.
    ///
    /// # Safety
    /// Queue and entry must satisfy the module's lifetime, exclusivity and
    /// linkage invariants. Entry must not already be on any queue.
    pub unsafe fn enqueue_head(
        head: *mut QueueEntry,
        entry: *mut QueueEntry,
    ) -> Result<(), QueueError> {
        // SAFETY: the unsafe entry caller guarantees live stationary aligned
        // heads/member objects, exclusive queue mutation and the real embedded
        // link offset (zero for linkage pointers). field handles the head sentinel
        // and rejects null; consistency checks run on caller-valid live neighbors.
        unsafe { super::insert_after(head, entry, head, 0) }
    }

    /// Insert a detached entry at the back (`enqueue` in C).
    ///
    /// # Safety
    /// Same requirements as enqueue_head.
    pub unsafe fn enqueue_tail(
        head: *mut QueueEntry,
        entry: *mut QueueEntry,
    ) -> Result<(), QueueError> {
        // SAFETY: the unsafe entry caller guarantees live stationary aligned
        // heads/member objects, exclusive queue mutation and the real embedded
        // link offset (zero for linkage pointers). field handles the head sentinel
        // and rejects null; consistency checks run on caller-valid live neighbors.
        unsafe { super::insert_before(head, entry, head, 0) }
    }

    /// Insert entry after predecessor (`insque` in C).
    ///
    /// # Safety
    /// Entry is detached and predecessor belongs to a valid exclusively
    /// accessible linkage queue. All affected pointers must remain live.
    pub unsafe fn insert_after(
        entry: *mut QueueEntry,
        predecessor: *mut QueueEntry,
    ) -> Result<(), QueueError> {
        // SAFETY: the unsafe entry caller guarantees live stationary aligned
        // heads/member objects, exclusive queue mutation and the real embedded
        // link offset (zero for linkage pointers). field handles the head sentinel
        // and rejects null; consistency checks run on caller-valid live neighbors.
        unsafe { super::insert_after(predecessor, entry, predecessor, 0) }
    }

    /// Remove an entry, clearing both pointers (`remqueue`/`remque` in C).
    ///
    /// # Safety
    /// Entry is linked, is not the queue head, and its entire queue is live,
    /// stationary and exclusively accessible.
    pub unsafe fn remove(entry: *mut QueueEntry) -> Result<(), QueueError> {
        // A null sentinel cannot equal an actual head or entry; offset is zero.
        // SAFETY: the unsafe entry caller guarantees live stationary aligned
        // heads/member objects, exclusive queue mutation and the real embedded
        // link offset (zero for linkage pointers). field handles the head sentinel
        // and rejects null; consistency checks run on caller-valid live neighbors.
        unsafe { super::remove(ptr::null_mut(), entry, 0) }
    }

    /// Remove first entry; return null for an empty queue (`dequeue` in C).
    ///
    /// # Safety
    /// Head and linked entries must satisfy this module's invariants, and the
    /// entire queue must be exclusively accessible.
    pub unsafe fn dequeue_head(head: *mut QueueEntry) -> Result<*mut QueueEntry, QueueError> {
        // SAFETY: the unsafe entry caller guarantees live stationary aligned
        // heads/member objects, exclusive queue mutation and the real embedded
        // link offset (zero for linkage pointers). field handles the head sentinel
        // and rejects null; consistency checks run on caller-valid live neighbors.
        unsafe {
            let entry = first(head);
            if entry == head {
                return Ok(ptr::null_mut());
            }
            remove(entry)?;
            Ok(entry)
        }
    }

    /// Remove last entry; return null for an empty queue.
    ///
    /// # Safety
    /// Same requirements as dequeue_head.
    pub unsafe fn dequeue_tail(head: *mut QueueEntry) -> Result<*mut QueueEntry, QueueError> {
        // SAFETY: the unsafe entry caller guarantees live stationary aligned
        // heads/member objects, exclusive queue mutation and the real embedded
        // link offset (zero for linkage pointers). field handles the head sentinel
        // and rejects null; consistency checks run on caller-valid live neighbors.
        unsafe {
            let entry = last(head);
            if entry == head {
                return Ok(ptr::null_mut());
            }
            remove(entry)?;
            Ok(entry)
        }
    }

    /// Remove a linked entry and prepend it to head, including the same queue.
    ///
    /// # Safety
    /// Entry must be a non-head member of a valid linkage queue. Both queues
    /// must be live, stationary and exclusively accessible.
    pub unsafe fn requeue_head(
        head: *mut QueueEntry,
        entry: *mut QueueEntry,
    ) -> Result<(), QueueError> {
        if head == entry {
            return Err(QueueError::HeadIsElement);
        }
        // SAFETY: the unsafe entry caller guarantees live stationary aligned
        // heads/member objects, exclusive queue mutation and the real embedded
        // link offset (zero for linkage pointers). field handles the head sentinel
        // and rejects null; consistency checks run on caller-valid live neighbors.
        unsafe {
            validate(head)?;
            validate(entry)?;
            remove(entry)?;
            enqueue_head(head, entry)
        }
    }

    /// Remove a linked entry and append it to head, including the same queue.
    ///
    /// # Safety
    /// Same requirements as requeue_head.
    pub unsafe fn requeue_tail(
        head: *mut QueueEntry,
        entry: *mut QueueEntry,
    ) -> Result<(), QueueError> {
        if head == entry {
            return Err(QueueError::HeadIsElement);
        }
        // SAFETY: the unsafe entry caller guarantees live stationary aligned
        // heads/member objects, exclusive queue mutation and the real embedded
        // link offset (zero for linkage pointers). field handles the head sentinel
        // and rejects null; consistency checks run on caller-valid live neighbors.
        unsafe {
            validate(head)?;
            validate(entry)?;
            remove(entry)?;
            enqueue_tail(head, entry)
        }
    }

    /// Rebase old's contents onto new and reinitialize old (`movqueue`).
    /// Any previous contents of new are abandoned, as in C.
    ///
    /// # Safety
    /// Old is a valid linkage queue; new is a different live writable head.
    /// Every affected queue/entry is stationary and exclusively accessible.
    pub unsafe fn move_queue(old: *mut QueueEntry, new: *mut QueueEntry) -> Result<(), QueueError> {
        // SAFETY: the unsafe entry caller guarantees live stationary aligned
        // heads/member objects, exclusive queue mutation and the real embedded
        // link offset (zero for linkage pointers). field handles the head sentinel
        // and rejects null; consistency checks run on caller-valid live neighbors.
        unsafe { rebase(old, new, 0, true) }
    }

    /// Equivalent of `qe_element`: recover an enclosing object from its link.
    ///
    /// # Safety
    /// Link must be a field at offset within a live T object. It must not be
    /// a sentinel; offset must be the correct `offset_of!(T, field)` value.
    /// The pointer must retain provenance for the entire containing allocation.
    pub unsafe fn enclosing<T>(link: *mut QueueEntry, offset: usize) -> *mut T {
        // SAFETY: the caller guarantees link is the aligned embedded QueueEntry
        // at offset inside a live T allocation, so subtraction stays in that same
        // allocation and reconstructs the enclosing address without dereferencing.
        unsafe { link.cast::<u8>().sub(offset).cast::<T>() }
    }
}

/// Method 2: pointers name enclosing objects; offset identifies their link.
/// Use `core::mem::offset_of!(Type, field)` for each offset argument. The same
/// offset must be used for every operation on a particular queue.
pub mod elements {
    use super::*;

    /// Validate both neighbors of an object (or the queue head).
    ///
    /// # Safety
    /// Head/object/neighbors and offset must satisfy the module invariants.
    /// Each non-head pointer names a live object with QueueEntry at offset.
    pub unsafe fn validate(
        head: *mut QueueEntry,
        object: *mut QueueEntry,
        offset: usize,
    ) -> Result<(), QueueError> {
        // SAFETY: the unsafe entry caller guarantees live stationary aligned
        // heads/member objects, exclusive queue mutation and the real embedded
        // link offset (zero for linkage pointers). field handles the head sentinel
        // and rejects null; consistency checks run on caller-valid live neighbors.
        unsafe { super::validate(head, object, offset) }
    }

    /// Return the object's link, special-casing the sentinel (`queue_field`).
    ///
    /// # Safety
    /// Object is a live containing object with a QueueEntry at offset, or head.
    pub unsafe fn field(
        head: *mut QueueEntry,
        object: *mut QueueEntry,
        offset: usize,
    ) -> Result<*mut QueueEntry, QueueError> {
        // SAFETY: the unsafe entry caller guarantees live stationary aligned
        // heads/member objects, exclusive queue mutation and the real embedded
        // link offset (zero for linkage pointers). field handles the head sentinel
        // and rejects null; consistency checks run on caller-valid live neighbors.
        unsafe { super::field(head, object, offset) }
    }

    /// Insert object before current, which may be head (`queue_insert_before`).
    ///
    /// # Safety
    /// Object is detached, current belongs to head, and offset is correct.
    /// Entire affected queue and object are live and exclusively accessible.
    pub unsafe fn insert_before(
        head: *mut QueueEntry,
        object: *mut QueueEntry,
        current: *mut QueueEntry,
        offset: usize,
    ) -> Result<(), QueueError> {
        // SAFETY: the unsafe entry caller guarantees live stationary aligned
        // heads/member objects, exclusive queue mutation and the real embedded
        // link offset (zero for linkage pointers). field handles the head sentinel
        // and rejects null; consistency checks run on caller-valid live neighbors.
        unsafe { super::insert_before(head, object, current, offset) }
    }

    /// Insert object after current, which may be head (`queue_insert_after`).
    ///
    /// # Safety
    /// Same requirements as insert_before.
    pub unsafe fn insert_after(
        head: *mut QueueEntry,
        object: *mut QueueEntry,
        current: *mut QueueEntry,
        offset: usize,
    ) -> Result<(), QueueError> {
        // SAFETY: the unsafe entry caller guarantees live stationary aligned
        // heads/member objects, exclusive queue mutation and the real embedded
        // link offset (zero for linkage pointers). field handles the head sentinel
        // and rejects null; consistency checks run on caller-valid live neighbors.
        unsafe { super::insert_after(head, object, current, offset) }
    }

    /// Append object (`queue_enter`), retaining the compiler publication fence.
    ///
    /// # Safety
    /// Same requirements as insert_before, with a valid head.
    pub unsafe fn enter(
        head: *mut QueueEntry,
        object: *mut QueueEntry,
        offset: usize,
    ) -> Result<(), QueueError> {
        // SAFETY: the unsafe entry caller guarantees live stationary aligned
        // heads/member objects, exclusive queue mutation and the real embedded
        // link offset (zero for linkage pointers). field handles the head sentinel
        // and rejects null; consistency checks run on caller-valid live neighbors.
        unsafe { insert_before(head, object, head, offset) }
    }

    /// Prepend object (`queue_enter_first`).
    ///
    /// # Safety
    /// Same requirements as enter.
    pub unsafe fn enter_first(
        head: *mut QueueEntry,
        object: *mut QueueEntry,
        offset: usize,
    ) -> Result<(), QueueError> {
        // SAFETY: the unsafe entry caller guarantees live stationary aligned
        // heads/member objects, exclusive queue mutation and the real embedded
        // link offset (zero for linkage pointers). field handles the head sentinel
        // and rejects null; consistency checks run on caller-valid live neighbors.
        unsafe { insert_after(head, object, head, offset) }
    }

    /// Remove object, retaining the compiler fence and null-link cleanup.
    ///
    /// # Safety
    /// Object belongs to head, is not the head, and offset is correct. Every
    /// affected object/head is live, stationary and exclusively accessible.
    pub unsafe fn remove(
        head: *mut QueueEntry,
        object: *mut QueueEntry,
        offset: usize,
    ) -> Result<(), QueueError> {
        // SAFETY: the unsafe entry caller guarantees live stationary aligned
        // heads/member objects, exclusive queue mutation and the real embedded
        // link offset (zero for linkage pointers). field handles the head sentinel
        // and rejects null; consistency checks run on caller-valid live neighbors.
        unsafe { super::remove(head, object, offset) }
    }

    /// Remove first object. Unlike method 1, empty returns head, not null.
    ///
    /// # Safety
    /// Head, objects and offset satisfy this module's invariants; exclusive
    /// access to the entire queue is required.
    pub unsafe fn remove_first(
        head: *mut QueueEntry,
        offset: usize,
    ) -> Result<*mut QueueEntry, QueueError> {
        // SAFETY: the unsafe entry caller guarantees live stationary aligned
        // heads/member objects, exclusive queue mutation and the real embedded
        // link offset (zero for linkage pointers). field handles the head sentinel
        // and rejects null; consistency checks run on caller-valid live neighbors.
        unsafe {
            let object = first(head);
            if object != head {
                remove(head, object, offset)?;
            }
            Ok(object)
        }
    }

    /// Remove last object. Empty returns head, not null.
    ///
    /// # Safety
    /// Same requirements as remove_first.
    pub unsafe fn remove_last(
        head: *mut QueueEntry,
        offset: usize,
    ) -> Result<*mut QueueEntry, QueueError> {
        // SAFETY: the unsafe entry caller guarantees live stationary aligned
        // heads/member objects, exclusive queue mutation and the real embedded
        // link offset (zero for linkage pointers). field handles the head sentinel
        // and rejects null; consistency checks run on caller-valid live neighbors.
        unsafe {
            let object = last(head);
            if object != head {
                remove(head, object, offset)?;
            }
            Ok(object)
        }
    }

    /// Rebase old onto new (`queue_new_head`). Does NOT reinitialize old.
    /// Old is stale after a nonempty transfer and must not be traversed; this
    /// differs from `movqueue` and intentionally preserves the source macro.
    ///
    /// # Safety
    /// Old is a valid element queue, new is a distinct writable head, offset
    /// is correct, and the entire affected memory is exclusively accessible.
    pub unsafe fn new_head(
        old: *mut QueueEntry,
        new: *mut QueueEntry,
        offset: usize,
    ) -> Result<(), QueueError> {
        // SAFETY: the unsafe entry caller guarantees live stationary aligned
        // heads/member objects, exclusive queue mutation and the real embedded
        // link offset (zero for linkage pointers). field handles the head sentinel
        // and rejects null; consistency checks run on caller-valid live neighbors.
        unsafe { rebase(old, new, offset, false) }
    }

    /// Rebase a nonempty source (`queue_assign`). Source is left stale.
    /// Unlike upstream's undefined empty-source use, return EmptySource.
    ///
    /// # Safety
    /// Same requirements as new_head.
    pub unsafe fn assign(
        to: *mut QueueEntry,
        from: *mut QueueEntry,
        offset: usize,
    ) -> Result<(), QueueError> {
        // SAFETY: the unsafe entry caller guarantees live stationary aligned
        // heads/member objects, exclusive queue mutation and the real embedded
        // link offset (zero for linkage pointers). field handles the head sentinel
        // and rejects null; consistency checks run on caller-valid live neighbors.
        unsafe {
            if is_empty(from) {
                return Err(QueueError::EmptySource);
            }
            new_head(from, to, offset)
        }
    }
}

/// Deletion-tolerant raw cursor for either linkage convention. `next` captures
/// the following pointer before returning the current pointer; callers may
/// remove/free the returned entry, but not the captured following one.
///
/// This deliberately does not implement safe Iterator: no Rust lifetime can
/// prove the external C queue's storage and synchronization obligations.
pub struct Cursor {
    head: *mut QueueEntry,
    next: *mut QueueEntry,
    offset: usize,
    reverse: bool,
}

impl Cursor {
    /// Start a forward or reverse walk. offset is zero for method 1.
    ///
    /// # Safety
    /// Head is live and initialized. All reachable objects satisfy the selected
    /// layout's invariants and remain live until visited or the cursor dropped.
    pub unsafe fn new(head: *mut QueueEntry, offset: usize, reverse: bool) -> Self {
        // SAFETY: the cursor caller keeps the head/cached successor and their
        // embedded fields live and serialized; offset is the actual link offset.
        // The sentinel is tested before an element access, and returned elements
        // may be removed only after the cursor has saved the next link.
        let next = unsafe {
            if reverse {
                last(head)
            } else {
                first(head)
            }
        };
        Self {
            head,
            next,
            offset,
            reverse,
        }
    }

    /// Return the next object, or None at head.
    ///
    /// # Safety
    /// Current head and captured next object remain live and stationary. Caller
    /// prevents concurrent mutation, and must not remove a not-yet-visited node.
    pub unsafe fn next(&mut self) -> Result<Option<*mut QueueEntry>, QueueError> {
        if self.next == self.head {
            return Ok(None);
        }
        let object = self.next;
        // SAFETY: the cursor caller keeps the head/cached successor and their
        // embedded fields live and serialized; offset is the actual link offset.
        // The sentinel is tested before an element access, and returned elements
        // may be removed only after the cursor has saved the next link.
        unsafe {
            let link = field(self.head, object, self.offset)?;
            self.next = if self.reverse {
                (*link).prev
            } else {
                (*link).next
            };
        }
        Ok(Some(object))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn abi_and_linkage_operations() {
        assert_eq!(
            core::mem::size_of::<QueueEntry>(),
            2 * core::mem::size_of::<usize>()
        );
        assert_eq!(core::mem::offset_of!(QueueEntry, next), 0);
        assert_eq!(
            core::mem::offset_of!(QueueEntry, prev),
            core::mem::size_of::<usize>()
        );
        let mut h = QueueEntry::detached();
        let mut other = QueueEntry::detached();
        let mut a = QueueEntry::detached();
        let mut b = QueueEntry::detached();
        let mut c = QueueEntry::detached();
        unsafe {
            initialize(ptr::addr_of_mut!(h));
            initialize(ptr::addr_of_mut!(other));
            assert!(linkage::dequeue_head(ptr::addr_of_mut!(h))
                .unwrap()
                .is_null());
            linkage::enqueue_tail(ptr::addr_of_mut!(h), ptr::addr_of_mut!(a)).unwrap();
            linkage::enqueue_head(ptr::addr_of_mut!(h), ptr::addr_of_mut!(b)).unwrap();
            linkage::insert_after(ptr::addr_of_mut!(c), ptr::addr_of_mut!(b)).unwrap();
            assert_eq!(first(ptr::addr_of!(h)), ptr::addr_of_mut!(b) as *mut _);
            assert_eq!(last(ptr::addr_of!(h)), ptr::addr_of_mut!(a) as *mut _);
            linkage::requeue_tail(ptr::addr_of_mut!(h), ptr::addr_of_mut!(b)).unwrap();
            linkage::requeue_head(ptr::addr_of_mut!(h), ptr::addr_of_mut!(a)).unwrap();
            assert_eq!(first(ptr::addr_of!(h)), ptr::addr_of_mut!(a) as *mut _);
            linkage::move_queue(ptr::addr_of_mut!(h), ptr::addr_of_mut!(other)).unwrap();
            assert!(is_empty(ptr::addr_of!(h)));
            let mut cursor = Cursor::new(ptr::addr_of_mut!(other), 0, false);
            for expected in [
                ptr::addr_of_mut!(a) as *mut _,
                ptr::addr_of_mut!(c) as *mut _,
                ptr::addr_of_mut!(b) as *mut _,
            ] {
                let actual = cursor.next().unwrap().unwrap();
                assert_eq!(actual, expected);
                linkage::remove(actual).unwrap();
                assert!((*actual).next.is_null() && (*actual).prev.is_null());
            }
            assert!(cursor.next().unwrap().is_none());
            assert!(is_empty(ptr::addr_of!(other)));
            linkage::move_queue(ptr::addr_of_mut!(h), ptr::addr_of_mut!(other)).unwrap();
            assert!(is_empty(ptr::addr_of!(other)));
        }
    }

    #[repr(C)]
    struct Object {
        id: u64,
        first_link: QueueEntry,
        padding: u32,
        second_link: QueueEntry,
    }

    impl Object {
        fn new(id: u64) -> Self {
            Self {
                id,
                first_link: QueueEntry::detached(),
                padding: 0,
                second_link: QueueEntry::detached(),
            }
        }
    }

    #[test]
    fn element_links_use_container_addresses_and_support_multiple_memberships() {
        let mut h = QueueEntry::detached();
        let mut h2 = QueueEntry::detached();
        let mut moved = QueueEntry::detached();
        let mut a = Object::new(10);
        let mut b = Object::new(20);
        let mut c = Object::new(30);
        let p1 = core::mem::offset_of!(Object, first_link);
        let p2 = core::mem::offset_of!(Object, second_link);
        let ap = ptr::addr_of_mut!(a).cast::<QueueEntry>();
        let bp = ptr::addr_of_mut!(b).cast::<QueueEntry>();
        let cp = ptr::addr_of_mut!(c).cast::<QueueEntry>();
        unsafe {
            initialize(ptr::addr_of_mut!(h));
            initialize(ptr::addr_of_mut!(h2));
            assert_eq!(
                elements::remove_first(ptr::addr_of_mut!(h), p1).unwrap(),
                ptr::addr_of_mut!(h) as *mut _
            );
            assert_eq!(
                linkage::enclosing::<Object>(ptr::addr_of_mut!(a.first_link), p1),
                ap.cast::<Object>()
            );
            elements::enter(ptr::addr_of_mut!(h), ap, p1).unwrap();
            elements::enter_first(ptr::addr_of_mut!(h), bp, p1).unwrap();
            elements::insert_before(ptr::addr_of_mut!(h), cp, ap, p1).unwrap();
            elements::enter(ptr::addr_of_mut!(h2), ap, p2).unwrap();
            elements::enter(ptr::addr_of_mut!(h2), cp, p2).unwrap();
            assert_eq!(first(ptr::addr_of!(h)), bp);
            assert_eq!(
                elements::field(ptr::addr_of_mut!(h), ap, p1).unwrap(),
                ptr::addr_of_mut!(a.first_link) as *mut _
            );
            elements::new_head(ptr::addr_of_mut!(h), ptr::addr_of_mut!(moved), p1).unwrap();
            // Old head remains stale: C queue_new_head does not reset it.
            assert_eq!(h.next, bp);
            initialize(ptr::addr_of_mut!(h));
            elements::validate(ptr::addr_of_mut!(moved), ap, p1).unwrap();
            assert_eq!(
                elements::remove_last(ptr::addr_of_mut!(moved), p1).unwrap(),
                ap
            );
            assert_eq!(
                elements::remove_first(ptr::addr_of_mut!(moved), p1).unwrap(),
                bp
            );
            assert_eq!(
                elements::remove_first(ptr::addr_of_mut!(moved), p1).unwrap(),
                cp
            );
            assert_eq!(
                elements::remove_first(ptr::addr_of_mut!(moved), p1).unwrap(),
                ptr::addr_of_mut!(moved) as *mut _
            );
            let mut cursor = Cursor::new(ptr::addr_of_mut!(h2), p2, true);
            assert_eq!(cursor.next().unwrap(), Some(cp));
            assert_eq!(cursor.next().unwrap(), Some(ap));
            assert_eq!(cursor.next().unwrap(), None);
            assert_eq!(
                elements::assign(ptr::addr_of_mut!(h), ptr::addr_of_mut!(moved), p1),
                Err(QueueError::EmptySource)
            );
            elements::assign(ptr::addr_of_mut!(h), ptr::addr_of_mut!(h2), p2).unwrap();
            initialize(ptr::addr_of_mut!(h2));
            assert_eq!(
                elements::remove_first(ptr::addr_of_mut!(h), p2).unwrap(),
                ap
            );
            assert_eq!(elements::remove_last(ptr::addr_of_mut!(h), p2).unwrap(), cp);
            assert!(is_empty(ptr::addr_of!(h)));
        }
    }

    #[test]
    fn rejects_inconsistent_live_links_before_mutation() {
        let mut h = QueueEntry::detached();
        let mut a = QueueEntry::detached();
        unsafe {
            initialize(ptr::addr_of_mut!(h));
            assert_eq!(
                linkage::validate(ptr::addr_of_mut!(a)),
                Err(QueueError::NullLink)
            );
            linkage::enqueue_head(ptr::addr_of_mut!(h), ptr::addr_of_mut!(a)).unwrap();
            (*ptr::addr_of_mut!(a)).prev = ptr::addr_of_mut!(a);
            assert_eq!(
                linkage::validate(ptr::addr_of_mut!(h)),
                Err(QueueError::InconsistentLink)
            );
            assert_eq!(
                linkage::remove(ptr::addr_of_mut!(a)),
                Err(QueueError::InconsistentLink)
            );
            assert_eq!(h.next, ptr::addr_of_mut!(a) as *mut _);
        }
    }
}
