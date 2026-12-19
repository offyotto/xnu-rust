/* SPDX-License-Identifier: APSL-2.0 */
/* Test-only C consumer of the opt-in Rust symbols, not a shipped dependency. */
#include "xnu_wkdm.h"
#include <stddef.h>
#include <string.h>

int wkdm_rust_c_abi_roundtrip(void) {
    _Alignas(16) uint32_t source[4096];
    _Alignas(16) uint32_t restored[4096];
    _Alignas(16) uint32_t encoded[4355];
    _Alignas(16) uint32_t scratch[4096];
    for (unsigned int variant = 0; variant < 3; variant++) {
        unsigned int words = variant == 2 ? 4096 : 1024;
        for (unsigned int index = 0; index < words; index++) {
            source[index] = 0x00340000u | ((index * 31u) & 1023u);
            restored[index] = 0xa5a5a5a5u;
        }
        int bytes;
        if (variant == 0) {
            bytes = WKdm_compress_new(source, encoded, scratch, words * 4);
        } else if (variant == 1) {
            bytes = WKdm_compress_4k(source, encoded, scratch, words * 4);
        } else {
            bytes = WKdm_compress_16k(source, encoded, scratch, words * 4);
        }
        if (bytes <= 0) return 10 + (int)variant;
        if (variant == 0) {
            WKdm_decompress_new(encoded, restored, NULL, (unsigned int)bytes);
        } else if (variant == 1) {
            WKdm_decompress_4k(encoded, restored, NULL, (unsigned int)bytes);
        } else {
            WKdm_decompress_16k(encoded, restored, NULL, (unsigned int)bytes);
        }
        if (memcmp(source, restored, words * 4) != 0) return 20 + (int)variant;
    }
    return 0;
}
