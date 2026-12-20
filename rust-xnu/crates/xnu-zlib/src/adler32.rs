// Generated from libkern/zlib/adler32.c; see README.md and LICENSE.sources.
pub type Byte = core::ffi::c_uchar;
pub type uInt = core::ffi::c_uint;
pub type uLong = core::ffi::c_ulong;
pub type Bytef = Byte;
#[export_name = "xnu_rust_zlib_adler32"]
pub unsafe extern "C" fn adler32(mut adler: uLong, mut buf: *const Bytef, mut len: uInt) -> uLong {
    let mut sum2: core::ffi::c_ulong = 0;
    let mut n: core::ffi::c_uint = 0;
    sum2 = (adler >> 16 as core::ffi::c_int & 0xffff as uLong) as core::ffi::c_ulong;
    adler &= 0xffff as uLong;
    if len == 1 as uInt {
        adler = adler.wrapping_add(*buf.offset(0 as core::ffi::c_int as isize) as uLong);
        if adler >= 65521 as core::ffi::c_ulong {
            adler = (adler as core::ffi::c_ulong).wrapping_sub(65521 as core::ffi::c_ulong) as uLong
                as uLong;
        }
        sum2 = sum2.wrapping_add(adler as core::ffi::c_ulong);
        if sum2 >= 65521 as core::ffi::c_ulong {
            sum2 = sum2.wrapping_sub(65521 as core::ffi::c_ulong);
        }
        return adler | (sum2 as uLong) << 16 as core::ffi::c_int;
    }
    if buf.is_null() {
        return 1 as uLong;
    }
    if len < 16 as uInt {
        loop {
            let fresh0 = len;
            len = len.wrapping_sub(1);
            if !(fresh0 != 0) {
                break;
            }
            let fresh1 = buf;
            buf = buf.offset(1);
            adler = adler.wrapping_add(*fresh1 as uLong);
            sum2 = sum2.wrapping_add(adler as core::ffi::c_ulong);
        }
        if adler >= 65521 as core::ffi::c_ulong {
            adler = (adler as core::ffi::c_ulong).wrapping_sub(65521 as core::ffi::c_ulong) as uLong
                as uLong;
        }
        sum2 = sum2.wrapping_rem(65521 as core::ffi::c_ulong);
        return adler | (sum2 as uLong) << 16 as core::ffi::c_int;
    }
    while len >= 5552 as uInt {
        len = len.wrapping_sub(5552 as uInt);
        n = (5552 as core::ffi::c_int / 16 as core::ffi::c_int) as core::ffi::c_uint;
        loop {
            adler = adler.wrapping_add(*buf.offset(0 as core::ffi::c_int as isize) as uLong);
            sum2 = sum2.wrapping_add(adler as core::ffi::c_ulong);
            adler = adler.wrapping_add(
                *buf.offset((0 as core::ffi::c_int + 1 as core::ffi::c_int) as isize) as uLong,
            );
            sum2 = sum2.wrapping_add(adler as core::ffi::c_ulong);
            adler = adler.wrapping_add(
                *buf.offset((0 as core::ffi::c_int + 2 as core::ffi::c_int) as isize) as uLong,
            );
            sum2 = sum2.wrapping_add(adler as core::ffi::c_ulong);
            adler = adler.wrapping_add(*buf.offset(
                (0 as core::ffi::c_int + 2 as core::ffi::c_int + 1 as core::ffi::c_int) as isize,
            ) as uLong);
            sum2 = sum2.wrapping_add(adler as core::ffi::c_ulong);
            adler = adler.wrapping_add(
                *buf.offset((0 as core::ffi::c_int + 4 as core::ffi::c_int) as isize) as uLong,
            );
            sum2 = sum2.wrapping_add(adler as core::ffi::c_ulong);
            adler = adler.wrapping_add(*buf.offset(
                (0 as core::ffi::c_int + 4 as core::ffi::c_int + 1 as core::ffi::c_int) as isize,
            ) as uLong);
            sum2 = sum2.wrapping_add(adler as core::ffi::c_ulong);
            adler = adler.wrapping_add(*buf.offset(
                (0 as core::ffi::c_int + 4 as core::ffi::c_int + 2 as core::ffi::c_int) as isize,
            ) as uLong);
            sum2 = sum2.wrapping_add(adler as core::ffi::c_ulong);
            adler = adler.wrapping_add(*buf.offset(
                (0 as core::ffi::c_int
                    + 4 as core::ffi::c_int
                    + 2 as core::ffi::c_int
                    + 1 as core::ffi::c_int) as isize,
            ) as uLong);
            sum2 = sum2.wrapping_add(adler as core::ffi::c_ulong);
            adler = adler.wrapping_add(*buf.offset(8 as core::ffi::c_int as isize) as uLong);
            sum2 = sum2.wrapping_add(adler as core::ffi::c_ulong);
            adler = adler.wrapping_add(
                *buf.offset((8 as core::ffi::c_int + 1 as core::ffi::c_int) as isize) as uLong,
            );
            sum2 = sum2.wrapping_add(adler as core::ffi::c_ulong);
            adler = adler.wrapping_add(
                *buf.offset((8 as core::ffi::c_int + 2 as core::ffi::c_int) as isize) as uLong,
            );
            sum2 = sum2.wrapping_add(adler as core::ffi::c_ulong);
            adler = adler.wrapping_add(*buf.offset(
                (8 as core::ffi::c_int + 2 as core::ffi::c_int + 1 as core::ffi::c_int) as isize,
            ) as uLong);
            sum2 = sum2.wrapping_add(adler as core::ffi::c_ulong);
            adler = adler.wrapping_add(
                *buf.offset((8 as core::ffi::c_int + 4 as core::ffi::c_int) as isize) as uLong,
            );
            sum2 = sum2.wrapping_add(adler as core::ffi::c_ulong);
            adler = adler.wrapping_add(*buf.offset(
                (8 as core::ffi::c_int + 4 as core::ffi::c_int + 1 as core::ffi::c_int) as isize,
            ) as uLong);
            sum2 = sum2.wrapping_add(adler as core::ffi::c_ulong);
            adler = adler.wrapping_add(*buf.offset(
                (8 as core::ffi::c_int + 4 as core::ffi::c_int + 2 as core::ffi::c_int) as isize,
            ) as uLong);
            sum2 = sum2.wrapping_add(adler as core::ffi::c_ulong);
            adler = adler.wrapping_add(*buf.offset(
                (8 as core::ffi::c_int
                    + 4 as core::ffi::c_int
                    + 2 as core::ffi::c_int
                    + 1 as core::ffi::c_int) as isize,
            ) as uLong);
            sum2 = sum2.wrapping_add(adler as core::ffi::c_ulong);
            buf = buf.offset(16 as core::ffi::c_int as isize);
            n = n.wrapping_sub(1);
            if !(n != 0) {
                break;
            }
        }
        adler = (adler as core::ffi::c_ulong).wrapping_rem(65521 as core::ffi::c_ulong) as uLong
            as uLong;
        sum2 = sum2.wrapping_rem(65521 as core::ffi::c_ulong);
    }
    if len != 0 {
        while len >= 16 as uInt {
            len = len.wrapping_sub(16 as uInt);
            adler = adler.wrapping_add(*buf.offset(0 as core::ffi::c_int as isize) as uLong);
            sum2 = sum2.wrapping_add(adler as core::ffi::c_ulong);
            adler = adler.wrapping_add(
                *buf.offset((0 as core::ffi::c_int + 1 as core::ffi::c_int) as isize) as uLong,
            );
            sum2 = sum2.wrapping_add(adler as core::ffi::c_ulong);
            adler = adler.wrapping_add(
                *buf.offset((0 as core::ffi::c_int + 2 as core::ffi::c_int) as isize) as uLong,
            );
            sum2 = sum2.wrapping_add(adler as core::ffi::c_ulong);
            adler = adler.wrapping_add(*buf.offset(
                (0 as core::ffi::c_int + 2 as core::ffi::c_int + 1 as core::ffi::c_int) as isize,
            ) as uLong);
            sum2 = sum2.wrapping_add(adler as core::ffi::c_ulong);
            adler = adler.wrapping_add(
                *buf.offset((0 as core::ffi::c_int + 4 as core::ffi::c_int) as isize) as uLong,
            );
            sum2 = sum2.wrapping_add(adler as core::ffi::c_ulong);
            adler = adler.wrapping_add(*buf.offset(
                (0 as core::ffi::c_int + 4 as core::ffi::c_int + 1 as core::ffi::c_int) as isize,
            ) as uLong);
            sum2 = sum2.wrapping_add(adler as core::ffi::c_ulong);
            adler = adler.wrapping_add(*buf.offset(
                (0 as core::ffi::c_int + 4 as core::ffi::c_int + 2 as core::ffi::c_int) as isize,
            ) as uLong);
            sum2 = sum2.wrapping_add(adler as core::ffi::c_ulong);
            adler = adler.wrapping_add(*buf.offset(
                (0 as core::ffi::c_int
                    + 4 as core::ffi::c_int
                    + 2 as core::ffi::c_int
                    + 1 as core::ffi::c_int) as isize,
            ) as uLong);
            sum2 = sum2.wrapping_add(adler as core::ffi::c_ulong);
            adler = adler.wrapping_add(*buf.offset(8 as core::ffi::c_int as isize) as uLong);
            sum2 = sum2.wrapping_add(adler as core::ffi::c_ulong);
            adler = adler.wrapping_add(
                *buf.offset((8 as core::ffi::c_int + 1 as core::ffi::c_int) as isize) as uLong,
            );
            sum2 = sum2.wrapping_add(adler as core::ffi::c_ulong);
            adler = adler.wrapping_add(
                *buf.offset((8 as core::ffi::c_int + 2 as core::ffi::c_int) as isize) as uLong,
            );
            sum2 = sum2.wrapping_add(adler as core::ffi::c_ulong);
            adler = adler.wrapping_add(*buf.offset(
                (8 as core::ffi::c_int + 2 as core::ffi::c_int + 1 as core::ffi::c_int) as isize,
            ) as uLong);
            sum2 = sum2.wrapping_add(adler as core::ffi::c_ulong);
            adler = adler.wrapping_add(
                *buf.offset((8 as core::ffi::c_int + 4 as core::ffi::c_int) as isize) as uLong,
            );
            sum2 = sum2.wrapping_add(adler as core::ffi::c_ulong);
            adler = adler.wrapping_add(*buf.offset(
                (8 as core::ffi::c_int + 4 as core::ffi::c_int + 1 as core::ffi::c_int) as isize,
            ) as uLong);
            sum2 = sum2.wrapping_add(adler as core::ffi::c_ulong);
            adler = adler.wrapping_add(*buf.offset(
                (8 as core::ffi::c_int + 4 as core::ffi::c_int + 2 as core::ffi::c_int) as isize,
            ) as uLong);
            sum2 = sum2.wrapping_add(adler as core::ffi::c_ulong);
            adler = adler.wrapping_add(*buf.offset(
                (8 as core::ffi::c_int
                    + 4 as core::ffi::c_int
                    + 2 as core::ffi::c_int
                    + 1 as core::ffi::c_int) as isize,
            ) as uLong);
            sum2 = sum2.wrapping_add(adler as core::ffi::c_ulong);
            buf = buf.offset(16 as core::ffi::c_int as isize);
        }
        loop {
            let fresh2 = len;
            len = len.wrapping_sub(1);
            if !(fresh2 != 0) {
                break;
            }
            let fresh3 = buf;
            buf = buf.offset(1);
            adler = adler.wrapping_add(*fresh3 as uLong);
            sum2 = sum2.wrapping_add(adler as core::ffi::c_ulong);
        }
        adler = (adler as core::ffi::c_ulong).wrapping_rem(65521 as core::ffi::c_ulong) as uLong
            as uLong;
        sum2 = sum2.wrapping_rem(65521 as core::ffi::c_ulong);
    }
    return adler | (sum2 as uLong) << 16 as core::ffi::c_int;
}
#[export_name = "xnu_rust_zlib_adler32_combine"]
pub unsafe extern "C" fn adler32_combine(
    mut adler1: uLong,
    mut adler2: uLong,
    mut len2: core::ffi::c_long,
) -> uLong {
    let mut sum1: core::ffi::c_ulong = 0;
    let mut sum2: core::ffi::c_ulong = 0;
    let mut rem: core::ffi::c_uint = 0;
    rem =
        (len2 as core::ffi::c_ulong).wrapping_rem(65521 as core::ffi::c_ulong) as core::ffi::c_uint;
    sum1 = (adler1 & 0xffff as uLong) as core::ffi::c_ulong;
    sum2 = (rem as core::ffi::c_ulong).wrapping_mul(sum1);
    sum2 = sum2.wrapping_rem(65521 as core::ffi::c_ulong);
    sum1 = sum1.wrapping_add(
        (adler2 as core::ffi::c_ulong & 0xffff as core::ffi::c_ulong)
            .wrapping_add(65521 as core::ffi::c_ulong)
            .wrapping_sub(1 as core::ffi::c_ulong),
    );
    sum2 = sum2.wrapping_add(
        (adler1 as core::ffi::c_ulong >> 16 as core::ffi::c_int & 0xffff as core::ffi::c_ulong)
            .wrapping_add(
                adler2 as core::ffi::c_ulong >> 16 as core::ffi::c_int
                    & 0xffff as core::ffi::c_ulong,
            )
            .wrapping_add(65521 as core::ffi::c_ulong)
            .wrapping_sub(rem as core::ffi::c_ulong),
    );
    if sum1 > 65521 as core::ffi::c_ulong {
        sum1 = sum1.wrapping_sub(65521 as core::ffi::c_ulong);
    }
    if sum1 > 65521 as core::ffi::c_ulong {
        sum1 = sum1.wrapping_sub(65521 as core::ffi::c_ulong);
    }
    if sum2 > (65521 as core::ffi::c_ulong) << 1 as core::ffi::c_int {
        sum2 = sum2.wrapping_sub((65521 as core::ffi::c_ulong) << 1 as core::ffi::c_int);
    }
    if sum2 > 65521 as core::ffi::c_ulong {
        sum2 = sum2.wrapping_sub(65521 as core::ffi::c_ulong);
    }
    return sum1 as uLong | (sum2 as uLong) << 16 as core::ffi::c_int;
}
