/* Explicit cross-codegen declarations, NOT Apple SDK/KDK compilation. */
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#define OS_FALLTHROUGH __attribute__((fallthrough))
#define TRUE 1
#define FALSE 0
extern void bzero(void *, size_t);
extern size_t strlcpy(char *, const char *, size_t);
extern size_t strlcat(char *, const char *, size_t);
extern size_t strlen(const char *);
extern int snprintf(char *, size_t, const char *, ...);
extern int scnprintf(char *, size_t, const char *, ...);
