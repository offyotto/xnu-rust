/* Declaration-only target shim, not an SDK or implementation of kernel hooks. */
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#define int64_t long long
#define TRUE 1
#define FALSE 0
#define kSuccess 1
typedef int boolean_t;
typedef void const *DTEntry;
char *PE_boot_args(void);
int SecureDTLookupEntry(DTEntry, const char *, DTEntry *);
int SecureDTGetProperty(DTEntry, const char *, void const **, unsigned int *);
void *memcpy(void *, const void *, size_t);
void *memset(void *, int, size_t);
int strcmp(char const *, char const *);
int strncmp(char const *, char const *, size_t);
size_t strlen(char const *);
#define assert(c) do { if (!(c)) __builtin_trap(); } while (0)
