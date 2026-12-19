/*
 * ARM64 Rust migration boundary. See rust-xnu/crates/xnu-arm64-platform/README.md.
 * Disabled unless the integrator supplies the audited Rust object explicitly.
 * No pmap_t, thread_t or saved-state representation crosses this boundary.
 */
#ifndef _ARM64_RUST_PLATFORM_H_
#define _ARM64_RUST_PLATFORM_H_
#include <stdint.h>
#include <stddef.h>

#if CONFIG_XNU_RUST_ARM64_PLATFORM
/* These configurations retain the original code until their Rust ABI/text
 * protection gates are verified. Never turn off a protection to enable Rust. */
#if __has_feature(ptrauth_calls) || XNU_MONITOR || CONFIG_SPTM
#error "ARM64 Rust platform: arm64e/PPL/SPTM integration is not verified; retain the original implementation"
#endif
#endif

#ifdef __cplusplus
#define XNU_ARM64_ABI_ASSERT static_assert
#define XNU_ARM64_ABI_ALIGNOF alignof
extern "C" {
#else
#define XNU_ARM64_ABI_ASSERT _Static_assert
#define XNU_ARM64_ABI_ALIGNOF _Alignof
#endif

struct xnu_arm64_ptov_entry { uint64_t pa, va, len; };
struct xnu_arm64_linear_map { uint64_t physical_base, virtual_base, size; };
XNU_ARM64_ABI_ASSERT(sizeof(struct xnu_arm64_ptov_entry) == 24, "ptov ABI size");
XNU_ARM64_ABI_ASSERT(XNU_ARM64_ABI_ALIGNOF(struct xnu_arm64_ptov_entry) == 8, "ptov ABI alignment");
XNU_ARM64_ABI_ASSERT(offsetof(struct xnu_arm64_ptov_entry, va) == 8, "ptov VA offset");
XNU_ARM64_ABI_ASSERT(offsetof(struct xnu_arm64_ptov_entry, len) == 16, "ptov length offset");
XNU_ARM64_ABI_ASSERT(sizeof(struct xnu_arm64_linear_map) == 24, "linear map ABI size");
XNU_ARM64_ABI_ASSERT(XNU_ARM64_ABI_ALIGNOF(struct xnu_arm64_linear_map) == 8, "linear map ABI alignment");
XNU_ARM64_ABI_ASSERT(offsetof(struct xnu_arm64_linear_map, physical_base) == 0, "physical base offset");
XNU_ARM64_ABI_ASSERT(offsetof(struct xnu_arm64_linear_map, virtual_base) == 8, "virtual base offset");
XNU_ARM64_ABI_ASSERT(offsetof(struct xnu_arm64_linear_map, size) == 16, "map size offset");
XNU_ARM64_ABI_ASSERT(sizeof(void *) == 8 && sizeof(size_t) == 8, "64-bit pointer/count ABI");

#define XNU_ARM64_FAULT_VM          1u
#define XNU_ARM64_FAULT_TRANSLATION 2u
#define XNU_ARM64_FAULT_PERMISSION  4u
#define XNU_ARM64_FAULT_ALIGNMENT   8u
#define XNU_ARM64_FAULT_PARITY      16u
#define XNU_ARM64_FAULT_EXTERNAL    32u
#define XNU_ARM64_FAULT_TABLE_WALK  64u

#define XNU_ARM64_PTE_VALID         1u
#define XNU_ARM64_TTE_VALID_TABLE   2u
#define XNU_ARM64_TTE_VALID_BLOCK   4u
#define XNU_ARM64_TTE_TABLE         8u
#define XNU_ARM64_TTE_BLOCK         16u

uint32_t xnu_arm64_fault_flags(uint32_t status, uint32_t t6020);
/* low 32 bits = FSC; high 32 bits = vm_prot_t; counters remain in C. */
uint64_t xnu_arm64_inspect_abort(uint32_t iss, uint32_t instruction);
uint32_t xnu_arm64_ttn_index(uint64_t addr, uint64_t va_mask, uint64_t mask, uint64_t shift);
uint32_t xnu_arm64_descriptor_flags(uint64_t entry);
/* Nonzero = success, zero = caller must panic. Output is untouched on failure.
 * Range max_len is updated even on failure, matching the original C order.
 * All pointers are nonnull/aligned/live; outputs do not alias any input. */
uint32_t xnu_arm64_phystokv(const struct xnu_arm64_ptov_entry *, size_t,
    const struct xnu_arm64_linear_map *, uint64_t pa, uint64_t *out);
uint32_t xnu_arm64_phystokv_range(const struct xnu_arm64_ptov_entry *, size_t,
    const struct xnu_arm64_linear_map *, uint64_t pa, uint64_t page_size, uint64_t *max_len, uint64_t *out);
uint32_t xnu_arm64_static_vtop(const struct xnu_arm64_ptov_entry *, size_t,
    const struct xnu_arm64_linear_map *, uint64_t va, uint64_t *out);
#ifdef __cplusplus
}
#endif
#undef XNU_ARM64_ABI_ASSERT
#undef XNU_ARM64_ABI_ALIGNOF
#endif
