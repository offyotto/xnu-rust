// Generated from libkern/zlib/deflate.c; see README.md and LICENSE.sources.

#[cfg(all(target_arch = "aarch64", target_vendor = "apple"))]
compile_error!("Apple AArch64 native callback storage is unverified; use C-owned call shims, not Rust function-pointer loads");
extern "C" {
    #[link_name = "xnu_rust_zlib_compressBound"]
    fn compressBound(sourceLen: uLong) -> uLong;
    #[link_name = "xnu_rust_zlib_adler32"]
    fn adler32(adler: uLong, buf: *const Bytef, len: uInt) -> uLong;
    #[link_name = "xnu_rust_zlib_z_crc32"]
    fn z_crc32(crc: uLong, buf: *const Bytef, len: uInt) -> uLong;
    fn memcpy(
        __dest: *mut core::ffi::c_void,
        __src: *const core::ffi::c_void,
        __n: size_t,
    ) -> *mut core::ffi::c_void;
    fn memset(
        __s: *mut core::ffi::c_void,
        __c: core::ffi::c_int,
        __n: size_t,
    ) -> *mut core::ffi::c_void;
    #[link_name = "xnu_rust_zlib_z_errmsg"]
    static z_errmsg: [*const core::ffi::c_char; 10];
    #[link_name = "xnu_rust_zlib__tr_init"]
    fn _tr_init(s: *mut deflate_state);
    #[link_name = "xnu_rust_zlib__tr_flush_block"]
    fn _tr_flush_block(
        s: *mut deflate_state,
        buf: *mut charf,
        stored_len: ulg,
        eof: core::ffi::c_int,
    );
    #[link_name = "xnu_rust_zlib__tr_align"]
    fn _tr_align(s: *mut deflate_state);
    #[link_name = "xnu_rust_zlib__tr_stored_block"]
    fn _tr_stored_block(
        s: *mut deflate_state,
        buf: *mut charf,
        stored_len: ulg,
        eof: core::ffi::c_int,
    );
    #[link_name = "xnu_rust_zlib__length_code"]
    static _length_code: [uch; 0];
    #[link_name = "xnu_rust_zlib__dist_code"]
    static _dist_code: [uch; 0];
}
pub type Byte = core::ffi::c_uchar;
pub type uInt = core::ffi::c_uint;
pub type uLong = core::ffi::c_ulong;
pub type Bytef = Byte;
pub type charf = core::ffi::c_char;
pub type voidpf = *mut core::ffi::c_void;
pub type alloc_func = Option<unsafe extern "C" fn(voidpf, uInt, uInt) -> voidpf>;
pub type free_func = Option<unsafe extern "C" fn(voidpf, voidpf) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct internal_state {
    pub strm: z_streamp,
    pub zinput: z_input_func,
    pub zoutput: z_output_func,
    pub status: core::ffi::c_int,
    pub pending_buf: *mut Bytef,
    pub pending_buf_size: ulg,
    pub pending_out: *mut Bytef,
    pub pending: uInt,
    pub wrap: core::ffi::c_int,
    pub gzhead: gz_headerp,
    pub gzindex: uInt,
    pub method: Byte,
    pub last_flush: core::ffi::c_int,
    pub w_size: uInt,
    pub w_bits: uInt,
    pub w_mask: uInt,
    pub window: *mut Bytef,
    pub window_size: ulg,
    pub prev: *mut Posf,
    pub head: *mut Posf,
    pub ins_h: uInt,
    pub hash_size: uInt,
    pub hash_bits: uInt,
    pub hash_mask: uInt,
    pub hash_shift: uInt,
    pub block_start: core::ffi::c_long,
    pub match_length: uInt,
    pub prev_match: IPos,
    pub match_available: core::ffi::c_int,
    pub strstart: uInt,
    pub match_start: uInt,
    pub lookahead: uInt,
    pub prev_length: uInt,
    pub max_chain_length: uInt,
    pub max_lazy_match: uInt,
    pub level: core::ffi::c_int,
    pub strategy: core::ffi::c_int,
    pub good_match: uInt,
    pub nice_match: core::ffi::c_int,
    pub dyn_ltree: [ct_data_s; 573],
    pub dyn_dtree: [ct_data_s; 61],
    pub bl_tree: [ct_data_s; 39],
    pub l_desc: tree_desc_s,
    pub d_desc: tree_desc_s,
    pub bl_desc: tree_desc_s,
    pub bl_count: [ush; 16],
    pub heap: [core::ffi::c_int; 573],
    pub heap_len: core::ffi::c_int,
    pub heap_max: core::ffi::c_int,
    pub depth: [uch; 573],
    pub l_buf: *mut uchf,
    pub lit_bufsize: uInt,
    pub last_lit: uInt,
    pub d_buf: *mut ushf,
    pub opt_len: ulg,
    pub static_len: ulg,
    pub matches: uInt,
    pub last_eob_len: core::ffi::c_int,
    pub bi_buf: ush,
    pub bi_valid: core::ffi::c_int,
}
pub type ush = core::ffi::c_ushort;
pub type ulg = core::ffi::c_ulong;
pub type ushf = ush;
pub type uchf = uch;
pub type uch = core::ffi::c_uchar;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct tree_desc_s {
    pub dyn_tree: *mut ct_data,
    pub max_code: core::ffi::c_int,
    pub stat_desc: *mut static_tree_desc,
}
pub type static_tree_desc = static_tree_desc_s;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct static_tree_desc_s {
    pub dummy: core::ffi::c_int,
}
pub type ct_data = ct_data_s;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ct_data_s {
    pub fc: C2RustUnnamed_0,
    pub dl: C2RustUnnamed,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed {
    pub dad: ush,
    pub len: ush,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_0 {
    pub freq: ush,
    pub code: ush,
}
pub type IPos = core::ffi::c_uint;
pub type Posf = Pos;
pub type Pos = ush;
pub type gz_headerp = *mut gz_header;
pub type gz_header = gz_header_s;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct gz_header_s {
    pub text: core::ffi::c_int,
    pub time: uLong,
    pub xflags: core::ffi::c_int,
    pub os: core::ffi::c_int,
    pub extra: *mut Bytef,
    pub extra_len: uInt,
    pub extra_max: uInt,
    pub name: *mut Bytef,
    pub name_max: uInt,
    pub comment: *mut Bytef,
    pub comm_max: uInt,
    pub hcrc: core::ffi::c_int,
    pub done: core::ffi::c_int,
}
pub type z_output_func =
    Option<unsafe extern "C" fn(z_streamp, *mut Bytef, core::ffi::c_uint) -> core::ffi::c_int>;
pub type z_streamp = *mut z_stream;
pub type z_stream = z_stream_s;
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
pub type z_input_func =
    Option<unsafe extern "C" fn(z_streamp, *mut Bytef, core::ffi::c_uint) -> core::ffi::c_int>;
pub type deflate_state = internal_state;
pub type size_t = usize;
pub const block_done: block_state = 1;
pub type block_state = core::ffi::c_uint;
pub const finish_done: block_state = 3;
pub const finish_started: block_state = 2;
pub const need_more: block_state = 0;
pub type compress_func =
    Option<unsafe extern "C" fn(*mut deflate_state, core::ffi::c_int) -> block_state>;
pub type config = config_s;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct config_s {
    pub good_length: ush,
    pub max_lazy: ush,
    pub nice_length: ush,
    pub max_chain: ush,
    pub func: compress_func,
}
#[export_name = "xnu_rust_zlib_deflate_copyright"]
pub static mut deflate_copyright: [core::ffi::c_char; 53] = unsafe {
    ::core::mem::transmute::<[u8; 53], [core::ffi::c_char; 53]>(
        *b" deflate 1.2.3 Copyright 1995-2005 Jean-loup Gailly \0",
    )
};
static mut configuration_table: [config; 10] = unsafe {
    [
        {
            let mut init = config_s {
                good_length: 0 as ush,
                max_lazy: 0 as ush,
                nice_length: 0 as ush,
                max_chain: 0 as ush,
                func: Some(
                    deflate_stored
                        as unsafe extern "C" fn(
                            *mut deflate_state,
                            core::ffi::c_int,
                        ) -> block_state,
                ),
            };
            init
        },
        {
            let mut init = config_s {
                good_length: 4 as ush,
                max_lazy: 4 as ush,
                nice_length: 8 as ush,
                max_chain: 4 as ush,
                func: Some(
                    deflate_fast
                        as unsafe extern "C" fn(
                            *mut deflate_state,
                            core::ffi::c_int,
                        ) -> block_state,
                ),
            };
            init
        },
        {
            let mut init = config_s {
                good_length: 4 as ush,
                max_lazy: 5 as ush,
                nice_length: 16 as ush,
                max_chain: 8 as ush,
                func: Some(
                    deflate_fast
                        as unsafe extern "C" fn(
                            *mut deflate_state,
                            core::ffi::c_int,
                        ) -> block_state,
                ),
            };
            init
        },
        {
            let mut init = config_s {
                good_length: 4 as ush,
                max_lazy: 6 as ush,
                nice_length: 32 as ush,
                max_chain: 32 as ush,
                func: Some(
                    deflate_fast
                        as unsafe extern "C" fn(
                            *mut deflate_state,
                            core::ffi::c_int,
                        ) -> block_state,
                ),
            };
            init
        },
        {
            let mut init = config_s {
                good_length: 4 as ush,
                max_lazy: 4 as ush,
                nice_length: 16 as ush,
                max_chain: 16 as ush,
                func: Some(
                    deflate_slow
                        as unsafe extern "C" fn(
                            *mut deflate_state,
                            core::ffi::c_int,
                        ) -> block_state,
                ),
            };
            init
        },
        {
            let mut init = config_s {
                good_length: 8 as ush,
                max_lazy: 16 as ush,
                nice_length: 32 as ush,
                max_chain: 32 as ush,
                func: Some(
                    deflate_slow
                        as unsafe extern "C" fn(
                            *mut deflate_state,
                            core::ffi::c_int,
                        ) -> block_state,
                ),
            };
            init
        },
        {
            let mut init = config_s {
                good_length: 8 as ush,
                max_lazy: 16 as ush,
                nice_length: 128 as ush,
                max_chain: 128 as ush,
                func: Some(
                    deflate_slow
                        as unsafe extern "C" fn(
                            *mut deflate_state,
                            core::ffi::c_int,
                        ) -> block_state,
                ),
            };
            init
        },
        {
            let mut init = config_s {
                good_length: 8 as ush,
                max_lazy: 32 as ush,
                nice_length: 128 as ush,
                max_chain: 256 as ush,
                func: Some(
                    deflate_slow
                        as unsafe extern "C" fn(
                            *mut deflate_state,
                            core::ffi::c_int,
                        ) -> block_state,
                ),
            };
            init
        },
        {
            let mut init = config_s {
                good_length: 32 as ush,
                max_lazy: 128 as ush,
                nice_length: 258 as ush,
                max_chain: 1024 as ush,
                func: Some(
                    deflate_slow
                        as unsafe extern "C" fn(
                            *mut deflate_state,
                            core::ffi::c_int,
                        ) -> block_state,
                ),
            };
            init
        },
        {
            let mut init = config_s {
                good_length: 32 as ush,
                max_lazy: 258 as ush,
                nice_length: 258 as ush,
                max_chain: 4096 as ush,
                func: Some(
                    deflate_slow
                        as unsafe extern "C" fn(
                            *mut deflate_state,
                            core::ffi::c_int,
                        ) -> block_state,
                ),
            };
            init
        },
    ]
};
#[export_name = "xnu_rust_zlib_deflateInit_"]
pub unsafe extern "C" fn deflateInit_(
    mut strm: z_streamp,
    mut level: core::ffi::c_int,
    mut version: *const core::ffi::c_char,
    mut stream_size: core::ffi::c_int,
) -> core::ffi::c_int {
    return deflateInit2_(
        strm,
        level,
        8 as core::ffi::c_int,
        15 as core::ffi::c_int,
        8 as core::ffi::c_int,
        0 as core::ffi::c_int,
        version,
        stream_size,
    );
}
#[export_name = "xnu_rust_zlib_deflateInit2_"]
pub unsafe extern "C" fn deflateInit2_(
    mut strm: z_streamp,
    mut level: core::ffi::c_int,
    mut method: core::ffi::c_int,
    mut windowBits: core::ffi::c_int,
    mut memLevel: core::ffi::c_int,
    mut strategy: core::ffi::c_int,
    mut version: *const core::ffi::c_char,
    mut stream_size: core::ffi::c_int,
) -> core::ffi::c_int {
    let mut s: *mut deflate_state = 0 as *mut deflate_state;
    let mut wrap: core::ffi::c_int = 1 as core::ffi::c_int;
    static mut my_version: [core::ffi::c_char; 6] =
        unsafe { ::core::mem::transmute::<[u8; 6], [core::ffi::c_char; 6]>(*b"1.2.3\0") };
    let mut overlay: *mut ushf = 0 as *mut ushf;
    if version.is_null()
        || *version.offset(0 as core::ffi::c_int as isize) as core::ffi::c_int
            != my_version[0 as core::ffi::c_int as usize] as core::ffi::c_int
        || stream_size as usize != ::core::mem::size_of::<z_stream>() as usize
    {
        return -(6 as core::ffi::c_int);
    }
    if strm.is_null() {
        return -(2 as core::ffi::c_int);
    }
    (*strm).msg = 0 as *mut core::ffi::c_char;
    if level == -(1 as core::ffi::c_int) {
        level = 6 as core::ffi::c_int;
    }
    if windowBits < 0 as core::ffi::c_int {
        wrap = 0 as core::ffi::c_int;
        windowBits = -windowBits;
    } else if windowBits > 15 as core::ffi::c_int {
        wrap = 2 as core::ffi::c_int;
        windowBits -= 16 as core::ffi::c_int;
    }
    if memLevel < 1 as core::ffi::c_int
        || memLevel > 9 as core::ffi::c_int
        || method != 8 as core::ffi::c_int
        || windowBits < 8 as core::ffi::c_int
        || windowBits > 15 as core::ffi::c_int
        || level < 0 as core::ffi::c_int
        || level > 9 as core::ffi::c_int
        || strategy < 0 as core::ffi::c_int
        || strategy > 4 as core::ffi::c_int
    {
        return -(2 as core::ffi::c_int);
    }
    if windowBits == 8 as core::ffi::c_int {
        windowBits = 9 as core::ffi::c_int;
    }
    s = (Some(((*strm).zalloc).expect("non-null function pointer")))
        .expect("non-null function pointer")(
        (*strm).opaque,
        1 as uInt,
        ::core::mem::size_of::<deflate_state>() as uInt,
    ) as *mut deflate_state;
    if s.is_null() {
        return -(4 as core::ffi::c_int);
    }
    (*strm).state = s as *mut internal_state;
    (*s).strm = strm;
    (*s).wrap = wrap;
    (*s).gzhead = 0 as gz_headerp;
    (*s).w_bits = windowBits as uInt;
    (*s).w_size = ((1 as core::ffi::c_int) << (*s).w_bits) as uInt;
    (*s).w_mask = ((*s).w_size).wrapping_sub(1 as uInt);
    (*s).hash_bits = (memLevel + 7 as core::ffi::c_int) as uInt;
    (*s).hash_size = ((1 as core::ffi::c_int) << (*s).hash_bits) as uInt;
    (*s).hash_mask = ((*s).hash_size).wrapping_sub(1 as uInt);
    (*s).hash_shift = ((*s).hash_bits)
        .wrapping_add(3 as uInt)
        .wrapping_sub(1 as uInt)
        .wrapping_div(3 as uInt);
    (*s).window = (Some(((*strm).zalloc).expect("non-null function pointer")))
        .expect("non-null function pointer")(
        (*strm).opaque,
        (*s).w_size,
        (2 as usize).wrapping_mul(::core::mem::size_of::<Byte>() as usize) as uInt,
    ) as *mut Bytef;
    (*s).prev = (Some(((*strm).zalloc).expect("non-null function pointer")))
        .expect("non-null function pointer")(
        (*strm).opaque,
        (*s).w_size,
        ::core::mem::size_of::<Pos>() as uInt,
    ) as *mut Posf;
    (*s).head = (Some(((*strm).zalloc).expect("non-null function pointer")))
        .expect("non-null function pointer")(
        (*strm).opaque,
        (*s).hash_size,
        ::core::mem::size_of::<Pos>() as uInt,
    ) as *mut Posf;
    (*s).lit_bufsize = ((1 as core::ffi::c_int) << memLevel + 6 as core::ffi::c_int) as uInt;
    overlay = (Some(((*strm).zalloc).expect("non-null function pointer")))
        .expect("non-null function pointer")(
        (*strm).opaque,
        (*s).lit_bufsize,
        (::core::mem::size_of::<ush>() as usize).wrapping_add(2 as usize) as uInt,
    ) as *mut ushf;
    (*s).pending_buf = overlay as *mut uchf as *mut Bytef;
    (*s).pending_buf_size = ((*s).lit_bufsize as usize)
        .wrapping_mul((::core::mem::size_of::<ush>() as usize).wrapping_add(2 as usize))
        as ulg;
    if ((*s).window).is_null()
        || ((*s).prev).is_null()
        || ((*s).head).is_null()
        || ((*s).pending_buf).is_null()
    {
        (*s).status = 666 as core::ffi::c_int;
        (*strm).msg = z_errmsg[(2 as core::ffi::c_int - -(4 as core::ffi::c_int)) as usize]
            as *mut core::ffi::c_char;
        deflateEnd(strm);
        return -(4 as core::ffi::c_int);
    }
    (*s).d_buf = overlay.offset(
        ((*s).lit_bufsize as usize).wrapping_div(::core::mem::size_of::<ush>() as usize) as isize,
    );
    (*s).l_buf = ((*s).pending_buf).offset(
        (1 as usize)
            .wrapping_add(::core::mem::size_of::<ush>() as usize)
            .wrapping_mul((*s).lit_bufsize as usize) as isize,
    ) as *mut uchf;
    (*s).level = level;
    (*s).strategy = strategy;
    (*s).method = method as Byte;
    return deflateReset(strm);
}
#[export_name = "xnu_rust_zlib_deflateSetDictionary"]
pub unsafe extern "C" fn deflateSetDictionary(
    mut strm: z_streamp,
    mut dictionary: *const Bytef,
    mut dictLength: uInt,
) -> core::ffi::c_int {
    let mut s: *mut deflate_state = 0 as *mut deflate_state;
    let mut length: uInt = dictLength;
    let mut n: uInt = 0;
    let mut hash_head: IPos = 0 as IPos;
    if strm.is_null()
        || ((*strm).state).is_null()
        || dictionary.is_null()
        || (*(*strm).state).wrap == 2 as core::ffi::c_int
        || (*(*strm).state).wrap == 1 as core::ffi::c_int
            && (*(*strm).state).status != 42 as core::ffi::c_int
    {
        return -(2 as core::ffi::c_int);
    }
    s = (*strm).state as *mut deflate_state;
    if (*s).wrap != 0 {
        (*strm).adler = adler32((*strm).adler, dictionary, dictLength);
    }
    if length < 3 as uInt {
        return 0 as core::ffi::c_int;
    }
    if length
        > ((*s).w_size).wrapping_sub(
            (258 as core::ffi::c_int + 3 as core::ffi::c_int + 1 as core::ffi::c_int) as uInt,
        )
    {
        length = ((*s).w_size).wrapping_sub(
            (258 as core::ffi::c_int + 3 as core::ffi::c_int + 1 as core::ffi::c_int) as uInt,
        );
        dictionary = dictionary.offset(dictLength.wrapping_sub(length) as isize);
    }
    memcpy(
        (*s).window as *mut core::ffi::c_void,
        dictionary as *const core::ffi::c_void,
        length as size_t,
    );
    (*s).strstart = length;
    (*s).block_start = length as core::ffi::c_long;
    (*s).ins_h = *((*s).window).offset(0 as core::ffi::c_int as isize) as uInt;
    (*s).ins_h = ((*s).ins_h << (*s).hash_shift
        ^ *((*s).window).offset(1 as core::ffi::c_int as isize) as uInt)
        & (*s).hash_mask;
    n = 0 as uInt;
    while n <= length.wrapping_sub(3 as uInt) {
        (*s).ins_h = ((*s).ins_h << (*s).hash_shift
            ^ *((*s).window).offset(
                n.wrapping_add((3 as core::ffi::c_int - 1 as core::ffi::c_int) as uInt) as isize,
            ) as uInt)
            & (*s).hash_mask;
        let ref mut fresh45 = *((*s).prev).offset((n & (*s).w_mask) as isize);
        *fresh45 = *((*s).head).offset((*s).ins_h as isize);
        hash_head = *fresh45 as IPos;
        *((*s).head).offset((*s).ins_h as isize) = n as Pos as Posf;
        n = n.wrapping_add(1);
    }
    if hash_head != 0 {
        hash_head = 0 as IPos;
    }
    return 0 as core::ffi::c_int;
}
#[export_name = "xnu_rust_zlib_deflateResetWithIO"]
pub unsafe extern "C" fn deflateResetWithIO(
    mut strm: z_streamp,
    mut zinput: z_input_func,
    mut zoutput: z_output_func,
) -> core::ffi::c_int {
    let mut zerr: core::ffi::c_int = 0;
    zerr = deflateReset(strm);
    if 0 as core::ffi::c_int != zerr {
        return zerr;
    }
    (*(*strm).state).zinput = zinput;
    (*(*strm).state).zoutput = zoutput;
    return 0 as core::ffi::c_int;
}
#[export_name = "xnu_rust_zlib_deflateReset"]
pub unsafe extern "C" fn deflateReset(mut strm: z_streamp) -> core::ffi::c_int {
    let mut s: *mut deflate_state = 0 as *mut deflate_state;
    if strm.is_null()
        || ((*strm).state).is_null()
        || ((*strm).zalloc).is_none()
        || ((*strm).zfree).is_none()
    {
        return -(2 as core::ffi::c_int);
    }
    (*strm).total_out = 0 as uLong;
    (*strm).total_in = (*strm).total_out;
    (*strm).msg = 0 as *mut core::ffi::c_char;
    (*strm).data_type = 2 as core::ffi::c_int;
    s = (*strm).state as *mut deflate_state;
    (*s).pending = 0 as uInt;
    (*s).pending_out = (*s).pending_buf;
    (*s).zinput = Some(
        read_buf
            as unsafe extern "C" fn(z_streamp, *mut Bytef, core::ffi::c_uint) -> core::ffi::c_int,
    ) as z_input_func;
    (*s).zoutput = None;
    if (*s).wrap < 0 as core::ffi::c_int {
        (*s).wrap = -(*s).wrap;
    }
    (*s).status = if (*s).wrap != 0 {
        42 as core::ffi::c_int
    } else {
        113 as core::ffi::c_int
    };
    (*strm).adler = if (*s).wrap == 2 as core::ffi::c_int {
        z_crc32(0 as uLong, 0 as *const Bytef, 0 as uInt)
    } else {
        adler32(0 as uLong, 0 as *const Bytef, 0 as uInt)
    };
    (*s).last_flush = 0 as core::ffi::c_int;
    _tr_init(s);
    lm_init(s);
    return 0 as core::ffi::c_int;
}
#[export_name = "xnu_rust_zlib_deflateSetHeader"]
pub unsafe extern "C" fn deflateSetHeader(
    mut strm: z_streamp,
    mut head: gz_headerp,
) -> core::ffi::c_int {
    if strm.is_null() || ((*strm).state).is_null() {
        return -(2 as core::ffi::c_int);
    }
    if (*(*strm).state).wrap != 2 as core::ffi::c_int {
        return -(2 as core::ffi::c_int);
    }
    (*(*strm).state).gzhead = head;
    return 0 as core::ffi::c_int;
}
#[export_name = "xnu_rust_zlib_deflatePrime"]
pub unsafe extern "C" fn deflatePrime(
    mut strm: z_streamp,
    mut bits: core::ffi::c_int,
    mut value: core::ffi::c_int,
) -> core::ffi::c_int {
    if strm.is_null() || ((*strm).state).is_null() {
        return -(2 as core::ffi::c_int);
    }
    (*(*strm).state).bi_valid = bits;
    (*(*strm).state).bi_buf =
        (value & ((1 as core::ffi::c_int) << bits) - 1 as core::ffi::c_int) as ush;
    return 0 as core::ffi::c_int;
}
#[export_name = "xnu_rust_zlib_deflateParams"]
pub unsafe extern "C" fn deflateParams(
    mut strm: z_streamp,
    mut level: core::ffi::c_int,
    mut strategy: core::ffi::c_int,
) -> core::ffi::c_int {
    let mut s: *mut deflate_state = 0 as *mut deflate_state;
    let mut err: core::ffi::c_int = 0 as core::ffi::c_int;
    if strm.is_null() || ((*strm).state).is_null() {
        return -(2 as core::ffi::c_int);
    }
    s = (*strm).state as *mut deflate_state;
    if level == -(1 as core::ffi::c_int) {
        level = 6 as core::ffi::c_int;
    }
    if level < 0 as core::ffi::c_int
        || level > 9 as core::ffi::c_int
        || strategy < 0 as core::ffi::c_int
        || strategy > 4 as core::ffi::c_int
    {
        return -(2 as core::ffi::c_int);
    }
    // The pinned configuration_table maps levels 0, 1..3, 4..9 to three algorithms.
    if (((*s).level == 0) as u8 + ((*s).level <= 3) as u8)
        != ((level == 0) as u8 + (level <= 3) as u8)
        && (*strm).total_in != 0 as uLong
    {
        err = deflate(strm, 1 as core::ffi::c_int);
    }
    if (*s).level != level {
        (*s).level = level;
        (*s).max_lazy_match = configuration_table[level as usize].max_lazy as uInt;
        (*s).good_match = configuration_table[level as usize].good_length as uInt;
        (*s).nice_match = configuration_table[level as usize].nice_length as core::ffi::c_int;
        (*s).max_chain_length = configuration_table[level as usize].max_chain as uInt;
    }
    (*s).strategy = strategy;
    return err;
}
#[export_name = "xnu_rust_zlib_deflateTune"]
pub unsafe extern "C" fn deflateTune(
    mut strm: z_streamp,
    mut good_length: core::ffi::c_int,
    mut max_lazy: core::ffi::c_int,
    mut nice_length: core::ffi::c_int,
    mut max_chain: core::ffi::c_int,
) -> core::ffi::c_int {
    let mut s: *mut deflate_state = 0 as *mut deflate_state;
    if strm.is_null() || ((*strm).state).is_null() {
        return -(2 as core::ffi::c_int);
    }
    s = (*strm).state as *mut deflate_state;
    (*s).good_match = good_length as uInt;
    (*s).max_lazy_match = max_lazy as uInt;
    (*s).nice_match = nice_length;
    (*s).max_chain_length = max_chain as uInt;
    return 0 as core::ffi::c_int;
}
#[export_name = "xnu_rust_zlib_deflateBound"]
pub unsafe extern "C" fn deflateBound(mut strm: z_streamp, mut sourceLen: uLong) -> uLong {
    let mut s: *mut deflate_state = 0 as *mut deflate_state;
    let mut destLen: uLong = 0;
    destLen = sourceLen
        .wrapping_add(sourceLen.wrapping_add(7 as uLong) >> 3 as core::ffi::c_int)
        .wrapping_add(sourceLen.wrapping_add(63 as uLong) >> 6 as core::ffi::c_int)
        .wrapping_add(11 as uLong);
    if strm.is_null() || ((*strm).state).is_null() {
        return destLen;
    }
    s = (*strm).state as *mut deflate_state;
    if (*s).w_bits != 15 as uInt
        || (*s).hash_bits != (8 as core::ffi::c_int + 7 as core::ffi::c_int) as uInt
    {
        return destLen;
    }
    return compressBound(sourceLen);
}
unsafe extern "C" fn putShortMSB(mut s: *mut deflate_state, mut b: uInt) {
    let fresh34 = (*s).pending;
    (*s).pending = ((*s).pending).wrapping_add(1);
    *((*s).pending_buf).offset(fresh34 as isize) = (b >> 8 as core::ffi::c_int) as Byte as Bytef;
    let fresh35 = (*s).pending;
    (*s).pending = ((*s).pending).wrapping_add(1);
    *((*s).pending_buf).offset(fresh35 as isize) = (b & 0xff as uInt) as Byte as Bytef;
}
unsafe extern "C" fn flush_pending(mut strm: z_streamp) {
    let mut len: core::ffi::c_uint = (*(*strm).state).pending as core::ffi::c_uint;
    if ((*(*strm).state).zoutput).is_some() {
        len = (Some(((*(*strm).state).zoutput).expect("non-null function pointer")))
            .expect("non-null function pointer")(
            strm, (*(*strm).state).pending_out, len
        ) as core::ffi::c_uint;
    } else {
        if len > (*strm).avail_out {
            len = (*strm).avail_out as core::ffi::c_uint;
        }
        if len == 0 as core::ffi::c_uint {
            return;
        }
        memcpy(
            (*strm).next_out as *mut core::ffi::c_void,
            (*(*strm).state).pending_out as *const core::ffi::c_void,
            len as size_t,
        );
        (*strm).next_out = ((*strm).next_out).offset(len as isize);
        (*strm).avail_out =
            ((*strm).avail_out as core::ffi::c_uint).wrapping_sub(len) as uInt as uInt;
    }
    (*(*strm).state).pending_out = ((*(*strm).state).pending_out).offset(len as isize);
    (*strm).total_out = ((*strm).total_out).wrapping_add(len as uLong);
    (*(*strm).state).pending =
        ((*(*strm).state).pending as core::ffi::c_uint).wrapping_sub(len) as uInt as uInt;
    if (*(*strm).state).pending == 0 as uInt {
        (*(*strm).state).pending_out = (*(*strm).state).pending_buf;
    }
}
#[export_name = "xnu_rust_zlib_deflate"]
pub unsafe extern "C" fn deflate(
    mut strm: z_streamp,
    mut flush: core::ffi::c_int,
) -> core::ffi::c_int {
    let mut old_flush: core::ffi::c_int = 0;
    let mut s: *mut deflate_state = 0 as *mut deflate_state;
    if strm.is_null()
        || ((*strm).state).is_null()
        || flush > 5 as core::ffi::c_int
        || flush < 0 as core::ffi::c_int
    {
        return -(2 as core::ffi::c_int);
    }
    s = (*strm).state as *mut deflate_state;
    if ((*strm).next_out).is_null()
        || ((*strm).next_in).is_null() && (*strm).avail_in != 0 as uInt
        || (*s).status == 666 as core::ffi::c_int && flush != 5 as core::ffi::c_int
    {
        (*strm).msg = z_errmsg[(2 as core::ffi::c_int - -(2 as core::ffi::c_int)) as usize]
            as *mut core::ffi::c_char;
        return -(2 as core::ffi::c_int);
    }
    if (*strm).avail_out == 0 as uInt {
        (*strm).msg = z_errmsg[(2 as core::ffi::c_int - -(5 as core::ffi::c_int)) as usize]
            as *mut core::ffi::c_char;
        return -(5 as core::ffi::c_int);
    }
    (*s).strm = strm;
    old_flush = (*s).last_flush;
    (*s).last_flush = flush;
    if (*s).status == 42 as core::ffi::c_int {
        if (*s).wrap == 2 as core::ffi::c_int {
            (*strm).adler = z_crc32(0 as uLong, 0 as *const Bytef, 0 as uInt);
            let fresh0 = (*s).pending;
            (*s).pending = ((*s).pending).wrapping_add(1);
            *((*s).pending_buf).offset(fresh0 as isize) = 31 as Bytef;
            let fresh1 = (*s).pending;
            (*s).pending = ((*s).pending).wrapping_add(1);
            *((*s).pending_buf).offset(fresh1 as isize) = 139 as Bytef;
            let fresh2 = (*s).pending;
            (*s).pending = ((*s).pending).wrapping_add(1);
            *((*s).pending_buf).offset(fresh2 as isize) = 8 as Bytef;
            if ((*s).gzhead).is_null() {
                let fresh3 = (*s).pending;
                (*s).pending = ((*s).pending).wrapping_add(1);
                *((*s).pending_buf).offset(fresh3 as isize) = 0 as Bytef;
                let fresh4 = (*s).pending;
                (*s).pending = ((*s).pending).wrapping_add(1);
                *((*s).pending_buf).offset(fresh4 as isize) = 0 as Bytef;
                let fresh5 = (*s).pending;
                (*s).pending = ((*s).pending).wrapping_add(1);
                *((*s).pending_buf).offset(fresh5 as isize) = 0 as Bytef;
                let fresh6 = (*s).pending;
                (*s).pending = ((*s).pending).wrapping_add(1);
                *((*s).pending_buf).offset(fresh6 as isize) = 0 as Bytef;
                let fresh7 = (*s).pending;
                (*s).pending = ((*s).pending).wrapping_add(1);
                *((*s).pending_buf).offset(fresh7 as isize) = 0 as Bytef;
                let fresh8 = (*s).pending;
                (*s).pending = ((*s).pending).wrapping_add(1);
                *((*s).pending_buf).offset(fresh8 as isize) =
                    (if (*s).level == 9 as core::ffi::c_int {
                        2 as core::ffi::c_int
                    } else if (*s).strategy >= 2 as core::ffi::c_int
                        || (*s).level < 2 as core::ffi::c_int
                    {
                        4 as core::ffi::c_int
                    } else {
                        0 as core::ffi::c_int
                    }) as Bytef;
                let fresh9 = (*s).pending;
                (*s).pending = ((*s).pending).wrapping_add(1);
                *((*s).pending_buf).offset(fresh9 as isize) = 0x3 as Bytef;
                (*s).status = 113 as core::ffi::c_int;
            } else {
                let fresh10 = (*s).pending;
                (*s).pending = ((*s).pending).wrapping_add(1);
                *((*s).pending_buf).offset(fresh10 as isize) =
                    ((if (*(*s).gzhead).text != 0 {
                        1 as core::ffi::c_int
                    } else {
                        0 as core::ffi::c_int
                    }) + (if (*(*s).gzhead).hcrc != 0 {
                        2 as core::ffi::c_int
                    } else {
                        0 as core::ffi::c_int
                    }) + (if ((*(*s).gzhead).extra).is_null() {
                        0 as core::ffi::c_int
                    } else {
                        4 as core::ffi::c_int
                    }) + (if ((*(*s).gzhead).name).is_null() {
                        0 as core::ffi::c_int
                    } else {
                        8 as core::ffi::c_int
                    }) + (if ((*(*s).gzhead).comment).is_null() {
                        0 as core::ffi::c_int
                    } else {
                        16 as core::ffi::c_int
                    })) as Bytef;
                let fresh11 = (*s).pending;
                (*s).pending = ((*s).pending).wrapping_add(1);
                *((*s).pending_buf).offset(fresh11 as isize) =
                    ((*(*s).gzhead).time & 0xff as uLong) as Byte as Bytef;
                let fresh12 = (*s).pending;
                (*s).pending = ((*s).pending).wrapping_add(1);
                *((*s).pending_buf).offset(fresh12 as isize) =
                    ((*(*s).gzhead).time >> 8 as core::ffi::c_int & 0xff as uLong) as Byte as Bytef;
                let fresh13 = (*s).pending;
                (*s).pending = ((*s).pending).wrapping_add(1);
                *((*s).pending_buf).offset(fresh13 as isize) =
                    ((*(*s).gzhead).time >> 16 as core::ffi::c_int & 0xff as uLong) as Byte
                        as Bytef;
                let fresh14 = (*s).pending;
                (*s).pending = ((*s).pending).wrapping_add(1);
                *((*s).pending_buf).offset(fresh14 as isize) =
                    ((*(*s).gzhead).time >> 24 as core::ffi::c_int & 0xff as uLong) as Byte
                        as Bytef;
                let fresh15 = (*s).pending;
                (*s).pending = ((*s).pending).wrapping_add(1);
                *((*s).pending_buf).offset(fresh15 as isize) =
                    (if (*s).level == 9 as core::ffi::c_int {
                        2 as core::ffi::c_int
                    } else if (*s).strategy >= 2 as core::ffi::c_int
                        || (*s).level < 2 as core::ffi::c_int
                    {
                        4 as core::ffi::c_int
                    } else {
                        0 as core::ffi::c_int
                    }) as Bytef;
                let fresh16 = (*s).pending;
                (*s).pending = ((*s).pending).wrapping_add(1);
                *((*s).pending_buf).offset(fresh16 as isize) =
                    ((*(*s).gzhead).os & 0xff as core::ffi::c_int) as Bytef;
                if !((*(*s).gzhead).extra).is_null() {
                    let fresh17 = (*s).pending;
                    (*s).pending = ((*s).pending).wrapping_add(1);
                    *((*s).pending_buf).offset(fresh17 as isize) =
                        ((*(*s).gzhead).extra_len & 0xff as uInt) as Bytef;
                    let fresh18 = (*s).pending;
                    (*s).pending = ((*s).pending).wrapping_add(1);
                    *((*s).pending_buf).offset(fresh18 as isize) =
                        ((*(*s).gzhead).extra_len >> 8 as core::ffi::c_int & 0xff as uInt) as Bytef;
                }
                if (*(*s).gzhead).hcrc != 0 {
                    (*strm).adler = z_crc32((*strm).adler, (*s).pending_buf, (*s).pending);
                }
                (*s).gzindex = 0 as uInt;
                (*s).status = 69 as core::ffi::c_int;
            }
        } else {
            let mut header: uInt = (8 as uInt)
                .wrapping_add(((*s).w_bits).wrapping_sub(8 as uInt) << 4 as core::ffi::c_int)
                << 8 as core::ffi::c_int;
            let mut level_flags: uInt = 0;
            if (*s).strategy >= 2 as core::ffi::c_int || (*s).level < 2 as core::ffi::c_int {
                level_flags = 0 as uInt;
            } else if (*s).level < 6 as core::ffi::c_int {
                level_flags = 1 as uInt;
            } else if (*s).level == 6 as core::ffi::c_int {
                level_flags = 2 as uInt;
            } else {
                level_flags = 3 as uInt;
            }
            header |= level_flags << 6 as core::ffi::c_int;
            if (*s).strstart != 0 as uInt {
                header |= 0x20 as uInt;
            }
            header =
                header.wrapping_add((31 as uInt).wrapping_sub(header.wrapping_rem(31 as uInt)));
            (*s).status = 113 as core::ffi::c_int;
            putShortMSB(s, header);
            if (*s).strstart != 0 as uInt {
                putShortMSB(s, ((*strm).adler >> 16 as core::ffi::c_int) as uInt);
                putShortMSB(s, ((*strm).adler & 0xffff as uLong) as uInt);
            }
            (*strm).adler = adler32(0 as uLong, 0 as *const Bytef, 0 as uInt);
        }
    }
    if (*s).status == 69 as core::ffi::c_int {
        if !((*(*s).gzhead).extra).is_null() {
            let mut beg: uInt = (*s).pending;
            while (*s).gzindex < (*(*s).gzhead).extra_len & 0xffff as uInt {
                if (*s).pending as ulg == (*s).pending_buf_size {
                    if (*(*s).gzhead).hcrc != 0 && (*s).pending > beg {
                        (*strm).adler = z_crc32(
                            (*strm).adler,
                            ((*s).pending_buf).offset(beg as isize),
                            ((*s).pending).wrapping_sub(beg),
                        );
                    }
                    flush_pending(strm);
                    beg = (*s).pending;
                    if (*s).pending as ulg == (*s).pending_buf_size {
                        break;
                    }
                }
                let fresh19 = (*s).pending;
                (*s).pending = ((*s).pending).wrapping_add(1);
                *((*s).pending_buf).offset(fresh19 as isize) =
                    *((*(*s).gzhead).extra).offset((*s).gzindex as isize);
                (*s).gzindex = ((*s).gzindex).wrapping_add(1);
            }
            if (*(*s).gzhead).hcrc != 0 && (*s).pending > beg {
                (*strm).adler = z_crc32(
                    (*strm).adler,
                    ((*s).pending_buf).offset(beg as isize),
                    ((*s).pending).wrapping_sub(beg),
                );
            }
            if (*s).gzindex == (*(*s).gzhead).extra_len {
                (*s).gzindex = 0 as uInt;
                (*s).status = 73 as core::ffi::c_int;
            }
        } else {
            (*s).status = 73 as core::ffi::c_int;
        }
    }
    if (*s).status == 73 as core::ffi::c_int {
        if !((*(*s).gzhead).name).is_null() {
            let mut beg_0: uInt = (*s).pending;
            let mut val: Bytef = 0;
            loop {
                if (*s).pending as ulg == (*s).pending_buf_size {
                    if (*(*s).gzhead).hcrc != 0 && (*s).pending > beg_0 {
                        (*strm).adler = z_crc32(
                            (*strm).adler,
                            ((*s).pending_buf).offset(beg_0 as isize),
                            ((*s).pending).wrapping_sub(beg_0),
                        );
                    }
                    flush_pending(strm);
                    beg_0 = (*s).pending;
                    if (*s).pending as ulg == (*s).pending_buf_size {
                        val = 1 as Bytef;
                        break;
                    }
                }
                let fresh20 = (*s).gzindex;
                (*s).gzindex = ((*s).gzindex).wrapping_add(1);
                val = *((*(*s).gzhead).name).offset(fresh20 as isize);
                let fresh21 = (*s).pending;
                (*s).pending = ((*s).pending).wrapping_add(1);
                *((*s).pending_buf).offset(fresh21 as isize) = val;
                if !(val as core::ffi::c_int != 0 as core::ffi::c_int) {
                    break;
                }
            }
            if (*(*s).gzhead).hcrc != 0 && (*s).pending > beg_0 {
                (*strm).adler = z_crc32(
                    (*strm).adler,
                    ((*s).pending_buf).offset(beg_0 as isize),
                    ((*s).pending).wrapping_sub(beg_0),
                );
            }
            if val as core::ffi::c_int == 0 as core::ffi::c_int {
                (*s).gzindex = 0 as uInt;
                (*s).status = 91 as core::ffi::c_int;
            }
        } else {
            (*s).status = 91 as core::ffi::c_int;
        }
    }
    if (*s).status == 91 as core::ffi::c_int {
        if !((*(*s).gzhead).comment).is_null() {
            let mut beg_1: uInt = (*s).pending;
            let mut val_0: Bytef = 0;
            loop {
                if (*s).pending as ulg == (*s).pending_buf_size {
                    if (*(*s).gzhead).hcrc != 0 && (*s).pending > beg_1 {
                        (*strm).adler = z_crc32(
                            (*strm).adler,
                            ((*s).pending_buf).offset(beg_1 as isize),
                            ((*s).pending).wrapping_sub(beg_1),
                        );
                    }
                    flush_pending(strm);
                    beg_1 = (*s).pending;
                    if (*s).pending as ulg == (*s).pending_buf_size {
                        val_0 = 1 as Bytef;
                        break;
                    }
                }
                let fresh22 = (*s).gzindex;
                (*s).gzindex = ((*s).gzindex).wrapping_add(1);
                val_0 = *((*(*s).gzhead).comment).offset(fresh22 as isize);
                let fresh23 = (*s).pending;
                (*s).pending = ((*s).pending).wrapping_add(1);
                *((*s).pending_buf).offset(fresh23 as isize) = val_0;
                if !(val_0 as core::ffi::c_int != 0 as core::ffi::c_int) {
                    break;
                }
            }
            if (*(*s).gzhead).hcrc != 0 && (*s).pending > beg_1 {
                (*strm).adler = z_crc32(
                    (*strm).adler,
                    ((*s).pending_buf).offset(beg_1 as isize),
                    ((*s).pending).wrapping_sub(beg_1),
                );
            }
            if val_0 as core::ffi::c_int == 0 as core::ffi::c_int {
                (*s).status = 103 as core::ffi::c_int;
            }
        } else {
            (*s).status = 103 as core::ffi::c_int;
        }
    }
    if (*s).status == 103 as core::ffi::c_int {
        if (*(*s).gzhead).hcrc != 0 {
            if ((*s).pending).wrapping_add(2 as uInt) as ulg > (*s).pending_buf_size {
                flush_pending(strm);
            }
            if ((*s).pending).wrapping_add(2 as uInt) as ulg <= (*s).pending_buf_size {
                let fresh24 = (*s).pending;
                (*s).pending = ((*s).pending).wrapping_add(1);
                *((*s).pending_buf).offset(fresh24 as isize) =
                    ((*strm).adler & 0xff as uLong) as Byte as Bytef;
                let fresh25 = (*s).pending;
                (*s).pending = ((*s).pending).wrapping_add(1);
                *((*s).pending_buf).offset(fresh25 as isize) =
                    ((*strm).adler >> 8 as core::ffi::c_int & 0xff as uLong) as Byte as Bytef;
                (*strm).adler = z_crc32(0 as uLong, 0 as *const Bytef, 0 as uInt);
                (*s).status = 113 as core::ffi::c_int;
            }
        } else {
            (*s).status = 113 as core::ffi::c_int;
        }
    }
    if (*s).pending != 0 as uInt {
        flush_pending(strm);
        if (*strm).avail_out == 0 as uInt {
            (*s).last_flush = -(1 as core::ffi::c_int);
            return 0 as core::ffi::c_int;
        }
    } else if (*strm).avail_in == 0 as uInt && flush <= old_flush && flush != 5 as core::ffi::c_int
    {
        (*strm).msg = z_errmsg[(2 as core::ffi::c_int - -(5 as core::ffi::c_int)) as usize]
            as *mut core::ffi::c_char;
        return -(5 as core::ffi::c_int);
    }
    if (*s).status == 666 as core::ffi::c_int && (*strm).avail_in != 0 as uInt {
        (*strm).msg = z_errmsg[(2 as core::ffi::c_int - -(5 as core::ffi::c_int)) as usize]
            as *mut core::ffi::c_char;
        return -(5 as core::ffi::c_int);
    }
    if (*strm).avail_in != 0 as uInt
        || (*s).lookahead != 0 as uInt
        || flush != 0 as core::ffi::c_int && (*s).status != 666 as core::ffi::c_int
    {
        let mut bstate: block_state = need_more;
        bstate = (Some(
            ((*core::ptr::addr_of!(configuration_table)
                .cast::<config>()
                .offset((*s).level as isize))
            .func)
                .expect("non-null function pointer"),
        ))
        .expect("non-null function pointer")(s, flush);
        if bstate as core::ffi::c_uint == finish_started as core::ffi::c_int as core::ffi::c_uint
            || bstate as core::ffi::c_uint == finish_done as core::ffi::c_int as core::ffi::c_uint
        {
            (*s).status = 666 as core::ffi::c_int;
        }
        if bstate as core::ffi::c_uint == need_more as core::ffi::c_int as core::ffi::c_uint
            || bstate as core::ffi::c_uint
                == finish_started as core::ffi::c_int as core::ffi::c_uint
        {
            if (*strm).avail_out == 0 as uInt {
                (*s).last_flush = -(1 as core::ffi::c_int);
            }
            return 0 as core::ffi::c_int;
        }
        if bstate as core::ffi::c_uint == block_done as core::ffi::c_int as core::ffi::c_uint {
            if flush == 1 as core::ffi::c_int {
                _tr_align(s);
            } else {
                _tr_stored_block(s, 0 as *mut charf, 0 as ulg, 0 as core::ffi::c_int);
                if flush == 4 as core::ffi::c_int {
                    *((*s).head).offset(((*s).hash_size).wrapping_sub(1 as uInt) as isize) =
                        0 as Posf;
                    memset(
                        (*s).head as *mut Bytef as *mut core::ffi::c_void,
                        0 as core::ffi::c_int,
                        (((*s).hash_size).wrapping_sub(1 as uInt) as size_t)
                            .wrapping_mul(::core::mem::size_of::<Posf>() as size_t),
                    );
                }
            }
            flush_pending(strm);
            if (*strm).avail_out == 0 as uInt {
                (*s).last_flush = -(1 as core::ffi::c_int);
                return 0 as core::ffi::c_int;
            }
        }
    }
    if flush != 5 as core::ffi::c_int {
        return 0 as core::ffi::c_int;
    }
    if (*s).wrap <= 0 as core::ffi::c_int {
        return 1 as core::ffi::c_int;
    }
    if (*s).wrap == 2 as core::ffi::c_int {
        let fresh26 = (*s).pending;
        (*s).pending = ((*s).pending).wrapping_add(1);
        *((*s).pending_buf).offset(fresh26 as isize) =
            ((*strm).adler & 0xff as uLong) as Byte as Bytef;
        let fresh27 = (*s).pending;
        (*s).pending = ((*s).pending).wrapping_add(1);
        *((*s).pending_buf).offset(fresh27 as isize) =
            ((*strm).adler >> 8 as core::ffi::c_int & 0xff as uLong) as Byte as Bytef;
        let fresh28 = (*s).pending;
        (*s).pending = ((*s).pending).wrapping_add(1);
        *((*s).pending_buf).offset(fresh28 as isize) =
            ((*strm).adler >> 16 as core::ffi::c_int & 0xff as uLong) as Byte as Bytef;
        let fresh29 = (*s).pending;
        (*s).pending = ((*s).pending).wrapping_add(1);
        *((*s).pending_buf).offset(fresh29 as isize) =
            ((*strm).adler >> 24 as core::ffi::c_int & 0xff as uLong) as Byte as Bytef;
        let fresh30 = (*s).pending;
        (*s).pending = ((*s).pending).wrapping_add(1);
        *((*s).pending_buf).offset(fresh30 as isize) =
            ((*strm).total_in & 0xff as uLong) as Byte as Bytef;
        let fresh31 = (*s).pending;
        (*s).pending = ((*s).pending).wrapping_add(1);
        *((*s).pending_buf).offset(fresh31 as isize) =
            ((*strm).total_in >> 8 as core::ffi::c_int & 0xff as uLong) as Byte as Bytef;
        let fresh32 = (*s).pending;
        (*s).pending = ((*s).pending).wrapping_add(1);
        *((*s).pending_buf).offset(fresh32 as isize) =
            ((*strm).total_in >> 16 as core::ffi::c_int & 0xff as uLong) as Byte as Bytef;
        let fresh33 = (*s).pending;
        (*s).pending = ((*s).pending).wrapping_add(1);
        *((*s).pending_buf).offset(fresh33 as isize) =
            ((*strm).total_in >> 24 as core::ffi::c_int & 0xff as uLong) as Byte as Bytef;
    } else {
        putShortMSB(s, ((*strm).adler >> 16 as core::ffi::c_int) as uInt);
        putShortMSB(s, ((*strm).adler & 0xffff as uLong) as uInt);
    }
    flush_pending(strm);
    if (*s).wrap > 0 as core::ffi::c_int {
        (*s).wrap = -(*s).wrap;
    }
    return if (*s).pending != 0 as uInt {
        0 as core::ffi::c_int
    } else {
        1 as core::ffi::c_int
    };
}
#[export_name = "xnu_rust_zlib_deflateEnd"]
pub unsafe extern "C" fn deflateEnd(mut strm: z_streamp) -> core::ffi::c_int {
    let mut status: core::ffi::c_int = 0;
    if strm.is_null() || ((*strm).state).is_null() {
        return -(2 as core::ffi::c_int);
    }
    status = (*(*strm).state).status;
    if status != 42 as core::ffi::c_int
        && status != 69 as core::ffi::c_int
        && status != 73 as core::ffi::c_int
        && status != 91 as core::ffi::c_int
        && status != 103 as core::ffi::c_int
        && status != 113 as core::ffi::c_int
        && status != 666 as core::ffi::c_int
    {
        return -(2 as core::ffi::c_int);
    }
    if !((*(*strm).state).pending_buf).is_null() {
        (Some(((*strm).zfree).expect("non-null function pointer")))
            .expect("non-null function pointer")(
            (*strm).opaque,
            (*(*strm).state).pending_buf as voidpf,
        );
    }
    if !((*(*strm).state).head).is_null() {
        (Some(((*strm).zfree).expect("non-null function pointer")))
            .expect("non-null function pointer")(
            (*strm).opaque, (*(*strm).state).head as voidpf
        );
    }
    if !((*(*strm).state).prev).is_null() {
        (Some(((*strm).zfree).expect("non-null function pointer")))
            .expect("non-null function pointer")(
            (*strm).opaque, (*(*strm).state).prev as voidpf
        );
    }
    if !((*(*strm).state).window).is_null() {
        (Some(((*strm).zfree).expect("non-null function pointer")))
            .expect("non-null function pointer")(
            (*strm).opaque, (*(*strm).state).window as voidpf
        );
    }
    (Some(((*strm).zfree).expect("non-null function pointer"))).expect("non-null function pointer")(
        (*strm).opaque,
        (*strm).state as voidpf,
    );
    (*strm).state = 0 as *mut internal_state;
    return if status == 113 as core::ffi::c_int {
        -(3 as core::ffi::c_int)
    } else {
        0 as core::ffi::c_int
    };
}
#[export_name = "xnu_rust_zlib_deflateCopy"]
pub unsafe extern "C" fn deflateCopy(
    mut dest: z_streamp,
    mut source: z_streamp,
) -> core::ffi::c_int {
    let mut ds: *mut deflate_state = 0 as *mut deflate_state;
    let mut ss: *mut deflate_state = 0 as *mut deflate_state;
    let mut overlay: *mut ushf = 0 as *mut ushf;
    if source.is_null() || dest.is_null() || ((*source).state).is_null() {
        return -(2 as core::ffi::c_int);
    }
    ss = (*source).state as *mut deflate_state;
    memcpy(
        dest as *mut core::ffi::c_void,
        source as *const core::ffi::c_void,
        ::core::mem::size_of::<z_stream>() as size_t,
    );
    ds = (Some(((*dest).zalloc).expect("non-null function pointer")))
        .expect("non-null function pointer")(
        (*dest).opaque,
        1 as uInt,
        ::core::mem::size_of::<deflate_state>() as uInt,
    ) as *mut deflate_state;
    if ds.is_null() {
        return -(4 as core::ffi::c_int);
    }
    (*dest).state = ds as *mut internal_state;
    memcpy(
        ds as *mut core::ffi::c_void,
        ss as *const core::ffi::c_void,
        ::core::mem::size_of::<deflate_state>() as size_t,
    );
    (*ds).strm = dest;
    (*ds).window = (Some(((*dest).zalloc).expect("non-null function pointer")))
        .expect("non-null function pointer")(
        (*dest).opaque,
        (*ds).w_size,
        (2 as usize).wrapping_mul(::core::mem::size_of::<Byte>() as usize) as uInt,
    ) as *mut Bytef;
    (*ds).prev = (Some(((*dest).zalloc).expect("non-null function pointer")))
        .expect("non-null function pointer")(
        (*dest).opaque,
        (*ds).w_size,
        ::core::mem::size_of::<Pos>() as uInt,
    ) as *mut Posf;
    (*ds).head = (Some(((*dest).zalloc).expect("non-null function pointer")))
        .expect("non-null function pointer")(
        (*dest).opaque,
        (*ds).hash_size,
        ::core::mem::size_of::<Pos>() as uInt,
    ) as *mut Posf;
    overlay = (Some(((*dest).zalloc).expect("non-null function pointer")))
        .expect("non-null function pointer")(
        (*dest).opaque,
        (*ds).lit_bufsize,
        (::core::mem::size_of::<ush>() as usize).wrapping_add(2 as usize) as uInt,
    ) as *mut ushf;
    (*ds).pending_buf = overlay as *mut uchf as *mut Bytef;
    if ((*ds).window).is_null()
        || ((*ds).prev).is_null()
        || ((*ds).head).is_null()
        || ((*ds).pending_buf).is_null()
    {
        deflateEnd(dest);
        return -(4 as core::ffi::c_int);
    }
    memcpy(
        (*ds).window as *mut core::ffi::c_void,
        (*ss).window as *const core::ffi::c_void,
        (((*ds).w_size).wrapping_mul(2 as uInt) as size_t)
            .wrapping_mul(::core::mem::size_of::<Byte>() as size_t),
    );
    memcpy(
        (*ds).prev as *mut core::ffi::c_void,
        (*ss).prev as *const core::ffi::c_void,
        ((*ds).w_size as size_t).wrapping_mul(::core::mem::size_of::<Pos>() as size_t),
    );
    memcpy(
        (*ds).head as *mut core::ffi::c_void,
        (*ss).head as *const core::ffi::c_void,
        ((*ds).hash_size as size_t).wrapping_mul(::core::mem::size_of::<Pos>() as size_t),
    );
    memcpy(
        (*ds).pending_buf as *mut core::ffi::c_void,
        (*ss).pending_buf as *const core::ffi::c_void,
        (*ds).pending_buf_size as uInt as size_t,
    );
    (*ds).pending_out = ((*ds).pending_buf)
        .offset(((*ss).pending_out).offset_from((*ss).pending_buf) as core::ffi::c_long as isize);
    (*ds).d_buf = overlay.offset(
        ((*ds).lit_bufsize as usize).wrapping_div(::core::mem::size_of::<ush>() as usize) as isize,
    );
    (*ds).l_buf = ((*ds).pending_buf).offset(
        (1 as usize)
            .wrapping_add(::core::mem::size_of::<ush>() as usize)
            .wrapping_mul((*ds).lit_bufsize as usize) as isize,
    ) as *mut uchf;
    (*ds).l_desc.dyn_tree = ((*ds).dyn_ltree).as_mut_ptr() as *mut ct_data;
    (*ds).d_desc.dyn_tree = ((*ds).dyn_dtree).as_mut_ptr() as *mut ct_data;
    (*ds).bl_desc.dyn_tree = ((*ds).bl_tree).as_mut_ptr() as *mut ct_data;
    return 0 as core::ffi::c_int;
}
unsafe extern "C" fn read_buf(
    mut strm: z_streamp,
    mut buf: *mut Bytef,
    mut size: core::ffi::c_uint,
) -> core::ffi::c_int {
    let mut len: core::ffi::c_uint = (*strm).avail_in as core::ffi::c_uint;
    if len > size {
        len = size;
    }
    if len == 0 as core::ffi::c_uint {
        return 0 as core::ffi::c_int;
    }
    (*strm).avail_in = ((*strm).avail_in as core::ffi::c_uint).wrapping_sub(len) as uInt as uInt;
    if (*(*strm).state).wrap == 1 as core::ffi::c_int {
        (*strm).adler = adler32((*strm).adler, (*strm).next_in, len as uInt);
    } else if (*(*strm).state).wrap == 2 as core::ffi::c_int {
        (*strm).adler = z_crc32((*strm).adler, (*strm).next_in, len as uInt);
    }
    memcpy(
        buf as *mut core::ffi::c_void,
        (*strm).next_in as *const core::ffi::c_void,
        len as size_t,
    );
    (*strm).next_in = ((*strm).next_in).offset(len as isize);
    (*strm).total_in = ((*strm).total_in).wrapping_add(len as uLong);
    return len as core::ffi::c_int;
}
unsafe extern "C" fn lm_init(mut s: *mut deflate_state) {
    (*s).window_size = (2 as core::ffi::c_long as ulg).wrapping_mul((*s).w_size as ulg);
    *((*s).head).offset(((*s).hash_size).wrapping_sub(1 as uInt) as isize) = 0 as Posf;
    memset(
        (*s).head as *mut Bytef as *mut core::ffi::c_void,
        0 as core::ffi::c_int,
        (((*s).hash_size).wrapping_sub(1 as uInt) as size_t)
            .wrapping_mul(::core::mem::size_of::<Posf>() as size_t),
    );
    (*s).max_lazy_match = configuration_table[(*s).level as usize].max_lazy as uInt;
    (*s).good_match = configuration_table[(*s).level as usize].good_length as uInt;
    (*s).nice_match = configuration_table[(*s).level as usize].nice_length as core::ffi::c_int;
    (*s).max_chain_length = configuration_table[(*s).level as usize].max_chain as uInt;
    (*s).strstart = 0 as uInt;
    (*s).block_start = 0 as core::ffi::c_long;
    (*s).lookahead = 0 as uInt;
    (*s).prev_length = (3 as core::ffi::c_int - 1 as core::ffi::c_int) as uInt;
    (*s).match_length = (*s).prev_length;
    (*s).match_available = 0 as core::ffi::c_int;
    (*s).ins_h = 0 as uInt;
}
unsafe extern "C" fn longest_match(mut s: *mut deflate_state, mut cur_match: IPos) -> uInt {
    let mut chain_length: core::ffi::c_uint = (*s).max_chain_length as core::ffi::c_uint;
    let mut scan: *mut Bytef = ((*s).window).offset((*s).strstart as isize);
    let mut match_0: *mut Bytef = 0 as *mut Bytef;
    let mut len: core::ffi::c_int = 0;
    let mut best_len: core::ffi::c_int = (*s).prev_length as core::ffi::c_int;
    let mut nice_match: core::ffi::c_int = (*s).nice_match;
    let mut limit: IPos = if (*s).strstart
        > ((*s).w_size).wrapping_sub(
            (258 as core::ffi::c_int + 3 as core::ffi::c_int + 1 as core::ffi::c_int) as uInt,
        ) {
        ((*s).strstart as IPos).wrapping_sub(((*s).w_size).wrapping_sub(
            (258 as core::ffi::c_int + 3 as core::ffi::c_int + 1 as core::ffi::c_int) as uInt,
        ))
    } else {
        0 as IPos
    };
    let mut prev: *mut Posf = (*s).prev;
    let mut wmask: uInt = (*s).w_mask;
    let mut strend: *mut Bytef = ((*s).window)
        .offset((*s).strstart as isize)
        .offset(258 as core::ffi::c_int as isize);
    let mut scan_end1: Byte = *scan.offset((best_len - 1 as core::ffi::c_int) as isize);
    let mut scan_end: Byte = *scan.offset(best_len as isize);
    if (*s).prev_length >= (*s).good_match {
        chain_length >>= 2 as core::ffi::c_int;
    }
    if nice_match as uInt > (*s).lookahead {
        nice_match = (*s).lookahead as core::ffi::c_int;
    }
    loop {
        match_0 = ((*s).window).offset(cur_match as isize);
        if !(*match_0.offset(best_len as isize) as core::ffi::c_int != scan_end as core::ffi::c_int
            || *match_0.offset((best_len - 1 as core::ffi::c_int) as isize) as core::ffi::c_int
                != scan_end1 as core::ffi::c_int
            || *match_0 as core::ffi::c_int != *scan as core::ffi::c_int
            || {
                match_0 = match_0.offset(1);
                *match_0 as core::ffi::c_int
                    != *scan.offset(1 as core::ffi::c_int as isize) as core::ffi::c_int
            })
        {
            scan = scan.offset(2 as core::ffi::c_int as isize);
            match_0 = match_0.offset(1);
            loop {
                scan = scan.offset(1);
                match_0 = match_0.offset(1);
                if !(*scan as core::ffi::c_int == *match_0 as core::ffi::c_int
                    && {
                        scan = scan.offset(1);
                        match_0 = match_0.offset(1);
                        *scan as core::ffi::c_int == *match_0 as core::ffi::c_int
                    }
                    && {
                        scan = scan.offset(1);
                        match_0 = match_0.offset(1);
                        *scan as core::ffi::c_int == *match_0 as core::ffi::c_int
                    }
                    && {
                        scan = scan.offset(1);
                        match_0 = match_0.offset(1);
                        *scan as core::ffi::c_int == *match_0 as core::ffi::c_int
                    }
                    && {
                        scan = scan.offset(1);
                        match_0 = match_0.offset(1);
                        *scan as core::ffi::c_int == *match_0 as core::ffi::c_int
                    }
                    && {
                        scan = scan.offset(1);
                        match_0 = match_0.offset(1);
                        *scan as core::ffi::c_int == *match_0 as core::ffi::c_int
                    }
                    && {
                        scan = scan.offset(1);
                        match_0 = match_0.offset(1);
                        *scan as core::ffi::c_int == *match_0 as core::ffi::c_int
                    }
                    && {
                        scan = scan.offset(1);
                        match_0 = match_0.offset(1);
                        *scan as core::ffi::c_int == *match_0 as core::ffi::c_int
                    }
                    && scan < strend)
                {
                    break;
                }
            }
            len = 258 as core::ffi::c_int
                - strend.offset_from(scan) as core::ffi::c_long as core::ffi::c_int;
            scan = strend.offset(-(258 as core::ffi::c_int as isize));
            if len > best_len {
                (*s).match_start = cur_match as uInt;
                best_len = len;
                if len >= nice_match {
                    break;
                }
                scan_end1 = *scan.offset((best_len - 1 as core::ffi::c_int) as isize) as Byte;
                scan_end = *scan.offset(best_len as isize) as Byte;
            }
        }
        cur_match = *prev.offset((cur_match as uInt & wmask) as isize) as IPos;
        if !(cur_match > limit && {
            chain_length = chain_length.wrapping_sub(1);
            chain_length != 0 as core::ffi::c_uint
        }) {
            break;
        }
    }
    if best_len as uInt <= (*s).lookahead {
        return best_len as uInt;
    }
    return (*s).lookahead;
}
unsafe extern "C" fn longest_match_fast(mut s: *mut deflate_state, mut cur_match: IPos) -> uInt {
    let mut scan: *mut Bytef = ((*s).window).offset((*s).strstart as isize);
    let mut match_0: *mut Bytef = 0 as *mut Bytef;
    let mut len: core::ffi::c_int = 0;
    let mut strend: *mut Bytef = ((*s).window)
        .offset((*s).strstart as isize)
        .offset(258 as core::ffi::c_int as isize);
    match_0 = ((*s).window).offset(cur_match as isize);
    if *match_0.offset(0 as core::ffi::c_int as isize) as core::ffi::c_int
        != *scan.offset(0 as core::ffi::c_int as isize) as core::ffi::c_int
        || *match_0.offset(1 as core::ffi::c_int as isize) as core::ffi::c_int
            != *scan.offset(1 as core::ffi::c_int as isize) as core::ffi::c_int
    {
        return (3 as core::ffi::c_int - 1 as core::ffi::c_int) as uInt;
    }
    scan = scan.offset(2 as core::ffi::c_int as isize);
    match_0 = match_0.offset(2 as core::ffi::c_int as isize);
    loop {
        scan = scan.offset(1);
        match_0 = match_0.offset(1);
        if !(*scan as core::ffi::c_int == *match_0 as core::ffi::c_int
            && {
                scan = scan.offset(1);
                match_0 = match_0.offset(1);
                *scan as core::ffi::c_int == *match_0 as core::ffi::c_int
            }
            && {
                scan = scan.offset(1);
                match_0 = match_0.offset(1);
                *scan as core::ffi::c_int == *match_0 as core::ffi::c_int
            }
            && {
                scan = scan.offset(1);
                match_0 = match_0.offset(1);
                *scan as core::ffi::c_int == *match_0 as core::ffi::c_int
            }
            && {
                scan = scan.offset(1);
                match_0 = match_0.offset(1);
                *scan as core::ffi::c_int == *match_0 as core::ffi::c_int
            }
            && {
                scan = scan.offset(1);
                match_0 = match_0.offset(1);
                *scan as core::ffi::c_int == *match_0 as core::ffi::c_int
            }
            && {
                scan = scan.offset(1);
                match_0 = match_0.offset(1);
                *scan as core::ffi::c_int == *match_0 as core::ffi::c_int
            }
            && {
                scan = scan.offset(1);
                match_0 = match_0.offset(1);
                *scan as core::ffi::c_int == *match_0 as core::ffi::c_int
            }
            && scan < strend)
        {
            break;
        }
    }
    len =
        258 as core::ffi::c_int - strend.offset_from(scan) as core::ffi::c_long as core::ffi::c_int;
    if len < 3 as core::ffi::c_int {
        return (3 as core::ffi::c_int - 1 as core::ffi::c_int) as uInt;
    }
    (*s).match_start = cur_match as uInt;
    return if len as uInt <= (*s).lookahead {
        len as uInt
    } else {
        (*s).lookahead
    };
}
unsafe extern "C" fn fill_window(mut s: *mut deflate_state) {
    let mut n: core::ffi::c_uint = 0;
    let mut m: core::ffi::c_uint = 0;
    let mut p: *mut Posf = 0 as *mut Posf;
    let mut more: core::ffi::c_uint = 0;
    let mut wsize: uInt = (*s).w_size;
    loop {
        more = ((*s).window_size)
            .wrapping_sub((*s).lookahead as ulg)
            .wrapping_sub((*s).strstart as ulg) as core::ffi::c_uint;
        if ::core::mem::size_of::<core::ffi::c_int>() as usize <= 2 as usize {
            if more == 0 as core::ffi::c_uint
                && (*s).strstart == 0 as uInt
                && (*s).lookahead == 0 as uInt
            {
                more = wsize as core::ffi::c_uint;
            } else if more == -(1 as core::ffi::c_int) as core::ffi::c_uint {
                more = more.wrapping_sub(1);
            }
        }
        if (*s).strstart
            >= wsize.wrapping_add(((*s).w_size).wrapping_sub(
                (258 as core::ffi::c_int + 3 as core::ffi::c_int + 1 as core::ffi::c_int) as uInt,
            ))
        {
            memcpy(
                (*s).window as *mut core::ffi::c_void,
                ((*s).window).offset(wsize as isize) as *const core::ffi::c_void,
                wsize as size_t,
            );
            (*s).match_start = ((*s).match_start).wrapping_sub(wsize);
            (*s).strstart = ((*s).strstart).wrapping_sub(wsize);
            (*s).block_start -= wsize as core::ffi::c_long;
            n = (*s).hash_size as core::ffi::c_uint;
            p = &mut *((*s).head).offset(n as isize) as *mut Posf;
            loop {
                p = p.offset(-1);
                m = *p as core::ffi::c_uint;
                *p = (if m >= wsize {
                    m.wrapping_sub(wsize as core::ffi::c_uint)
                } else {
                    0 as core::ffi::c_uint
                }) as Pos as Posf;
                n = n.wrapping_sub(1);
                if !(n != 0) {
                    break;
                }
            }
            n = wsize as core::ffi::c_uint;
            p = &mut *((*s).prev).offset(n as isize) as *mut Posf;
            loop {
                p = p.offset(-1);
                m = *p as core::ffi::c_uint;
                *p = (if m >= wsize {
                    m.wrapping_sub(wsize as core::ffi::c_uint)
                } else {
                    0 as core::ffi::c_uint
                }) as Pos as Posf;
                n = n.wrapping_sub(1);
                if !(n != 0) {
                    break;
                }
            }
            more = more.wrapping_add(wsize as core::ffi::c_uint);
        }
        if (*(*s).strm).avail_in == 0 as uInt {
            return;
        }
        n = (Some(((*s).zinput).expect("non-null function pointer")))
            .expect("non-null function pointer")(
            (*s).strm,
            ((*s).window)
                .offset((*s).strstart as isize)
                .offset((*s).lookahead as isize),
            more,
        ) as core::ffi::c_uint;
        (*s).lookahead = ((*s).lookahead as core::ffi::c_uint).wrapping_add(n) as uInt as uInt;
        if (*s).lookahead >= 3 as uInt {
            (*s).ins_h = *((*s).window).offset((*s).strstart as isize) as uInt;
            (*s).ins_h = ((*s).ins_h << (*s).hash_shift
                ^ *((*s).window).offset(((*s).strstart).wrapping_add(1 as uInt) as isize) as uInt)
                & (*s).hash_mask;
        }
        if !((*s).lookahead
            < (258 as core::ffi::c_int + 3 as core::ffi::c_int + 1 as core::ffi::c_int) as uInt
            && (*(*s).strm).avail_in != 0 as uInt)
        {
            break;
        }
    }
}
unsafe extern "C" fn deflate_stored(
    mut s: *mut deflate_state,
    mut flush: core::ffi::c_int,
) -> block_state {
    let mut max_block_size: ulg = 0xffff as ulg;
    let mut max_start: ulg = 0;
    if max_block_size > ((*s).pending_buf_size).wrapping_sub(5 as ulg) {
        max_block_size = ((*s).pending_buf_size).wrapping_sub(5 as ulg);
    }
    loop {
        if (*s).lookahead <= 1 as uInt {
            fill_window(s);
            if (*s).lookahead == 0 as uInt && flush == 0 as core::ffi::c_int {
                return need_more;
            }
            if (*s).lookahead == 0 as uInt {
                break;
            }
        }
        (*s).strstart = ((*s).strstart).wrapping_add((*s).lookahead);
        (*s).lookahead = 0 as uInt;
        max_start = ((*s).block_start as ulg).wrapping_add(max_block_size);
        if (*s).strstart == 0 as uInt || (*s).strstart as ulg >= max_start {
            (*s).lookahead = ((*s).strstart as ulg).wrapping_sub(max_start) as uInt;
            (*s).strstart = max_start as uInt;
            _tr_flush_block(
                s,
                if (*s).block_start >= 0 as core::ffi::c_long {
                    &mut *((*s).window).offset((*s).block_start as core::ffi::c_uint as isize)
                        as *mut Bytef as *mut charf
                } else {
                    0 as *mut charf
                },
                ((*s).strstart as core::ffi::c_long - (*s).block_start) as ulg,
                0 as core::ffi::c_int,
            );
            (*s).block_start = (*s).strstart as core::ffi::c_long;
            flush_pending((*s).strm);
            if (*(*s).strm).avail_out == 0 as uInt {
                return (if 0 as core::ffi::c_int != 0 {
                    finish_started as core::ffi::c_int
                } else {
                    need_more as core::ffi::c_int
                }) as block_state;
            }
        }
        if ((*s).strstart).wrapping_sub((*s).block_start as uInt)
            >= ((*s).w_size).wrapping_sub(
                (258 as core::ffi::c_int + 3 as core::ffi::c_int + 1 as core::ffi::c_int) as uInt,
            )
        {
            _tr_flush_block(
                s,
                if (*s).block_start >= 0 as core::ffi::c_long {
                    &mut *((*s).window).offset((*s).block_start as core::ffi::c_uint as isize)
                        as *mut Bytef as *mut charf
                } else {
                    0 as *mut charf
                },
                ((*s).strstart as core::ffi::c_long - (*s).block_start) as ulg,
                0 as core::ffi::c_int,
            );
            (*s).block_start = (*s).strstart as core::ffi::c_long;
            flush_pending((*s).strm);
            if (*(*s).strm).avail_out == 0 as uInt {
                return (if 0 as core::ffi::c_int != 0 {
                    finish_started as core::ffi::c_int
                } else {
                    need_more as core::ffi::c_int
                }) as block_state;
            }
        }
    }
    _tr_flush_block(
        s,
        if (*s).block_start >= 0 as core::ffi::c_long {
            &mut *((*s).window).offset((*s).block_start as core::ffi::c_uint as isize) as *mut Bytef
                as *mut charf
        } else {
            0 as *mut charf
        },
        ((*s).strstart as core::ffi::c_long - (*s).block_start) as ulg,
        (flush == 5 as core::ffi::c_int) as core::ffi::c_int,
    );
    (*s).block_start = (*s).strstart as core::ffi::c_long;
    flush_pending((*s).strm);
    if (*(*s).strm).avail_out == 0 as uInt {
        return (if flush == 5 as core::ffi::c_int {
            finish_started as core::ffi::c_int
        } else {
            need_more as core::ffi::c_int
        }) as block_state;
    }
    return (if flush == 5 as core::ffi::c_int {
        finish_done as core::ffi::c_int
    } else {
        block_done as core::ffi::c_int
    }) as block_state;
}
unsafe extern "C" fn deflate_fast(
    mut s: *mut deflate_state,
    mut flush: core::ffi::c_int,
) -> block_state {
    let mut hash_head: IPos = 0 as IPos;
    let mut bflush: core::ffi::c_int = 0;
    loop {
        if (*s).lookahead
            < (258 as core::ffi::c_int + 3 as core::ffi::c_int + 1 as core::ffi::c_int) as uInt
        {
            fill_window(s);
            if (*s).lookahead
                < (258 as core::ffi::c_int + 3 as core::ffi::c_int + 1 as core::ffi::c_int) as uInt
                && flush == 0 as core::ffi::c_int
            {
                return need_more;
            }
            if (*s).lookahead == 0 as uInt {
                break;
            }
        }
        if (*s).lookahead >= 3 as uInt {
            (*s).ins_h = ((*s).ins_h << (*s).hash_shift
                ^ *((*s).window).offset(
                    ((*s).strstart)
                        .wrapping_add((3 as core::ffi::c_int - 1 as core::ffi::c_int) as uInt)
                        as isize,
                ) as uInt)
                & (*s).hash_mask;
            let ref mut fresh41 = *((*s).prev).offset(((*s).strstart & (*s).w_mask) as isize);
            *fresh41 = *((*s).head).offset((*s).ins_h as isize);
            hash_head = *fresh41 as IPos;
            *((*s).head).offset((*s).ins_h as isize) = (*s).strstart as Pos as Posf;
        }
        if hash_head != 0 as IPos
            && ((*s).strstart as IPos).wrapping_sub(hash_head)
                <= ((*s).w_size).wrapping_sub(
                    (258 as core::ffi::c_int + 3 as core::ffi::c_int + 1 as core::ffi::c_int)
                        as uInt,
                )
        {
            if (*s).strategy != 2 as core::ffi::c_int && (*s).strategy != 3 as core::ffi::c_int {
                (*s).match_length = longest_match(s, hash_head);
            } else if (*s).strategy == 3 as core::ffi::c_int
                && ((*s).strstart as IPos).wrapping_sub(hash_head) == 1 as core::ffi::c_uint
            {
                (*s).match_length = longest_match_fast(s, hash_head);
            }
        }
        if (*s).match_length >= 3 as uInt {
            let mut len: uch = ((*s).match_length).wrapping_sub(3 as uInt) as uch;
            let mut dist: ush = ((*s).strstart).wrapping_sub((*s).match_start) as ush;
            *((*s).d_buf).offset((*s).last_lit as isize) = dist as ushf;
            let fresh42 = (*s).last_lit;
            (*s).last_lit = ((*s).last_lit).wrapping_add(1);
            *((*s).l_buf).offset(fresh42 as isize) = len as uchf;
            dist = dist.wrapping_sub(1);
            (*s).dyn_ltree[(*_length_code.as_ptr().offset(len as isize) as core::ffi::c_int
                + 256 as core::ffi::c_int
                + 1 as core::ffi::c_int) as usize]
                .fc
                .freq = ((*s).dyn_ltree[(*_length_code.as_ptr().offset(len as isize)
                as core::ffi::c_int
                + 256 as core::ffi::c_int
                + 1 as core::ffi::c_int) as usize]
                .fc
                .freq)
                .wrapping_add(1);
            (*s).dyn_dtree[(if (dist as core::ffi::c_int) < 256 as core::ffi::c_int {
                *_dist_code.as_ptr().offset(dist as isize) as core::ffi::c_int
            } else {
                *_dist_code.as_ptr().offset(
                    (256 as core::ffi::c_int + (dist as core::ffi::c_int >> 7 as core::ffi::c_int))
                        as isize,
                ) as core::ffi::c_int
            }) as usize]
                .fc
                .freq = ((*s).dyn_dtree[(if (dist as core::ffi::c_int) < 256 as core::ffi::c_int {
                *_dist_code.as_ptr().offset(dist as isize) as core::ffi::c_int
            } else {
                *_dist_code.as_ptr().offset(
                    (256 as core::ffi::c_int + (dist as core::ffi::c_int >> 7 as core::ffi::c_int))
                        as isize,
                ) as core::ffi::c_int
            }) as usize]
                .fc
                .freq)
                .wrapping_add(1);
            bflush =
                ((*s).last_lit == ((*s).lit_bufsize).wrapping_sub(1 as uInt)) as core::ffi::c_int;
            (*s).lookahead = ((*s).lookahead).wrapping_sub((*s).match_length);
            if (*s).match_length <= (*s).max_lazy_match && (*s).lookahead >= 3 as uInt {
                (*s).match_length = ((*s).match_length).wrapping_sub(1);
                loop {
                    (*s).strstart = ((*s).strstart).wrapping_add(1);
                    (*s).ins_h =
                        ((*s).ins_h << (*s).hash_shift
                            ^ *((*s).window).offset(((*s).strstart).wrapping_add(
                                (3 as core::ffi::c_int - 1 as core::ffi::c_int) as uInt,
                            ) as isize) as uInt)
                            & (*s).hash_mask;
                    let ref mut fresh43 =
                        *((*s).prev).offset(((*s).strstart & (*s).w_mask) as isize);
                    *fresh43 = *((*s).head).offset((*s).ins_h as isize);
                    hash_head = *fresh43 as IPos;
                    *((*s).head).offset((*s).ins_h as isize) = (*s).strstart as Pos as Posf;
                    (*s).match_length = ((*s).match_length).wrapping_sub(1);
                    if !((*s).match_length != 0 as uInt) {
                        break;
                    }
                }
                (*s).strstart = ((*s).strstart).wrapping_add(1);
            } else {
                (*s).strstart = ((*s).strstart).wrapping_add((*s).match_length);
                (*s).match_length = 0 as uInt;
                (*s).ins_h = *((*s).window).offset((*s).strstart as isize) as uInt;
                (*s).ins_h = ((*s).ins_h << (*s).hash_shift
                    ^ *((*s).window).offset(((*s).strstart).wrapping_add(1 as uInt) as isize)
                        as uInt)
                    & (*s).hash_mask;
            }
        } else {
            let mut cc: uch = *((*s).window).offset((*s).strstart as isize);
            *((*s).d_buf).offset((*s).last_lit as isize) = 0 as ushf;
            let fresh44 = (*s).last_lit;
            (*s).last_lit = ((*s).last_lit).wrapping_add(1);
            *((*s).l_buf).offset(fresh44 as isize) = cc as uchf;
            (*s).dyn_ltree[cc as usize].fc.freq =
                ((*s).dyn_ltree[cc as usize].fc.freq).wrapping_add(1);
            bflush =
                ((*s).last_lit == ((*s).lit_bufsize).wrapping_sub(1 as uInt)) as core::ffi::c_int;
            (*s).lookahead = ((*s).lookahead).wrapping_sub(1);
            (*s).strstart = ((*s).strstart).wrapping_add(1);
        }
        if bflush != 0 {
            _tr_flush_block(
                s,
                if (*s).block_start >= 0 as core::ffi::c_long {
                    &mut *((*s).window).offset((*s).block_start as core::ffi::c_uint as isize)
                        as *mut Bytef as *mut charf
                } else {
                    0 as *mut charf
                },
                ((*s).strstart as core::ffi::c_long - (*s).block_start) as ulg,
                0 as core::ffi::c_int,
            );
            (*s).block_start = (*s).strstart as core::ffi::c_long;
            flush_pending((*s).strm);
            if (*(*s).strm).avail_out == 0 as uInt {
                return (if 0 as core::ffi::c_int != 0 {
                    finish_started as core::ffi::c_int
                } else {
                    need_more as core::ffi::c_int
                }) as block_state;
            }
        }
    }
    _tr_flush_block(
        s,
        if (*s).block_start >= 0 as core::ffi::c_long {
            &mut *((*s).window).offset((*s).block_start as core::ffi::c_uint as isize) as *mut Bytef
                as *mut charf
        } else {
            0 as *mut charf
        },
        ((*s).strstart as core::ffi::c_long - (*s).block_start) as ulg,
        (flush == 5 as core::ffi::c_int) as core::ffi::c_int,
    );
    (*s).block_start = (*s).strstart as core::ffi::c_long;
    flush_pending((*s).strm);
    if (*(*s).strm).avail_out == 0 as uInt {
        return (if flush == 5 as core::ffi::c_int {
            finish_started as core::ffi::c_int
        } else {
            need_more as core::ffi::c_int
        }) as block_state;
    }
    return (if flush == 5 as core::ffi::c_int {
        finish_done as core::ffi::c_int
    } else {
        block_done as core::ffi::c_int
    }) as block_state;
}
unsafe extern "C" fn deflate_slow(
    mut s: *mut deflate_state,
    mut flush: core::ffi::c_int,
) -> block_state {
    let mut hash_head: IPos = 0 as IPos;
    let mut bflush: core::ffi::c_int = 0;
    loop {
        if (*s).lookahead
            < (258 as core::ffi::c_int + 3 as core::ffi::c_int + 1 as core::ffi::c_int) as uInt
        {
            fill_window(s);
            if (*s).lookahead
                < (258 as core::ffi::c_int + 3 as core::ffi::c_int + 1 as core::ffi::c_int) as uInt
                && flush == 0 as core::ffi::c_int
            {
                return need_more;
            }
            if (*s).lookahead == 0 as uInt {
                break;
            }
        }
        if (*s).lookahead >= 3 as uInt {
            (*s).ins_h = ((*s).ins_h << (*s).hash_shift
                ^ *((*s).window).offset(
                    ((*s).strstart)
                        .wrapping_add((3 as core::ffi::c_int - 1 as core::ffi::c_int) as uInt)
                        as isize,
                ) as uInt)
                & (*s).hash_mask;
            let ref mut fresh36 = *((*s).prev).offset(((*s).strstart & (*s).w_mask) as isize);
            *fresh36 = *((*s).head).offset((*s).ins_h as isize);
            hash_head = *fresh36 as IPos;
            *((*s).head).offset((*s).ins_h as isize) = (*s).strstart as Pos as Posf;
        }
        (*s).prev_length = (*s).match_length;
        (*s).prev_match = (*s).match_start as IPos;
        (*s).match_length = (3 as core::ffi::c_int - 1 as core::ffi::c_int) as uInt;
        if hash_head != 0 as IPos
            && (*s).prev_length < (*s).max_lazy_match
            && ((*s).strstart as IPos).wrapping_sub(hash_head)
                <= ((*s).w_size).wrapping_sub(
                    (258 as core::ffi::c_int + 3 as core::ffi::c_int + 1 as core::ffi::c_int)
                        as uInt,
                )
        {
            if (*s).strategy != 2 as core::ffi::c_int && (*s).strategy != 3 as core::ffi::c_int {
                (*s).match_length = longest_match(s, hash_head);
            } else if (*s).strategy == 3 as core::ffi::c_int
                && ((*s).strstart as IPos).wrapping_sub(hash_head) == 1 as core::ffi::c_uint
            {
                (*s).match_length = longest_match_fast(s, hash_head);
            }
            if (*s).match_length <= 5 as uInt
                && ((*s).strategy == 1 as core::ffi::c_int
                    || (*s).match_length == 3 as uInt
                        && ((*s).strstart).wrapping_sub((*s).match_start) > 4096 as uInt)
            {
                (*s).match_length = (3 as core::ffi::c_int - 1 as core::ffi::c_int) as uInt;
            }
        }
        if (*s).prev_length >= 3 as uInt && (*s).match_length <= (*s).prev_length {
            let mut max_insert: uInt = ((*s).strstart)
                .wrapping_add((*s).lookahead)
                .wrapping_sub(3 as uInt);
            let mut len: uch = ((*s).prev_length).wrapping_sub(3 as uInt) as uch;
            let mut dist: ush = ((*s).strstart as IPos)
                .wrapping_sub(1 as IPos)
                .wrapping_sub((*s).prev_match) as ush;
            *((*s).d_buf).offset((*s).last_lit as isize) = dist as ushf;
            let fresh37 = (*s).last_lit;
            (*s).last_lit = ((*s).last_lit).wrapping_add(1);
            *((*s).l_buf).offset(fresh37 as isize) = len as uchf;
            dist = dist.wrapping_sub(1);
            (*s).dyn_ltree[(*_length_code.as_ptr().offset(len as isize) as core::ffi::c_int
                + 256 as core::ffi::c_int
                + 1 as core::ffi::c_int) as usize]
                .fc
                .freq = ((*s).dyn_ltree[(*_length_code.as_ptr().offset(len as isize)
                as core::ffi::c_int
                + 256 as core::ffi::c_int
                + 1 as core::ffi::c_int) as usize]
                .fc
                .freq)
                .wrapping_add(1);
            (*s).dyn_dtree[(if (dist as core::ffi::c_int) < 256 as core::ffi::c_int {
                *_dist_code.as_ptr().offset(dist as isize) as core::ffi::c_int
            } else {
                *_dist_code.as_ptr().offset(
                    (256 as core::ffi::c_int + (dist as core::ffi::c_int >> 7 as core::ffi::c_int))
                        as isize,
                ) as core::ffi::c_int
            }) as usize]
                .fc
                .freq = ((*s).dyn_dtree[(if (dist as core::ffi::c_int) < 256 as core::ffi::c_int {
                *_dist_code.as_ptr().offset(dist as isize) as core::ffi::c_int
            } else {
                *_dist_code.as_ptr().offset(
                    (256 as core::ffi::c_int + (dist as core::ffi::c_int >> 7 as core::ffi::c_int))
                        as isize,
                ) as core::ffi::c_int
            }) as usize]
                .fc
                .freq)
                .wrapping_add(1);
            bflush =
                ((*s).last_lit == ((*s).lit_bufsize).wrapping_sub(1 as uInt)) as core::ffi::c_int;
            (*s).lookahead =
                ((*s).lookahead).wrapping_sub(((*s).prev_length).wrapping_sub(1 as uInt));
            (*s).prev_length = ((*s).prev_length).wrapping_sub(2 as uInt);
            loop {
                (*s).strstart = ((*s).strstart).wrapping_add(1);
                if (*s).strstart <= max_insert {
                    (*s).ins_h =
                        ((*s).ins_h << (*s).hash_shift
                            ^ *((*s).window).offset(((*s).strstart).wrapping_add(
                                (3 as core::ffi::c_int - 1 as core::ffi::c_int) as uInt,
                            ) as isize) as uInt)
                            & (*s).hash_mask;
                    let ref mut fresh38 =
                        *((*s).prev).offset(((*s).strstart & (*s).w_mask) as isize);
                    *fresh38 = *((*s).head).offset((*s).ins_h as isize);
                    hash_head = *fresh38 as IPos;
                    *((*s).head).offset((*s).ins_h as isize) = (*s).strstart as Pos as Posf;
                }
                (*s).prev_length = ((*s).prev_length).wrapping_sub(1);
                if !((*s).prev_length != 0 as uInt) {
                    break;
                }
            }
            (*s).match_available = 0 as core::ffi::c_int;
            (*s).match_length = (3 as core::ffi::c_int - 1 as core::ffi::c_int) as uInt;
            (*s).strstart = ((*s).strstart).wrapping_add(1);
            if bflush != 0 {
                _tr_flush_block(
                    s,
                    if (*s).block_start >= 0 as core::ffi::c_long {
                        &mut *((*s).window).offset((*s).block_start as core::ffi::c_uint as isize)
                            as *mut Bytef as *mut charf
                    } else {
                        0 as *mut charf
                    },
                    ((*s).strstart as core::ffi::c_long - (*s).block_start) as ulg,
                    0 as core::ffi::c_int,
                );
                (*s).block_start = (*s).strstart as core::ffi::c_long;
                flush_pending((*s).strm);
                if (*(*s).strm).avail_out == 0 as uInt {
                    return (if 0 as core::ffi::c_int != 0 {
                        finish_started as core::ffi::c_int
                    } else {
                        need_more as core::ffi::c_int
                    }) as block_state;
                }
            }
        } else if (*s).match_available != 0 {
            let mut cc: uch =
                *((*s).window).offset(((*s).strstart).wrapping_sub(1 as uInt) as isize);
            *((*s).d_buf).offset((*s).last_lit as isize) = 0 as ushf;
            let fresh39 = (*s).last_lit;
            (*s).last_lit = ((*s).last_lit).wrapping_add(1);
            *((*s).l_buf).offset(fresh39 as isize) = cc as uchf;
            (*s).dyn_ltree[cc as usize].fc.freq =
                ((*s).dyn_ltree[cc as usize].fc.freq).wrapping_add(1);
            bflush =
                ((*s).last_lit == ((*s).lit_bufsize).wrapping_sub(1 as uInt)) as core::ffi::c_int;
            if bflush != 0 {
                _tr_flush_block(
                    s,
                    if (*s).block_start >= 0 as core::ffi::c_long {
                        &mut *((*s).window).offset((*s).block_start as core::ffi::c_uint as isize)
                            as *mut Bytef as *mut charf
                    } else {
                        0 as *mut charf
                    },
                    ((*s).strstart as core::ffi::c_long - (*s).block_start) as ulg,
                    0 as core::ffi::c_int,
                );
                (*s).block_start = (*s).strstart as core::ffi::c_long;
                flush_pending((*s).strm);
            }
            (*s).strstart = ((*s).strstart).wrapping_add(1);
            (*s).lookahead = ((*s).lookahead).wrapping_sub(1);
            if (*(*s).strm).avail_out == 0 as uInt {
                return need_more;
            }
        } else {
            (*s).match_available = 1 as core::ffi::c_int;
            (*s).strstart = ((*s).strstart).wrapping_add(1);
            (*s).lookahead = ((*s).lookahead).wrapping_sub(1);
        }
    }
    if (*s).match_available != 0 {
        let mut cc_0: uch = *((*s).window).offset(((*s).strstart).wrapping_sub(1 as uInt) as isize);
        *((*s).d_buf).offset((*s).last_lit as isize) = 0 as ushf;
        let fresh40 = (*s).last_lit;
        (*s).last_lit = ((*s).last_lit).wrapping_add(1);
        *((*s).l_buf).offset(fresh40 as isize) = cc_0 as uchf;
        (*s).dyn_ltree[cc_0 as usize].fc.freq =
            ((*s).dyn_ltree[cc_0 as usize].fc.freq).wrapping_add(1);
        bflush = ((*s).last_lit == ((*s).lit_bufsize).wrapping_sub(1 as uInt)) as core::ffi::c_int;
        (*s).match_available = 0 as core::ffi::c_int;
    }
    _tr_flush_block(
        s,
        if (*s).block_start >= 0 as core::ffi::c_long {
            &mut *((*s).window).offset((*s).block_start as core::ffi::c_uint as isize) as *mut Bytef
                as *mut charf
        } else {
            0 as *mut charf
        },
        ((*s).strstart as core::ffi::c_long - (*s).block_start) as ulg,
        (flush == 5 as core::ffi::c_int) as core::ffi::c_int,
    );
    (*s).block_start = (*s).strstart as core::ffi::c_long;
    flush_pending((*s).strm);
    if (*(*s).strm).avail_out == 0 as uInt {
        return (if flush == 5 as core::ffi::c_int {
            finish_started as core::ffi::c_int
        } else {
            need_more as core::ffi::c_int
        }) as block_state;
    }
    return (if flush == 5 as core::ffi::c_int {
        finish_done as core::ffi::c_int
    } else {
        block_done as core::ffi::c_int
    }) as block_state;
}
#[export_name = "xnu_rust_zlib_zlib_deflate_memory_size"]
pub unsafe extern "C" fn zlib_deflate_memory_size(
    mut wbits: core::ffi::c_int,
    mut memlevel: core::ffi::c_int,
) -> uLong {
    return (31 as uLong)
        .wrapping_add(::core::mem::size_of::<deflate_state>() as uLong)
        .wrapping_add(((1 as core::ffi::c_int) << wbits + 2 as core::ffi::c_int) as uLong)
        .wrapping_add(((1 as core::ffi::c_int) << memlevel + 9 as core::ffi::c_int) as uLong);
}
