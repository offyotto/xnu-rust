//! Host C++ caller test. Build only through tests/differential.py --c-abi,
//! which supplies the C++ adapter object and standard C++ runtime.
use std::ffi::{c_char, c_int, CString};
unsafe extern "C" {
    fn xnu_c_trace_main(argc: c_int, argv: *mut *mut c_char) -> c_int;
}
fn main() {
    std::hint::black_box(xnu_priority_queue::c_abi::link_anchor());
    let args: Vec<CString> = std::env::args().map(|s| CString::new(s).unwrap()).collect();
    let mut pointers: Vec<*mut c_char> = args.iter().map(|s| s.as_ptr().cast_mut()).collect();
    pointers.push(std::ptr::null_mut());
    let result = unsafe { xnu_c_trace_main(args.len() as c_int, pointers.as_mut_ptr()) };
    std::process::exit(result);
}
