//! Allocation-free counterparts of the five queue families in `bsd/sys/queue.h`.
//!
//! These are intrusive raw-pointer primitives, not owning collections. They do
//! not allocate, synchronize, pin objects, or extend lifetimes. Every operation
//! that reads or changes linkage is unsafe. Keep all participating heads and
//! nodes at fixed addresses, retain their storage, and serialize access. Use a
//! distinct adapter for each embedded linkage. See each module's safety contract.
//!
//! `queue-debug` records two Rust caller locations on tail-queue heads/entries
//! and poisons precisely the fields poisoned by `QUEUE_MACRO_DEBUG`. Debug trace
//! metadata is Rust-native, **not** the C debug ABI. Nondebug layouts are `repr(C)`.
//!
//! # Example
//!
//! ```
//! use core::mem::offset_of;
//! use xnu_bsd_queue::{slist, SingleAdapter, SingleEntry};
//! #[repr(C)]
//! struct Job { value: u32, pending: SingleEntry<Job> }
//! struct Pending;
//! // SAFETY: this is the actual offset of a properly aligned SingleEntry<Job>.
//! unsafe impl SingleAdapter for Pending {
//!     type Node = Job;
//!     const OFFSET: usize = offset_of!(Job, pending);
//! }
//! let mut head = slist::Head::new();
//! let mut job = Job { value: 7, pending: SingleEntry::new() };
//! let head_ptr = &raw mut head;
//! let job_ptr = &raw mut job;
//! // SAFETY: these local objects stay live and stationary until unlinked,
//! // no concurrent access or conflicting references exist, and job is detached.
//! unsafe {
//!     slist::insert_head::<Pending>(head_ptr, job_ptr);
//!     assert_eq!((*head_ptr).first, job_ptr);
//!     assert_eq!(slist::remove_head::<Pending>(head_ptr), job_ptr);
//!     assert!((*head_ptr).is_empty());
//! }
//! ```
#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]

use core::{marker::PhantomData, ptr};

/// A valid-address structural check failed. This does not validate addresses.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LinkError {
    /// The first entry does not refer back to the head.
    Head,
    /// The following entry does not refer back to the current entry.
    Next,
    /// The previous entry/slot does not refer to the current entry.
    Previous,
    /// A requested item was not found in a singly-linked queue.
    NotFound,
    /// A transfer tried to use the same source and destination head.
    SameHead,
}

/// An initialized singly-linked entry, shared by SLIST and STAILQ.
#[repr(C)]
pub struct SingleEntry<T> {
    pub next: *mut T,
}
impl<T> SingleEntry<T> {
    pub const fn new() -> Self {
        Self {
            next: ptr::null_mut(),
        }
    }
}
impl<T> Default for SingleEntry<T> {
    fn default() -> Self {
        Self::new()
    }
}

/// LIST entry: the previous pointer addresses the slot containing this node.
#[repr(C)]
pub struct ListEntry<T> {
    pub next: *mut T,
    pub previous: *mut *mut T,
}
impl<T> ListEntry<T> {
    pub const fn new() -> Self {
        Self {
            next: ptr::null_mut(),
            previous: ptr::null_mut(),
        }
    }
}
impl<T> Default for ListEntry<T> {
    fn default() -> Self {
        Self::new()
    }
}

/// Two recent Rust source locations, replacing C's `qm_trace` under queue-debug.
#[cfg(feature = "queue-debug")]
#[derive(Clone, Copy, Debug, Default)]
pub struct Trace {
    pub last: Option<&'static core::panic::Location<'static>>,
    pub previous: Option<&'static core::panic::Location<'static>>,
}
#[cfg(feature = "queue-debug")]
impl Trace {
    const fn new() -> Self {
        Self {
            last: None,
            previous: None,
        }
    }
    #[track_caller]
    fn record(&mut self) {
        self.previous = self.last;
        self.last = Some(core::panic::Location::caller());
    }
}

/// TAILQ entry; the debug feature adds Rust-native trace metadata.
#[repr(C)]
pub struct TailEntry<T> {
    pub next: *mut T,
    pub previous: *mut *mut T,
    #[cfg(feature = "queue-debug")]
    pub trace: Trace,
}
impl<T> TailEntry<T> {
    pub const fn new() -> Self {
        Self {
            next: ptr::null_mut(),
            previous: ptr::null_mut(),
            #[cfg(feature = "queue-debug")]
            trace: Trace::new(),
        }
    }
}
impl<T> Default for TailEntry<T> {
    fn default() -> Self {
        Self::new()
    }
}

/// CIRCLEQ entry: both pointers address nodes or the owning head's sentinel.
#[repr(C)]
pub struct CircleEntry<T> {
    pub next: *mut T,
    pub previous: *mut T,
}
impl<T> CircleEntry<T> {
    pub const fn new() -> Self {
        Self {
            next: ptr::null_mut(),
            previous: ptr::null_mut(),
        }
    }
}
impl<T> Default for CircleEntry<T> {
    fn default() -> Self {
        Self::new()
    }
}

macro_rules! adapter {
    ($name:ident, $entry:ident) => {
        /// Describes one embedded link field in a stationary node.
        ///
        /// # Safety
        /// OFFSET must be the actual byte offset of an initialized entry of the
        /// specified type inside Node. It must be properly aligned, exclusively
        /// used by this membership, and in the same allocated object as Node.
        /// Any overridden entry method must return exactly that embedded field.
        pub unsafe trait $name {
            type Node;
            const OFFSET: usize;
            /// Recover the embedded entry without creating references.
            ///
            /// # Safety
            /// Node must point to live storage satisfying the adapter contract.
            unsafe fn entry(node: *mut Self::Node) -> *mut $entry<Self::Node> {
                // SAFETY: the unsafe Adapter implementation guarantees OFFSET is the
                // aligned embedded entry inside this same allocation; the caller guarantees
                // node is live, so this byte offset never leaves its allocated object.
                unsafe { node.cast::<u8>().add(Self::OFFSET).cast() }
            }
        }
    };
}
adapter!(SingleAdapter, SingleEntry);
adapter!(ListAdapter, ListEntry);
adapter!(TailAdapter, TailEntry);
adapter!(CircleAdapter, CircleEntry);

#[cfg(feature = "queue-debug")]
fn poisoned<T>() -> *mut T {
    ptr::without_provenance_mut(usize::MAX)
}

/// CIRCLEQ: legacy head-sentinel circular queues.
pub mod circleq;
/// Historical `NOTFB31` quehead, insque and remque primitives.
pub mod legacy;
/// LIST: constant-time removal with pointer-to-pointer previous links.
pub mod list;
/// SLIST: one head pointer, linear arbitrary removal.
pub mod slist;
/// STAILQ: singly-linked FIFO with an address-of-tail-next head field.
pub mod stailq;
/// TAILQ: bidirectional traversal, FIFO insertion and constant-time removal.
pub mod tailq;
