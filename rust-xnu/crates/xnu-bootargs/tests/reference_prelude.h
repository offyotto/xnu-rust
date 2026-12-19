/* Native-only declaration shim. Actual XNU code is compiled unchanged after
 * headers and public test symbols are renamed. This is NOT a full SDK TU. */
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include <string.h>
#include <assert.h>
#include <stdlib.h>
#define int64_t long long /* Apple's int64_t agrees with getval's long long. */
typedef int boolean_t;
typedef void const *DTEntry;
#define TRUE 1
#define FALSE 0
#define kSuccess 1
char *PE_boot_args(void);
int SecureDTLookupEntry(DTEntry, const char *, DTEntry *);
int SecureDTGetProperty(DTEntry, const char *, void const **, unsigned int *);
