//! Scheduler mechanisms connected to existing XNU entry points.
//!
//! No allocator, locks, CPU selection, sleep emulation or implicit thread
//! ownership is supplied. The production C adapter retains original thread
//! lifetime, pset lock, splsched, policy dispatch, clock, assertion and trap
//! boundaries. See the crate README for the intentionally incomplete domain.
#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]

#[cfg(feature = "kernel-abi")]
pub mod abi;
pub mod accounting;
pub mod clutch;
pub mod run_queue;

#[cfg(all(feature = "kernel-abi", not(target_pointer_width = "64")))]
compile_error!("The current scheduler C bridge is LP64 only; original 32-bit C remains active");
#[cfg(all(feature = "kernel-abi", target_endian = "big"))]
compile_error!("The current scheduler C bridge has only little-endian ABI evidence");

#[cfg(feature = "kernel-abi")]
pub mod wait;
