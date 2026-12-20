// Generated from libkern/zlib/inflate.c; see README.md and LICENSE.sources.

#[cfg(all(target_arch = "aarch64", target_vendor = "apple"))]
compile_error!("Apple AArch64 native callback storage is unverified; use C-owned call shims, not Rust function-pointer loads");
#[repr(C)]
pub struct internal_state {
    _private: [u8; 0],
}
extern "C" {
    #[link_name = "xnu_rust_zlib_adler32"]
    fn adler32(adler: uLong, buf: *const Bytef, len: uInt) -> uLong;
    #[link_name = "xnu_rust_zlib_z_crc32"]
    fn z_crc32(crc: uLong, buf: *const Bytef, len: uInt) -> uLong;
    fn memcpy(
        __dest: *mut core::ffi::c_void,
        __src: *const core::ffi::c_void,
        __n: size_t,
    ) -> *mut core::ffi::c_void;
    #[link_name = "xnu_rust_zlib_inflate_table"]
    fn inflate_table(
        type_0: codetype,
        lens: *mut core::ffi::c_ushort,
        codes: core::ffi::c_uint,
        table: *mut *mut code,
        bits: *mut core::ffi::c_uint,
        work: *mut core::ffi::c_ushort,
    ) -> core::ffi::c_int;
    #[link_name = "xnu_rust_zlib_inflate_fast"]
    fn inflate_fast(strm: z_streamp, start: core::ffi::c_uint);
}
pub type Byte = core::ffi::c_uchar;
pub type uInt = core::ffi::c_uint;
pub type uLong = core::ffi::c_ulong;
pub type Bytef = Byte;
pub type voidpf = *mut core::ffi::c_void;
pub type alloc_func = Option<unsafe extern "C" fn(voidpf, uInt, uInt) -> voidpf>;
pub type free_func = Option<unsafe extern "C" fn(voidpf, voidpf) -> ()>;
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
pub type gz_header = gz_header_s;
pub type gz_headerp = *mut gz_header;
pub const TYPE: inflate_mode = 11;
pub type inflate_mode = core::ffi::c_uint;
pub const SYNC: inflate_mode = 29;
pub const MEM: inflate_mode = 28;
pub const BAD: inflate_mode = 27;
pub const DONE: inflate_mode = 26;
pub const LENGTH: inflate_mode = 25;
pub const CHECK: inflate_mode = 24;
pub const LIT: inflate_mode = 23;
pub const MATCH: inflate_mode = 22;
pub const DISTEXT: inflate_mode = 21;
pub const DIST: inflate_mode = 20;
pub const LENEXT: inflate_mode = 19;
pub const LEN: inflate_mode = 18;
pub const CODELENS: inflate_mode = 17;
pub const LENLENS: inflate_mode = 16;
pub const TABLE: inflate_mode = 15;
pub const COPY: inflate_mode = 14;
pub const STORED: inflate_mode = 13;
pub const TYPEDO: inflate_mode = 12;
pub const DICT: inflate_mode = 10;
pub const DICTID: inflate_mode = 9;
pub const HCRC: inflate_mode = 8;
pub const COMMENT: inflate_mode = 7;
pub const NAME: inflate_mode = 6;
pub const EXTRA: inflate_mode = 5;
pub const EXLEN: inflate_mode = 4;
pub const OS: inflate_mode = 3;
pub const TIME: inflate_mode = 2;
pub const FLAGS: inflate_mode = 1;
pub const HEAD: inflate_mode = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct inflate_state {
    pub mode: inflate_mode,
    pub last: core::ffi::c_int,
    pub wrap: core::ffi::c_int,
    pub havedict: core::ffi::c_int,
    pub flags: core::ffi::c_int,
    pub dmax: core::ffi::c_uint,
    pub check: core::ffi::c_ulong,
    pub total: core::ffi::c_ulong,
    pub head: gz_headerp,
    pub wbits: core::ffi::c_uint,
    pub wsize: core::ffi::c_uint,
    pub whave: core::ffi::c_uint,
    pub write: core::ffi::c_uint,
    pub window: *mut core::ffi::c_uchar,
    pub hold: core::ffi::c_ulong,
    pub bits: core::ffi::c_uint,
    pub length: core::ffi::c_uint,
    pub offset: core::ffi::c_uint,
    pub extra: core::ffi::c_uint,
    pub lencode: *const code,
    pub distcode: *const code,
    pub lenbits: core::ffi::c_uint,
    pub distbits: core::ffi::c_uint,
    pub ncode: core::ffi::c_uint,
    pub nlen: core::ffi::c_uint,
    pub ndist: core::ffi::c_uint,
    pub have: core::ffi::c_uint,
    pub next: *mut code,
    pub lens: [core::ffi::c_ushort; 320],
    pub work: [core::ffi::c_ushort; 288],
    pub codes: [code; 2048],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct code {
    pub op: core::ffi::c_uchar,
    pub bits: core::ffi::c_uchar,
    pub val: core::ffi::c_ushort,
}
pub type size_t = usize;
pub type codetype = core::ffi::c_uint;
pub const DISTS: codetype = 2;
pub const LENS: codetype = 1;
pub const CODES: codetype = 0;
#[export_name = "xnu_rust_zlib_inflateReset"]
pub unsafe extern "C" fn inflateReset(mut strm: z_streamp) -> core::ffi::c_int {
    let mut state: *mut inflate_state = 0 as *mut inflate_state;
    if strm.is_null() || ((*strm).state).is_null() {
        return -(2 as core::ffi::c_int);
    }
    state = (*strm).state as *mut inflate_state;
    (*state).total = 0 as core::ffi::c_ulong;
    (*strm).total_out = (*state).total as uLong;
    (*strm).total_in = (*strm).total_out;
    (*strm).msg = 0 as *mut core::ffi::c_char;
    (*strm).adler = 1 as uLong;
    (*state).mode = HEAD;
    (*state).last = 0 as core::ffi::c_int;
    (*state).havedict = 0 as core::ffi::c_int;
    (*state).dmax = 32768 as core::ffi::c_uint;
    (*state).head = 0 as gz_headerp;
    (*state).wsize = 0 as core::ffi::c_uint;
    (*state).whave = 0 as core::ffi::c_uint;
    (*state).write = 0 as core::ffi::c_uint;
    (*state).hold = 0 as core::ffi::c_ulong;
    (*state).bits = 0 as core::ffi::c_uint;
    (*state).next = ((*state).codes).as_mut_ptr();
    (*state).distcode = (*state).next;
    (*state).lencode = (*state).distcode;
    return 0 as core::ffi::c_int;
}
#[export_name = "xnu_rust_zlib_inflatePrime"]
pub unsafe extern "C" fn inflatePrime(
    mut strm: z_streamp,
    mut bits: core::ffi::c_int,
    mut value: core::ffi::c_int,
) -> core::ffi::c_int {
    let mut state: *mut inflate_state = 0 as *mut inflate_state;
    if strm.is_null() || ((*strm).state).is_null() {
        return -(2 as core::ffi::c_int);
    }
    state = (*strm).state as *mut inflate_state;
    if bits > 16 as core::ffi::c_int
        || ((*state).bits).wrapping_add(bits as core::ffi::c_uint) > 32 as core::ffi::c_uint
    {
        return -(2 as core::ffi::c_int);
    }
    value = (value as core::ffi::c_long
        & ((1 as core::ffi::c_long) << bits) - 1 as core::ffi::c_long)
        as core::ffi::c_int;
    (*state).hold = ((*state).hold).wrapping_add((value << (*state).bits) as core::ffi::c_ulong);
    (*state).bits = ((*state).bits).wrapping_add(bits as core::ffi::c_uint);
    return 0 as core::ffi::c_int;
}
#[export_name = "xnu_rust_zlib_inflateInit2_"]
pub unsafe extern "C" fn inflateInit2_(
    mut strm: z_streamp,
    mut windowBits: core::ffi::c_int,
    mut version: *const core::ffi::c_char,
    mut stream_size: core::ffi::c_int,
) -> core::ffi::c_int {
    let mut state: *mut inflate_state = 0 as *mut inflate_state;
    if version.is_null()
        || *version.offset(0 as core::ffi::c_int as isize) as core::ffi::c_int
            != ::core::mem::transmute::<[u8; 6], [core::ffi::c_char; 6]>(*b"1.2.3\0")
                [0 as core::ffi::c_int as usize] as core::ffi::c_int
        || stream_size != ::core::mem::size_of::<z_stream>() as core::ffi::c_int
    {
        return -(6 as core::ffi::c_int);
    }
    if strm.is_null() {
        return -(2 as core::ffi::c_int);
    }
    (*strm).msg = 0 as *mut core::ffi::c_char;
    state = (Some(((*strm).zalloc).expect("non-null function pointer")))
        .expect("non-null function pointer")(
        (*strm).opaque,
        1 as uInt,
        ::core::mem::size_of::<inflate_state>() as uInt,
    ) as *mut inflate_state;
    if state.is_null() {
        return -(4 as core::ffi::c_int);
    }
    (*strm).state = state as *mut internal_state;
    if windowBits < 0 as core::ffi::c_int {
        (*state).wrap = 0 as core::ffi::c_int;
        windowBits = -windowBits;
    } else {
        (*state).wrap = (windowBits >> 4 as core::ffi::c_int) + 1 as core::ffi::c_int;
        if windowBits < 48 as core::ffi::c_int {
            windowBits &= 15 as core::ffi::c_int;
        }
    }
    if windowBits < 8 as core::ffi::c_int || windowBits > 15 as core::ffi::c_int {
        (Some(((*strm).zfree).expect("non-null function pointer")))
            .expect("non-null function pointer")((*strm).opaque, state as voidpf);
        (*strm).state = 0 as *mut internal_state;
        return -(2 as core::ffi::c_int);
    }
    (*state).wbits = windowBits as core::ffi::c_uint;
    (*state).window = 0 as *mut core::ffi::c_uchar;
    return inflateReset(strm);
}
#[export_name = "xnu_rust_zlib_inflateInit_"]
pub unsafe extern "C" fn inflateInit_(
    mut strm: z_streamp,
    mut version: *const core::ffi::c_char,
    mut stream_size: core::ffi::c_int,
) -> core::ffi::c_int {
    return inflateInit2_(strm, 15 as core::ffi::c_int, version, stream_size);
}
unsafe extern "C" fn fixedtables(mut state: *mut inflate_state) {
    static mut lenfix: [code; 512] = [
        {
            let mut init = code {
                op: 96 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 0 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 80 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 16 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 20 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 115 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 18 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 31 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 112 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 48 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 192 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 16 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 10 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 96 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 32 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 160 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 0 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 128 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 64 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 224 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 16 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 6 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 88 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 24 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 144 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 19 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 59 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 120 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 56 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 208 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 17 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 17 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 104 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 40 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 176 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 8 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 136 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 72 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 240 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 16 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 4 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 84 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 20 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 21 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 227 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 19 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 43 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 116 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 52 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 200 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 17 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 13 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 100 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 36 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 168 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 4 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 132 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 68 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 232 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 16 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 8 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 92 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 28 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 152 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 20 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 83 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 124 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 60 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 216 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 18 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 23 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 108 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 44 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 184 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 12 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 140 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 76 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 248 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 16 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 3 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 82 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 18 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 21 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 163 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 19 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 35 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 114 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 50 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 196 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 17 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 11 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 98 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 34 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 164 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 2 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 130 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 66 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 228 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 16 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 7 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 90 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 26 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 148 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 20 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 67 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 122 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 58 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 212 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 18 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 19 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 106 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 42 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 180 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 10 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 138 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 74 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 244 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 16 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 5 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 86 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 22 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 64 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 0 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 19 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 51 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 118 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 54 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 204 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 17 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 15 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 102 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 38 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 172 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 6 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 134 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 70 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 236 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 16 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 9 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 94 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 30 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 156 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 20 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 99 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 126 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 62 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 220 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 18 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 27 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 110 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 46 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 188 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 14 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 142 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 78 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 252 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 96 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 0 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 81 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 17 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 21 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 131 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 18 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 31 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 113 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 49 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 194 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 16 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 10 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 97 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 33 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 162 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 1 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 129 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 65 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 226 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 16 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 6 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 89 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 25 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 146 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 19 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 59 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 121 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 57 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 210 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 17 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 17 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 105 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 41 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 178 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 9 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 137 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 73 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 242 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 16 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 4 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 85 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 21 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 16 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 258 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 19 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 43 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 117 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 53 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 202 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 17 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 13 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 101 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 37 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 170 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 5 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 133 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 69 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 234 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 16 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 8 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 93 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 29 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 154 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 20 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 83 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 125 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 61 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 218 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 18 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 23 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 109 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 45 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 186 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 13 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 141 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 77 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 250 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 16 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 3 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 83 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 19 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 21 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 195 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 19 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 35 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 115 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 51 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 198 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 17 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 11 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 99 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 35 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 166 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 3 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 131 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 67 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 230 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 16 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 7 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 91 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 27 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 150 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 20 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 67 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 123 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 59 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 214 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 18 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 19 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 107 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 43 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 182 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 11 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 139 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 75 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 246 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 16 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 5 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 87 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 23 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 64 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 0 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 19 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 51 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 119 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 55 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 206 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 17 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 15 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 103 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 39 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 174 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 7 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 135 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 71 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 238 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 16 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 9 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 95 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 31 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 158 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 20 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 99 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 127 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 63 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 222 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 18 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 27 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 111 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 47 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 190 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 15 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 143 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 79 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 254 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 96 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 0 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 80 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 16 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 20 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 115 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 18 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 31 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 112 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 48 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 193 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 16 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 10 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 96 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 32 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 161 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 0 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 128 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 64 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 225 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 16 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 6 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 88 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 24 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 145 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 19 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 59 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 120 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 56 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 209 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 17 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 17 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 104 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 40 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 177 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 8 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 136 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 72 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 241 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 16 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 4 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 84 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 20 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 21 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 227 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 19 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 43 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 116 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 52 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 201 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 17 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 13 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 100 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 36 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 169 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 4 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 132 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 68 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 233 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 16 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 8 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 92 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 28 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 153 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 20 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 83 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 124 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 60 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 217 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 18 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 23 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 108 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 44 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 185 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 12 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 140 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 76 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 249 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 16 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 3 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 82 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 18 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 21 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 163 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 19 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 35 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 114 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 50 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 197 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 17 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 11 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 98 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 34 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 165 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 2 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 130 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 66 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 229 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 16 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 7 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 90 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 26 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 149 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 20 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 67 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 122 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 58 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 213 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 18 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 19 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 106 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 42 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 181 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 10 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 138 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 74 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 245 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 16 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 5 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 86 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 22 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 64 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 0 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 19 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 51 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 118 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 54 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 205 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 17 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 15 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 102 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 38 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 173 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 6 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 134 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 70 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 237 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 16 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 9 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 94 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 30 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 157 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 20 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 99 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 126 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 62 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 221 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 18 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 27 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 110 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 46 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 189 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 14 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 142 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 78 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 253 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 96 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 0 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 81 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 17 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 21 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 131 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 18 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 31 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 113 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 49 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 195 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 16 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 10 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 97 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 33 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 163 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 1 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 129 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 65 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 227 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 16 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 6 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 89 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 25 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 147 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 19 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 59 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 121 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 57 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 211 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 17 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 17 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 105 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 41 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 179 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 9 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 137 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 73 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 243 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 16 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 4 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 85 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 21 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 16 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 258 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 19 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 43 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 117 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 53 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 203 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 17 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 13 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 101 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 37 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 171 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 5 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 133 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 69 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 235 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 16 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 8 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 93 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 29 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 155 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 20 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 83 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 125 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 61 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 219 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 18 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 23 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 109 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 45 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 187 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 13 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 141 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 77 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 251 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 16 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 3 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 83 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 19 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 21 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 195 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 19 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 35 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 115 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 51 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 199 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 17 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 11 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 99 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 35 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 167 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 3 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 131 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 67 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 231 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 16 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 7 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 91 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 27 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 151 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 20 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 67 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 123 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 59 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 215 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 18 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 19 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 107 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 43 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 183 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 11 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 139 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 75 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 247 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 16 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 5 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 87 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 23 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 64 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 0 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 19 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 51 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 119 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 55 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 207 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 17 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 15 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 103 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 39 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 175 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 7 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 135 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 71 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 239 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 16 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 9 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 95 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 31 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 159 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 20 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 99 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 127 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 63 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 223 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 18 as core::ffi::c_uchar,
                bits: 7 as core::ffi::c_uchar,
                val: 27 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 111 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 47 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 191 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 15 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 143 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 8 as core::ffi::c_uchar,
                val: 79 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 0 as core::ffi::c_uchar,
                bits: 9 as core::ffi::c_uchar,
                val: 255 as core::ffi::c_ushort,
            };
            init
        },
    ];
    static mut distfix: [code; 32] = [
        {
            let mut init = code {
                op: 16 as core::ffi::c_uchar,
                bits: 5 as core::ffi::c_uchar,
                val: 1 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 23 as core::ffi::c_uchar,
                bits: 5 as core::ffi::c_uchar,
                val: 257 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 19 as core::ffi::c_uchar,
                bits: 5 as core::ffi::c_uchar,
                val: 17 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 27 as core::ffi::c_uchar,
                bits: 5 as core::ffi::c_uchar,
                val: 4097 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 17 as core::ffi::c_uchar,
                bits: 5 as core::ffi::c_uchar,
                val: 5 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 25 as core::ffi::c_uchar,
                bits: 5 as core::ffi::c_uchar,
                val: 1025 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 21 as core::ffi::c_uchar,
                bits: 5 as core::ffi::c_uchar,
                val: 65 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 29 as core::ffi::c_uchar,
                bits: 5 as core::ffi::c_uchar,
                val: 16385 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 16 as core::ffi::c_uchar,
                bits: 5 as core::ffi::c_uchar,
                val: 3 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 24 as core::ffi::c_uchar,
                bits: 5 as core::ffi::c_uchar,
                val: 513 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 20 as core::ffi::c_uchar,
                bits: 5 as core::ffi::c_uchar,
                val: 33 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 28 as core::ffi::c_uchar,
                bits: 5 as core::ffi::c_uchar,
                val: 8193 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 18 as core::ffi::c_uchar,
                bits: 5 as core::ffi::c_uchar,
                val: 9 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 26 as core::ffi::c_uchar,
                bits: 5 as core::ffi::c_uchar,
                val: 2049 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 22 as core::ffi::c_uchar,
                bits: 5 as core::ffi::c_uchar,
                val: 129 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 64 as core::ffi::c_uchar,
                bits: 5 as core::ffi::c_uchar,
                val: 0 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 16 as core::ffi::c_uchar,
                bits: 5 as core::ffi::c_uchar,
                val: 2 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 23 as core::ffi::c_uchar,
                bits: 5 as core::ffi::c_uchar,
                val: 385 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 19 as core::ffi::c_uchar,
                bits: 5 as core::ffi::c_uchar,
                val: 25 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 27 as core::ffi::c_uchar,
                bits: 5 as core::ffi::c_uchar,
                val: 6145 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 17 as core::ffi::c_uchar,
                bits: 5 as core::ffi::c_uchar,
                val: 7 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 25 as core::ffi::c_uchar,
                bits: 5 as core::ffi::c_uchar,
                val: 1537 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 21 as core::ffi::c_uchar,
                bits: 5 as core::ffi::c_uchar,
                val: 97 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 29 as core::ffi::c_uchar,
                bits: 5 as core::ffi::c_uchar,
                val: 24577 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 16 as core::ffi::c_uchar,
                bits: 5 as core::ffi::c_uchar,
                val: 4 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 24 as core::ffi::c_uchar,
                bits: 5 as core::ffi::c_uchar,
                val: 769 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 20 as core::ffi::c_uchar,
                bits: 5 as core::ffi::c_uchar,
                val: 49 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 28 as core::ffi::c_uchar,
                bits: 5 as core::ffi::c_uchar,
                val: 12289 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 18 as core::ffi::c_uchar,
                bits: 5 as core::ffi::c_uchar,
                val: 13 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 26 as core::ffi::c_uchar,
                bits: 5 as core::ffi::c_uchar,
                val: 3073 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 22 as core::ffi::c_uchar,
                bits: 5 as core::ffi::c_uchar,
                val: 193 as core::ffi::c_ushort,
            };
            init
        },
        {
            let mut init = code {
                op: 64 as core::ffi::c_uchar,
                bits: 5 as core::ffi::c_uchar,
                val: 0 as core::ffi::c_ushort,
            };
            init
        },
    ];
    (*state).lencode = core::ptr::addr_of!(lenfix).cast::<code>();
    (*state).lenbits = 9 as core::ffi::c_uint;
    (*state).distcode = core::ptr::addr_of!(distfix).cast::<code>();
    (*state).distbits = 5 as core::ffi::c_uint;
}
unsafe extern "C" fn updatewindow(
    mut strm: z_streamp,
    mut out: core::ffi::c_uint,
) -> core::ffi::c_int {
    let mut state: *mut inflate_state = 0 as *mut inflate_state;
    let mut copy: core::ffi::c_uint = 0;
    let mut dist: core::ffi::c_uint = 0;
    state = (*strm).state as *mut inflate_state;
    if ((*state).window).is_null() {
        (*state).window = (Some(((*strm).zalloc).expect("non-null function pointer")))
            .expect("non-null function pointer")(
            (*strm).opaque,
            (1 as uInt) << (*state).wbits,
            ::core::mem::size_of::<core::ffi::c_uchar>() as uInt,
        ) as *mut core::ffi::c_uchar;
        if ((*state).window).is_null() {
            return 1 as core::ffi::c_int;
        }
    }
    if (*state).wsize == 0 as core::ffi::c_uint {
        (*state).wsize = (1 as core::ffi::c_uint) << (*state).wbits;
        (*state).write = 0 as core::ffi::c_uint;
        (*state).whave = 0 as core::ffi::c_uint;
    }
    copy = (out as uInt).wrapping_sub((*strm).avail_out) as core::ffi::c_uint;
    if copy >= (*state).wsize {
        memcpy(
            (*state).window as *mut core::ffi::c_void,
            ((*strm).next_out).offset(-((*state).wsize as isize)) as *const core::ffi::c_void,
            (*state).wsize as size_t,
        );
        (*state).write = 0 as core::ffi::c_uint;
        (*state).whave = (*state).wsize;
    } else {
        dist = ((*state).wsize).wrapping_sub((*state).write);
        if dist > copy {
            dist = copy;
        }
        memcpy(
            ((*state).window).offset((*state).write as isize) as *mut core::ffi::c_void,
            ((*strm).next_out).offset(-(copy as isize)) as *const core::ffi::c_void,
            dist as size_t,
        );
        copy = copy.wrapping_sub(dist);
        if copy != 0 {
            memcpy(
                (*state).window as *mut core::ffi::c_void,
                ((*strm).next_out).offset(-(copy as isize)) as *const core::ffi::c_void,
                copy as size_t,
            );
            (*state).write = copy;
            (*state).whave = (*state).wsize;
        } else {
            (*state).write = ((*state).write).wrapping_add(dist);
            if (*state).write == (*state).wsize {
                (*state).write = 0 as core::ffi::c_uint;
            }
            if (*state).whave < (*state).wsize {
                (*state).whave = ((*state).whave).wrapping_add(dist);
            }
        }
    }
    return 0 as core::ffi::c_int;
}
#[export_name = "xnu_rust_zlib_inflate"]
pub unsafe extern "C" fn inflate(
    mut strm: z_streamp,
    mut flush: core::ffi::c_int,
) -> core::ffi::c_int {
    let mut current_block: u64;
    let mut state: *mut inflate_state = 0 as *mut inflate_state;
    let mut next: *mut core::ffi::c_uchar = 0 as *mut core::ffi::c_uchar;
    let mut put: *mut core::ffi::c_uchar = 0 as *mut core::ffi::c_uchar;
    let mut have: core::ffi::c_uint = 0;
    let mut left: core::ffi::c_uint = 0;
    let mut hold: core::ffi::c_ulong = 0;
    let mut bits: core::ffi::c_uint = 0;
    let mut in_0: core::ffi::c_uint = 0;
    let mut out: core::ffi::c_uint = 0;
    let mut copy: core::ffi::c_uint = 0;
    let mut from: *mut core::ffi::c_uchar = 0 as *mut core::ffi::c_uchar;
    let mut this: code = code {
        op: 0,
        bits: 0,
        val: 0,
    };
    let mut last: code = code {
        op: 0,
        bits: 0,
        val: 0,
    };
    let mut len: core::ffi::c_uint = 0;
    let mut ret: core::ffi::c_int = 0;
    let mut hbuf: [core::ffi::c_uchar; 4] = [0; 4];
    static mut order: [core::ffi::c_ushort; 19] = [
        16 as core::ffi::c_int as core::ffi::c_ushort,
        17 as core::ffi::c_int as core::ffi::c_ushort,
        18 as core::ffi::c_int as core::ffi::c_ushort,
        0 as core::ffi::c_int as core::ffi::c_ushort,
        8 as core::ffi::c_int as core::ffi::c_ushort,
        7 as core::ffi::c_int as core::ffi::c_ushort,
        9 as core::ffi::c_int as core::ffi::c_ushort,
        6 as core::ffi::c_int as core::ffi::c_ushort,
        10 as core::ffi::c_int as core::ffi::c_ushort,
        5 as core::ffi::c_int as core::ffi::c_ushort,
        11 as core::ffi::c_int as core::ffi::c_ushort,
        4 as core::ffi::c_int as core::ffi::c_ushort,
        12 as core::ffi::c_int as core::ffi::c_ushort,
        3 as core::ffi::c_int as core::ffi::c_ushort,
        13 as core::ffi::c_int as core::ffi::c_ushort,
        2 as core::ffi::c_int as core::ffi::c_ushort,
        14 as core::ffi::c_int as core::ffi::c_ushort,
        1 as core::ffi::c_int as core::ffi::c_ushort,
        15 as core::ffi::c_int as core::ffi::c_ushort,
    ];
    if strm.is_null()
        || ((*strm).state).is_null()
        || ((*strm).next_out).is_null()
        || ((*strm).next_in).is_null() && (*strm).avail_in != 0 as uInt
    {
        return -(2 as core::ffi::c_int);
    }
    state = (*strm).state as *mut inflate_state;
    if (*state).mode as core::ffi::c_uint == TYPE as core::ffi::c_int as core::ffi::c_uint {
        (*state).mode = TYPEDO;
    }
    put = (*strm).next_out as *mut core::ffi::c_uchar;
    left = (*strm).avail_out as core::ffi::c_uint;
    next = (*strm).next_in as *mut core::ffi::c_uchar;
    have = (*strm).avail_in as core::ffi::c_uint;
    hold = (*state).hold;
    bits = (*state).bits;
    in_0 = have;
    out = left;
    ret = 0 as core::ffi::c_int;
    's_88: loop {
        match (*state).mode as core::ffi::c_uint {
            0 => {
                if (*state).wrap == 0 as core::ffi::c_int {
                    (*state).mode = TYPEDO;
                    continue;
                } else {
                    while bits < 16 as core::ffi::c_int as core::ffi::c_uint {
                        if have == 0 as core::ffi::c_uint {
                            break 's_88;
                        }
                        have = have.wrapping_sub(1);
                        let fresh0 = next;
                        next = next.offset(1);
                        hold = hold.wrapping_add((*fresh0 as core::ffi::c_ulong) << bits);
                        bits = bits.wrapping_add(8 as core::ffi::c_uint);
                    }
                    if (*state).wrap & 2 as core::ffi::c_int != 0
                        && hold == 0x8b1f as core::ffi::c_ulong
                    {
                        (*state).check =
                            z_crc32(0 as uLong, 0 as *const Bytef, 0 as uInt) as core::ffi::c_ulong;
                        hbuf[0 as core::ffi::c_int as usize] = hold as core::ffi::c_uchar;
                        hbuf[1 as core::ffi::c_int as usize] =
                            (hold >> 8 as core::ffi::c_int) as core::ffi::c_uchar;
                        (*state).check =
                            z_crc32((*state).check as uLong, hbuf.as_mut_ptr(), 2 as uInt)
                                as core::ffi::c_ulong;
                        hold = 0 as core::ffi::c_ulong;
                        bits = 0 as core::ffi::c_uint;
                        (*state).mode = FLAGS;
                        continue;
                    } else {
                        (*state).flags = 0 as core::ffi::c_int;
                        if !((*state).head).is_null() {
                            (*(*state).head).done = -(1 as core::ffi::c_int);
                        }
                        if (*state).wrap & 1 as core::ffi::c_int == 0
                            || (((hold as core::ffi::c_uint
                                & ((1 as core::ffi::c_uint) << 8 as core::ffi::c_int)
                                    .wrapping_sub(1 as core::ffi::c_uint))
                                << 8 as core::ffi::c_int)
                                as core::ffi::c_ulong)
                                .wrapping_add(hold >> 8 as core::ffi::c_int)
                                .wrapping_rem(31 as core::ffi::c_ulong)
                                != 0
                        {
                            (*strm).msg = b"incorrect header check\0" as *const u8
                                as *const core::ffi::c_char
                                as *mut core::ffi::c_char;
                            (*state).mode = BAD;
                            continue;
                        } else if hold as core::ffi::c_uint
                            & ((1 as core::ffi::c_uint) << 4 as core::ffi::c_int)
                                .wrapping_sub(1 as core::ffi::c_uint)
                            != 8 as core::ffi::c_uint
                        {
                            (*strm).msg = b"unknown compression method\0" as *const u8
                                as *const core::ffi::c_char
                                as *mut core::ffi::c_char;
                            (*state).mode = BAD;
                            continue;
                        } else {
                            hold >>= 4 as core::ffi::c_int;
                            bits = bits.wrapping_sub(4 as core::ffi::c_int as core::ffi::c_uint);
                            len = (hold as core::ffi::c_uint
                                & ((1 as core::ffi::c_uint) << 4 as core::ffi::c_int)
                                    .wrapping_sub(1 as core::ffi::c_uint))
                            .wrapping_add(8 as core::ffi::c_uint);
                            if len > (*state).wbits {
                                (*strm).msg = b"invalid window size\0" as *const u8
                                    as *const core::ffi::c_char
                                    as *mut core::ffi::c_char;
                                (*state).mode = BAD;
                                continue;
                            } else {
                                (*state).dmax = (1 as core::ffi::c_uint) << len;
                                (*state).check = adler32(0 as uLong, 0 as *const Bytef, 0 as uInt)
                                    as core::ffi::c_ulong;
                                (*strm).adler = (*state).check as uLong;
                                (*state).mode = (if hold & 0x200 as core::ffi::c_ulong != 0 {
                                    DICTID as core::ffi::c_int
                                } else {
                                    TYPE as core::ffi::c_int
                                }) as inflate_mode;
                                hold = 0 as core::ffi::c_ulong;
                                bits = 0 as core::ffi::c_uint;
                                continue;
                            }
                        }
                    }
                }
            }
            1 => {
                while bits < 16 as core::ffi::c_int as core::ffi::c_uint {
                    if have == 0 as core::ffi::c_uint {
                        break 's_88;
                    }
                    have = have.wrapping_sub(1);
                    let fresh1 = next;
                    next = next.offset(1);
                    hold = hold.wrapping_add((*fresh1 as core::ffi::c_ulong) << bits);
                    bits = bits.wrapping_add(8 as core::ffi::c_uint);
                }
                (*state).flags = hold as core::ffi::c_int;
                if (*state).flags & 0xff as core::ffi::c_int != 8 as core::ffi::c_int {
                    (*strm).msg = b"unknown compression method\0" as *const u8
                        as *const core::ffi::c_char
                        as *mut core::ffi::c_char;
                    (*state).mode = BAD;
                    continue;
                } else if (*state).flags & 0xe000 as core::ffi::c_int != 0 {
                    (*strm).msg = b"unknown header flags set\0" as *const u8
                        as *const core::ffi::c_char
                        as *mut core::ffi::c_char;
                    (*state).mode = BAD;
                    continue;
                } else {
                    if !((*state).head).is_null() {
                        (*(*state).head).text = (hold >> 8 as core::ffi::c_int
                            & 1 as core::ffi::c_ulong)
                            as core::ffi::c_int;
                    }
                    if (*state).flags & 0x200 as core::ffi::c_int != 0 {
                        hbuf[0 as core::ffi::c_int as usize] = hold as core::ffi::c_uchar;
                        hbuf[1 as core::ffi::c_int as usize] =
                            (hold >> 8 as core::ffi::c_int) as core::ffi::c_uchar;
                        (*state).check =
                            z_crc32((*state).check as uLong, hbuf.as_mut_ptr(), 2 as uInt)
                                as core::ffi::c_ulong;
                    }
                    hold = 0 as core::ffi::c_ulong;
                    bits = 0 as core::ffi::c_uint;
                    (*state).mode = TIME;
                }
                current_block = 17167606947040001567;
            }
            2 => {
                current_block = 17167606947040001567;
            }
            3 => {
                current_block = 13003737910779602957;
            }
            4 => {
                current_block = 16429767322052670555;
            }
            5 => {
                current_block = 14146614613186727711;
            }
            6 => {
                current_block = 16168035904432745724;
            }
            7 => {
                current_block = 7343662559263759439;
            }
            8 => {
                current_block = 18018901114339951972;
            }
            9 => {
                while bits < 32 as core::ffi::c_int as core::ffi::c_uint {
                    if have == 0 as core::ffi::c_uint {
                        break 's_88;
                    }
                    have = have.wrapping_sub(1);
                    let fresh10 = next;
                    next = next.offset(1);
                    hold = hold.wrapping_add((*fresh10 as core::ffi::c_ulong) << bits);
                    bits = bits.wrapping_add(8 as core::ffi::c_uint);
                }
                (*state).check = (hold >> 24 as core::ffi::c_int & 0xff as core::ffi::c_ulong)
                    .wrapping_add(hold >> 8 as core::ffi::c_int & 0xff00 as core::ffi::c_ulong)
                    .wrapping_add((hold & 0xff00 as core::ffi::c_ulong) << 8 as core::ffi::c_int)
                    .wrapping_add((hold & 0xff as core::ffi::c_ulong) << 24 as core::ffi::c_int);
                (*strm).adler = (*state).check as uLong;
                hold = 0 as core::ffi::c_ulong;
                bits = 0 as core::ffi::c_uint;
                (*state).mode = DICT;
                current_block = 17513148302838498461;
            }
            10 => {
                current_block = 17513148302838498461;
            }
            11 => {
                current_block = 7822129706622160761;
            }
            12 => {
                current_block = 14314526103220412958;
            }
            13 => {
                hold >>= bits & 7 as core::ffi::c_uint;
                bits = bits.wrapping_sub(bits & 7 as core::ffi::c_uint);
                while bits < 32 as core::ffi::c_int as core::ffi::c_uint {
                    if have == 0 as core::ffi::c_uint {
                        break 's_88;
                    }
                    have = have.wrapping_sub(1);
                    let fresh12 = next;
                    next = next.offset(1);
                    hold = hold.wrapping_add((*fresh12 as core::ffi::c_ulong) << bits);
                    bits = bits.wrapping_add(8 as core::ffi::c_uint);
                }
                if hold & 0xffff as core::ffi::c_ulong
                    != hold >> 16 as core::ffi::c_int ^ 0xffff as core::ffi::c_ulong
                {
                    (*strm).msg = b"invalid stored block lengths\0" as *const u8
                        as *const core::ffi::c_char
                        as *mut core::ffi::c_char;
                    (*state).mode = BAD;
                    continue;
                } else {
                    (*state).length = hold as core::ffi::c_uint & 0xffff as core::ffi::c_uint;
                    hold = 0 as core::ffi::c_ulong;
                    bits = 0 as core::ffi::c_uint;
                    (*state).mode = COPY;
                }
                current_block = 9406002497423400361;
            }
            14 => {
                current_block = 9406002497423400361;
            }
            15 => {
                while bits < 14 as core::ffi::c_int as core::ffi::c_uint {
                    if have == 0 as core::ffi::c_uint {
                        break 's_88;
                    }
                    have = have.wrapping_sub(1);
                    let fresh13 = next;
                    next = next.offset(1);
                    hold = hold.wrapping_add((*fresh13 as core::ffi::c_ulong) << bits);
                    bits = bits.wrapping_add(8 as core::ffi::c_uint);
                }
                (*state).nlen = (hold as core::ffi::c_uint
                    & ((1 as core::ffi::c_uint) << 5 as core::ffi::c_int)
                        .wrapping_sub(1 as core::ffi::c_uint))
                .wrapping_add(257 as core::ffi::c_uint);
                hold >>= 5 as core::ffi::c_int;
                bits = bits.wrapping_sub(5 as core::ffi::c_int as core::ffi::c_uint);
                (*state).ndist = (hold as core::ffi::c_uint
                    & ((1 as core::ffi::c_uint) << 5 as core::ffi::c_int)
                        .wrapping_sub(1 as core::ffi::c_uint))
                .wrapping_add(1 as core::ffi::c_uint);
                hold >>= 5 as core::ffi::c_int;
                bits = bits.wrapping_sub(5 as core::ffi::c_int as core::ffi::c_uint);
                (*state).ncode = (hold as core::ffi::c_uint
                    & ((1 as core::ffi::c_uint) << 4 as core::ffi::c_int)
                        .wrapping_sub(1 as core::ffi::c_uint))
                .wrapping_add(4 as core::ffi::c_uint);
                hold >>= 4 as core::ffi::c_int;
                bits = bits.wrapping_sub(4 as core::ffi::c_int as core::ffi::c_uint);
                if (*state).nlen > 286 as core::ffi::c_uint
                    || (*state).ndist > 30 as core::ffi::c_uint
                {
                    (*strm).msg = b"too many length or distance symbols\0" as *const u8
                        as *const core::ffi::c_char
                        as *mut core::ffi::c_char;
                    (*state).mode = BAD;
                    continue;
                } else {
                    (*state).have = 0 as core::ffi::c_uint;
                    (*state).mode = LENLENS;
                }
                current_block = 11123731432167558619;
            }
            16 => {
                current_block = 11123731432167558619;
            }
            17 => {
                current_block = 8752412851861032177;
            }
            18 => {
                current_block = 8085337086024616189;
            }
            19 => {
                current_block = 9118064127334071205;
            }
            20 => {
                current_block = 8690373054574399517;
            }
            21 => {
                current_block = 17027873988458142951;
            }
            22 => {
                current_block = 451532537293855284;
            }
            23 => {
                if left == 0 as core::ffi::c_uint {
                    break;
                }
                let fresh33 = put;
                put = put.offset(1);
                *fresh33 = (*state).length as core::ffi::c_uchar;
                left = left.wrapping_sub(1);
                (*state).mode = LEN;
                continue;
            }
            24 => {
                if (*state).wrap != 0 {
                    while bits < 32 as core::ffi::c_int as core::ffi::c_uint {
                        if have == 0 as core::ffi::c_uint {
                            break 's_88;
                        }
                        have = have.wrapping_sub(1);
                        let fresh34 = next;
                        next = next.offset(1);
                        hold = hold.wrapping_add((*fresh34 as core::ffi::c_ulong) << bits);
                        bits = bits.wrapping_add(8 as core::ffi::c_uint);
                    }
                    out = out.wrapping_sub(left);
                    (*strm).total_out = ((*strm).total_out).wrapping_add(out as uLong);
                    (*state).total = ((*state).total).wrapping_add(out as core::ffi::c_ulong);
                    if out != 0 {
                        (*state).check = (if (*state).flags != 0 {
                            z_crc32(
                                (*state).check as uLong,
                                put.offset(-(out as isize)),
                                out as uInt,
                            )
                        } else {
                            adler32(
                                (*state).check as uLong,
                                put.offset(-(out as isize)),
                                out as uInt,
                            )
                        }) as core::ffi::c_ulong;
                        (*strm).adler = (*state).check as uLong;
                    }
                    out = left;
                    if (if (*state).flags != 0 {
                        hold
                    } else {
                        (hold >> 24 as core::ffi::c_int & 0xff as core::ffi::c_ulong)
                            .wrapping_add(
                                hold >> 8 as core::ffi::c_int & 0xff00 as core::ffi::c_ulong,
                            )
                            .wrapping_add(
                                (hold & 0xff00 as core::ffi::c_ulong) << 8 as core::ffi::c_int,
                            )
                            .wrapping_add(
                                (hold & 0xff as core::ffi::c_ulong) << 24 as core::ffi::c_int,
                            )
                    }) != (*state).check
                    {
                        (*strm).msg = b"incorrect data check\0" as *const u8
                            as *const core::ffi::c_char
                            as *mut core::ffi::c_char;
                        (*state).mode = BAD;
                        continue;
                    } else {
                        hold = 0 as core::ffi::c_ulong;
                        bits = 0 as core::ffi::c_uint;
                    }
                }
                (*state).mode = LENGTH;
                current_block = 306104585380170498;
            }
            25 => {
                current_block = 306104585380170498;
            }
            26 => {
                current_block = 11538747596021838440;
            }
            27 => {
                ret = -(3 as core::ffi::c_int);
                break;
            }
            28 => return -(4 as core::ffi::c_int),
            29 | _ => return -(2 as core::ffi::c_int),
        }
        match current_block {
            306104585380170498 => {
                if (*state).wrap != 0 && (*state).flags != 0 {
                    while bits < 32 as core::ffi::c_int as core::ffi::c_uint {
                        if have == 0 as core::ffi::c_uint {
                            break 's_88;
                        }
                        have = have.wrapping_sub(1);
                        let fresh35 = next;
                        next = next.offset(1);
                        hold = hold.wrapping_add((*fresh35 as core::ffi::c_ulong) << bits);
                        bits = bits.wrapping_add(8 as core::ffi::c_uint);
                    }
                    if hold != (*state).total & 0xffffffff as core::ffi::c_ulong {
                        (*strm).msg = b"incorrect length check\0" as *const u8
                            as *const core::ffi::c_char
                            as *mut core::ffi::c_char;
                        (*state).mode = BAD;
                        continue;
                    } else {
                        hold = 0 as core::ffi::c_ulong;
                        bits = 0 as core::ffi::c_uint;
                    }
                }
                (*state).mode = DONE;
                current_block = 11538747596021838440;
            }
            11123731432167558619 => {
                while (*state).have < (*state).ncode {
                    while bits < 3 as core::ffi::c_int as core::ffi::c_uint {
                        if have == 0 as core::ffi::c_uint {
                            break 's_88;
                        }
                        have = have.wrapping_sub(1);
                        let fresh14 = next;
                        next = next.offset(1);
                        hold = hold.wrapping_add((*fresh14 as core::ffi::c_ulong) << bits);
                        bits = bits.wrapping_add(8 as core::ffi::c_uint);
                    }
                    let fresh15 = (*state).have;
                    (*state).have = ((*state).have).wrapping_add(1);
                    (*state).lens[order[fresh15 as usize] as usize] = (hold as core::ffi::c_uint
                        & ((1 as core::ffi::c_uint) << 3 as core::ffi::c_int)
                            .wrapping_sub(1 as core::ffi::c_uint))
                        as core::ffi::c_ushort;
                    hold >>= 3 as core::ffi::c_int;
                    bits = bits.wrapping_sub(3 as core::ffi::c_int as core::ffi::c_uint);
                }
                while (*state).have < 19 as core::ffi::c_uint {
                    let fresh16 = (*state).have;
                    (*state).have = ((*state).have).wrapping_add(1);
                    (*state).lens[order[fresh16 as usize] as usize] = 0 as core::ffi::c_ushort;
                }
                (*state).next = ((*state).codes).as_mut_ptr();
                (*state).lencode = (*state).next as *const code;
                (*state).lenbits = 7 as core::ffi::c_uint;
                ret = inflate_table(
                    CODES,
                    ((*state).lens).as_mut_ptr(),
                    19 as core::ffi::c_uint,
                    &mut (*state).next,
                    &mut (*state).lenbits,
                    ((*state).work).as_mut_ptr(),
                );
                if ret != 0 {
                    (*strm).msg = b"invalid code lengths set\0" as *const u8
                        as *const core::ffi::c_char
                        as *mut core::ffi::c_char;
                    (*state).mode = BAD;
                    continue;
                } else {
                    (*state).have = 0 as core::ffi::c_uint;
                    (*state).mode = CODELENS;
                }
                current_block = 8752412851861032177;
            }
            9406002497423400361 => {
                copy = (*state).length;
                if copy != 0 {
                    if copy > have {
                        copy = have;
                    }
                    if copy > left {
                        copy = left;
                    }
                    if copy == 0 as core::ffi::c_uint {
                        break;
                    }
                    memcpy(
                        put as *mut core::ffi::c_void,
                        next as *const core::ffi::c_void,
                        copy as size_t,
                    );
                    have = have.wrapping_sub(copy);
                    next = next.offset(copy as isize);
                    left = left.wrapping_sub(copy);
                    put = put.offset(copy as isize);
                    (*state).length = ((*state).length).wrapping_sub(copy);
                    continue;
                } else {
                    (*state).mode = TYPE;
                    continue;
                }
            }
            17513148302838498461 => {
                if (*state).havedict == 0 as core::ffi::c_int {
                    (*strm).next_out = put as *mut Bytef;
                    (*strm).avail_out = left as uInt;
                    (*strm).next_in = next as *mut Bytef;
                    (*strm).avail_in = have as uInt;
                    (*state).hold = hold;
                    (*state).bits = bits;
                    return 2 as core::ffi::c_int;
                }
                (*state).check =
                    adler32(0 as uLong, 0 as *const Bytef, 0 as uInt) as core::ffi::c_ulong;
                (*strm).adler = (*state).check as uLong;
                (*state).mode = TYPE;
                current_block = 7822129706622160761;
            }
            17167606947040001567 => {
                while bits < 32 as core::ffi::c_int as core::ffi::c_uint {
                    if have == 0 as core::ffi::c_uint {
                        break 's_88;
                    }
                    have = have.wrapping_sub(1);
                    let fresh2 = next;
                    next = next.offset(1);
                    hold = hold.wrapping_add((*fresh2 as core::ffi::c_ulong) << bits);
                    bits = bits.wrapping_add(8 as core::ffi::c_uint);
                }
                if !((*state).head).is_null() {
                    (*(*state).head).time = hold as uLong;
                }
                if (*state).flags & 0x200 as core::ffi::c_int != 0 {
                    hbuf[0 as core::ffi::c_int as usize] = hold as core::ffi::c_uchar;
                    hbuf[1 as core::ffi::c_int as usize] =
                        (hold >> 8 as core::ffi::c_int) as core::ffi::c_uchar;
                    hbuf[2 as core::ffi::c_int as usize] =
                        (hold >> 16 as core::ffi::c_int) as core::ffi::c_uchar;
                    hbuf[3 as core::ffi::c_int as usize] =
                        (hold >> 24 as core::ffi::c_int) as core::ffi::c_uchar;
                    (*state).check = z_crc32((*state).check as uLong, hbuf.as_mut_ptr(), 4 as uInt)
                        as core::ffi::c_ulong;
                }
                hold = 0 as core::ffi::c_ulong;
                bits = 0 as core::ffi::c_uint;
                (*state).mode = OS;
                current_block = 13003737910779602957;
            }
            _ => {}
        }
        match current_block {
            8752412851861032177 => {
                while (*state).have < ((*state).nlen).wrapping_add((*state).ndist) {
                    loop {
                        this = *((*state).lencode).offset(
                            (hold as core::ffi::c_uint
                                & ((1 as core::ffi::c_uint) << (*state).lenbits)
                                    .wrapping_sub(1 as core::ffi::c_uint))
                                as isize,
                        );
                        if this.bits as core::ffi::c_uint <= bits {
                            break;
                        }
                        if have == 0 as core::ffi::c_uint {
                            break 's_88;
                        }
                        have = have.wrapping_sub(1);
                        let fresh17 = next;
                        next = next.offset(1);
                        hold = hold.wrapping_add((*fresh17 as core::ffi::c_ulong) << bits);
                        bits = bits.wrapping_add(8 as core::ffi::c_uint);
                    }
                    if (this.val as core::ffi::c_int) < 16 as core::ffi::c_int {
                        while bits < this.bits as core::ffi::c_uint {
                            if have == 0 as core::ffi::c_uint {
                                break 's_88;
                            }
                            have = have.wrapping_sub(1);
                            let fresh18 = next;
                            next = next.offset(1);
                            hold = hold.wrapping_add((*fresh18 as core::ffi::c_ulong) << bits);
                            bits = bits.wrapping_add(8 as core::ffi::c_uint);
                        }
                        hold >>= this.bits as core::ffi::c_int;
                        bits = bits.wrapping_sub(this.bits as core::ffi::c_uint);
                        let fresh19 = (*state).have;
                        (*state).have = ((*state).have).wrapping_add(1);
                        (*state).lens[fresh19 as usize] = this.val;
                    } else {
                        if this.val as core::ffi::c_int == 16 as core::ffi::c_int {
                            while bits
                                < (this.bits as core::ffi::c_int + 2 as core::ffi::c_int)
                                    as core::ffi::c_uint
                            {
                                if have == 0 as core::ffi::c_uint {
                                    break 's_88;
                                }
                                have = have.wrapping_sub(1);
                                let fresh20 = next;
                                next = next.offset(1);
                                hold = hold.wrapping_add((*fresh20 as core::ffi::c_ulong) << bits);
                                bits = bits.wrapping_add(8 as core::ffi::c_uint);
                            }
                            hold >>= this.bits as core::ffi::c_int;
                            bits = bits.wrapping_sub(this.bits as core::ffi::c_uint);
                            if (*state).have == 0 as core::ffi::c_uint {
                                (*strm).msg = b"invalid bit length repeat\0" as *const u8
                                    as *const core::ffi::c_char
                                    as *mut core::ffi::c_char;
                                (*state).mode = BAD;
                                break;
                            } else {
                                len = (*state).lens
                                    [((*state).have).wrapping_sub(1 as core::ffi::c_uint) as usize]
                                    as core::ffi::c_uint;
                                copy = (3 as core::ffi::c_uint).wrapping_add(
                                    hold as core::ffi::c_uint
                                        & ((1 as core::ffi::c_uint) << 2 as core::ffi::c_int)
                                            .wrapping_sub(1 as core::ffi::c_uint),
                                );
                                hold >>= 2 as core::ffi::c_int;
                                bits =
                                    bits.wrapping_sub(2 as core::ffi::c_int as core::ffi::c_uint);
                            }
                        } else if this.val as core::ffi::c_int == 17 as core::ffi::c_int {
                            while bits
                                < (this.bits as core::ffi::c_int + 3 as core::ffi::c_int)
                                    as core::ffi::c_uint
                            {
                                if have == 0 as core::ffi::c_uint {
                                    break 's_88;
                                }
                                have = have.wrapping_sub(1);
                                let fresh21 = next;
                                next = next.offset(1);
                                hold = hold.wrapping_add((*fresh21 as core::ffi::c_ulong) << bits);
                                bits = bits.wrapping_add(8 as core::ffi::c_uint);
                            }
                            hold >>= this.bits as core::ffi::c_int;
                            bits = bits.wrapping_sub(this.bits as core::ffi::c_uint);
                            len = 0 as core::ffi::c_uint;
                            copy = (3 as core::ffi::c_uint).wrapping_add(
                                hold as core::ffi::c_uint
                                    & ((1 as core::ffi::c_uint) << 3 as core::ffi::c_int)
                                        .wrapping_sub(1 as core::ffi::c_uint),
                            );
                            hold >>= 3 as core::ffi::c_int;
                            bits = bits.wrapping_sub(3 as core::ffi::c_int as core::ffi::c_uint);
                        } else {
                            while bits
                                < (this.bits as core::ffi::c_int + 7 as core::ffi::c_int)
                                    as core::ffi::c_uint
                            {
                                if have == 0 as core::ffi::c_uint {
                                    break 's_88;
                                }
                                have = have.wrapping_sub(1);
                                let fresh22 = next;
                                next = next.offset(1);
                                hold = hold.wrapping_add((*fresh22 as core::ffi::c_ulong) << bits);
                                bits = bits.wrapping_add(8 as core::ffi::c_uint);
                            }
                            hold >>= this.bits as core::ffi::c_int;
                            bits = bits.wrapping_sub(this.bits as core::ffi::c_uint);
                            len = 0 as core::ffi::c_uint;
                            copy = (11 as core::ffi::c_uint).wrapping_add(
                                hold as core::ffi::c_uint
                                    & ((1 as core::ffi::c_uint) << 7 as core::ffi::c_int)
                                        .wrapping_sub(1 as core::ffi::c_uint),
                            );
                            hold >>= 7 as core::ffi::c_int;
                            bits = bits.wrapping_sub(7 as core::ffi::c_int as core::ffi::c_uint);
                        }
                        if ((*state).have).wrapping_add(copy)
                            > ((*state).nlen).wrapping_add((*state).ndist)
                        {
                            (*strm).msg = b"invalid bit length repeat\0" as *const u8
                                as *const core::ffi::c_char
                                as *mut core::ffi::c_char;
                            (*state).mode = BAD;
                            break;
                        } else {
                            loop {
                                let fresh23 = copy;
                                copy = copy.wrapping_sub(1);
                                if !(fresh23 != 0) {
                                    break;
                                }
                                let fresh24 = (*state).have;
                                (*state).have = ((*state).have).wrapping_add(1);
                                (*state).lens[fresh24 as usize] = len as core::ffi::c_ushort;
                            }
                        }
                    }
                }
                if (*state).mode as core::ffi::c_uint
                    == BAD as core::ffi::c_int as core::ffi::c_uint
                {
                    continue;
                }
                (*state).next = ((*state).codes).as_mut_ptr();
                (*state).lencode = (*state).next as *const code;
                (*state).lenbits = 9 as core::ffi::c_uint;
                ret = inflate_table(
                    LENS,
                    ((*state).lens).as_mut_ptr(),
                    (*state).nlen,
                    &mut (*state).next,
                    &mut (*state).lenbits,
                    ((*state).work).as_mut_ptr(),
                );
                if ret != 0 {
                    (*strm).msg = b"invalid literal/lengths set\0" as *const u8
                        as *const core::ffi::c_char
                        as *mut core::ffi::c_char;
                    (*state).mode = BAD;
                    continue;
                } else {
                    (*state).distcode = (*state).next as *const code;
                    (*state).distbits = 6 as core::ffi::c_uint;
                    ret = inflate_table(
                        DISTS,
                        ((*state).lens).as_mut_ptr().offset((*state).nlen as isize),
                        (*state).ndist,
                        &mut (*state).next,
                        &mut (*state).distbits,
                        ((*state).work).as_mut_ptr(),
                    );
                    if ret != 0 {
                        (*strm).msg = b"invalid distances set\0" as *const u8
                            as *const core::ffi::c_char
                            as *mut core::ffi::c_char;
                        (*state).mode = BAD;
                        continue;
                    } else {
                        (*state).mode = LEN;
                    }
                }
                current_block = 8085337086024616189;
            }
            13003737910779602957 => {
                while bits < 16 as core::ffi::c_int as core::ffi::c_uint {
                    if have == 0 as core::ffi::c_uint {
                        break 's_88;
                    }
                    have = have.wrapping_sub(1);
                    let fresh3 = next;
                    next = next.offset(1);
                    hold = hold.wrapping_add((*fresh3 as core::ffi::c_ulong) << bits);
                    bits = bits.wrapping_add(8 as core::ffi::c_uint);
                }
                if !((*state).head).is_null() {
                    (*(*state).head).xflags =
                        (hold & 0xff as core::ffi::c_ulong) as core::ffi::c_int;
                    (*(*state).head).os = (hold >> 8 as core::ffi::c_int) as core::ffi::c_int;
                }
                if (*state).flags & 0x200 as core::ffi::c_int != 0 {
                    hbuf[0 as core::ffi::c_int as usize] = hold as core::ffi::c_uchar;
                    hbuf[1 as core::ffi::c_int as usize] =
                        (hold >> 8 as core::ffi::c_int) as core::ffi::c_uchar;
                    (*state).check = z_crc32((*state).check as uLong, hbuf.as_mut_ptr(), 2 as uInt)
                        as core::ffi::c_ulong;
                }
                hold = 0 as core::ffi::c_ulong;
                bits = 0 as core::ffi::c_uint;
                (*state).mode = EXLEN;
                current_block = 16429767322052670555;
            }
            7822129706622160761 => {
                if flush == 6 as core::ffi::c_int {
                    break;
                }
                current_block = 14314526103220412958;
            }
            11538747596021838440 => {
                ret = 1 as core::ffi::c_int;
                break;
            }
            _ => {}
        }
        match current_block {
            8085337086024616189 => {
                if have >= 6 as core::ffi::c_uint && left >= 258 as core::ffi::c_uint {
                    (*strm).next_out = put as *mut Bytef;
                    (*strm).avail_out = left as uInt;
                    (*strm).next_in = next as *mut Bytef;
                    (*strm).avail_in = have as uInt;
                    (*state).hold = hold;
                    (*state).bits = bits;
                    inflate_fast(strm, out);
                    put = (*strm).next_out as *mut core::ffi::c_uchar;
                    left = (*strm).avail_out as core::ffi::c_uint;
                    next = (*strm).next_in as *mut core::ffi::c_uchar;
                    have = (*strm).avail_in as core::ffi::c_uint;
                    hold = (*state).hold;
                    bits = (*state).bits;
                    continue;
                } else {
                    loop {
                        this = *((*state).lencode).offset(
                            (hold as core::ffi::c_uint
                                & ((1 as core::ffi::c_uint) << (*state).lenbits)
                                    .wrapping_sub(1 as core::ffi::c_uint))
                                as isize,
                        );
                        if this.bits as core::ffi::c_uint <= bits {
                            break;
                        }
                        if have == 0 as core::ffi::c_uint {
                            break 's_88;
                        }
                        have = have.wrapping_sub(1);
                        let fresh25 = next;
                        next = next.offset(1);
                        hold = hold.wrapping_add((*fresh25 as core::ffi::c_ulong) << bits);
                        bits = bits.wrapping_add(8 as core::ffi::c_uint);
                    }
                    if this.op as core::ffi::c_int != 0
                        && this.op as core::ffi::c_int & 0xf0 as core::ffi::c_int
                            == 0 as core::ffi::c_int
                    {
                        last = this;
                        loop {
                            this = *((*state).lencode).offset(
                                (last.val as core::ffi::c_uint).wrapping_add(
                                    (hold as core::ffi::c_uint
                                        & ((1 as core::ffi::c_uint)
                                            << last.bits as core::ffi::c_int
                                                + last.op as core::ffi::c_int)
                                            .wrapping_sub(1 as core::ffi::c_uint))
                                        >> last.bits as core::ffi::c_int,
                                ) as isize,
                            );
                            if (last.bits as core::ffi::c_int + this.bits as core::ffi::c_int)
                                as core::ffi::c_uint
                                <= bits
                            {
                                break;
                            }
                            if have == 0 as core::ffi::c_uint {
                                break 's_88;
                            }
                            have = have.wrapping_sub(1);
                            let fresh26 = next;
                            next = next.offset(1);
                            hold = hold.wrapping_add((*fresh26 as core::ffi::c_ulong) << bits);
                            bits = bits.wrapping_add(8 as core::ffi::c_uint);
                        }
                        hold >>= last.bits as core::ffi::c_int;
                        bits = bits.wrapping_sub(last.bits as core::ffi::c_uint);
                    }
                    hold >>= this.bits as core::ffi::c_int;
                    bits = bits.wrapping_sub(this.bits as core::ffi::c_uint);
                    (*state).length = this.val as core::ffi::c_uint;
                    if this.op as core::ffi::c_int == 0 as core::ffi::c_int {
                        (*state).mode = LIT;
                        continue;
                    } else if this.op as core::ffi::c_int & 32 as core::ffi::c_int != 0 {
                        (*state).mode = TYPE;
                        continue;
                    } else if this.op as core::ffi::c_int & 64 as core::ffi::c_int != 0 {
                        (*strm).msg = b"invalid literal/length code\0" as *const u8
                            as *const core::ffi::c_char
                            as *mut core::ffi::c_char;
                        (*state).mode = BAD;
                        continue;
                    } else {
                        (*state).extra = this.op as core::ffi::c_uint & 15 as core::ffi::c_uint;
                        (*state).mode = LENEXT;
                    }
                }
                current_block = 9118064127334071205;
            }
            14314526103220412958 => {
                if (*state).last != 0 {
                    hold >>= bits & 7 as core::ffi::c_uint;
                    bits = bits.wrapping_sub(bits & 7 as core::ffi::c_uint);
                    (*state).mode = CHECK;
                    continue;
                } else {
                    while bits < 3 as core::ffi::c_int as core::ffi::c_uint {
                        if have == 0 as core::ffi::c_uint {
                            break 's_88;
                        }
                        have = have.wrapping_sub(1);
                        let fresh11 = next;
                        next = next.offset(1);
                        hold = hold.wrapping_add((*fresh11 as core::ffi::c_ulong) << bits);
                        bits = bits.wrapping_add(8 as core::ffi::c_uint);
                    }
                    (*state).last = (hold as core::ffi::c_uint
                        & ((1 as core::ffi::c_uint) << 1 as core::ffi::c_int)
                            .wrapping_sub(1 as core::ffi::c_uint))
                        as core::ffi::c_int;
                    hold >>= 1 as core::ffi::c_int;
                    bits = bits.wrapping_sub(1 as core::ffi::c_int as core::ffi::c_uint);
                    match hold as core::ffi::c_uint
                        & ((1 as core::ffi::c_uint) << 2 as core::ffi::c_int)
                            .wrapping_sub(1 as core::ffi::c_uint)
                    {
                        0 => {
                            (*state).mode = STORED;
                        }
                        1 => {
                            fixedtables(state);
                            (*state).mode = LEN;
                        }
                        2 => {
                            (*state).mode = TABLE;
                        }
                        3 => {
                            (*strm).msg = b"invalid block type\0" as *const u8
                                as *const core::ffi::c_char
                                as *mut core::ffi::c_char;
                            (*state).mode = BAD;
                        }
                        _ => {}
                    }
                    hold >>= 2 as core::ffi::c_int;
                    bits = bits.wrapping_sub(2 as core::ffi::c_int as core::ffi::c_uint);
                    continue;
                }
            }
            16429767322052670555 => {
                if (*state).flags & 0x400 as core::ffi::c_int != 0 {
                    while bits < 16 as core::ffi::c_int as core::ffi::c_uint {
                        if have == 0 as core::ffi::c_uint {
                            break 's_88;
                        }
                        have = have.wrapping_sub(1);
                        let fresh4 = next;
                        next = next.offset(1);
                        hold = hold.wrapping_add((*fresh4 as core::ffi::c_ulong) << bits);
                        bits = bits.wrapping_add(8 as core::ffi::c_uint);
                    }
                    (*state).length = hold as core::ffi::c_uint;
                    if !((*state).head).is_null() {
                        (*(*state).head).extra_len = hold as core::ffi::c_uint as uInt;
                    }
                    if (*state).flags & 0x200 as core::ffi::c_int != 0 {
                        hbuf[0 as core::ffi::c_int as usize] = hold as core::ffi::c_uchar;
                        hbuf[1 as core::ffi::c_int as usize] =
                            (hold >> 8 as core::ffi::c_int) as core::ffi::c_uchar;
                        (*state).check =
                            z_crc32((*state).check as uLong, hbuf.as_mut_ptr(), 2 as uInt)
                                as core::ffi::c_ulong;
                    }
                    hold = 0 as core::ffi::c_ulong;
                    bits = 0 as core::ffi::c_uint;
                } else if !((*state).head).is_null() {
                    (*(*state).head).extra = 0 as *mut Bytef;
                }
                (*state).mode = EXTRA;
                current_block = 14146614613186727711;
            }
            _ => {}
        }
        match current_block {
            9118064127334071205 => {
                if (*state).extra != 0 {
                    while bits < (*state).extra {
                        if have == 0 as core::ffi::c_uint {
                            break 's_88;
                        }
                        have = have.wrapping_sub(1);
                        let fresh27 = next;
                        next = next.offset(1);
                        hold = hold.wrapping_add((*fresh27 as core::ffi::c_ulong) << bits);
                        bits = bits.wrapping_add(8 as core::ffi::c_uint);
                    }
                    (*state).length = ((*state).length).wrapping_add(
                        hold as core::ffi::c_uint
                            & ((1 as core::ffi::c_uint) << (*state).extra)
                                .wrapping_sub(1 as core::ffi::c_uint),
                    );
                    hold >>= (*state).extra;
                    bits = bits.wrapping_sub((*state).extra);
                }
                (*state).mode = DIST;
                current_block = 8690373054574399517;
            }
            14146614613186727711 => {
                if (*state).flags & 0x400 as core::ffi::c_int != 0 {
                    copy = (*state).length;
                    if copy > have {
                        copy = have;
                    }
                    if copy != 0 {
                        if !((*state).head).is_null() && !((*(*state).head).extra).is_null() {
                            len = ((*(*state).head).extra_len as core::ffi::c_uint)
                                .wrapping_sub((*state).length);
                            memcpy(
                                ((*(*state).head).extra).offset(len as isize)
                                    as *mut core::ffi::c_void,
                                next as *const core::ffi::c_void,
                                (if len.wrapping_add(copy) > (*(*state).head).extra_max {
                                    ((*(*state).head).extra_max as core::ffi::c_uint)
                                        .wrapping_sub(len)
                                } else {
                                    copy
                                }) as size_t,
                            );
                        }
                        if (*state).flags & 0x200 as core::ffi::c_int != 0 {
                            (*state).check = z_crc32((*state).check as uLong, next, copy as uInt)
                                as core::ffi::c_ulong;
                        }
                        have = have.wrapping_sub(copy);
                        next = next.offset(copy as isize);
                        (*state).length = ((*state).length).wrapping_sub(copy);
                    }
                    if (*state).length != 0 {
                        break;
                    }
                }
                (*state).length = 0 as core::ffi::c_uint;
                (*state).mode = NAME;
                current_block = 16168035904432745724;
            }
            _ => {}
        }
        match current_block {
            8690373054574399517 => {
                loop {
                    this = *((*state).distcode).offset(
                        (hold as core::ffi::c_uint
                            & ((1 as core::ffi::c_uint) << (*state).distbits)
                                .wrapping_sub(1 as core::ffi::c_uint))
                            as isize,
                    );
                    if this.bits as core::ffi::c_uint <= bits {
                        break;
                    }
                    if have == 0 as core::ffi::c_uint {
                        break 's_88;
                    }
                    have = have.wrapping_sub(1);
                    let fresh28 = next;
                    next = next.offset(1);
                    hold = hold.wrapping_add((*fresh28 as core::ffi::c_ulong) << bits);
                    bits = bits.wrapping_add(8 as core::ffi::c_uint);
                }
                if this.op as core::ffi::c_int & 0xf0 as core::ffi::c_int == 0 as core::ffi::c_int {
                    last = this;
                    loop {
                        this = *((*state).distcode).offset(
                            (last.val as core::ffi::c_uint).wrapping_add(
                                (hold as core::ffi::c_uint
                                    & ((1 as core::ffi::c_uint)
                                        << last.bits as core::ffi::c_int
                                            + last.op as core::ffi::c_int)
                                        .wrapping_sub(1 as core::ffi::c_uint))
                                    >> last.bits as core::ffi::c_int,
                            ) as isize,
                        );
                        if (last.bits as core::ffi::c_int + this.bits as core::ffi::c_int)
                            as core::ffi::c_uint
                            <= bits
                        {
                            break;
                        }
                        if have == 0 as core::ffi::c_uint {
                            break 's_88;
                        }
                        have = have.wrapping_sub(1);
                        let fresh29 = next;
                        next = next.offset(1);
                        hold = hold.wrapping_add((*fresh29 as core::ffi::c_ulong) << bits);
                        bits = bits.wrapping_add(8 as core::ffi::c_uint);
                    }
                    hold >>= last.bits as core::ffi::c_int;
                    bits = bits.wrapping_sub(last.bits as core::ffi::c_uint);
                }
                hold >>= this.bits as core::ffi::c_int;
                bits = bits.wrapping_sub(this.bits as core::ffi::c_uint);
                if this.op as core::ffi::c_int & 64 as core::ffi::c_int != 0 {
                    (*strm).msg = b"invalid distance code\0" as *const u8
                        as *const core::ffi::c_char
                        as *mut core::ffi::c_char;
                    (*state).mode = BAD;
                    continue;
                } else {
                    (*state).offset = this.val as core::ffi::c_uint;
                    (*state).extra = this.op as core::ffi::c_uint & 15 as core::ffi::c_uint;
                    (*state).mode = DISTEXT;
                }
                current_block = 17027873988458142951;
            }
            16168035904432745724 => {
                if (*state).flags & 0x800 as core::ffi::c_int != 0 {
                    if have == 0 as core::ffi::c_uint {
                        break;
                    }
                    copy = 0 as core::ffi::c_uint;
                    loop {
                        let fresh5 = copy;
                        copy = copy.wrapping_add(1);
                        len = *next.offset(fresh5 as isize) as core::ffi::c_uint;
                        if !((*state).head).is_null()
                            && !((*(*state).head).name).is_null()
                            && (*state).length < (*(*state).head).name_max
                        {
                            let fresh6 = (*state).length;
                            (*state).length = ((*state).length).wrapping_add(1);
                            *((*(*state).head).name).offset(fresh6 as isize) = len as Bytef;
                        }
                        if !(len != 0 && copy < have) {
                            break;
                        }
                    }
                    if (*state).flags & 0x200 as core::ffi::c_int != 0 {
                        (*state).check = z_crc32((*state).check as uLong, next, copy as uInt)
                            as core::ffi::c_ulong;
                    }
                    have = have.wrapping_sub(copy);
                    next = next.offset(copy as isize);
                    if len != 0 {
                        break;
                    }
                } else if !((*state).head).is_null() {
                    (*(*state).head).name = 0 as *mut Bytef;
                }
                (*state).length = 0 as core::ffi::c_uint;
                (*state).mode = COMMENT;
                current_block = 7343662559263759439;
            }
            _ => {}
        }
        match current_block {
            17027873988458142951 => {
                if (*state).extra != 0 {
                    while bits < (*state).extra {
                        if have == 0 as core::ffi::c_uint {
                            break 's_88;
                        }
                        have = have.wrapping_sub(1);
                        let fresh30 = next;
                        next = next.offset(1);
                        hold = hold.wrapping_add((*fresh30 as core::ffi::c_ulong) << bits);
                        bits = bits.wrapping_add(8 as core::ffi::c_uint);
                    }
                    (*state).offset = ((*state).offset).wrapping_add(
                        hold as core::ffi::c_uint
                            & ((1 as core::ffi::c_uint) << (*state).extra)
                                .wrapping_sub(1 as core::ffi::c_uint),
                    );
                    hold >>= (*state).extra;
                    bits = bits.wrapping_sub((*state).extra);
                }
                if (*state).offset > ((*state).whave).wrapping_add(out).wrapping_sub(left) {
                    (*strm).msg = b"invalid distance too far back\0" as *const u8
                        as *const core::ffi::c_char
                        as *mut core::ffi::c_char;
                    (*state).mode = BAD;
                    continue;
                } else {
                    (*state).mode = MATCH;
                }
                current_block = 451532537293855284;
            }
            7343662559263759439 => {
                if (*state).flags & 0x1000 as core::ffi::c_int != 0 {
                    if have == 0 as core::ffi::c_uint {
                        break;
                    }
                    copy = 0 as core::ffi::c_uint;
                    loop {
                        let fresh7 = copy;
                        copy = copy.wrapping_add(1);
                        len = *next.offset(fresh7 as isize) as core::ffi::c_uint;
                        if !((*state).head).is_null()
                            && !((*(*state).head).comment).is_null()
                            && (*state).length < (*(*state).head).comm_max
                        {
                            let fresh8 = (*state).length;
                            (*state).length = ((*state).length).wrapping_add(1);
                            *((*(*state).head).comment).offset(fresh8 as isize) = len as Bytef;
                        }
                        if !(len != 0 && copy < have) {
                            break;
                        }
                    }
                    if (*state).flags & 0x200 as core::ffi::c_int != 0 {
                        (*state).check = z_crc32((*state).check as uLong, next, copy as uInt)
                            as core::ffi::c_ulong;
                    }
                    have = have.wrapping_sub(copy);
                    next = next.offset(copy as isize);
                    if len != 0 {
                        break;
                    }
                } else if !((*state).head).is_null() {
                    (*(*state).head).comment = 0 as *mut Bytef;
                }
                (*state).mode = HCRC;
                current_block = 18018901114339951972;
            }
            _ => {}
        }
        match current_block {
            18018901114339951972 => {
                if (*state).flags & 0x200 as core::ffi::c_int != 0 {
                    while bits < 16 as core::ffi::c_int as core::ffi::c_uint {
                        if have == 0 as core::ffi::c_uint {
                            break 's_88;
                        }
                        have = have.wrapping_sub(1);
                        let fresh9 = next;
                        next = next.offset(1);
                        hold = hold.wrapping_add((*fresh9 as core::ffi::c_ulong) << bits);
                        bits = bits.wrapping_add(8 as core::ffi::c_uint);
                    }
                    if hold != (*state).check & 0xffff as core::ffi::c_ulong {
                        (*strm).msg = b"header crc mismatch\0" as *const u8
                            as *const core::ffi::c_char
                            as *mut core::ffi::c_char;
                        (*state).mode = BAD;
                        continue;
                    } else {
                        hold = 0 as core::ffi::c_ulong;
                        bits = 0 as core::ffi::c_uint;
                    }
                }
                if !((*state).head).is_null() {
                    (*(*state).head).hcrc =
                        (*state).flags >> 9 as core::ffi::c_int & 1 as core::ffi::c_int;
                    (*(*state).head).done = 1 as core::ffi::c_int;
                }
                (*state).check =
                    z_crc32(0 as uLong, 0 as *const Bytef, 0 as uInt) as core::ffi::c_ulong;
                (*strm).adler = (*state).check as uLong;
                (*state).mode = TYPE;
            }
            _ => {
                if left == 0 as core::ffi::c_uint {
                    break;
                }
                copy = out.wrapping_sub(left);
                if (*state).offset > copy {
                    copy = ((*state).offset).wrapping_sub(copy);
                    if copy > (*state).write {
                        copy = copy.wrapping_sub((*state).write);
                        from =
                            ((*state).window).offset(((*state).wsize).wrapping_sub(copy) as isize);
                    } else {
                        from =
                            ((*state).window).offset(((*state).write).wrapping_sub(copy) as isize);
                    }
                    if copy > (*state).length {
                        copy = (*state).length;
                    }
                } else {
                    from = put.offset(-((*state).offset as isize));
                    copy = (*state).length;
                }
                if copy > left {
                    copy = left;
                }
                left = left.wrapping_sub(copy);
                (*state).length = ((*state).length).wrapping_sub(copy);
                loop {
                    let fresh31 = from;
                    from = from.offset(1);
                    let fresh32 = put;
                    put = put.offset(1);
                    *fresh32 = *fresh31;
                    copy = copy.wrapping_sub(1);
                    if !(copy != 0) {
                        break;
                    }
                }
                if (*state).length == 0 as core::ffi::c_uint {
                    (*state).mode = LEN;
                }
            }
        }
    }
    (*strm).next_out = put as *mut Bytef;
    (*strm).avail_out = left as uInt;
    (*strm).next_in = next as *mut Bytef;
    (*strm).avail_in = have as uInt;
    (*state).hold = hold;
    (*state).bits = bits;
    if (*state).wsize != 0
        || ((*state).mode as core::ffi::c_uint) < CHECK as core::ffi::c_int as core::ffi::c_uint
            && out != (*strm).avail_out
    {
        if updatewindow(strm, out) != 0 {
            (*state).mode = MEM;
            return -(4 as core::ffi::c_int);
        }
    }
    in_0 = in_0.wrapping_sub((*strm).avail_in as core::ffi::c_uint);
    out = out.wrapping_sub((*strm).avail_out as core::ffi::c_uint);
    (*strm).total_in = ((*strm).total_in).wrapping_add(in_0 as uLong);
    (*strm).total_out = ((*strm).total_out).wrapping_add(out as uLong);
    (*state).total = ((*state).total).wrapping_add(out as core::ffi::c_ulong);
    if (*state).wrap != 0 && out != 0 {
        (*state).check = (if (*state).flags != 0 {
            z_crc32(
                (*state).check as uLong,
                ((*strm).next_out).offset(-(out as isize)),
                out as uInt,
            )
        } else {
            adler32(
                (*state).check as uLong,
                ((*strm).next_out).offset(-(out as isize)),
                out as uInt,
            )
        }) as core::ffi::c_ulong;
        (*strm).adler = (*state).check as uLong;
    }
    (*strm).data_type = ((*state).bits)
        .wrapping_add(
            (if (*state).last != 0 {
                64 as core::ffi::c_int
            } else {
                0 as core::ffi::c_int
            }) as core::ffi::c_uint,
        )
        .wrapping_add(
            (if (*state).mode as core::ffi::c_uint == TYPE as core::ffi::c_int as core::ffi::c_uint
            {
                128 as core::ffi::c_int
            } else {
                0 as core::ffi::c_int
            }) as core::ffi::c_uint,
        ) as core::ffi::c_int;
    if (in_0 == 0 as core::ffi::c_uint && out == 0 as core::ffi::c_uint
        || flush == 5 as core::ffi::c_int)
        && ret == 0 as core::ffi::c_int
    {
        ret = -(5 as core::ffi::c_int);
    }
    return ret;
}
#[export_name = "xnu_rust_zlib_inflateEnd"]
pub unsafe extern "C" fn inflateEnd(mut strm: z_streamp) -> core::ffi::c_int {
    let mut state: *mut inflate_state = 0 as *mut inflate_state;
    if strm.is_null() || ((*strm).state).is_null() || ((*strm).zfree).is_none() {
        return -(2 as core::ffi::c_int);
    }
    state = (*strm).state as *mut inflate_state;
    if !((*state).window).is_null() {
        (Some(((*strm).zfree).expect("non-null function pointer")))
            .expect("non-null function pointer")((*strm).opaque, (*state).window as voidpf);
    }
    (Some(((*strm).zfree).expect("non-null function pointer"))).expect("non-null function pointer")(
        (*strm).opaque,
        (*strm).state as voidpf,
    );
    (*strm).state = 0 as *mut internal_state;
    return 0 as core::ffi::c_int;
}
#[export_name = "xnu_rust_zlib_inflateSetDictionary"]
pub unsafe extern "C" fn inflateSetDictionary(
    mut strm: z_streamp,
    mut dictionary: *const Bytef,
    mut dictLength: uInt,
) -> core::ffi::c_int {
    let mut state: *mut inflate_state = 0 as *mut inflate_state;
    let mut id: core::ffi::c_ulong = 0;
    if strm.is_null() || ((*strm).state).is_null() {
        return -(2 as core::ffi::c_int);
    }
    state = (*strm).state as *mut inflate_state;
    if (*state).wrap != 0 as core::ffi::c_int
        && (*state).mode as core::ffi::c_uint != DICT as core::ffi::c_int as core::ffi::c_uint
    {
        return -(2 as core::ffi::c_int);
    }
    if (*state).mode as core::ffi::c_uint == DICT as core::ffi::c_int as core::ffi::c_uint {
        id = adler32(0 as uLong, 0 as *const Bytef, 0 as uInt) as core::ffi::c_ulong;
        id = adler32(id as uLong, dictionary, dictLength) as core::ffi::c_ulong;
        if id != (*state).check {
            return -(3 as core::ffi::c_int);
        }
    }
    if updatewindow(strm, (*strm).avail_out as core::ffi::c_uint) != 0 {
        (*state).mode = MEM;
        return -(4 as core::ffi::c_int);
    }
    if dictLength > (*state).wsize {
        memcpy(
            (*state).window as *mut core::ffi::c_void,
            dictionary
                .offset(dictLength as isize)
                .offset(-((*state).wsize as isize)) as *const core::ffi::c_void,
            (*state).wsize as size_t,
        );
        (*state).whave = (*state).wsize;
    } else {
        memcpy(
            ((*state).window)
                .offset((*state).wsize as isize)
                .offset(-(dictLength as isize)) as *mut core::ffi::c_void,
            dictionary as *const core::ffi::c_void,
            dictLength as size_t,
        );
        (*state).whave = dictLength as core::ffi::c_uint;
    }
    (*state).havedict = 1 as core::ffi::c_int;
    return 0 as core::ffi::c_int;
}
#[export_name = "xnu_rust_zlib_inflateGetHeader"]
pub unsafe extern "C" fn inflateGetHeader(
    mut strm: z_streamp,
    mut head: gz_headerp,
) -> core::ffi::c_int {
    let mut state: *mut inflate_state = 0 as *mut inflate_state;
    if strm.is_null() || ((*strm).state).is_null() {
        return -(2 as core::ffi::c_int);
    }
    state = (*strm).state as *mut inflate_state;
    if (*state).wrap & 2 as core::ffi::c_int == 0 as core::ffi::c_int {
        return -(2 as core::ffi::c_int);
    }
    (*state).head = head;
    (*head).done = 0 as core::ffi::c_int;
    return 0 as core::ffi::c_int;
}
unsafe extern "C" fn syncsearch(
    mut have: *mut core::ffi::c_uint,
    mut buf: *mut core::ffi::c_uchar,
    mut len: core::ffi::c_uint,
) -> core::ffi::c_uint {
    let mut got: core::ffi::c_uint = 0;
    let mut next: core::ffi::c_uint = 0;
    got = *have;
    next = 0 as core::ffi::c_uint;
    while next < len && got < 4 as core::ffi::c_uint {
        if *buf.offset(next as isize) as core::ffi::c_int
            == (if got < 2 as core::ffi::c_uint {
                0 as core::ffi::c_int
            } else {
                0xff as core::ffi::c_int
            })
        {
            got = got.wrapping_add(1);
        } else if *buf.offset(next as isize) != 0 {
            got = 0 as core::ffi::c_uint;
        } else {
            got = (4 as core::ffi::c_uint).wrapping_sub(got);
        }
        next = next.wrapping_add(1);
    }
    *have = got;
    return next;
}
#[export_name = "xnu_rust_zlib_inflateSync"]
pub unsafe extern "C" fn inflateSync(mut strm: z_streamp) -> core::ffi::c_int {
    let mut len: core::ffi::c_uint = 0;
    let mut in_0: core::ffi::c_ulong = 0;
    let mut out: core::ffi::c_ulong = 0;
    let mut buf: [core::ffi::c_uchar; 4] = [0; 4];
    let mut state: *mut inflate_state = 0 as *mut inflate_state;
    if strm.is_null() || ((*strm).state).is_null() {
        return -(2 as core::ffi::c_int);
    }
    state = (*strm).state as *mut inflate_state;
    if (*strm).avail_in == 0 as uInt && (*state).bits < 8 as core::ffi::c_uint {
        return -(5 as core::ffi::c_int);
    }
    if (*state).mode as core::ffi::c_uint != SYNC as core::ffi::c_int as core::ffi::c_uint {
        (*state).mode = SYNC;
        (*state).hold <<= (*state).bits & 7 as core::ffi::c_uint;
        (*state).bits = ((*state).bits).wrapping_sub((*state).bits & 7 as core::ffi::c_uint);
        len = 0 as core::ffi::c_uint;
        while (*state).bits >= 8 as core::ffi::c_uint {
            let fresh36 = len;
            len = len.wrapping_add(1);
            buf[fresh36 as usize] = (*state).hold as core::ffi::c_uchar;
            (*state).hold >>= 8 as core::ffi::c_int;
            (*state).bits = ((*state).bits).wrapping_sub(8 as core::ffi::c_uint);
        }
        (*state).have = 0 as core::ffi::c_uint;
        syncsearch(&mut (*state).have, buf.as_mut_ptr(), len);
    }
    len = syncsearch(
        &mut (*state).have,
        (*strm).next_in as *mut core::ffi::c_uchar,
        (*strm).avail_in as core::ffi::c_uint,
    );
    (*strm).avail_in = ((*strm).avail_in as core::ffi::c_uint).wrapping_sub(len) as uInt as uInt;
    (*strm).next_in = ((*strm).next_in).offset(len as isize);
    (*strm).total_in = ((*strm).total_in).wrapping_add(len as uLong);
    if (*state).have != 4 as core::ffi::c_uint {
        return -(3 as core::ffi::c_int);
    }
    in_0 = (*strm).total_in as core::ffi::c_ulong;
    out = (*strm).total_out as core::ffi::c_ulong;
    inflateReset(strm);
    (*strm).total_in = in_0 as uLong;
    (*strm).total_out = out as uLong;
    (*state).mode = TYPE;
    return 0 as core::ffi::c_int;
}
#[export_name = "xnu_rust_zlib_inflateSyncPoint"]
pub unsafe extern "C" fn inflateSyncPoint(mut strm: z_streamp) -> core::ffi::c_int {
    let mut state: *mut inflate_state = 0 as *mut inflate_state;
    if strm.is_null() || ((*strm).state).is_null() {
        return -(2 as core::ffi::c_int);
    }
    state = (*strm).state as *mut inflate_state;
    return ((*state).mode as core::ffi::c_uint == STORED as core::ffi::c_int as core::ffi::c_uint
        && (*state).bits == 0 as core::ffi::c_uint) as core::ffi::c_int;
}
#[export_name = "xnu_rust_zlib_inflateCopy"]
pub unsafe extern "C" fn inflateCopy(
    mut dest: z_streamp,
    mut source: z_streamp,
) -> core::ffi::c_int {
    let mut state: *mut inflate_state = 0 as *mut inflate_state;
    let mut copy: *mut inflate_state = 0 as *mut inflate_state;
    let mut window: *mut core::ffi::c_uchar = 0 as *mut core::ffi::c_uchar;
    let mut wsize: core::ffi::c_uint = 0;
    if dest.is_null()
        || source.is_null()
        || ((*source).state).is_null()
        || ((*source).zalloc).is_none()
        || ((*source).zfree).is_none()
    {
        return -(2 as core::ffi::c_int);
    }
    state = (*source).state as *mut inflate_state;
    copy = (Some(((*source).zalloc).expect("non-null function pointer")))
        .expect("non-null function pointer")(
        (*source).opaque,
        1 as uInt,
        ::core::mem::size_of::<inflate_state>() as uInt,
    ) as *mut inflate_state;
    if copy.is_null() {
        return -(4 as core::ffi::c_int);
    }
    window = 0 as *mut core::ffi::c_uchar;
    if !((*state).window).is_null() {
        window = (Some(((*source).zalloc).expect("non-null function pointer")))
            .expect("non-null function pointer")(
            (*source).opaque,
            (1 as uInt) << (*state).wbits,
            ::core::mem::size_of::<core::ffi::c_uchar>() as uInt,
        ) as *mut core::ffi::c_uchar;
        if window.is_null() {
            (Some(((*source).zfree).expect("non-null function pointer")))
                .expect("non-null function pointer")((*source).opaque, copy as voidpf);
            return -(4 as core::ffi::c_int);
        }
    }
    memcpy(
        dest as *mut core::ffi::c_void,
        source as *const core::ffi::c_void,
        ::core::mem::size_of::<z_stream>() as size_t,
    );
    memcpy(
        copy as *mut core::ffi::c_void,
        state as *const core::ffi::c_void,
        ::core::mem::size_of::<inflate_state>() as size_t,
    );
    if (*state).lencode >= ((*state).codes).as_mut_ptr() as *const code
        && (*state).lencode
            <= ((*state).codes)
                .as_mut_ptr()
                .offset(2048 as core::ffi::c_int as isize)
                .offset(-(1 as core::ffi::c_int as isize)) as *const code
    {
        (*copy).lencode = ((*copy).codes).as_mut_ptr().offset(
            ((*state).lencode).offset_from(((*state).codes).as_mut_ptr()) as core::ffi::c_long
                as isize,
        );
        (*copy).distcode = ((*copy).codes).as_mut_ptr().offset(
            ((*state).distcode).offset_from(((*state).codes).as_mut_ptr()) as core::ffi::c_long
                as isize,
        );
    }
    (*copy).next = ((*copy).codes).as_mut_ptr().offset(
        ((*state).next).offset_from(((*state).codes).as_mut_ptr()) as core::ffi::c_long as isize,
    );
    if !window.is_null() {
        wsize = (1 as core::ffi::c_uint) << (*state).wbits;
        memcpy(
            window as *mut core::ffi::c_void,
            (*state).window as *const core::ffi::c_void,
            wsize as size_t,
        );
    }
    (*copy).window = window;
    (*dest).state = copy as *mut internal_state;
    return 0 as core::ffi::c_int;
}
