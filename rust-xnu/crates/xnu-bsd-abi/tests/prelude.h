/* Host/target declaration shim only; no Unicode algorithms are replaced. */
#include <stdint.h>
#include <stddef.h>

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
extern void *bsd_harness_allocate(size_t, int);
extern void bsd_harness_deallocate(void *, size_t, int);
extern __attribute__((noreturn)) void panic(const char *, ...);
extern size_t strlen(const char *);
#define assert(expr) ((expr) ? (void)0 : __builtin_trap())
#define kalloc_data(bytes, flags) bsd_harness_allocate((bytes), VARIANT)
#define kfree_data(pointer, bytes) bsd_harness_deallocate((pointer), (bytes), VARIANT)
#define JOIN_I(a, b) a##b
#define JOIN(a, b) JOIN_I(a, b)
#define unicode_combinable JOIN(PREFIX, unicode_combinable)
#define unicode_decomposeable JOIN(PREFIX, unicode_decomposeable)
#define utf8_encodelen JOIN(PREFIX, utf8_encodelen)
#define utf8_encodestr JOIN(PREFIX, utf8_encodestr)
#define utf8_decodestr JOIN(PREFIX, utf8_decodestr)
#define utf8_validatestr JOIN(PREFIX, utf8_validatestr)
#define utf8_normalizestr JOIN(PREFIX, utf8_normalizestr)
#define xattr_validatename JOIN(PREFIX, xattr_validatename)

#define utf_extrabytes JOIN(PREFIX, utf_extrabytes)
#define hexdigits JOIN(PREFIX, hexdigits)

#define KERNEL 1
#define __APPLE_API_UNSTABLE 1
#define __BEGIN_DECLS
#define __END_DECLS
