//! Raw-pointer boundary for existing BSD UTF and network conversion C ABIs.
//!
//! Public exports are prefixed; the existing C entry points select them only
//! under `XNU_RUST_UTFCONV=1` or `XNU_RUST_INET=1`. C retains the default
//! paths, allocator policy and nonreentrant IPv4 text storage.
//! Output memory can be uninitialized. No integer reference is formed until a
//! tracked prefix has actually been initialized; untouched tails stay untouched.
#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]

mod inet;
pub use inet::*;

use core::{ffi::c_void, mem, ptr, slice};
use xnu_utfconv::{self as utf, Output};

/// Private raw storage never escapes to safe code. Each operation starts with
/// initialized=0, even if the C caller supplied initialized bytes.
struct KernelOutput<T: Copy> {
    base: *mut T,
    capacity: usize,
    initialized: usize,
}

impl<T: Copy> KernelOutput<T> {
    /// Caller grants exclusive, aligned writable storage for capacity elements.
    unsafe fn new(base: *mut T, capacity: usize) -> Self {
        Self {
            base,
            capacity,
            initialized: 0,
        }
    }
}

impl<T: Copy> Output<T> for KernelOutput<T> {
    fn capacity(&self) -> usize {
        self.capacity
    }
    fn write(&mut self, index: usize, value: T) {
        assert!(index < self.capacity && index <= self.initialized);
        // SAFETY: Constructor guarantees allocation/alignment; bounds are
        // checked above. Raw write initializes storage without reading it.
        unsafe { self.base.add(index).write(value) };
        self.initialized = self.initialized.max(index + 1);
    }
    fn read(&self, index: usize) -> T {
        assert!(index < self.initialized);
        // SAFETY: Only values written by this operation can be read. All T in
        // this crate are Copy integers, so no move/drop/lifetime is introduced.
        unsafe { self.base.add(index).read() }
    }
}

unsafe fn input<'a, T>(base: *const T, length: usize) -> &'a [T] {
    if length == 0 {
        &[]
    } else {
        // SAFETY: Each caller requires initialized, aligned input of this length.
        unsafe { slice::from_raw_parts(base, length) }
    }
}

/// C ABI for the legacy combining predicate.
#[unsafe(no_mangle)]
pub extern "C" fn xnu_rust_unicode_combinable(character: u16) -> i32 {
    i32::from(utf::unicode_combinable(character))
}

/// C ABI for the legacy decomposition predicate.
#[unsafe(no_mangle)]
pub extern "C" fn xnu_rust_unicode_decomposeable(character: u16) -> i32 {
    i32::from(utf::unicode_decomposeable(character))
}

/// C ABI length estimate; odd input byte counts round down as upstream does.
///
/// # Safety
/// `source` is aligned and readable for `bytes / 2` initialized u16s. Extents
/// fit isize, remain live for the call, and are not concurrently modified.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xnu_rust_utf8_encodelen(
    source: *const u16,
    bytes: usize,
    slash: u16,
    flags: i32,
) -> usize {
    // SAFETY: the FFI caller guarantees aligned initialized source storage
    // for the specified byte/element count within isize::MAX, immutable and
    // disjoint from output; input handles a zero-length/null source separately.
    utf::utf8_encodelen(unsafe { input(source, bytes / 2) }, slash, flags as u32)
}

/// C ABI encoder. The untouched output tail is never read or initialized.
///
/// # Safety
/// Input has the encodelen contract. `destination` is writable for `capacity`
/// bytes and does not overlap input. `written` is a writable aligned size_t;
/// all storage stays live without conflicting concurrent access. Null pointers
/// are allowed only for zero-size source/destination extents, never `written`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xnu_rust_utf8_encodestr(
    source: *const u16,
    bytes: usize,
    destination: *mut u8,
    written: *mut usize,
    capacity: usize,
    slash: u16,
    flags: i32,
) -> i32 {
    // SAFETY: the FFI caller guarantees aligned initialized source storage
    // for the specified byte/element count within isize::MAX, immutable and
    // disjoint from output; input handles a zero-length/null source separately.
    let source = unsafe { input(source, bytes / 2) };
    // SAFETY: the FFI caller grants aligned exclusive output storage for
    // capacity bytes (u16 capacity is divided by two); KernelOutput tracks
    // initialization so untouched native output is never read.
    let mut output = unsafe { KernelOutput::new(destination, capacity) };
    let result = utf::utf8_encodestr_into(source, &mut output, slash, flags as u32);
    // SAFETY: the FFI caller guarantees written is a live aligned writable
    // usize output disjoint from source/output buffers; this raw store needs
    // no initialized prior value.
    unsafe { written.write(result.written) };
    result.errno()
}

/// C ABI decoder. Output capacity is in bytes, not UTF-16 units.
///
/// # Safety
/// Input is readable for `bytes` initialized bytes. Destination is aligned and
/// writable for `capacity / 2` u16s, and does not overlap input. `written` is a
/// writable aligned size_t. All extents fit isize and have exclusive access for
/// writes. Output may initially be uninitialized. Zero-size buffers may be null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xnu_rust_utf8_decodestr(
    source: *const u8,
    bytes: usize,
    destination: *mut u16,
    written: *mut usize,
    capacity: usize,
    slash: u16,
    flags: i32,
) -> i32 {
    // SAFETY: the FFI caller guarantees aligned initialized source storage
    // for the specified byte/element count within isize::MAX, immutable and
    // disjoint from output; input handles a zero-length/null source separately.
    let source = unsafe { input(source, bytes) };
    // SAFETY: the FFI caller grants aligned exclusive output storage for
    // capacity bytes (u16 capacity is divided by two); KernelOutput tracks
    // initialization so untouched native output is never read.
    let mut output = unsafe { KernelOutput::new(destination, capacity / 2) };
    let result = utf::utf8_decodestr_into(source, &mut output, slash, flags as u32);
    // SAFETY: the FFI caller guarantees written is a live aligned writable
    // usize output disjoint from source/output buffers; this raw store needs
    // no initialized prior value.
    unsafe { written.write(result.written) };
    result.errno()
}

/// C ABI validator, including XNU's NUL/noncharacter behavior.
///
/// # Safety
/// Source is readable for `bytes` initialized bytes, all in one live allocation,
/// with no concurrent mutation. Extent fits isize; null is allowed if bytes=0.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xnu_rust_utf8_validatestr(source: *const u8, bytes: usize) -> i32 {
    // SAFETY: the FFI caller guarantees aligned initialized source storage
    // for the specified byte/element count within isize::MAX, immutable and
    // disjoint from output; input handles a zero-length/null source separately.
    match utf::utf8_validatestr(unsafe { input(source, bytes) }) {
        Ok(()) => 0,
        Err(error) => error as i32,
    }
}

/// Same allocation policy as kalloc_data(bytes, Z_WAITOK).
pub type Allocate = unsafe extern "C" fn(usize) -> *mut c_void;
/// Free the exact original allocation extent, not the decoder's output count.
pub type Deallocate = unsafe extern "C" fn(*mut c_void, usize);

struct Scratch {
    pointer: *mut c_void,
    bytes: usize,
    free: Deallocate,
}
impl Drop for Scratch {
    fn drop(&mut self) {
        // SAFETY: The synchronous allocator callback supplied this live block;
        // it is freed once, with the exact original size and matching callback.
        unsafe { (self.free)(self.pointer, self.bytes) };
    }
}

/// C ABI normalizer with C-owned allocation policy, no Rust global allocator.
/// Invalid flags preserve the caller's output-length word, matching upstream.
///
/// # Safety
/// Input/destination/written obey the encoder's disjoint byte-buffer contract.
/// Callbacks must allocate suitably aligned exclusive storage for the requested
/// byte extent and free it once. They may sleep under existing Z_WAITOK rules,
/// must not unwind, and must not mutate source/destination. Allocation failure
/// returns ENOMEM (12) rather than using a null block.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xnu_rust_utf8_normalizestr(
    source: *const u8,
    bytes: usize,
    destination: *mut u8,
    written: *mut usize,
    capacity: usize,
    flags: i32,
    allocate: Allocate,
    free: Deallocate,
) -> i32 {
    let flags = flags as u32;
    let allowed = utf::UTF_DECOMPOSED
        | utf::UTF_PRECOMPOSED
        | utf::UTF_NO_NULL_TERM
        | utf::UTF_ESCAPE_ILLEGAL;
    if flags & !allowed != 0
        || (flags & (utf::UTF_DECOMPOSED | utf::UTF_PRECOMPOSED)).count_ones() != 1
    {
        return utf::Error::Invalid as i32;
    }
    // SAFETY: the FFI caller guarantees aligned initialized source storage
    // for the specified byte/element count within isize::MAX, immutable and
    // disjoint from output; input handles a zero-length/null source separately.
    let source = unsafe { input(source, bytes) };
    // Match the original ASCII/output-capacity fast path before allocating.
    // An oversized non-ASCII input is rejected by the engine without allocation.
    let non_ascii_reached = source
        .iter()
        .take(capacity)
        .take_while(|&&b| b != 0)
        .any(|&b| b >= 0x80);
    let scratch_bytes = if non_ascii_reached && bytes <= utf::MAX_PATH_LEN {
        bytes
            * if flags & utf::UTF_PRECOMPOSED != 0 {
                2
            } else {
                3
            }
    } else {
        0
    };
    let mut stack = [0u16; 32];
    let mut heap = None;
    if scratch_bytes > mem::size_of_val(&stack) {
        // SAFETY: the FFI caller supplies the native allocator callback with
        // the declared ABI and non-unwinding behavior; scratch_bytes was bounded
        // before this call and the returned pointer is checked before use.
        let pointer = unsafe { allocate(scratch_bytes) };
        if pointer.is_null() {
            return 12;
        }
        heap = Some(Scratch {
            pointer,
            bytes: scratch_bytes,
            free,
        });
    }
    let scratch = if let Some(allocation) = heap.as_ref() {
        let units = allocation.bytes / 2;
        let pointer = allocation.pointer.cast::<u16>();
        // SAFETY: Scratch is initialized before creating a reference, unlike
        // output which stays behind raw tracked writes. Odd trailing bytes are
        // not interpreted as a u16 and are left outside the slice.
        unsafe {
            ptr::write_bytes(pointer, 0, units);
            slice::from_raw_parts_mut(pointer, units)
        }
    } else {
        &mut stack[..]
    };
    // SAFETY: the FFI caller grants aligned exclusive output storage for
    // capacity bytes (u16 capacity is divided by two); KernelOutput tracks
    // initialization so untouched native output is never read.
    let mut output = unsafe { KernelOutput::new(destination, capacity) };
    let result = utf::utf8_normalizestr_into(source, &mut output, scratch, flags);
    // SAFETY: the FFI caller guarantees written is a live aligned writable
    // usize output disjoint from source/output buffers; this raw store needs
    // no initialized prior value.
    unsafe { written.write(result.written) };
    result.errno()
}

#[cfg(all(target_arch = "aarch64", target_vendor = "apple"))]
compile_error!("Apple AArch64 native callback storage is unverified; use C-owned call shims, not Rust function-pointer loads");
