#include "xnu_sort.h"
#include <stdint.h>
#include <string.h>

static int ascending(const void *a, const void *b)
{
    int32_t av, bv;
    memcpy(&av, a, sizeof(av));
    memcpy(&bv, b, sizeof(bv));
    return av < bv ? INT32_MIN : av > bv ? INT32_MAX : 0;
}

static int descending(const void *a, const void *b)
{
    return ascending(b, a);
}

int xnu_sort_c_abi_test(void)
{
    struct record { int32_t key; uint32_t serial; } values[97];
    for (size_t i = 0; i < 97; ++i) {
        values[i].key = (int32_t)((i * 61) % 97);
        values[i].serial = (uint32_t)i;
    }
    qsort(values, 97, sizeof(values[0]), ascending);
    for (size_t i = 0; i < 97; ++i) {
        if (values[i].key != (int32_t)i) { return 1; }
        if ((values[i].serial * 61) % 97 != i) { return 2; }
        int32_t key = (int32_t)i;
        if (bsearch(&key, values, 97, sizeof(values[0]), ascending) != &values[i]) {
            return 3;
        }
    }
    kx_qsort(values, 97, sizeof(values[0]), descending);
    for (size_t i = 0; i < 97; ++i) {
        if (values[i].key != (int32_t)(96 - i)) { return 4; }
    }
    int32_t missing = -1;
    if (bsearch(&missing, values, 97, sizeof(values[0]), descending) != NULL) {
        return 5;
    }
    int32_t duplicates[4] = { 7, 7, 7, 7 };
    int32_t key = 7;
    if (bsearch(&key, duplicates, 4, sizeof(int32_t), ascending) != &duplicates[2]) {
        return 6;
    }
    qsort(NULL, 0, 0, ascending);
    kx_qsort(NULL, 0, 0, ascending);
    if (bsearch(NULL, NULL, 0, 0, ascending) != NULL) { return 7; }
    return 0;
}

/* Make the test prove these call sites resolve to the Rust exports, not a
 * same-named function from the host process's C library. */
uintptr_t xnu_sort_c_qsort_address(void) { return (uintptr_t)&qsort; }
uintptr_t xnu_sort_c_kx_qsort_address(void) { return (uintptr_t)&kx_qsort; }
uintptr_t xnu_sort_c_bsearch_address(void) { return (uintptr_t)&bsearch; }
