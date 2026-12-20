use super::*;
use core::{
    ffi::{c_int, c_uint, c_ulong, c_void},
    mem::{align_of, offset_of, size_of},
};
use std::{vec, vec::Vec};
unsafe extern "C" {
    fn calloc(n: usize, size: usize) -> *mut c_void;
    fn free(p: *mut c_void);
    fn oracle_codec(
        encode: c_int,
        level: c_int,
        strategy: c_int,
        window: c_int,
        input: *const u8,
        len: c_uint,
        output: *mut u8,
        cap: c_uint,
        written: *mut c_uint,
        checksum: *mut c_ulong,
        dict: *const u8,
        dict_len: c_uint,
    ) -> c_int;
    fn xnu_oracle_zlib_adler32(initial: c_ulong, ptr: *const u8, len: c_uint) -> c_ulong;
    fn xnu_oracle_zlib_z_crc32(initial: c_ulong, ptr: *const u8, len: c_uint) -> c_ulong;
    fn xnu_oracle_zlib_adler32_combine(a: c_ulong, b: c_ulong, len: core::ffi::c_long) -> c_ulong;
    fn xnu_oracle_zlib_z_crc32_combine(a: c_ulong, b: c_ulong, len: core::ffi::c_long) -> c_ulong;
    fn oracle_stream_size() -> usize;
    fn oracle_stream_align() -> usize;
    fn oracle_stream_offset(field: c_uint) -> usize;
}
// SAFETY: Both callback users retain allocations until this matching free.
unsafe extern "C" fn allocate(_: *mut c_void, n: c_uint, s: c_uint) -> *mut c_void {
    unsafe { calloc(n as usize, s as usize) }
}
unsafe extern "C" fn release(_: *mut c_void, p: *mut c_void) {
    unsafe { free(p) }
}
fn stream() -> deflate::z_stream {
    // SAFETY: C stream contains integers, pointers and Option callbacks; zero is valid.
    let mut s: deflate::z_stream = unsafe { core::mem::zeroed() };
    s.zalloc = Some(allocate);
    s.zfree = Some(release);
    s
}
fn codec(
    rust: bool,
    encode: bool,
    level: i32,
    strategy: i32,
    window: i32,
    input: &[u8],
    capacity: usize,
    dict: &[u8],
) -> (i32, Vec<u8>, u64) {
    let mut output = vec![0xa5; capacity];
    let mut written = 0;
    let mut checksum = 0;
    // SAFETY: slices are live and initialized, callbacks allocate zeroed storage,
    // and the stream/allocations stay live until the matching End operation.
    let r = unsafe {
        if !rust {
            oracle_codec(
                encode as _,
                level,
                strategy,
                window,
                input.as_ptr(),
                input.len() as _,
                output.as_mut_ptr(),
                capacity as _,
                &mut written,
                &mut checksum,
                dict.as_ptr(),
                dict.len() as _,
            )
        } else {
            let mut s = stream();
            s.next_in = input.as_ptr() as _;
            s.avail_in = input.len() as _;
            s.next_out = output.as_mut_ptr();
            s.avail_out = capacity as _;
            let ip = (&mut s as *mut deflate::z_stream).cast::<inflate::z_stream>();
            let mut r = if encode {
                deflate::deflateInit2_(
                    &mut s,
                    level,
                    8,
                    window,
                    8,
                    strategy,
                    c"1.2.3".as_ptr(),
                    size_of::<deflate::z_stream>() as _,
                )
            } else {
                inflate::inflateInit2_(
                    ip,
                    window,
                    c"1.2.3".as_ptr(),
                    size_of::<inflate::z_stream>() as _,
                )
            };
            if r == 0 {
                if encode && !dict.is_empty() {
                    assert_eq!(
                        deflate::deflateSetDictionary(&mut s, dict.as_ptr(), dict.len() as _),
                        0
                    );
                }
                r = if encode {
                    deflate::deflate(&mut s, 5)
                } else {
                    inflate::inflate(ip, 5)
                };
                if !encode && r == 2 && !dict.is_empty() {
                    r = inflate::inflateSetDictionary(ip, dict.as_ptr(), dict.len() as _);
                    if r == 0 {
                        r = inflate::inflate(ip, 5);
                    }
                }
                written = s.total_out as _;
                checksum = s.adler;
                if encode {
                    deflate::deflateEnd(&mut s);
                } else {
                    inflate::inflateEnd(ip);
                }
            }
            r
        }
    };
    output.truncate(written as usize);
    (r, output, checksum as u64)
}
fn data(n: usize, kind: usize) -> Vec<u8> {
    let mut v = vec![0; n];
    let mut state = 0x91f1_2345u32;
    for (i, x) in v.iter_mut().enumerate() {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        *x = match kind {
            0 => 0,
            1 => (i % 251) as u8,
            2 => b"kernel rust migration"[i % 21],
            _ => state as u8,
        };
    }
    v
}
#[test]
fn stream_layout_matches_real_c() {
    type S = deflate::z_stream;
    unsafe {
        assert_eq!(size_of::<S>(), oracle_stream_size());
        assert_eq!(align_of::<S>(), oracle_stream_align());
        let offsets = [
            offset_of!(S, next_in),
            offset_of!(S, avail_in),
            offset_of!(S, total_in),
            offset_of!(S, next_out),
            offset_of!(S, avail_out),
            offset_of!(S, total_out),
            offset_of!(S, msg),
            offset_of!(S, state),
            offset_of!(S, zalloc),
            offset_of!(S, zfree),
            offset_of!(S, opaque),
            offset_of!(S, data_type),
            offset_of!(S, adler),
            offset_of!(S, reserved),
        ];
        for (i, v) in offsets.into_iter().enumerate() {
            assert_eq!(v, oracle_stream_offset(i as _));
        }
    }
    assert_eq!(size_of::<S>(), size_of::<inflate::z_stream>());
    assert_eq!(size_of::<S>(), size_of::<infback::z_stream>());
}
#[test]
fn checksum_and_combine_parity() {
    for n in [0, 1, 2, 15, 16, 17, 255, 256, 5551, 5552, 5553, 65536] {
        for kind in 0..4 {
            let b = data(n, kind);
            for init in [0, 1, 0x12345678, 0xffffffff] {
                unsafe {
                    assert_eq!(
                        adler32_bytes(init as _, &b) as u64,
                        xnu_oracle_zlib_adler32(init, b.as_ptr(), n as _)
                    );
                    assert_eq!(
                        adler32::adler32(init, b.as_ptr(), n as _),
                        xnu_oracle_zlib_adler32(init, b.as_ptr(), n as _)
                    );
                    assert_eq!(
                        z_crc32::z_crc32(init, b.as_ptr(), n as _),
                        xnu_oracle_zlib_z_crc32(init, b.as_ptr(), n as _)
                    );
                }
            }
            let split = n / 3;
            let aa = adler32_bytes(1, &b[..split]);
            let ab = adler32_bytes(1, &b[split..]);
            let ca = crc32_bytes(0, &b[..split]);
            let cb = crc32_bytes(0, &b[split..]);
            unsafe {
                let al = adler32::adler32_combine(aa as _, ab as _, (n - split) as _);
                assert_eq!(
                    al,
                    xnu_oracle_zlib_adler32_combine(aa as _, ab as _, (n - split) as _)
                ); /* Preserve the pinned implementation even for noncanonical empty sums. */
                let cl = z_crc32::z_crc32_combine(ca as _, cb as _, (n - split) as _);
                assert_eq!(
                    cl,
                    xnu_oracle_zlib_z_crc32_combine(ca as _, cb as _, (n - split) as _)
                );
                assert_eq!(cl as u32, crc32_bytes(0, &b));
            }
        }
    }
}
#[test]
fn full_codec_cross_roundtrips() {
    let mut count = 0;
    for n in [0, 1, 3, 31, 257, 4096, 65536] {
        for kind in 0..4 {
            let input = data(n, kind);
            for level in [0, 1, 6, 9] {
                for strategy in 0..5 {
                    for window in [-15, 15, 31] {
                        let a = codec(
                            false,
                            true,
                            level,
                            strategy,
                            window,
                            &input,
                            n * 2 + 1024,
                            &[],
                        );
                        let b = codec(
                            true,
                            true,
                            level,
                            strategy,
                            window,
                            &input,
                            n * 2 + 1024,
                            &[],
                        );
                        assert_eq!(a.0, 1);
                        assert!(a==b,"encode mismatch n={n} kind={kind} level={level} strategy={strategy} window={window}, rc={}/{}, lengths={}/{}",a.0,b.0,a.1.len(),b.1.len());
                        let x = codec(true, false, 0, 0, window, &a.1, n + 512, &[]);
                        let y = codec(false, false, 0, 0, window, &b.1, n + 512, &[]);
                        assert_eq!(x, y);
                        assert_eq!(x.0, 1);
                        assert_eq!(x.1, input);
                        count += 1;
                    }
                }
            }
        }
    }
    std::println!(
        "{count} byte-identical compression and bidirectional decompression configurations"
    );
}
#[test]
fn dictionary_and_output_capacity_parity() {
    let dictionary = data(32768, 2);
    let input = data(8192, 2);
    for level in [0, 1, 6, 9] {
        let c = codec(false, true, level, 0, 15, &input, 16384, &dictionary);
        let r = codec(true, true, level, 0, 15, &input, 16384, &dictionary);
        assert!(c == r, "dictionary compression mismatch at level {level}");
        assert_eq!(c.0, 1);
        for cap in [0, 1, 31, 512, 8192, 16384] {
            let x = codec(false, false, 0, 0, 15, &r.1, cap, &dictionary);
            let y = codec(true, false, 0, 0, 15, &c.1, cap, &dictionary);
            assert_eq!(x, y);
        }
        for cap in [0, 1, 2, 5, 17, 31, 512] {
            assert_eq!(
                codec(false, true, level, 0, 15, &input, cap, &[]),
                codec(true, true, level, 0, 15, &input, cap, &[])
            );
        }
    }
}
unsafe extern "C" {
    fn oracle_parameter_transition(
        old: c_int,
        new: c_int,
        input: *const u8,
        len: c_uint,
        out: *mut u8,
        cap: c_uint,
        written: *mut c_uint,
    ) -> c_int;
}
#[test]
fn all_level_transitions_match_c() {
    let input = data(8192, 2);
    for old in 0..10 {
        for new in 0..10 {
            let mut c = vec![0; 20000];
            let mut rust = c.clone();
            let mut written = 0;
            let cr = unsafe {
                oracle_parameter_transition(
                    old,
                    new,
                    input.as_ptr(),
                    input.len() as _,
                    c.as_mut_ptr(),
                    c.len() as _,
                    &mut written,
                )
            };
            c.truncate(written as _);
            let mut s = stream();
            s.next_out = rust.as_mut_ptr();
            s.avail_out = rust.len() as _;
            unsafe {
                assert_eq!(
                    deflate::deflateInit2_(
                        &mut s,
                        old,
                        8,
                        15,
                        8,
                        0,
                        c"1.2.3".as_ptr(),
                        size_of::<deflate::z_stream>() as _
                    ),
                    0
                );
                s.next_in = input.as_ptr() as _;
                s.avail_in = (input.len() / 2) as _;
                assert_eq!(deflate::deflate(&mut s, 0), 0);
                assert_eq!(deflate::deflateParams(&mut s, new, 0), 0);
                s.next_in = input.as_ptr().add(input.len() / 2) as _;
                s.avail_in = (input.len() - input.len() / 2) as _;
                let rr = deflate::deflate(&mut s, 5);
                rust.truncate(s.total_out as _);
                assert_eq!(rr, cr);
                assert!(c == rust, "level transition {old}->{new}");
                assert_eq!(deflate::deflateEnd(&mut s), 0);
            }
        }
    }
}
#[test]
fn initialization_allocation_failure_and_version_errors() {
    unsafe extern "C" fn denied(_: *mut c_void, _: u32, _: u32) -> *mut c_void {
        core::ptr::null_mut()
    }
    for encode in [false, true] {
        let mut s = stream();
        s.zalloc = Some(denied);
        let p = (&mut s as *mut deflate::z_stream).cast::<inflate::z_stream>();
        unsafe {
            let r = if encode {
                deflate::deflateInit2_(
                    &mut s,
                    6,
                    8,
                    15,
                    8,
                    0,
                    c"1.2.3".as_ptr(),
                    size_of::<deflate::z_stream>() as _,
                )
            } else {
                inflate::inflateInit2_(
                    p,
                    15,
                    c"1.2.3".as_ptr(),
                    size_of::<inflate::z_stream>() as _,
                )
            };
            assert_eq!(r, -4);
            assert!(s.state.is_null());
            let r = if encode {
                deflate::deflateInit_(&mut s, 6, c"0.0.0".as_ptr(), 0)
            } else {
                inflate::inflateInit_(p, c"0.0.0".as_ptr(), 0)
            };
            assert_eq!(r, -6);
        }
    }
}
