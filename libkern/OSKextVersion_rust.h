/* Private candidate ABI. SPDX-License-Identifier: APSL-2.0. */
#ifndef XNU_OSKEXT_VERSION_RUST_H
#define XNU_OSKEXT_VERSION_RUST_H
#include <stdint.h>
#if __SIZEOF_POINTER__ != 8
#error "Rust kext version candidate requires the verified LP64 interface"
#endif
#if defined(__arm64e__) || (defined(XNU_RUST_PROTECTED_ABI) && XNU_RUST_PROTECTED_ABI) || (defined(CONFIG_SPTM) && CONFIG_SPTM) || (defined(XNU_MONITOR) && XNU_MONITOR)
#error "Rust kext version protected target validation is still open"
#endif
#if defined(__has_feature)
#if __has_feature(ptrauth_calls)
#error "Rust kext version authenticated-call ABI validation is still open"
#endif
#endif
#ifdef __cplusplus
extern "C" {
#endif
/* Null input yields -1. Otherwise the original readable-prefix contract applies;
 * no strlen scan of ignored trailing bytes. No borrowed pointers are retained. */
int64_t xnu_kext_parse_version(const char *);
/* Native Boolean remains in OSKextVersion.c; this private result is always 0/1.
 * The output may be uninitialized. A short or null buffer is never touched. */
uint8_t xnu_kext_format_version(int64_t, char *, uint32_t);
#ifdef __cplusplus
}
#endif
#endif
