/* Opt-in production C ABI for the existing allocation-free Rust IP converters.
 * Original public in_addr/socklen_t ABI and nonreentrant C static storage stay
 * in their original C translation units. See xnu-bsd-abi/README.md. */
#ifndef _LIBKERN_NET_INET_RUST_H_
#define _LIBKERN_NET_INET_RUST_H_
_Static_assert(sizeof(in_addr_t) == 4 && (in_addr_t)-1 > 0,
    "Rust network ABI requires unsigned 32-bit in_addr_t");
_Static_assert(sizeof(socklen_t) == 4 && (socklen_t)-1 > 0,
    "Rust network ABI requires unsigned 32-bit socklen_t");
_Static_assert(sizeof(struct in_addr) == 4 &&
    __builtin_offsetof(struct in_addr, s_addr) == 0,
    "Rust network ABI requires the original in_addr layout");
extern int xnu_rust_inet_aton(const char *, void *);
extern int xnu_rust_inet_pton(int, const char *, void *);
extern const char *xnu_rust_inet_ntop(int, const void *, char *, socklen_t);
extern char *xnu_rust_inet_ntoa_r(in_addr_t, char *, size_t);
#endif
