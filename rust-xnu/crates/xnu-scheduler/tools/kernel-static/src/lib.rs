//! Optional freestanding archive with the existing kernel panic boundary.
//! This is NOT a kernel, linker script, boot wrapper or PAC runtime.
#![no_std]
pub use xnu_scheduler::abi;
extern "C" {
    fn xnu_sched_fail(code: u32, entry: *mut core::ffi::c_void) -> !;
}
#[panic_handler]
fn panic(_: &core::panic::PanicInfo<'_>) -> ! {
    // C ends at the original non-returning kernel panic. Never unwind into C.
    unsafe { xnu_sched_fail(5, core::ptr::null_mut()) }
}
