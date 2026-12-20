// Generated from libkern/zlib/zutil.c; see README.md and LICENSE.sources.
pub type uInt = core::ffi::c_uint;
pub type uLong = core::ffi::c_ulong;
pub type voidpf = *mut core::ffi::c_void;
#[export_name = "xnu_rust_zlib_z_errmsg"]
pub static mut z_errmsg: [*const core::ffi::c_char; 10] = [
    b"need dictionary\0" as *const u8 as *const core::ffi::c_char,
    b"stream end\0" as *const u8 as *const core::ffi::c_char,
    b"\0" as *const u8 as *const core::ffi::c_char,
    b"file error\0" as *const u8 as *const core::ffi::c_char,
    b"stream error\0" as *const u8 as *const core::ffi::c_char,
    b"data error\0" as *const u8 as *const core::ffi::c_char,
    b"insufficient memory\0" as *const u8 as *const core::ffi::c_char,
    b"buffer error\0" as *const u8 as *const core::ffi::c_char,
    b"incompatible version\0" as *const u8 as *const core::ffi::c_char,
    b"\0" as *const u8 as *const core::ffi::c_char,
];
#[export_name = "xnu_rust_zlib_zlibVersion"]
pub unsafe extern "C" fn zlibVersion() -> *const core::ffi::c_char {
    return b"1.2.3\0" as *const u8 as *const core::ffi::c_char;
}
#[export_name = "xnu_rust_zlib_zlibCompileFlags"]
pub unsafe extern "C" fn zlibCompileFlags() -> uLong {
    let mut flags: uLong = 0;
    flags = 0 as uLong;
    match ::core::mem::size_of::<uInt>() {
        2 => {}
        4 => {
            flags = flags.wrapping_add(1 as uLong);
        }
        8 => {
            flags = flags.wrapping_add(2 as uLong);
        }
        _ => {
            flags = flags.wrapping_add(3 as uLong);
        }
    }
    match ::core::mem::size_of::<uLong>() {
        2 => {}
        4 => {
            flags = flags.wrapping_add(((1 as core::ffi::c_int) << 2 as core::ffi::c_int) as uLong);
        }
        8 => {
            flags = flags.wrapping_add(((2 as core::ffi::c_int) << 2 as core::ffi::c_int) as uLong);
        }
        _ => {
            flags = flags.wrapping_add(((3 as core::ffi::c_int) << 2 as core::ffi::c_int) as uLong);
        }
    }
    match ::core::mem::size_of::<voidpf>() {
        2 => {}
        4 => {
            flags = flags.wrapping_add(((1 as core::ffi::c_int) << 4 as core::ffi::c_int) as uLong);
        }
        8 => {
            flags = flags.wrapping_add(((2 as core::ffi::c_int) << 4 as core::ffi::c_int) as uLong);
        }
        _ => {
            flags = flags.wrapping_add(((3 as core::ffi::c_int) << 4 as core::ffi::c_int) as uLong);
        }
    }
    match ::core::mem::size_of::<core::ffi::c_long>() {
        2 => {}
        4 => {
            flags = flags.wrapping_add(((1 as core::ffi::c_int) << 6 as core::ffi::c_int) as uLong);
        }
        8 => {
            flags = flags.wrapping_add(((2 as core::ffi::c_int) << 6 as core::ffi::c_int) as uLong);
        }
        _ => {
            flags = flags.wrapping_add(((3 as core::ffi::c_int) << 6 as core::ffi::c_int) as uLong);
        }
    }
    return flags;
}
#[export_name = "xnu_rust_zlib_zError"]
pub unsafe extern "C" fn zError(mut err: core::ffi::c_int) -> *const core::ffi::c_char {
    return z_errmsg[(2 as core::ffi::c_int - err) as usize];
}
