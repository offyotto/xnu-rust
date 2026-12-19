/* Host boundary doubles only, not reconstructed Apple C++ ABI. Selected
 * production method bodies are extracted unchanged from their source files. */
#include <stdint.h>
#include <stddef.h>
#include <string.h>
#include <stdexcept>
#include <type_traits>

#define JOIN_INNER(a,b) a##b
#define JOIN(a,b) JOIN_INNER(a,b)
#define TEST_NAME(n) JOIN(TEST_PREFIX,n)
#define OSTypeID(type) (&collectionTag)
#define OSDynamicCast(type, value) dynamic_cast<type *>(value)

struct ObjectResult {
    uint32_t raw;
    int32_t returned;
    uint32_t freed;
    uint32_t panic;
};
struct MatchResult {
    uint32_t returned;
    uint32_t keys_raw;
    uint32_t keys_freed;
    uint32_t iterator_raw;
    uint32_t iterator_freed;
    uint32_t property_raw;
    uint32_t property_freed;
    uint32_t compares;
    uint32_t lookups;
    uint32_t copies;
    uint32_t equals;
    uint32_t trace_len;
    uint32_t trace[96];
};
