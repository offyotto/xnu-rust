#ifndef XNU_BLIST_HOST_SYSTM
#define XNU_BLIST_HOST_SYSTM
_Noreturn void oracle_panic(const char *message, ...);
#define panic oracle_panic
#endif
