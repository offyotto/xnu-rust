#include "arm64/rust_platform.h"
/* All seven real exports, values and pointer outputs, called with target C ABI. */
uint32_t xnu19_abi_caller(void) {
    uint32_t errors = 0;
    const struct xnu_arm64_ptov_entry entries[8] = {{0x1000, 0x10000, 0x1000}};
    const struct xnu_arm64_linear_map map = { 0x1000, 0x80000, 0x10000 };
    uint64_t address = 0, length = 0xffff;
    if (xnu_arm64_fault_flags(0x18, 1) != XNU_ARM64_FAULT_EXTERNAL) errors |= 1;
    if (xnu_arm64_inspect_abort(0x10d, 0) != (UINT64_C(1) << 32 | 0x0d)) errors |= 2;
    if (xnu_arm64_inspect_abort(0x14d, 0) != (UINT64_C(3) << 32 | 0x0d)) errors |= 4;
    if (xnu_arm64_ttn_index(UINT64_MAX, 0x0000ffffffffffff, 0x1ff000, 12) != 511) errors |= 8;
    if (xnu_arm64_descriptor_flags(3) != (XNU_ARM64_PTE_VALID | XNU_ARM64_TTE_VALID_TABLE | XNU_ARM64_TTE_TABLE)) errors |= 16;
    if (!xnu_arm64_phystokv(entries, 8, &map, 0x1234, &address) || address != 0x10234) errors |= 32;
    if (!xnu_arm64_phystokv_range(entries, 8, &map, 0x1234, 4096, &length, &address) || address != 0x10234 || length != 0xdcc) errors |= 64;
    if (!xnu_arm64_static_vtop(entries, 8, &map, 0x10234, &address) || address != 0x1234) errors |= 128;
    address = UINT64_C(0xdeadbeef);
    if (xnu_arm64_phystokv(entries, 8, &map, 0, &address) || address != UINT64_C(0xdeadbeef)) errors |= 256;
    return errors;
}
