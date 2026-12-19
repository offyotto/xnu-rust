//! `NOTFB31` legacy `quehead` helpers, including their unusual detach behavior.
use super::*;

#[repr(C)]
pub struct QueHead {
    pub next: *mut QueHead,
    pub previous: *mut QueHead,
}
impl QueHead {
    pub const fn uninitialized() -> Self {
        Self {
            next: ptr::null_mut(),
            previous: ptr::null_mut(),
        }
    }
}
/// Make an empty circular list at a stationary address.
/// # Safety
/// Head must be live/aligned and exclusively accessible. Prior links are invalid.
pub unsafe fn init(head: *mut QueHead) {
    // SAFETY: the caller guarantees head is live, aligned, stationary and
    // exclusively writable per the module contract; initialization writes only
    // its own fields and installs pointers back into this same live head.
    unsafe {
        (*head).next = head;
        (*head).previous = head;
    }
}
/// # Safety
/// Element and any nonnull next node must be live, aligned and serialized.
pub unsafe fn check_next(element: *mut QueHead) -> Result<(), LinkError> {
    // SAFETY: the module contract requires live aligned head/member links
    // and serialized access, supplied by the unsafe caller; insertion/removal
    // uses only those member links and updates their reciprocal pointers.
    unsafe {
        let next = (*element).next;
        if !next.is_null() && (*next).previous != element {
            Err(LinkError::Next)
        } else {
            Ok(())
        }
    }
}
/// # Safety
/// Element and any nonnull previous node must be live, aligned and serialized.
pub unsafe fn check_previous(element: *mut QueHead) -> Result<(), LinkError> {
    // SAFETY: the module contract requires live aligned head/member links
    // and serialized access, supplied by the unsafe caller; insertion/removal
    // uses only those member links and updates their reciprocal pointers.
    unsafe {
        let prev = (*element).previous;
        if !prev.is_null() && (*prev).next != element {
            Err(LinkError::Previous)
        } else {
            Ok(())
        }
    }
}
/// Equivalent to `insque(element, anchor)`.
/// # Safety
/// All nodes stay live/stationary, initialized and serialized. Element is
/// detached/exclusively owned; anchor is linked and its next pointer is nonnull.
pub unsafe fn insert_after(anchor: *mut QueHead, element: *mut QueHead) -> Result<(), LinkError> {
    // SAFETY: the module contract requires live aligned head/member links
    // and serialized access, supplied by the unsafe caller; insertion/removal
    // uses only those member links and updates their reciprocal pointers.
    unsafe {
        check_next(anchor)?;
        (*element).next = (*anchor).next;
        (*element).previous = anchor;
        (*anchor).next = element;
        (*(*element).next).previous = element;
        Ok(())
    }
}
/// Equivalent to `remque`: clears previous ONLY; next remains stale.
/// # Safety
/// Element is linked with nonnull live neighbors. All storage stays stationary,
/// aligned and serialized; no references may alias the changed fields.
pub unsafe fn remove(element: *mut QueHead) -> Result<(), LinkError> {
    // SAFETY: the module contract requires live aligned head/member links
    // and serialized access, supplied by the unsafe caller; insertion/removal
    // uses only those member links and updates their reciprocal pointers.
    unsafe {
        check_next(element)?;
        check_previous(element)?;
        (*(*element).next).previous = (*element).previous;
        (*(*element).previous).next = (*element).next;
        (*element).previous = ptr::null_mut();
        Ok(())
    }
}
