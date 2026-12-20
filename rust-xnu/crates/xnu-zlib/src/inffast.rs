// Generated from libkern/zlib/inffast.c; see README.md and LICENSE.sources.

#[cfg(all(target_arch = "aarch64", target_vendor = "apple"))]
compile_error!("Apple AArch64 native callback storage is unverified; use C-owned call shims, not Rust function-pointer loads");
#[repr(C)]
pub struct internal_state {
    _private: [u8; 0],
}
extern "C" {}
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct code {
    pub op: core::ffi::c_uchar,
    pub bits: core::ffi::c_uchar,
    pub val: core::ffi::c_ushort,
}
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
pub const TYPE: inflate_mode = 11;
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
#[export_name = "xnu_rust_zlib_inflate_fast"]
pub unsafe extern "C" fn inflate_fast(mut strm: z_streamp, mut start: core::ffi::c_uint) {
    let mut state: *mut inflate_state = 0 as *mut inflate_state;
    let mut in_0: *mut core::ffi::c_uchar = 0 as *mut core::ffi::c_uchar;
    let mut last: *mut core::ffi::c_uchar = 0 as *mut core::ffi::c_uchar;
    let mut out: *mut core::ffi::c_uchar = 0 as *mut core::ffi::c_uchar;
    let mut beg: *mut core::ffi::c_uchar = 0 as *mut core::ffi::c_uchar;
    let mut end: *mut core::ffi::c_uchar = 0 as *mut core::ffi::c_uchar;
    let mut wsize: core::ffi::c_uint = 0;
    let mut whave: core::ffi::c_uint = 0;
    let mut write: core::ffi::c_uint = 0;
    let mut window: *mut core::ffi::c_uchar = 0 as *mut core::ffi::c_uchar;
    let mut hold: core::ffi::c_ulong = 0;
    let mut bits: core::ffi::c_uint = 0;
    let mut lcode: *const code = 0 as *const code;
    let mut dcode: *const code = 0 as *const code;
    let mut lmask: core::ffi::c_uint = 0;
    let mut dmask: core::ffi::c_uint = 0;
    let mut this: code = code {
        op: 0,
        bits: 0,
        val: 0,
    };
    let mut op: core::ffi::c_uint = 0;
    let mut len: core::ffi::c_uint = 0;
    let mut dist: core::ffi::c_uint = 0;
    let mut from: *mut core::ffi::c_uchar = 0 as *mut core::ffi::c_uchar;
    state = (*strm).state as *mut inflate_state;
    in_0 = (*strm).next_in as *mut core::ffi::c_uchar;
    last = in_0.offset(((*strm).avail_in).wrapping_sub(5 as uInt) as isize);
    out = (*strm).next_out as *mut core::ffi::c_uchar;
    beg = out.offset(-((start as uInt).wrapping_sub((*strm).avail_out) as isize));
    end = out.offset(((*strm).avail_out).wrapping_sub(257 as uInt) as isize);
    wsize = (*state).wsize;
    whave = (*state).whave;
    write = (*state).write;
    window = (*state).window;
    hold = (*state).hold;
    bits = (*state).bits;
    lcode = (*state).lencode;
    dcode = (*state).distcode;
    lmask = ((1 as core::ffi::c_uint) << (*state).lenbits).wrapping_sub(1 as core::ffi::c_uint);
    dmask = ((1 as core::ffi::c_uint) << (*state).distbits).wrapping_sub(1 as core::ffi::c_uint);
    let mut current_block_141: u64;
    's_94: loop {
        if bits < 15 as core::ffi::c_uint {
            let fresh0 = in_0;
            in_0 = in_0.offset(1);
            hold = hold.wrapping_add((*fresh0 as core::ffi::c_ulong) << bits);
            bits = bits.wrapping_add(8 as core::ffi::c_uint);
            let fresh1 = in_0;
            in_0 = in_0.offset(1);
            hold = hold.wrapping_add((*fresh1 as core::ffi::c_ulong) << bits);
            bits = bits.wrapping_add(8 as core::ffi::c_uint);
        }
        this = *lcode.offset((hold & lmask as core::ffi::c_ulong) as isize);
        loop {
            op = this.bits as core::ffi::c_uint;
            hold >>= op;
            bits = bits.wrapping_sub(op);
            op = this.op as core::ffi::c_uint;
            if op == 0 as core::ffi::c_uint {
                let fresh2 = out;
                out = out.offset(1);
                *fresh2 = this.val as core::ffi::c_uchar;
                current_block_141 = 5689001924483802034;
                break;
            } else if op & 16 as core::ffi::c_uint != 0 {
                len = this.val as core::ffi::c_uint;
                op &= 15 as core::ffi::c_uint;
                if op != 0 {
                    if bits < op {
                        let fresh3 = in_0;
                        in_0 = in_0.offset(1);
                        hold = hold.wrapping_add((*fresh3 as core::ffi::c_ulong) << bits);
                        bits = bits.wrapping_add(8 as core::ffi::c_uint);
                    }
                    len = len.wrapping_add(
                        hold as core::ffi::c_uint
                            & ((1 as core::ffi::c_uint) << op).wrapping_sub(1 as core::ffi::c_uint),
                    );
                    hold >>= op;
                    bits = bits.wrapping_sub(op);
                }
                if bits < 15 as core::ffi::c_uint {
                    let fresh4 = in_0;
                    in_0 = in_0.offset(1);
                    hold = hold.wrapping_add((*fresh4 as core::ffi::c_ulong) << bits);
                    bits = bits.wrapping_add(8 as core::ffi::c_uint);
                    let fresh5 = in_0;
                    in_0 = in_0.offset(1);
                    hold = hold.wrapping_add((*fresh5 as core::ffi::c_ulong) << bits);
                    bits = bits.wrapping_add(8 as core::ffi::c_uint);
                }
                this = *dcode.offset((hold & dmask as core::ffi::c_ulong) as isize);
                current_block_141 = 8065261661721215020;
                break;
            } else if op & 64 as core::ffi::c_uint == 0 as core::ffi::c_uint {
                this = *lcode.offset((this.val as core::ffi::c_ulong).wrapping_add(
                    hold & ((1 as core::ffi::c_uint) << op).wrapping_sub(1 as core::ffi::c_uint)
                        as core::ffi::c_ulong,
                ) as isize);
            } else if op & 32 as core::ffi::c_uint != 0 {
                current_block_141 = 8533724845731836612;
                break;
            } else {
                current_block_141 = 9508502311343125869;
                break;
            }
        }
        match current_block_141 {
            8065261661721215020 => {
                loop {
                    op = this.bits as core::ffi::c_uint;
                    hold >>= op;
                    bits = bits.wrapping_sub(op);
                    op = this.op as core::ffi::c_uint;
                    if op & 16 as core::ffi::c_uint != 0 {
                        dist = this.val as core::ffi::c_uint;
                        op &= 15 as core::ffi::c_uint;
                        if bits < op {
                            let fresh6 = in_0;
                            in_0 = in_0.offset(1);
                            hold = hold.wrapping_add((*fresh6 as core::ffi::c_ulong) << bits);
                            bits = bits.wrapping_add(8 as core::ffi::c_uint);
                            if bits < op {
                                let fresh7 = in_0;
                                in_0 = in_0.offset(1);
                                hold = hold.wrapping_add((*fresh7 as core::ffi::c_ulong) << bits);
                                bits = bits.wrapping_add(8 as core::ffi::c_uint);
                            }
                        }
                        dist = dist.wrapping_add(
                            hold as core::ffi::c_uint
                                & ((1 as core::ffi::c_uint) << op)
                                    .wrapping_sub(1 as core::ffi::c_uint),
                        );
                        hold >>= op;
                        bits = bits.wrapping_sub(op);
                        op = out.offset_from(beg) as core::ffi::c_long as core::ffi::c_uint;
                        if dist > op {
                            current_block_141 = 5235537862154438448;
                            break;
                        } else {
                            current_block_141 = 6072622540298447352;
                            break;
                        }
                    } else if op & 64 as core::ffi::c_uint == 0 as core::ffi::c_uint {
                        this = *dcode.offset(
                            (this.val as core::ffi::c_ulong).wrapping_add(
                                hold & ((1 as core::ffi::c_uint) << op)
                                    .wrapping_sub(1 as core::ffi::c_uint)
                                    as core::ffi::c_ulong,
                            ) as isize,
                        );
                    } else {
                        (*strm).msg = b"invalid distance code\0" as *const u8
                            as *const core::ffi::c_char
                            as *mut core::ffi::c_char;
                        (*state).mode = BAD;
                        break 's_94;
                    }
                }
                match current_block_141 {
                    6072622540298447352 => {
                        from = out.offset(-(dist as isize));
                        loop {
                            let fresh26 = from;
                            from = from.offset(1);
                            let fresh27 = out;
                            out = out.offset(1);
                            *fresh27 = *fresh26;
                            let fresh28 = from;
                            from = from.offset(1);
                            let fresh29 = out;
                            out = out.offset(1);
                            *fresh29 = *fresh28;
                            let fresh30 = from;
                            from = from.offset(1);
                            let fresh31 = out;
                            out = out.offset(1);
                            *fresh31 = *fresh30;
                            len = len.wrapping_sub(3 as core::ffi::c_uint);
                            if !(len > 2 as core::ffi::c_uint) {
                                break;
                            }
                        }
                        if len != 0 {
                            let fresh32 = from;
                            from = from.offset(1);
                            let fresh33 = out;
                            out = out.offset(1);
                            *fresh33 = *fresh32;
                            if len > 1 as core::ffi::c_uint {
                                let fresh34 = from;
                                from = from.offset(1);
                                let fresh35 = out;
                                out = out.offset(1);
                                *fresh35 = *fresh34;
                            }
                        }
                    }
                    _ => {
                        op = dist.wrapping_sub(op);
                        if op > whave {
                            (*strm).msg = b"invalid distance too far back\0" as *const u8
                                as *const core::ffi::c_char
                                as *mut core::ffi::c_char;
                            (*state).mode = BAD;
                            break;
                        } else {
                            from = window;
                            if write == 0 as core::ffi::c_uint {
                                from = from.offset(wsize.wrapping_sub(op) as isize);
                                if op < len {
                                    len = len.wrapping_sub(op);
                                    loop {
                                        let fresh8 = from;
                                        from = from.offset(1);
                                        let fresh9 = out;
                                        out = out.offset(1);
                                        *fresh9 = *fresh8;
                                        op = op.wrapping_sub(1);
                                        if !(op != 0) {
                                            break;
                                        }
                                    }
                                    from = out.offset(-(dist as isize));
                                }
                            } else if write < op {
                                from = from
                                    .offset(wsize.wrapping_add(write).wrapping_sub(op) as isize);
                                op = op.wrapping_sub(write);
                                if op < len {
                                    len = len.wrapping_sub(op);
                                    loop {
                                        let fresh10 = from;
                                        from = from.offset(1);
                                        let fresh11 = out;
                                        out = out.offset(1);
                                        *fresh11 = *fresh10;
                                        op = op.wrapping_sub(1);
                                        if !(op != 0) {
                                            break;
                                        }
                                    }
                                    from = window;
                                    if write < len {
                                        op = write;
                                        len = len.wrapping_sub(op);
                                        loop {
                                            let fresh12 = from;
                                            from = from.offset(1);
                                            let fresh13 = out;
                                            out = out.offset(1);
                                            *fresh13 = *fresh12;
                                            op = op.wrapping_sub(1);
                                            if !(op != 0) {
                                                break;
                                            }
                                        }
                                        from = out.offset(-(dist as isize));
                                    }
                                }
                            } else {
                                from = from.offset(write.wrapping_sub(op) as isize);
                                if op < len {
                                    len = len.wrapping_sub(op);
                                    loop {
                                        let fresh14 = from;
                                        from = from.offset(1);
                                        let fresh15 = out;
                                        out = out.offset(1);
                                        *fresh15 = *fresh14;
                                        op = op.wrapping_sub(1);
                                        if !(op != 0) {
                                            break;
                                        }
                                    }
                                    from = out.offset(-(dist as isize));
                                }
                            }
                            while len > 2 as core::ffi::c_uint {
                                let fresh16 = from;
                                from = from.offset(1);
                                let fresh17 = out;
                                out = out.offset(1);
                                *fresh17 = *fresh16;
                                let fresh18 = from;
                                from = from.offset(1);
                                let fresh19 = out;
                                out = out.offset(1);
                                *fresh19 = *fresh18;
                                let fresh20 = from;
                                from = from.offset(1);
                                let fresh21 = out;
                                out = out.offset(1);
                                *fresh21 = *fresh20;
                                len = len.wrapping_sub(3 as core::ffi::c_uint);
                            }
                            if len != 0 {
                                let fresh22 = from;
                                from = from.offset(1);
                                let fresh23 = out;
                                out = out.offset(1);
                                *fresh23 = *fresh22;
                                if len > 1 as core::ffi::c_uint {
                                    let fresh24 = from;
                                    from = from.offset(1);
                                    let fresh25 = out;
                                    out = out.offset(1);
                                    *fresh25 = *fresh24;
                                }
                            }
                        }
                    }
                }
            }
            9508502311343125869 => {
                (*strm).msg = b"invalid literal/length code\0" as *const u8
                    as *const core::ffi::c_char
                    as *mut core::ffi::c_char;
                (*state).mode = BAD;
                break;
            }
            8533724845731836612 => {
                (*state).mode = TYPE;
                break;
            }
            _ => {}
        }
        if !(in_0 < last && out < end) {
            break;
        }
    }
    len = bits >> 3 as core::ffi::c_int;
    in_0 = in_0.offset(-(len as isize));
    bits = bits.wrapping_sub(len << 3 as core::ffi::c_int);
    hold &= ((1 as core::ffi::c_uint) << bits).wrapping_sub(1 as core::ffi::c_uint)
        as core::ffi::c_ulong;
    (*strm).next_in = in_0 as *mut Bytef;
    (*strm).next_out = out as *mut Bytef;
    (*strm).avail_in = (if in_0 < last {
        5 as core::ffi::c_long + last.offset_from(in_0) as core::ffi::c_long
    } else {
        5 as core::ffi::c_long - in_0.offset_from(last) as core::ffi::c_long
    }) as core::ffi::c_uint as uInt;
    (*strm).avail_out = (if out < end {
        257 as core::ffi::c_long + end.offset_from(out) as core::ffi::c_long
    } else {
        257 as core::ffi::c_long - out.offset_from(end) as core::ffi::c_long
    }) as core::ffi::c_uint as uInt;
    (*state).hold = hold;
    (*state).bits = bits;
}
