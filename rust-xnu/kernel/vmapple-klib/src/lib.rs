#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]

use core::{ffi::c_void, mem, ptr, slice};
use xnu_utfconv::{self as utf, Output};

// Re-export optimized LZ4 & WKdm C ABI symbols into the kernel staticlib
pub use xnu_lz4::ffi as lz4_ffi;
pub use xnu_wkdm::ffi as wkdm_ffi;

unsafe extern "C" {
    #[link_name = "panic"]
    fn kernel_panic(message: *const core::ffi::c_char, ...) -> !;
    fn xnu_utfconv_rust_alloc_shim(bytes: usize) -> *mut c_void;
    fn xnu_utfconv_rust_free_shim(ptr: *mut c_void, bytes: usize);
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo<'_>) -> ! {
    // SAFETY: XNU's panic() never returns and accepts a static NUL-terminated format string.
    unsafe { kernel_panic(c"xnu-rust kernel invariant failure".as_ptr()) }
}

struct KernelOutput<T: Copy> {
    base: *mut T,
    capacity: usize,
    initialized: usize,
}

impl<T: Copy> KernelOutput<T> {
    unsafe fn new(base: *mut T, capacity: usize) -> Self {
        Self { base, capacity, initialized: 0 }
    }
}

impl<T: Copy> Output<T> for KernelOutput<T> {
    #[inline(always)]
    fn capacity(&self) -> usize { self.capacity }
    #[inline(always)]
    fn write(&mut self, index: usize, value: T) {
        if index < self.capacity {
            // SAFETY: caller grants exclusive aligned writable storage of `capacity` elements.
            unsafe { self.base.add(index).write(value) };
            if index + 1 > self.initialized { self.initialized = index + 1; }
        }
    }
    #[inline(always)]
    fn read(&self, index: usize) -> T {
        // SAFETY: only previously written indices are read.
        unsafe { self.base.add(index).read() }
    }
    #[inline(always)]
    fn write_slice(&mut self, index: usize, values: &[T]) {
        if index + values.len() <= self.capacity {
            // SAFETY: contiguous writable range within `capacity`, disjoint from `values`.
            unsafe { ptr::copy_nonoverlapping(values.as_ptr(), self.base.add(index), values.len()) };
            if index + values.len() > self.initialized { self.initialized = index + values.len(); }
        }
    }
}

unsafe fn input<'a, T>(base: *const T, length: usize) -> &'a [T] {
    if length == 0 { &[] } else { unsafe { slice::from_raw_parts(base, length) } }
}

#[unsafe(no_mangle)]
pub extern "C" fn xnu_rust_unicode_combinable(character: u16) -> i32 {
    i32::from(utf::unicode_combinable(character))
}

#[unsafe(no_mangle)]
pub extern "C" fn xnu_rust_unicode_decomposeable(character: u16) -> i32 {
    i32::from(utf::unicode_decomposeable(character))
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn xnu_rust_utf8_encodelen(
    source: *const u16, bytes: usize, slash: u16, flags: i32,
) -> usize {
    utf::utf8_encodelen(unsafe { input(source, bytes / 2) }, slash, flags as u32)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn xnu_rust_utf8_encodestr(
    source: *const u16, bytes: usize, destination: *mut u8, written: *mut usize,
    capacity: usize, slash: u16, flags: i32,
) -> i32 {
    let source = unsafe { input(source, bytes / 2) };
    let mut output = unsafe { KernelOutput::new(destination, capacity) };
    let result = utf::utf8_encodestr_into(source, &mut output, slash, flags as u32);
    unsafe { written.write(result.written) };
    result.errno()
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn xnu_rust_utf8_decodestr(
    source: *const u8, bytes: usize, destination: *mut u16, written: *mut usize,
    capacity: usize, slash: u16, flags: i32,
) -> i32 {
    let source = unsafe { input(source, bytes) };
    let mut output = unsafe { KernelOutput::new(destination, capacity / 2) };
    let result = utf::utf8_decodestr_into(source, &mut output, slash, flags as u32);
    unsafe { written.write(result.written) };
    result.errno()
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn xnu_rust_utf8_validatestr(source: *const u8, bytes: usize) -> i32 {
    match utf::utf8_validatestr(unsafe { input(source, bytes) }) {
        Ok(()) => 0,
        Err(error) => error as i32,
    }
}

struct Scratch { pointer: *mut c_void, bytes: usize }
impl Drop for Scratch {
    fn drop(&mut self) {
        // SAFETY: frees exact block allocated via C-owned shim (no PAC fn ptr stored in Rust).
        unsafe { xnu_utfconv_rust_free_shim(self.pointer, self.bytes) };
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn xnu_rust_utf8_normalizestr(
    source: *const u8, bytes: usize, destination: *mut u8, written: *mut usize,
    capacity: usize, flags: i32, _allocate: *const c_void, _free: *const c_void,
) -> i32 {
    let flags = flags as u32;
    let allowed = utf::UTF_DECOMPOSED | utf::UTF_PRECOMPOSED | utf::UTF_NO_NULL_TERM | utf::UTF_ESCAPE_ILLEGAL;
    if flags & !allowed != 0 || (flags & (utf::UTF_DECOMPOSED | utf::UTF_PRECOMPOSED)).count_ones() != 1 {
        return utf::Error::Invalid as i32;
    }
    let source = unsafe { input(source, bytes) };
    let non_ascii_reached = source.iter().take(capacity).take_while(|&&b| b != 0).any(|&b| b >= 0x80);
    let scratch_bytes = if non_ascii_reached && bytes <= utf::MAX_PATH_LEN {
        bytes * if flags & utf::UTF_PRECOMPOSED != 0 { 2 } else { 3 }
    } else {
        0
    };
    let mut stack = [0u16; 32];
    let mut heap = None;
    if scratch_bytes > mem::size_of_val(&stack) {
        let pointer = unsafe { xnu_utfconv_rust_alloc_shim(scratch_bytes) };
        if pointer.is_null() { return 12; }
        heap = Some(Scratch { pointer, bytes: scratch_bytes });
    }
    let scratch = if let Some(ref alloc) = heap {
        let units = alloc.bytes / 2;
        let pointer = alloc.pointer.cast::<u16>();
        unsafe { ptr::write_bytes(pointer, 0, units); slice::from_raw_parts_mut(pointer, units) }
    } else {
        &mut stack[..]
    };
    let mut output = unsafe { KernelOutput::new(destination, capacity) };
    let result = utf::utf8_normalizestr_into(source, &mut output, scratch, flags);
    unsafe { written.write(result.written) };
    result.errno()
}
