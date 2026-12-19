/*
 * Candidate Rust bridge for the public bsd/sys/utfconv.h entry points.
 * Opt-in only: compile vfs_utfconv.c with XNU_RUST_UTFCONV=1 and link the
 * xnu-bsd-abi kernel static library. Default builds retain the original C.
 * See rust-xnu/crates/xnu-bsd-abi/README.md for gates and safety contracts.
 */
#ifndef _VFS_UTFCONV_RUST_H_
#define _VFS_UTFCONV_RUST_H_

extern int xnu_rust_unicode_combinable(u_int16_t);
extern int xnu_rust_unicode_decomposeable(u_int16_t);
extern size_t xnu_rust_utf8_encodelen(const u_int16_t *, size_t, u_int16_t, int);
extern int xnu_rust_utf8_encodestr(const u_int16_t *, size_t, u_int8_t *,
    size_t *, size_t, u_int16_t, int);
extern int xnu_rust_utf8_decodestr(const u_int8_t *, size_t, u_int16_t *,
    size_t *, size_t, u_int16_t, int);
extern int xnu_rust_utf8_validatestr(const u_int8_t *, size_t);
extern int xnu_rust_utf8_normalizestr(const u_int8_t *, size_t, u_int8_t *,
    size_t *, size_t, int, void *(*)(size_t), void (*)(void *, size_t));

/* C may permit overlap that the Rust slice input contract does not. Leave
 * those calls on the original implementation rather than silently narrowing
 * the established ABI. Integer range checks do not dereference addresses. */
static inline int
xnu_utfconv_rust_range(const void *pointer, size_t length)
{
	return length == 0 || (pointer != NULL &&
	       length <= ((size_t)-1 >> 1) &&
	       (uintptr_t)pointer <= (uintptr_t)-1 - length);
}

static inline int
xnu_utfconv_rust_disjoint(const void *source, size_t input_bytes,
    const void *destination, size_t output_bytes)
{
	if (!xnu_utfconv_rust_range(source, input_bytes) ||
	    !xnu_utfconv_rust_range(destination, output_bytes)) {
		return 0;
	}
	return input_bytes == 0 || output_bytes == 0 ||
	       (uintptr_t)source + input_bytes <= (uintptr_t)destination ||
	       (uintptr_t)destination + output_bytes <= (uintptr_t)source;
}

static void *
xnu_utfconv_rust_allocate(size_t bytes)
{
	return kalloc_data(bytes, Z_WAITOK);
}

static void
xnu_utfconv_rust_deallocate(void *pointer, size_t bytes)
{
	kfree_data(pointer, bytes);
}

#endif
