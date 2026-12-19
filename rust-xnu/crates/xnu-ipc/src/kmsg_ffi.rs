//! Native kmsg queue bridge. Only the separately asserted two-pointer link ABI
//! crosses as a Rust type. Kmsg layout, QoS location, enclosing-object offsets,
//! native trap and all locks remain on the C side.

use crate::{
    circle::{self, QueueEntry},
    kmsg::{self, Queue},
};
use core::ffi::c_void;

unsafe extern "C" {
    fn xnu_ipc_kmsg_enqueue_native(queue: *mut c_void, message: *mut c_void) -> bool;
    fn xnu_ipc_kmsg_first_native(queue: *mut c_void) -> *mut c_void;
    fn xnu_ipc_kmsg_previous_native(message: *mut c_void) -> *mut c_void;
    fn xnu_ipc_kmsg_qos_native(message: *mut c_void) -> u8;
    fn xnu_ipc_kmsg_set_qos_native(message: *mut c_void, qos: u8);
}
struct NativeQueue(*mut c_void);
impl Queue for NativeQueue {
    type Message = *mut c_void;
    fn enqueue(&mut self, message: Self::Message) -> bool {
        // SAFETY: NativeQueue is private to unsafe exports; their native callers
        // supply live locked queues and messages, and the kmsg algorithm traverses
        // only that membership. The C adapters own layout access and do not unwind.
        unsafe { xnu_ipc_kmsg_enqueue_native(self.0, message) }
    }
    fn first(&self) -> Self::Message {
        // SAFETY: NativeQueue is private to unsafe exports; their native callers
        // supply live locked queues and messages, and the kmsg algorithm traverses
        // only that membership. The C adapters own layout access and do not unwind.
        unsafe { xnu_ipc_kmsg_first_native(self.0) }
    }
    fn previous(&self, message: Self::Message) -> Self::Message {
        // SAFETY: NativeQueue is private to unsafe exports; their native callers
        // supply live locked queues and messages, and the kmsg algorithm traverses
        // only that membership. The C adapters own layout access and do not unwind.
        unsafe { xnu_ipc_kmsg_previous_native(message) }
    }
    fn qos(&self, message: Self::Message) -> u8 {
        // SAFETY: NativeQueue is private to unsafe exports; their native callers
        // supply live locked queues and messages, and the kmsg algorithm traverses
        // only that membership. The C adapters own layout access and do not unwind.
        unsafe { xnu_ipc_kmsg_qos_native(message) }
    }
    fn set_qos(&mut self, message: Self::Message, qos: u8) {
        // SAFETY: NativeQueue is private to unsafe exports; their native callers
        // supply live locked queues and messages, and the kmsg algorithm traverses
        // only that membership. The C adapters own layout access and do not unwind.
        unsafe { xnu_ipc_kmsg_set_qos_native(message, qos) }
    }
}

/// # Safety
/// Head and detached entry satisfy `circle::enqueue_tail` safety contract.
/// The native wrapper must trap a negative result, never continue silently.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xnu_rs_ipc_circle_enqueue(
    head: *mut *mut QueueEntry,
    entry: *mut QueueEntry,
) -> i32 {
    // SAFETY: the unsafe caller guarantees live aligned stationary ring
    // heads/nodes with serialized access and exclusive link membership;
    // the two-pointer QueueEntry ABI is compile-time checked, and null/empty
    // cases are handled before traversal; consistency tests cannot validate
    // dangling addresses.
    match unsafe { circle::enqueue_tail(head, entry) } {
        Ok(empty) => i32::from(empty),
        Err(_) => -1,
    }
}
/// # Safety
/// Head/member satisfy `circle::dequeue` safety contract; negative result traps.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xnu_rs_ipc_circle_dequeue(
    head: *mut *mut QueueEntry,
    entry: *mut QueueEntry,
) -> i32 {
    // SAFETY: the unsafe caller guarantees live aligned stationary ring
    // heads/nodes with serialized access and exclusive link membership;
    // the two-pointer QueueEntry ABI is compile-time checked, and null/empty
    // cases are handled before traversal; consistency tests cannot validate
    // dangling addresses.
    match unsafe { circle::dequeue(head, entry) } {
        Ok(()) => 0,
        Err(_) => -1,
    }
}
/// # Safety
/// Heads/disjoint rings satisfy `circle::concat_tail`; negative result traps.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xnu_rs_ipc_circle_concat(
    destination: *mut *mut QueueEntry,
    source: *mut *mut QueueEntry,
) -> i32 {
    // SAFETY: the unsafe caller guarantees live aligned stationary ring
    // heads/nodes with serialized access and exclusive link membership;
    // the two-pointer QueueEntry ABI is compile-time checked, and null/empty
    // cases are handled before traversal; consistency tests cannot validate
    // dangling addresses.
    match unsafe { circle::concat_tail(destination, source) } {
        Ok(empty) => i32::from(empty),
        Err(_) => -1,
    }
}
/// # Safety
/// Live queue locked as in ipc_kmsg_enqueue_qos, detached authorized message.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xnu_rs_ipc_kmsg_enqueue_qos(
    queue: *mut c_void,
    message: *mut c_void,
) -> bool {
    kmsg::enqueue_qos(&mut NativeQueue(queue), message)
}
/// # Safety
/// Live nonempty locked queue, message is a member, no concurrent mutation.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xnu_rs_ipc_kmsg_override_qos(
    queue: *mut c_void,
    message: *mut c_void,
    qos: u8,
) -> bool {
    kmsg::override_qos(&mut NativeQueue(queue), message, qos)
}
