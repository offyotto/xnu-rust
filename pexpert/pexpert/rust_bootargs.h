/* APSL-2.0. Internal, default-off platform boot-input Rust boundary.
 * Native boot storage and SecureDT/IOKit validation retain their ownership.
 * See rust-xnu/crates/xnu-bootargs/README.md for legacy buffer contracts. */
#ifndef _PEXPERT_RUST_BOOTARGS_H_
#define _PEXPERT_RUST_BOOTARGS_H_
#include <stdint.h>
#include <stddef.h>
#ifndef __has_feature
#define __has_feature(x) 0
#endif
#if CONFIG_XNU_RUST_BOOTARGS
#if __has_feature(ptrauth_calls) || XNU_MONITOR || CONFIG_SPTM
#error "Rust bootargs protected integration is not verified; retain original implementation"
#endif
#if defined(__x86_64h__) || CONFIG_KERNEL_TAGGING || KASAN || KCSAN || UBSAN || KCOV || CONFIG_KCOV
#error "Rust bootargs specialized/instrumented integration is not verified; retain original implementation"
#endif
#if !(defined(__x86_64__) || defined(__arm64__) || defined(__aarch64__)) || !__LP64__ || __BYTE_ORDER__ != __ORDER_LITTLE_ENDIAN__
#error "Rust bootargs target integration is not verified; retain original implementation"
#endif
#endif
#ifdef __cplusplus
extern "C" {
#define XNU_BOOTARGS_ASSERT static_assert
#define XNU_BOOTARGS_ALIGNOF alignof
#else
#define XNU_BOOTARGS_ASSERT _Static_assert
#define XNU_BOOTARGS_ALIGNOF _Alignof
#endif
struct xnu_bootargs_services {
	uint32_t (*lookup_defaults)(void const **entry);
	uint32_t (*get_property)(void const *entry, char const *name, void const **data, uint32_t *size);
	int32_t (*io_default)(char const *name, void *output, uint32_t size);
};
XNU_BOOTARGS_ASSERT(sizeof(void *) == 8 && sizeof(size_t) == 8, "bootargs LP64 pointer/count ABI");
XNU_BOOTARGS_ASSERT(sizeof(int) == 4, "native integer ABI");
XNU_BOOTARGS_ASSERT(XNU_BOOTARGS_ALIGNOF(struct xnu_bootargs_services) == 8, "bootargs service ABI alignment");
XNU_BOOTARGS_ASSERT(sizeof(struct xnu_bootargs_services) == 24, "bootargs service ABI size");
XNU_BOOTARGS_ASSERT(offsetof(struct xnu_bootargs_services, lookup_defaults) == 0, "lookup ABI offset");
XNU_BOOTARGS_ASSERT(offsetof(struct xnu_bootargs_services, get_property) == 8, "property ABI offset");
XNU_BOOTARGS_ASSERT(offsetof(struct xnu_bootargs_services, io_default) == 16, "IOKit ABI offset");
uint32_t xnu_bootargs_parse(char const *, char const *, void *, int32_t, uint32_t, uint32_t);
uint32_t xnu_bootargs_range(char const *, int64_t *, int64_t *);
uint32_t xnu_bootargs_get_default(char const *, void *, uint32_t, struct xnu_bootargs_services const *);
#ifdef __cplusplus
}
#endif
#undef XNU_BOOTARGS_ASSERT
#undef XNU_BOOTARGS_ALIGNOF
#endif
