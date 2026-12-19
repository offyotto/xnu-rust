#ifndef XNU_RUST_LZ4_H
#define XNU_RUST_LZ4_H
#include <stddef.h>
#include <stdint.h>
/* Optional original symbol exports. Do not link alongside original definitions.
 * See Rust ffi documentation for complete raw-pointer and ownership contracts. */
#ifdef __cplusplus
extern "C" {
#endif
#define XNU_LZ4_HASH_ENTRIES 1024
#define XNU_LZ4_ENCODE_SCRATCH_SIZE 8192
#define XNU_LZ4_DECODE_SCRATCH_SIZE 0
typedef struct { uint32_t offset; uint32_t word; } xnu_lz4_hash_entry_t;
size_t lz4raw_encode_buffer(uint8_t *, size_t, const uint8_t *, size_t, xnu_lz4_hash_entry_t *);
size_t lz4raw_decode_buffer(uint8_t *, size_t, const uint8_t *, size_t, void *);
void lz4_encode_2gb(uint8_t **, size_t, const uint8_t **, const uint8_t *, size_t, xnu_lz4_hash_entry_t *, int);
int lz4_decode(uint8_t **, uint8_t *, uint8_t *, const uint8_t **, const uint8_t *);
#ifdef __cplusplus
}
#endif
#endif
