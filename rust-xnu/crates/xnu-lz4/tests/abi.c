#include "xnu_lz4.h"
#include <string.h>
_Static_assert(sizeof(xnu_lz4_hash_entry_t) == 8, "hash entry size");
_Static_assert(offsetof(xnu_lz4_hash_entry_t, word) == 4, "hash entry offset");
int xnu_lz4_c_abi_test(void) {
    uint8_t source[4096], wire[5000], decoded[4096];
    xnu_lz4_hash_entry_t table[XNU_LZ4_HASH_ENTRIES];
    for (size_t i=0; i<sizeof(source); ++i) source[i] = (uint8_t)(i % 31);
    size_t n = lz4raw_encode_buffer(wire, sizeof(wire), source, sizeof(source), table);
    if (!n) return 1;
    if (lz4raw_decode_buffer(decoded, sizeof(decoded), wire, n, NULL) != sizeof(source)) return 2;
    if (memcmp(source, decoded, sizeof(source))) return 3;
    uint8_t *dst=wire;
    const uint8_t *src=source;
    for (size_t i=0; i<XNU_LZ4_HASH_ENTRIES; ++i) { table[i].offset=0x80000000; table[i].word=0; }
    lz4_encode_2gb(&dst, sizeof(wire), &src, source, 1024, table, 1);
    lz4_encode_2gb(&dst, sizeof(wire)-(size_t)(dst-wire), &src, source, sizeof(source)-(size_t)(src-source), table, 0);
    if (src != source + sizeof(source)) return 4;
    uint8_t *plain=decoded;
    const uint8_t *encoded=wire;
    if (lz4_decode(&plain, decoded, decoded+sizeof(decoded), &encoded, dst)) return 5;
    if (plain != decoded + sizeof(decoded) || encoded != dst) return 6;
    if (memcmp(source, decoded, sizeof(source))) return 7;
    if (lz4raw_encode_buffer(NULL, 0, NULL, 0, NULL)) return 8;
    if (lz4raw_decode_buffer(NULL, 0, NULL, 0, NULL)) return 9;
    return 0;
}
