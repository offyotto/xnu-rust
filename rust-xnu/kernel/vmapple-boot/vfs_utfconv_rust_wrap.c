/*
 * PAC-free C wrapper for XNU's bsd/vfs/vfs_utfconv.c bridge.
 * Enables XNU_RUST_UTFCONV=1 and exports direct kalloc_data/kfree_data shims
 * so arm64e Rust code never stores or invokes C function pointers across the ABI.
 */
#define XNU_RUST_UTFCONV 1
#include "vfs/vfs_utfconv.c"

void *
xnu_utfconv_rust_alloc_shim(size_t bytes)
{
	return kalloc_data(bytes, Z_WAITOK);
}

void
xnu_utfconv_rust_free_shim(void *pointer, size_t bytes)
{
	kfree_data(pointer, bytes);
}
