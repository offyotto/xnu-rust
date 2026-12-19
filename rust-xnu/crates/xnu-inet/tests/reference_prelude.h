/* Native test-only host shim, never part of the Rust product. */
#include <stdint.h>
#include <stddef.h>
#include <stdio.h>
#include <string.h>
#include <limits.h>
typedef unsigned char u_char;
typedef unsigned int u_int;
typedef unsigned long u_long;
typedef uint32_t in_addr_t;
typedef uint32_t socklen_t;
typedef long long quad_t;
typedef unsigned long long u_quad_t;
#define QUAD_MAX LLONG_MAX
#define QUAD_MIN LLONG_MIN
#define UQUAD_MAX ULLONG_MAX
#define __CAST_AWAY_QUALIFIER(expression, qualifier, type) ((type)(expression))
struct in_addr { uint32_t s_addr; };
#define AF_INET 2
#define AF_INET6 30
#if __BYTE_ORDER__ == __ORDER_LITTLE_ENDIAN__
#define htonl(value) __builtin_bswap32(value)
#else
#define htonl(value) (value)
#endif
static inline size_t reference_strlcpy(char *dst, const char *src, size_t size) {
    size_t length = strlen(src);
    if (size != 0) {
        size_t copied = length < size - 1 ? length : size - 1;
        memcpy(dst, src, copied);
        dst[copied] = 0;
    }
    return length;
}
#define strlcpy reference_strlcpy
#define scnprintf snprintf
#define strtol reference_strtol
#define strtoul reference_strtoul
#define strtoq reference_strtoq
#define strtouq reference_strtouq
#define inet_aton reference_inet_aton
#define inet_ntoa reference_inet_ntoa
#define inet_ntoa_r reference_inet_ntoa_r
#define inet_pton reference_inet_pton
#define inet_ntop reference_inet_ntop
unsigned long reference_strtoul(const char *, char **, int);
