//! Platform boot-input algorithms. The native caller owns boot storage and all
//! SecureDT validation; this crate never changes firmware/protection policy.
#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]

pub mod ffi;
pub mod parse;
