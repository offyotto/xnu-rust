/* Host declarations only; no parser or formatter algorithm is replaced.
 * The actual pinned public typedef/max-length block is appended by build.rs. */
#include <stdint.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#define OS_FALLTHROUGH __attribute__((fallthrough))
#define TRUE 1
#define FALSE 0
#define bzero(p,n) memset((p),0,(n))
#define scnprintf snprintf /* every accepted buffer can hold the full output */
static inline __attribute__((unused)) size_t host_strlcpy(char *dst, const char *src, size_t n) {
    size_t length = strlen(src);
    if (n) {
        size_t count = length < n-1 ? length : n-1;
        memcpy(dst, src, count); dst[count] = 0;
    }
    return length;
}
static inline __attribute__((unused)) size_t host_strlcat(char *dst, const char *src, size_t n) {
    size_t used = 0;
    while (used < n && dst[used]) used++;
    if (used == n) return n+strlen(src);
    return used+host_strlcpy(dst+used,src,n-used);
}
#define strlcpy host_strlcpy
#define strlcat host_strlcat
#define JOIN2(a,b) a##b
#define JOIN(a,b) JOIN2(a,b)
#define FN(name) JOIN(PREFIX,name)
