/* Private boundary layout only; not a full kernel translation-unit build. */
#include <stddef.h>
#include "vm_compressor_pager_rust.h"
_Static_assert(sizeof(struct xnu_rust_vm_pager_hooks) == 9 * sizeof(void *), "hook table size");
#define CHECK_HOOK(name, index) \
    _Static_assert(offsetof(struct xnu_rust_vm_pager_hooks, name) == (index) * sizeof(void *), "hook " #name)
CHECK_HOOK(lookup, 0);
CHECK_HOOK(slot_count, 1);
CHECK_HOOK(occupied, 2);
CHECK_HOOK(compressed, 3);
CHECK_HOOK(read, 4);
CHECK_HOOK(write, 5);
CHECK_HOOK(free, 6);
CHECK_HOOK(triage, 7);
CHECK_HOOK(assert_dont_block, 8);
