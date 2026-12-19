//! BSD lifecycle algorithms entered by opt-in production C gates.
//! Kernel objects are opaque. The native bridge retains structure layout,
//! locking primitives, configuration policy and lifecycle ownership.
#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]

pub mod transition;

pub mod fork;

pub mod wait4;
