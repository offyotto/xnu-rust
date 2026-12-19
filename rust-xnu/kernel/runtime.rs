// Shared Rust kernel boundary. Original native kernel panic remains authoritative.
#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]

#[cfg(not(panic = "abort"))]
compile_error!("kernel aggregate requires abort panic, never unwinding across C");
#[cfg(not(target_pointer_width = "64"))]
compile_error!("kernel aggregate has no reviewed non-LP64 ABI");
#[cfg(all(target_arch = "aarch64", target_vendor = "apple"))]
compile_error!("Apple AArch64 kernel ABI is unverified; PAC storage must remain C-owned until native validation");

unsafe extern "C" {
    #[link_name = "panic"]
    fn kernel_panic(message: *const core::ffi::c_char, ...) -> !;
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo<'_>) -> ! {
    // Constant text, no formatting allocation, locks, scheduler or Rust unwind.
    // This preserves the fatal invariant path, not an error-return substitute.
    // SAFETY: the panic callback has the declared C ABI and never returns;
    // the caller passes only a static NUL-terminated message or the native
    // failure code/null diagnostic pair, with no Rust unwind across the ABI.
    unsafe { kernel_panic(c"Rust kernel invariant failure".as_ptr()) }
}
