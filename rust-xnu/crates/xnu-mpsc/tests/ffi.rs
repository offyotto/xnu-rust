#![cfg(all(feature = "c-abi", feature = "upstream-reference"))]
extern "C" {
    fn reference_drive_rust_abi() -> i32;
}

#[test]
fn real_c_caller_drives_the_rust_queue_abi() {
    // Force linker reachability of exported symbols in the Rust rlib.
    let _ = xnu_mpsc::ffi::xnu_mpsc_queue_init as *const ();
    assert_eq!(unsafe { reference_drive_rust_abi() }, 0);
}
