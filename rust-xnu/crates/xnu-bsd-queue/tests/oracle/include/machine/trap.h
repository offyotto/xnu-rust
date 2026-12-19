/* Host oracle only: never reached for the valid-input differential corpus. */
static inline void ml_fatal_trap_invalid_list_linkage(uintptr_t address) {
    (void)address;
    abort();
}
