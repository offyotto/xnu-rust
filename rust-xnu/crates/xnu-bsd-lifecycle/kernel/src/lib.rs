//! Standalone codegen/link test fixture, NOT the production aggregate archive.
#![no_std]
pub use xnu_bsd_lifecycle::*;
extern "C" { fn panic(format: *const core::ffi::c_char, ...) -> !; }
#[panic_handler]
fn panic_handler(_: &core::panic::PanicInfo<'_>) -> ! {
    unsafe { panic(b"Rust BSD lifecycle invariant failed\0".as_ptr().cast()) }
}
