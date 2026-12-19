/* SPDX-License-Identifier: APSL-2.0 */
/* Optional Rust migration ABI. Do not link alongside the original assembly.
 * The caller owns and serializes all separate buffers. Input/output words must
 * be aligned. Compression scratch is one page. Destination allocation capacity
 * must cover 12 + page_bytes/16 + page_bytes, independent of the budget.
 * A compressor return of 0 denotes a uniform page stored out of band.
 * Decoding requires the exact compressed byte count; scratch may be NULL.
 */
#ifndef XNU_RUST_WKDM_H
#define XNU_RUST_WKDM_H
#include <stdint.h>
#ifdef __cplusplus
extern "C" {
#endif
int WKdm_compress_new(const uint32_t *, uint32_t *, uint32_t *, unsigned int);
void WKdm_decompress_new(uint32_t *, uint32_t *, uint32_t *, unsigned int);
int WKdm_compress_4k(const uint32_t *, uint32_t *, uint32_t *, unsigned int);
void WKdm_decompress_4k(const uint32_t *, uint32_t *, uint32_t *, unsigned int);
int WKdm_compress_16k(uint32_t *, uint32_t *, uint32_t *, unsigned int);
void WKdm_decompress_16k(uint32_t *, uint32_t *, uint32_t *, unsigned int);
#ifdef __cplusplus
}
#endif
#endif
