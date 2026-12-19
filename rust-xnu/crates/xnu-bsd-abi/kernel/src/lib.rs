//! Candidate kernel archive. The whole-kernel build must ultimately provide one
//! common panic runtime instead of combining multiple leaf panic handlers.
#![no_std]
pub use xnu_bsd_abi::*;

unsafe extern "C" {
    #[link_name = "panic"]
    fn kernel_panic(format: *const core::ffi::c_char, ...) -> !;
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo<'_>) -> ! {
    // SAFETY: The existing kernel C panic function accepts a NUL-terminated
    // format string, with no conversion fields/extra arguments. It never returns.
    unsafe { kernel_panic(c"Rust BSD invariant failed".as_ptr()) }
}
