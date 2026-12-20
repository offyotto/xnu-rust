// Generated from libkern/zlib/compress.c; see README.md and LICENSE.sources.

#[cfg(all(target_arch = "aarch64", target_vendor = "apple"))]
compile_error!("Apple AArch64 native callback storage is unverified; use C-owned call shims, not Rust function-pointer loads");
extern "C" {
    #[link_name = "xnu_rust_zlib_deflate"]
    fn deflate(strm: z_streamp, flush: core::ffi::c_int) -> core::ffi::c_int;
    #[link_name = "xnu_rust_zlib_deflateEnd"]
    fn deflateEnd(strm: z_streamp) -> core::ffi::c_int;
    #[link_name = "xnu_rust_zlib_deflateInit_"]
    fn deflateInit_(
        strm: z_streamp,
        level: core::ffi::c_int,
        version: *const core::ffi::c_char,
        stream_size: core::ffi::c_int,
    ) -> core::ffi::c_int;
}
pub type Byte = core::ffi::c_uchar;
pub type uInt = core::ffi::c_uint;
pub type uLong = core::ffi::c_ulong;
pub type Bytef = Byte;
pub type uLongf = uLong;
pub type voidpf = *mut core::ffi::c_void;
pub type alloc_func = Option<unsafe extern "C" fn(voidpf, uInt, uInt) -> voidpf>;
pub type free_func = Option<unsafe extern "C" fn(voidpf, voidpf) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct internal_state {
    pub dummy: core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct z_stream_s {
    pub next_in: *mut Bytef,
    pub avail_in: uInt,
    pub total_in: uLong,
    pub next_out: *mut Bytef,
    pub avail_out: uInt,
    pub total_out: uLong,
    pub msg: *mut core::ffi::c_char,
    pub state: *mut internal_state,
    pub zalloc: alloc_func,
    pub zfree: free_func,
    pub opaque: voidpf,
    pub data_type: core::ffi::c_int,
    pub adler: uLong,
    pub reserved: uLong,
}
pub type z_stream = z_stream_s;
pub type z_streamp = *mut z_stream;
#[export_name = "xnu_rust_zlib_compress2"]
pub unsafe extern "C" fn compress2(
    mut dest: *mut Bytef,
    mut destLen: *mut uLongf,
    mut source: *const Bytef,
    mut sourceLen: uLong,
    mut level: core::ffi::c_int,
) -> core::ffi::c_int {
    let mut stream: z_stream = z_stream_s {
        next_in: 0 as *mut Bytef,
        avail_in: 0,
        total_in: 0,
        next_out: 0 as *mut Bytef,
        avail_out: 0,
        total_out: 0,
        msg: 0 as *mut core::ffi::c_char,
        state: 0 as *mut internal_state,
        zalloc: None,
        zfree: None,
        opaque: 0 as *mut core::ffi::c_void,
        data_type: 0,
        adler: 0,
        reserved: 0,
    };
    let mut err: core::ffi::c_int = 0;
    stream.next_in = source as *mut Bytef;
    stream.avail_in = sourceLen as uInt;
    stream.next_out = dest;
    stream.avail_out = *destLen as uInt;
    if stream.avail_out as uLong != *destLen {
        return -(5 as core::ffi::c_int);
    }
    stream.zalloc = None;
    stream.zfree = None;
    stream.opaque = 0 as voidpf;
    err = deflateInit_(
        &mut stream,
        level,
        b"1.2.3\0" as *const u8 as *const core::ffi::c_char,
        ::core::mem::size_of::<z_stream>() as core::ffi::c_int,
    );
    if err != 0 as core::ffi::c_int {
        return err;
    }
    err = deflate(&mut stream, 5 as core::ffi::c_int);
    if err != 1 as core::ffi::c_int {
        deflateEnd(&mut stream);
        return if err == 0 as core::ffi::c_int {
            -(5 as core::ffi::c_int)
        } else {
            err
        };
    }
    *destLen = stream.total_out as uLongf;
    err = deflateEnd(&mut stream);
    return err;
}
#[export_name = "xnu_rust_zlib_compress"]
pub unsafe extern "C" fn compress(
    mut dest: *mut Bytef,
    mut destLen: *mut uLongf,
    mut source: *const Bytef,
    mut sourceLen: uLong,
) -> core::ffi::c_int {
    return compress2(dest, destLen, source, sourceLen, -(1 as core::ffi::c_int));
}
#[export_name = "xnu_rust_zlib_compressBound"]
pub unsafe extern "C" fn compressBound(mut sourceLen: uLong) -> uLong {
    return sourceLen
        .wrapping_add(sourceLen >> 12 as core::ffi::c_int)
        .wrapping_add(sourceLen >> 14 as core::ffi::c_int)
        .wrapping_add(11 as uLong);
}
