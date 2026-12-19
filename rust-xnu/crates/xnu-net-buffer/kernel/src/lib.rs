//! Target-link probe, not a complete kernel runtime. The final combined kernel
//! must use one shared panic handler rather than combine leaf probe runtimes.
#![no_std]
pub use xnu_net_buffer::*;
extern "C" {
    fn panic(fmt: *const core::ffi::c_char, ...) -> !;
}
#[panic_handler]
fn failed(_: &core::panic::PanicInfo<'_>) -> ! {
    // SAFETY: NUL-terminated format without conversion fields; native panic
    // does not return. Rust never unwinds across the C boundary.
    unsafe { panic(c"Rust network buffer invariant failed".as_ptr()) }
}
