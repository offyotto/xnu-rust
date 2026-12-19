//! Isolated test archive only. Production aggregate must provide one panic runtime.
#![no_std]
pub use xnu_vfs_vnode::*;
unsafe extern "C" {
    #[link_name = "panic"]
    fn kernel_panic(format: *const core::ffi::c_char, ...) -> !;
}
#[panic_handler]
fn panic(_: &core::panic::PanicInfo<'_>) -> ! {
    // SAFETY: native panic takes a fixed C format string and never returns.
    unsafe { kernel_panic(c"Rust VFS vnode invariant failed".as_ptr()) }
}
