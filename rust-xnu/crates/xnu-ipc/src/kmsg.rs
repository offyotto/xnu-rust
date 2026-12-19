// Copyright (c) 2000-2020 Apple Inc. All rights reserved.
// Derived from osfmk/ipc/ipc_kmsg.c; see LICENSES and APPLE_LICENSE.

//! QoS propagation for already-authorized, locked kernel-message queues.
//! Does not parse a message, manipulate a right, sign/validate contents, or
//! change a scheduler priority itself. The returned booleans retain the native
//! mqueue caller's meaning: did this operation adjust the head's override?

/// Native queue boundary, or an independent safe queue model. Production
/// implementations preserve the original queue lock and kmsg lifetime rules.
pub trait Queue {
    type Message: Copy + Eq;
    /// Append a detached message. True only for empty -> nonempty transition.
    fn enqueue(&mut self, message: Self::Message) -> bool;
    /// First message in a queue known to be nonempty.
    fn first(&self) -> Self::Message;
    /// Previous message in the circular ring, including tail from first.
    fn previous(&self, message: Self::Message) -> Self::Message;
    fn qos(&self, message: Self::Message) -> u8;
    fn set_qos(&mut self, message: Self::Message, qos: u8);
}

/// Append and propagate a higher override backwards toward the head.
/// Caller owns detached message and holds the queue's native lock throughout.
pub fn enqueue_qos<Q: Queue>(queue: &mut Q, message: Q::Message) -> bool {
    let override_qos = queue.qos(message);
    if queue.enqueue(message) {
        return true;
    }
    let mut previous = queue.previous(message);
    while previous != message {
        if override_qos <= queue.qos(previous) {
            return false;
        }
        queue.set_qos(previous, override_qos);
        previous = queue.previous(previous);
    }
    true
}

/// Raise a member's override and predecessors until no further raise is needed.
/// `message` is a member of this nonempty queue; native lock held throughout.
pub fn override_qos<Q: Queue>(queue: &mut Q, message: Q::Message, qos: u8) -> bool {
    let first = queue.first();
    let mut current = message;
    while qos > queue.qos(current) {
        queue.set_qos(current, qos);
        if current == first {
            return true;
        }
        current = queue.previous(current);
    }
    false
}
