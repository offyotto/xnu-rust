//! IOKit lifetime and property-matching control flow, with existing C++ ABI
//! adapters in `OSObject.cpp` and `IOService.cpp` under XNU_RUST_IOKIT_RUNTIME.
//!
//! This is not a replacement C++ object model. Rust never reads a vtable or
//! allocates/frees a C++ object. Kernel panic and virtual free stay with the
//! callers; all foreign callbacks must be non-unwinding. See README for gates.
#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]

pub mod matching;
pub mod object;
