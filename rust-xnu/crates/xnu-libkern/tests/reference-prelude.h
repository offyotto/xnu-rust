/* Host adaptations only. Actual algorithms are read from the pinned source. */
#include <stdint.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <strings.h>
#include <stdatomic.h>
#include <limits.h>

#define KERNEL 1
#define KERNEL_PRIVATE 1
#define XNU_KERNEL_PRIVATE 1
#define DRIVERKIT_FRAMEWORK_INCLUDE 0
#define MACRO_BEGIN do {
#define MACRO_END } while (0)
#define __compiler_barrier() atomic_signal_fence(memory_order_seq_cst)
#define __improbable(x) (x)
#define __unused __attribute__((unused))
#define __DECONST(type, value) ((type)(uintptr_t)(value))
#define OS_FALLTHROUGH __attribute__((fallthrough))
#define TRUE 1
#define FALSE 0
#define kOSKextVersionMaxLength 20
#define scnprintf snprintf /* tested buffers always large enough, so returns agree */
typedef int64_t OSKextVersion;
typedef uint8_t Boolean;
typedef unsigned char u_char;

static size_t reference_strlcpy(char *dst, const char *src, size_t n) {
    size_t len = strlen(src);
    if (n) {
        size_t count = len < n - 1 ? len : n - 1;
        memcpy(dst, src, count);
        dst[count] = 0;
    }
    return len;
}
static size_t reference_strlcat(char *dst, const char *src, size_t n) {
    size_t used = strnlen(dst, n);
    if (used == n) return n + strlen(src);
    return used + reference_strlcpy(dst + used, src, n - used);
}
static void ml_fatal_trap_invalid_list_linkage(unsigned long address) {
    (void)address;
    abort();
}

#define strlcpy reference_strlcpy
#define strlcat reference_strlcat
#define memchr reference_memchr
#define scanc reference_scanc
#define strsep reference_strsep
#define url_decode reference_url_decode
#define bcd2bin_data reference_bcd2bin_data
#define bin2bcd_data reference_bin2bcd_data
#define hex2ascii_data reference_hex2ascii_data
#define OSKextParseVersionString reference_parse_version
#define OSKextVersionGetString reference_format_version
