// Generated from bsd/net/flowhash.c. Native integration is disabled.
pub type u_int8_t = core::ffi::c_uchar;
pub type u_int16_t = core::ffi::c_ushort;
pub type u_int32_t = core::ffi::c_uint;
pub type u_int64_t = core::ffi::c_ulonglong;
pub type uintptr_t = usize;
pub type net_flowhash_fn_t = unsafe extern "C" fn(
    *const core::ffi::c_void,
    u_int32_t,
    u_int32_t,
) -> u_int32_t;
#[export_name = "xnu_rust_shard03_net_flowhash"]
pub static mut net_flowhash: Option<net_flowhash_fn_t> = unsafe {
    Some(
        net_flowhash_mh3_x64_128
            as unsafe extern "C" fn(
                *const core::ffi::c_void,
                u_int32_t,
                u_int32_t,
            ) -> u_int32_t,
    )
};
#[inline]
unsafe extern "C" fn getblock32(
    mut p: *const u_int32_t,
    mut i: core::ffi::c_int,
) -> u_int32_t {
    return core::ptr::read_unaligned(p.offset(i as isize));
}
#[inline]
unsafe extern "C" fn getblock64(
    mut p: *const u_int64_t,
    mut i: core::ffi::c_int,
) -> u_int64_t {
    return core::ptr::read_unaligned(p.offset(i as isize));
}
#[inline]
unsafe extern "C" fn mh3_fmix32(mut h: u_int32_t) -> u_int32_t {
    h ^= h >> 16 as core::ffi::c_int;
    h = (h as core::ffi::c_uint).wrapping_mul(0x85ebca6b as core::ffi::c_uint)
        as u_int32_t as u_int32_t;
    h ^= h >> 13 as core::ffi::c_int;
    h = (h as core::ffi::c_uint).wrapping_mul(0xc2b2ae35 as core::ffi::c_uint)
        as u_int32_t as u_int32_t;
    h ^= h >> 16 as core::ffi::c_int;
    return h;
}
#[inline]
unsafe extern "C" fn mh3_fmix64(mut k: u_int64_t) -> u_int64_t {
    k ^= k >> 33 as core::ffi::c_int;
    k = (k as core::ffi::c_ulonglong)
        .wrapping_mul(0xff51afd7ed558ccd as core::ffi::c_ulonglong) as u_int64_t
        as u_int64_t;
    k ^= k >> 33 as core::ffi::c_int;
    k = (k as core::ffi::c_ulonglong)
        .wrapping_mul(0xc4ceb9fe1a85ec53 as core::ffi::c_ulonglong) as u_int64_t
        as u_int64_t;
    k ^= k >> 33 as core::ffi::c_int;
    return k;
}
#[export_name = "xnu_rust_shard03_net_flowhash_mh3_x86_32"]
pub unsafe extern "C" fn net_flowhash_mh3_x86_32(
    mut key: *const core::ffi::c_void,
    mut len: u_int32_t,
    seed: u_int32_t,
) -> u_int32_t {
    let mut data: *const u_int8_t = key as *const u_int8_t;
    let nblocks: u_int32_t = len.wrapping_div(4 as u_int32_t);
    let mut blocks: *const u_int32_t = 0 as *const u_int32_t;
    let mut tail: *const u_int8_t = 0 as *const u_int8_t;
    let mut h1: u_int32_t = seed;
    let mut k1: u_int32_t = 0;
    let mut i: core::ffi::c_int = 0;
    blocks = data.offset(nblocks.wrapping_mul(4 as u_int32_t) as isize)
        as *const core::ffi::c_void as *const u_int32_t;
    i = nblocks.wrapping_neg() as core::ffi::c_int;
    while i != 0 {
        k1 = getblock32(blocks, i);
        k1 = (k1 as core::ffi::c_uint).wrapping_mul(0xcc9e2d51 as core::ffi::c_uint)
            as u_int32_t as u_int32_t;
        k1 = k1 << 15 as core::ffi::c_int
            | k1 >> 32 as core::ffi::c_int - 15 as core::ffi::c_int;
        k1 = k1.wrapping_mul(0x1b873593 as u_int32_t);
        h1 ^= k1;
        h1 = h1 << 13 as core::ffi::c_int
            | h1 >> 32 as core::ffi::c_int - 13 as core::ffi::c_int;
        h1 = (h1 as core::ffi::c_uint)
            .wrapping_mul(5 as core::ffi::c_uint)
            .wrapping_add(0xe6546b64 as core::ffi::c_uint) as u_int32_t;
        i += 1;
    }
    tail = data.offset(nblocks.wrapping_mul(4 as u_int32_t) as isize)
        as *const core::ffi::c_void as *const u_int8_t;
    k1 = 0 as u_int32_t;
    let mut current_block_21: u64;
    match len & 3 as u_int32_t {
        3 => {
            k1
                ^= ((core::ptr::read_unaligned(tail.offset(2 as core::ffi::c_int as isize)) as core::ffi::c_int)
                    << 16 as core::ffi::c_int) as u_int32_t;
            current_block_21 = 18251950330692269672;
        }
        2 => {
            current_block_21 = 18251950330692269672;
        }
        1 => {
            current_block_21 = 2348807203814760597;
        }
        _ => {
            current_block_21 = 2370887241019905314;
        }
    }
    match current_block_21 {
        18251950330692269672 => {
            k1
                ^= ((core::ptr::read_unaligned(tail.offset(1 as core::ffi::c_int as isize)) as core::ffi::c_int)
                    << 8 as core::ffi::c_int) as u_int32_t;
            current_block_21 = 2348807203814760597;
        }
        _ => {}
    }
    match current_block_21 {
        2348807203814760597 => {
            k1 ^= core::ptr::read_unaligned(tail.offset(0 as core::ffi::c_int as isize)) as u_int32_t;
            k1 = (k1 as core::ffi::c_uint).wrapping_mul(0xcc9e2d51 as core::ffi::c_uint)
                as u_int32_t as u_int32_t;
            k1 = k1 << 15 as core::ffi::c_int
                | k1 >> 32 as core::ffi::c_int - 15 as core::ffi::c_int;
            k1 = k1.wrapping_mul(0x1b873593 as u_int32_t);
            h1 ^= k1;
        }
        _ => {}
    }
    h1 ^= len;
    h1 = mh3_fmix32(h1);
    return h1;
}
#[export_name = "xnu_rust_shard03_net_flowhash_mh3_x64_128"]
pub unsafe extern "C" fn net_flowhash_mh3_x64_128(
    mut key: *const core::ffi::c_void,
    mut len: u_int32_t,
    seed: u_int32_t,
) -> u_int32_t {
    let mut data: *const u_int8_t = key as *const u_int8_t;
    let nblocks: u_int32_t = len.wrapping_div(16 as u_int32_t);
    let mut blocks: *const u_int64_t = 0 as *const u_int64_t;
    let mut tail: *const u_int8_t = 0 as *const u_int8_t;
    let mut h1: u_int64_t = seed as u_int64_t;
    let mut k1: u_int64_t = 0;
    let mut h2: u_int64_t = seed as u_int64_t;
    let mut k2: u_int64_t = 0;
    let mut i: u_int32_t = 0;
    blocks = data as *const core::ffi::c_void as *const u_int64_t;
    i = 0 as u_int32_t;
    while i < nblocks {
        k1 = getblock64(
            blocks,
            i.wrapping_mul(2 as u_int32_t).wrapping_add(0 as u_int32_t)
                as core::ffi::c_int,
        );
        k2 = getblock64(
            blocks,
            i.wrapping_mul(2 as u_int32_t).wrapping_add(1 as u_int32_t)
                as core::ffi::c_int,
        );
        k1 = (k1 as core::ffi::c_ulonglong)
            .wrapping_mul(0x87c37b91114253d5 as core::ffi::c_ulonglong) as u_int64_t
            as u_int64_t;
        k1 = k1.rotate_left(31);
        k1 = (k1 as core::ffi::c_ulonglong)
            .wrapping_mul(0x4cf5ad432745937f as core::ffi::c_ulonglong) as u_int64_t
            as u_int64_t;
        h1 ^= k1;
        h1 = h1.rotate_left(27);
        h1 = h1.wrapping_add(h2);
        h1 = h1.wrapping_mul(5 as u_int64_t).wrapping_add(0x52dce729 as u_int64_t);
        k2 = (k2 as core::ffi::c_ulonglong)
            .wrapping_mul(0x4cf5ad432745937f as core::ffi::c_ulonglong) as u_int64_t
            as u_int64_t;
        k2 = k2.rotate_left(33);
        k2 = (k2 as core::ffi::c_ulonglong)
            .wrapping_mul(0x87c37b91114253d5 as core::ffi::c_ulonglong) as u_int64_t
            as u_int64_t;
        h2 ^= k2;
        h2 = h2.rotate_left(31);
        h2 = h2.wrapping_add(h1);
        h2 = h2.wrapping_mul(5 as u_int64_t).wrapping_add(0x38495ab5 as u_int64_t);
        i = i.wrapping_add(1);
    }
    tail = data.offset(nblocks.wrapping_mul(16 as u_int32_t) as isize)
        as *const core::ffi::c_void as *const u_int8_t;
    k1 = 0 as u_int64_t;
    k2 = 0 as u_int64_t;
    let mut current_block_59: u64;
    match len & 15 as u_int32_t {
        15 => {
            k2
                ^= (core::ptr::read_unaligned(tail.offset(14 as core::ffi::c_int as isize)) as u_int64_t)
                    << 48 as core::ffi::c_int;
            current_block_59 = 15898800284258182807;
        }
        14 => {
            current_block_59 = 15898800284258182807;
        }
        13 => {
            current_block_59 = 7808269772932317163;
        }
        12 => {
            current_block_59 = 5186551979340825479;
        }
        11 => {
            current_block_59 = 9274865807845469680;
        }
        10 => {
            current_block_59 = 14757060196771683570;
        }
        9 => {
            current_block_59 = 5759164078325609283;
        }
        8 => {
            current_block_59 = 11002010576118544248;
        }
        7 => {
            current_block_59 = 10924972674209523020;
        }
        6 => {
            current_block_59 = 9903233078919769412;
        }
        5 => {
            current_block_59 = 4845994615962630472;
        }
        4 => {
            current_block_59 = 13926139173943971245;
        }
        3 => {
            current_block_59 = 7987873400975853149;
        }
        2 => {
            current_block_59 = 339012740306139245;
        }
        1 => {
            current_block_59 = 15590322781858881582;
        }
        _ => {
            current_block_59 = 6174974146017752131;
        }
    }
    match current_block_59 {
        15898800284258182807 => {
            k2
                ^= (core::ptr::read_unaligned(tail.offset(13 as core::ffi::c_int as isize)) as u_int64_t)
                    << 40 as core::ffi::c_int;
            current_block_59 = 7808269772932317163;
        }
        _ => {}
    }
    match current_block_59 {
        7808269772932317163 => {
            k2
                ^= (core::ptr::read_unaligned(tail.offset(12 as core::ffi::c_int as isize)) as u_int64_t)
                    << 32 as core::ffi::c_int;
            current_block_59 = 5186551979340825479;
        }
        _ => {}
    }
    match current_block_59 {
        5186551979340825479 => {
            k2
                ^= (core::ptr::read_unaligned(tail.offset(11 as core::ffi::c_int as isize)) as u_int64_t)
                    << 24 as core::ffi::c_int;
            current_block_59 = 9274865807845469680;
        }
        _ => {}
    }
    match current_block_59 {
        9274865807845469680 => {
            k2
                ^= (core::ptr::read_unaligned(tail.offset(10 as core::ffi::c_int as isize)) as u_int64_t)
                    << 16 as core::ffi::c_int;
            current_block_59 = 14757060196771683570;
        }
        _ => {}
    }
    match current_block_59 {
        14757060196771683570 => {
            k2
                ^= (core::ptr::read_unaligned(tail.offset(9 as core::ffi::c_int as isize)) as u_int64_t)
                    << 8 as core::ffi::c_int;
            current_block_59 = 5759164078325609283;
        }
        _ => {}
    }
    match current_block_59 {
        5759164078325609283 => {
            k2
                ^= (core::ptr::read_unaligned(tail.offset(8 as core::ffi::c_int as isize)) as u_int64_t)
                    << 0 as core::ffi::c_int;
            k2 = (k2 as core::ffi::c_ulonglong)
                .wrapping_mul(0x4cf5ad432745937f as core::ffi::c_ulonglong) as u_int64_t
                as u_int64_t;
            k2 = k2.rotate_left(33);
            k2 = (k2 as core::ffi::c_ulonglong)
                .wrapping_mul(0x87c37b91114253d5 as core::ffi::c_ulonglong) as u_int64_t
                as u_int64_t;
            h2 ^= k2;
            current_block_59 = 11002010576118544248;
        }
        _ => {}
    }
    match current_block_59 {
        11002010576118544248 => {
            k1
                ^= (core::ptr::read_unaligned(tail.offset(7 as core::ffi::c_int as isize)) as u_int64_t)
                    << 56 as core::ffi::c_int;
            current_block_59 = 10924972674209523020;
        }
        _ => {}
    }
    match current_block_59 {
        10924972674209523020 => {
            k1
                ^= (core::ptr::read_unaligned(tail.offset(6 as core::ffi::c_int as isize)) as u_int64_t)
                    << 48 as core::ffi::c_int;
            current_block_59 = 9903233078919769412;
        }
        _ => {}
    }
    match current_block_59 {
        9903233078919769412 => {
            k1
                ^= (core::ptr::read_unaligned(tail.offset(5 as core::ffi::c_int as isize)) as u_int64_t)
                    << 40 as core::ffi::c_int;
            current_block_59 = 4845994615962630472;
        }
        _ => {}
    }
    match current_block_59 {
        4845994615962630472 => {
            k1
                ^= (core::ptr::read_unaligned(tail.offset(4 as core::ffi::c_int as isize)) as u_int64_t)
                    << 32 as core::ffi::c_int;
            current_block_59 = 13926139173943971245;
        }
        _ => {}
    }
    match current_block_59 {
        13926139173943971245 => {
            k1
                ^= (core::ptr::read_unaligned(tail.offset(3 as core::ffi::c_int as isize)) as u_int64_t)
                    << 24 as core::ffi::c_int;
            current_block_59 = 7987873400975853149;
        }
        _ => {}
    }
    match current_block_59 {
        7987873400975853149 => {
            k1
                ^= (core::ptr::read_unaligned(tail.offset(2 as core::ffi::c_int as isize)) as u_int64_t)
                    << 16 as core::ffi::c_int;
            current_block_59 = 339012740306139245;
        }
        _ => {}
    }
    match current_block_59 {
        339012740306139245 => {
            k1
                ^= (core::ptr::read_unaligned(tail.offset(1 as core::ffi::c_int as isize)) as u_int64_t)
                    << 8 as core::ffi::c_int;
            current_block_59 = 15590322781858881582;
        }
        _ => {}
    }
    match current_block_59 {
        15590322781858881582 => {
            k1
                ^= (core::ptr::read_unaligned(tail.offset(0 as core::ffi::c_int as isize)) as u_int64_t)
                    << 0 as core::ffi::c_int;
            k1 = (k1 as core::ffi::c_ulonglong)
                .wrapping_mul(0x87c37b91114253d5 as core::ffi::c_ulonglong) as u_int64_t
                as u_int64_t;
            k1 = k1.rotate_left(31);
            k1 = (k1 as core::ffi::c_ulonglong)
                .wrapping_mul(0x4cf5ad432745937f as core::ffi::c_ulonglong) as u_int64_t
                as u_int64_t;
            h1 ^= k1;
        }
        _ => {}
    }
    h1 ^= len as u_int64_t;
    h2 ^= len as u_int64_t;
    h1 = h1.wrapping_add(h2);
    h2 = h2.wrapping_add(h1);
    h1 = mh3_fmix64(h1);
    h2 = mh3_fmix64(h2);
    h1 = h1.wrapping_add(h2);
    h2 = h2.wrapping_add(h1);
    return (h1 & 0xffffffff as u_int64_t) as u_int32_t;
}
#[export_name = "xnu_rust_shard03_net_flowhash_jhash"]
pub unsafe extern "C" fn net_flowhash_jhash(
    mut key: *const core::ffi::c_void,
    mut len: u_int32_t,
    seed: u_int32_t,
) -> u_int32_t {
    let mut a: u_int32_t = 0;
    let mut b: u_int32_t = 0;
    let mut c: u_int32_t = 0;
    c = (0xdeadbeef as u_int32_t).wrapping_add(len).wrapping_add(seed);
    b = c;
    a = b;
    if key as uintptr_t & 3 as uintptr_t == 0 as uintptr_t
        || !(key as uintptr_t & 1 as uintptr_t == 0 as uintptr_t)
    {
        let mut k_len: u_int32_t = len;
        let mut k: *const u_int32_t = key as *const u_int32_t;
        let mut k16: *const u_int16_t = key as *const u_int16_t;
        let mut k8: *const u_int8_t = key as *const u_int8_t;
        while k_len > 12 as u_int32_t {
            a = a.wrapping_add(core::ptr::read_unaligned(k.offset(0 as core::ffi::c_int as isize)));
            b = b.wrapping_add(core::ptr::read_unaligned(k.offset(1 as core::ffi::c_int as isize)));
            c = c.wrapping_add(core::ptr::read_unaligned(k.offset(2 as core::ffi::c_int as isize)));
            a = a.wrapping_sub(c);
            a
                ^= c << 4 as core::ffi::c_int
                    | c >> 32 as core::ffi::c_int - 4 as core::ffi::c_int;
            c = c.wrapping_add(b);
            b = b.wrapping_sub(a);
            b
                ^= a << 6 as core::ffi::c_int
                    | a >> 32 as core::ffi::c_int - 6 as core::ffi::c_int;
            a = a.wrapping_add(c);
            c = c.wrapping_sub(b);
            c
                ^= b << 8 as core::ffi::c_int
                    | b >> 32 as core::ffi::c_int - 8 as core::ffi::c_int;
            b = b.wrapping_add(a);
            a = a.wrapping_sub(c);
            a
                ^= c << 16 as core::ffi::c_int
                    | c >> 32 as core::ffi::c_int - 16 as core::ffi::c_int;
            c = c.wrapping_add(b);
            b = b.wrapping_sub(a);
            b
                ^= a << 19 as core::ffi::c_int
                    | a >> 32 as core::ffi::c_int - 19 as core::ffi::c_int;
            a = a.wrapping_add(c);
            c = c.wrapping_sub(b);
            c
                ^= b << 4 as core::ffi::c_int
                    | b >> 32 as core::ffi::c_int - 4 as core::ffi::c_int;
            b = b.wrapping_add(a);
            k_len = k_len.wrapping_sub(12 as u_int32_t);
            k = k.offset(3 as core::ffi::c_int as isize);
        }
        match k_len {
            12 => {
                c = c.wrapping_add(core::ptr::read_unaligned(k.offset(2 as core::ffi::c_int as isize)));
                b = b.wrapping_add(core::ptr::read_unaligned(k.offset(1 as core::ffi::c_int as isize)));
                a = a.wrapping_add(core::ptr::read_unaligned(k.offset(0 as core::ffi::c_int as isize)));
            }
            11 => {
                c = c
                    .wrapping_add(
                        (core::ptr::read_unaligned(k8.offset(10 as core::ffi::c_int as isize)) as u_int32_t)
                            << 16 as core::ffi::c_int,
                    );
                c = c
                    .wrapping_add(
                        core::ptr::read_unaligned(k16.offset(4 as core::ffi::c_int as isize)) as u_int32_t,
                    );
                b = b.wrapping_add(core::ptr::read_unaligned(k.offset(1 as core::ffi::c_int as isize)));
                a = a.wrapping_add(core::ptr::read_unaligned(k.offset(0 as core::ffi::c_int as isize)));
            }
            10 => {
                c = c
                    .wrapping_add(
                        core::ptr::read_unaligned(k16.offset(4 as core::ffi::c_int as isize)) as u_int32_t,
                    );
                b = b.wrapping_add(core::ptr::read_unaligned(k.offset(1 as core::ffi::c_int as isize)));
                a = a.wrapping_add(core::ptr::read_unaligned(k.offset(0 as core::ffi::c_int as isize)));
            }
            9 => {
                c = c
                    .wrapping_add(
                        core::ptr::read_unaligned(k8.offset(8 as core::ffi::c_int as isize)) as u_int32_t,
                    );
                b = b.wrapping_add(core::ptr::read_unaligned(k.offset(1 as core::ffi::c_int as isize)));
                a = a.wrapping_add(core::ptr::read_unaligned(k.offset(0 as core::ffi::c_int as isize)));
            }
            8 => {
                b = b.wrapping_add(core::ptr::read_unaligned(k.offset(1 as core::ffi::c_int as isize)));
                a = a.wrapping_add(core::ptr::read_unaligned(k.offset(0 as core::ffi::c_int as isize)));
            }
            7 => {
                b = b
                    .wrapping_add(
                        (core::ptr::read_unaligned(k8.offset(6 as core::ffi::c_int as isize)) as u_int32_t)
                            << 16 as core::ffi::c_int,
                    );
                b = b
                    .wrapping_add(
                        core::ptr::read_unaligned(k16.offset(2 as core::ffi::c_int as isize)) as u_int32_t,
                    );
                a = a.wrapping_add(core::ptr::read_unaligned(k.offset(0 as core::ffi::c_int as isize)));
            }
            6 => {
                b = b
                    .wrapping_add(
                        core::ptr::read_unaligned(k16.offset(2 as core::ffi::c_int as isize)) as u_int32_t,
                    );
                a = a.wrapping_add(core::ptr::read_unaligned(k.offset(0 as core::ffi::c_int as isize)));
            }
            5 => {
                b = b
                    .wrapping_add(
                        core::ptr::read_unaligned(k8.offset(4 as core::ffi::c_int as isize)) as u_int32_t,
                    );
                a = a.wrapping_add(core::ptr::read_unaligned(k.offset(0 as core::ffi::c_int as isize)));
            }
            4 => {
                a = a.wrapping_add(core::ptr::read_unaligned(k.offset(0 as core::ffi::c_int as isize)));
            }
            3 => {
                a = a
                    .wrapping_add(
                        (core::ptr::read_unaligned(k8.offset(2 as core::ffi::c_int as isize)) as u_int32_t)
                            << 16 as core::ffi::c_int,
                    );
                a = a
                    .wrapping_add(
                        core::ptr::read_unaligned(k16.offset(0 as core::ffi::c_int as isize)) as u_int32_t,
                    );
            }
            2 => {
                a = a
                    .wrapping_add(
                        core::ptr::read_unaligned(k16.offset(0 as core::ffi::c_int as isize)) as u_int32_t,
                    );
            }
            1 => {
                a = a
                    .wrapping_add(
                        core::ptr::read_unaligned(k8.offset(0 as core::ffi::c_int as isize)) as u_int32_t,
                    );
            }
            0 => return c,
            _ => {}
        }
        c ^= b;
        c = c
            .wrapping_sub(
                b << 14 as core::ffi::c_int
                    | b >> 32 as core::ffi::c_int - 14 as core::ffi::c_int,
            );
        a ^= c;
        a = a
            .wrapping_sub(
                c << 11 as core::ffi::c_int
                    | c >> 32 as core::ffi::c_int - 11 as core::ffi::c_int,
            );
        b ^= a;
        b = b
            .wrapping_sub(
                a << 25 as core::ffi::c_int
                    | a >> 32 as core::ffi::c_int - 25 as core::ffi::c_int,
            );
        c ^= b;
        c = c
            .wrapping_sub(
                b << 16 as core::ffi::c_int
                    | b >> 32 as core::ffi::c_int - 16 as core::ffi::c_int,
            );
        a ^= c;
        a = a
            .wrapping_sub(
                c << 4 as core::ffi::c_int
                    | c >> 32 as core::ffi::c_int - 4 as core::ffi::c_int,
            );
        b ^= a;
        b = b
            .wrapping_sub(
                a << 14 as core::ffi::c_int
                    | a >> 32 as core::ffi::c_int - 14 as core::ffi::c_int,
            );
        c ^= b;
        c = c
            .wrapping_sub(
                b << 24 as core::ffi::c_int
                    | b >> 32 as core::ffi::c_int - 24 as core::ffi::c_int,
            );
        return c;
    }
    let mut k_len_0: u_int32_t = len;
    let mut k_0: *const u_int16_t = key as *const u_int16_t;
    let mut k8_0: *const u_int8_t = 0 as *const u_int8_t;
    while k_len_0 > 12 as u_int32_t {
        a = a
            .wrapping_add(
                (core::ptr::read_unaligned(k_0.offset(0 as core::ffi::c_int as isize)) as u_int32_t)
                    .wrapping_add(
                        (core::ptr::read_unaligned(k_0.offset(1 as core::ffi::c_int as isize)) as u_int32_t)
                            << 16 as core::ffi::c_int,
                    ),
            );
        b = b
            .wrapping_add(
                (core::ptr::read_unaligned(k_0.offset(2 as core::ffi::c_int as isize)) as u_int32_t)
                    .wrapping_add(
                        (core::ptr::read_unaligned(k_0.offset(3 as core::ffi::c_int as isize)) as u_int32_t)
                            << 16 as core::ffi::c_int,
                    ),
            );
        c = c
            .wrapping_add(
                (core::ptr::read_unaligned(k_0.offset(4 as core::ffi::c_int as isize)) as u_int32_t)
                    .wrapping_add(
                        (core::ptr::read_unaligned(k_0.offset(5 as core::ffi::c_int as isize)) as u_int32_t)
                            << 16 as core::ffi::c_int,
                    ),
            );
        a = a.wrapping_sub(c);
        a
            ^= c << 4 as core::ffi::c_int
                | c >> 32 as core::ffi::c_int - 4 as core::ffi::c_int;
        c = c.wrapping_add(b);
        b = b.wrapping_sub(a);
        b
            ^= a << 6 as core::ffi::c_int
                | a >> 32 as core::ffi::c_int - 6 as core::ffi::c_int;
        a = a.wrapping_add(c);
        c = c.wrapping_sub(b);
        c
            ^= b << 8 as core::ffi::c_int
                | b >> 32 as core::ffi::c_int - 8 as core::ffi::c_int;
        b = b.wrapping_add(a);
        a = a.wrapping_sub(c);
        a
            ^= c << 16 as core::ffi::c_int
                | c >> 32 as core::ffi::c_int - 16 as core::ffi::c_int;
        c = c.wrapping_add(b);
        b = b.wrapping_sub(a);
        b
            ^= a << 19 as core::ffi::c_int
                | a >> 32 as core::ffi::c_int - 19 as core::ffi::c_int;
        a = a.wrapping_add(c);
        c = c.wrapping_sub(b);
        c
            ^= b << 4 as core::ffi::c_int
                | b >> 32 as core::ffi::c_int - 4 as core::ffi::c_int;
        b = b.wrapping_add(a);
        k_len_0 = k_len_0.wrapping_sub(12 as u_int32_t);
        k_0 = k_0.offset(6 as core::ffi::c_int as isize);
    }
    k8_0 = k_0 as *const u_int8_t;
    let mut current_block_127: u64;
    match k_len_0 {
        12 => {
            c = c
                .wrapping_add(
                    (core::ptr::read_unaligned(k_0.offset(4 as core::ffi::c_int as isize)) as u_int32_t)
                        .wrapping_add(
                            (core::ptr::read_unaligned(k_0.offset(5 as core::ffi::c_int as isize)) as u_int32_t)
                                << 16 as core::ffi::c_int,
                        ),
                );
            b = b
                .wrapping_add(
                    (core::ptr::read_unaligned(k_0.offset(2 as core::ffi::c_int as isize)) as u_int32_t)
                        .wrapping_add(
                            (core::ptr::read_unaligned(k_0.offset(3 as core::ffi::c_int as isize)) as u_int32_t)
                                << 16 as core::ffi::c_int,
                        ),
                );
            a = a
                .wrapping_add(
                    (core::ptr::read_unaligned(k_0.offset(0 as core::ffi::c_int as isize)) as u_int32_t)
                        .wrapping_add(
                            (core::ptr::read_unaligned(k_0.offset(1 as core::ffi::c_int as isize)) as u_int32_t)
                                << 16 as core::ffi::c_int,
                        ),
                );
            current_block_127 = 4899250571165509867;
        }
        11 => {
            c = c
                .wrapping_add(
                    (core::ptr::read_unaligned(k8_0.offset(10 as core::ffi::c_int as isize)) as u_int32_t)
                        << 16 as core::ffi::c_int,
                );
            current_block_127 = 6218722221612397859;
        }
        10 => {
            current_block_127 = 6218722221612397859;
        }
        9 => {
            c = c
                .wrapping_add(core::ptr::read_unaligned(k8_0.offset(8 as core::ffi::c_int as isize)) as u_int32_t);
            current_block_127 = 5154759757216913107;
        }
        8 => {
            current_block_127 = 5154759757216913107;
        }
        7 => {
            b = b
                .wrapping_add(
                    (core::ptr::read_unaligned(k8_0.offset(6 as core::ffi::c_int as isize)) as u_int32_t)
                        << 16 as core::ffi::c_int,
                );
            current_block_127 = 13117423076242014721;
        }
        6 => {
            current_block_127 = 13117423076242014721;
        }
        5 => {
            b = b
                .wrapping_add(core::ptr::read_unaligned(k8_0.offset(4 as core::ffi::c_int as isize)) as u_int32_t);
            current_block_127 = 16368336330394982322;
        }
        4 => {
            current_block_127 = 16368336330394982322;
        }
        3 => {
            a = a
                .wrapping_add(
                    (core::ptr::read_unaligned(k8_0.offset(2 as core::ffi::c_int as isize)) as u_int32_t)
                        << 16 as core::ffi::c_int,
                );
            current_block_127 = 14283634218784605551;
        }
        2 => {
            current_block_127 = 14283634218784605551;
        }
        1 => {
            a = a
                .wrapping_add(core::ptr::read_unaligned(k8_0.offset(0 as core::ffi::c_int as isize)) as u_int32_t);
            current_block_127 = 4899250571165509867;
        }
        0 => return c,
        _ => {
            current_block_127 = 4899250571165509867;
        }
    }
    match current_block_127 {
        13117423076242014721 => {
            b = b.wrapping_add(core::ptr::read_unaligned(k_0.offset(2 as core::ffi::c_int as isize)) as u_int32_t);
            a = a
                .wrapping_add(
                    (core::ptr::read_unaligned(k_0.offset(0 as core::ffi::c_int as isize)) as u_int32_t)
                        .wrapping_add(
                            (core::ptr::read_unaligned(k_0.offset(1 as core::ffi::c_int as isize)) as u_int32_t)
                                << 16 as core::ffi::c_int,
                        ),
                );
        }
        5154759757216913107 => {
            b = b
                .wrapping_add(
                    (core::ptr::read_unaligned(k_0.offset(2 as core::ffi::c_int as isize)) as u_int32_t)
                        .wrapping_add(
                            (core::ptr::read_unaligned(k_0.offset(3 as core::ffi::c_int as isize)) as u_int32_t)
                                << 16 as core::ffi::c_int,
                        ),
                );
            a = a
                .wrapping_add(
                    (core::ptr::read_unaligned(k_0.offset(0 as core::ffi::c_int as isize)) as u_int32_t)
                        .wrapping_add(
                            (core::ptr::read_unaligned(k_0.offset(1 as core::ffi::c_int as isize)) as u_int32_t)
                                << 16 as core::ffi::c_int,
                        ),
                );
        }
        6218722221612397859 => {
            c = c.wrapping_add(core::ptr::read_unaligned(k_0.offset(4 as core::ffi::c_int as isize)) as u_int32_t);
            b = b
                .wrapping_add(
                    (core::ptr::read_unaligned(k_0.offset(2 as core::ffi::c_int as isize)) as u_int32_t)
                        .wrapping_add(
                            (core::ptr::read_unaligned(k_0.offset(3 as core::ffi::c_int as isize)) as u_int32_t)
                                << 16 as core::ffi::c_int,
                        ),
                );
            a = a
                .wrapping_add(
                    (core::ptr::read_unaligned(k_0.offset(0 as core::ffi::c_int as isize)) as u_int32_t)
                        .wrapping_add(
                            (core::ptr::read_unaligned(k_0.offset(1 as core::ffi::c_int as isize)) as u_int32_t)
                                << 16 as core::ffi::c_int,
                        ),
                );
        }
        16368336330394982322 => {
            a = a
                .wrapping_add(
                    (core::ptr::read_unaligned(k_0.offset(0 as core::ffi::c_int as isize)) as u_int32_t)
                        .wrapping_add(
                            (core::ptr::read_unaligned(k_0.offset(1 as core::ffi::c_int as isize)) as u_int32_t)
                                << 16 as core::ffi::c_int,
                        ),
                );
        }
        14283634218784605551 => {
            a = a.wrapping_add(core::ptr::read_unaligned(k_0.offset(0 as core::ffi::c_int as isize)) as u_int32_t);
        }
        _ => {}
    }
    c ^= b;
    c = c
        .wrapping_sub(
            b << 14 as core::ffi::c_int
                | b >> 32 as core::ffi::c_int - 14 as core::ffi::c_int,
        );
    a ^= c;
    a = a
        .wrapping_sub(
            c << 11 as core::ffi::c_int
                | c >> 32 as core::ffi::c_int - 11 as core::ffi::c_int,
        );
    b ^= a;
    b = b
        .wrapping_sub(
            a << 25 as core::ffi::c_int
                | a >> 32 as core::ffi::c_int - 25 as core::ffi::c_int,
        );
    c ^= b;
    c = c
        .wrapping_sub(
            b << 16 as core::ffi::c_int
                | b >> 32 as core::ffi::c_int - 16 as core::ffi::c_int,
        );
    a ^= c;
    a = a
        .wrapping_sub(
            c << 4 as core::ffi::c_int
                | c >> 32 as core::ffi::c_int - 4 as core::ffi::c_int,
        );
    b ^= a;
    b = b
        .wrapping_sub(
            a << 14 as core::ffi::c_int
                | a >> 32 as core::ffi::c_int - 14 as core::ffi::c_int,
        );
    c ^= b;
    c = c
        .wrapping_sub(
            b << 24 as core::ffi::c_int
                | b >> 32 as core::ffi::c_int - 24 as core::ffi::c_int,
        );
    return c;
}
