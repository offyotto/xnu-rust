#include <assert.h>
#include <stdbool.h>
#include <stdint.h>
#include <stddef.h>
#include <stdlib.h>
#include <string.h>
#define XNU_KERNEL_PRIVATE 1
#define __unused __attribute__((unused))
#define __assert_only __attribute__((unused))
#define __probable(x) (x)
#define FALSE 0
#define TRUE 1
#define MAX(a,b) ((a) > (b) ? (a) : (b))
#define panic(...) abort()
#define assertf(test, ...) assert(test)
#define lz4_encode_scratch_size 8192
#define WKdm_SCRATCH_BUF_SIZE_INTERNAL PAGE_SIZE
typedef int boolean_t;
typedef uint32_t WK_word;
static int oracle_wk, oracle_lz4, oracle_real, oracle_wk_calls, oracle_lz4_calls;
static int boot_requested = -1, boot_wk, boot_hybrid;
extern int _WKdm_compress_new(const uint32_t *, uint32_t *, uint32_t *, unsigned int);
extern void _WKdm_decompress_new(const uint32_t *, uint32_t *, uint32_t *, unsigned int);
extern size_t ref_encode(uint8_t *, size_t, const uint8_t *, size_t, void *);
extern size_t ref_decode(uint8_t *, size_t, const uint8_t *, size_t, void *);
static int WKdm_compress_new(WK_word *s, WK_word *d, WK_word *w, unsigned n) {
    ++oracle_wk_calls;
    return oracle_real ? _WKdm_compress_new(s,d,w,n) : oracle_wk;
}
static int WKdm_compress_4k(WK_word *s, WK_word *d, WK_word *w, unsigned n) {
    return WKdm_compress_new(s,d,w,n);
}
static int WKdm_compress_16k(WK_word *s, WK_word *d, WK_word *w, unsigned n) {
    return WKdm_compress_new(s,d,w,n);
}
static void WKdm_decompress_new(WK_word *s, WK_word *d, WK_word *w, unsigned n) {
    if (oracle_real) _WKdm_decompress_new(s,d,w,n);
}
static void WKdm_decompress_4k(WK_word *s, WK_word *d, WK_word *w, unsigned n) { WKdm_decompress_new(s,d,w,n); }
static void WKdm_decompress_16k(WK_word *s, WK_word *d, WK_word *w, unsigned n) { WKdm_decompress_new(s,d,w,n); }
static size_t lz4raw_encode_buffer(uint8_t *d, size_t dn, const uint8_t *s, size_t sn, void *w) {
    ++oracle_lz4_calls;
    return oracle_real ? ref_encode(d,dn,s,sn,w) : (size_t)oracle_lz4;
}
static size_t lz4raw_decode_buffer(uint8_t *d, size_t dn, const uint8_t *s, size_t sn, void *w) {
    return ref_decode(d,dn,s,sn,w);
}
static int PE_parse_boot_argn(const char *name, void *value, size_t size) {
    assert(size == 4);
    if (!strcmp(name, "vm_compressor_codec")) {
        if (boot_requested < 0) return 0;
        *(uint32_t *)value = (uint32_t)boot_requested; return 1;
    }
    int present = !strcmp(name, "-vm_compressor_wk") ? boot_wk : boot_hybrid;
    if (present) *(uint32_t *)value=1;
    return present;
}
