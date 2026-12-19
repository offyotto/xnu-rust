/* Host-only functional oracle. Never linked into the Rust kernel product. */
#include <stdint.h>
#include <stddef.h>
#include <stdlib.h>
#include <assert.h>
typedef uint8_t u_int8_t;
typedef uint16_t u_int16_t;
typedef uint32_t u_int32_t;
#define UTF_REVERSE_ENDIAN 0x0001
#define UTF_NO_NULL_TERM 0x0002
#define UTF_DECOMPOSED 0x0004
#define UTF_PRECOMPOSED 0x0008
#define UTF_ESCAPE_ILLEGAL 0x0010
#define UTF_SFM_CONVERSIONS 0x0020
#define EINVAL 22
#define ENAMETOOLONG 63
#define MAXPATHLEN 1024
#define Z_WAITOK 0
#define OSSwapInt16(value) __builtin_bswap16(value)
#define kalloc_data(bytes, flags) malloc(bytes)
#define kfree_data(pointer, bytes) free(pointer)
#define unicode_combinable reference_unicode_combinable
#define unicode_decomposeable reference_unicode_decomposeable
#define utf8_encodelen reference_utf8_encodelen
#define utf8_encodestr reference_utf8_encodestr
#define utf8_decodestr reference_utf8_decodestr
#define utf8_validatestr reference_utf8_validatestr
#define utf8_normalizestr reference_utf8_normalizestr
