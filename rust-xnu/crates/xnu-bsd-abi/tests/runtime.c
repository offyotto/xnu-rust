/* Thread-local allocation instrumentation; no kernel policy is emulated. */
#include <stdint.h>
#include <stddef.h>
#include <stdlib.h>
#include <stdarg.h>
#include <stdio.h>

struct stats { size_t allocs, frees, allocated, freed, mismatches; };
static _Thread_local struct stats variants[3];
static _Thread_local int fail_alloc;
struct block { size_t bytes; max_align_t alignment; };

void *bsd_harness_allocate(size_t bytes, int variant)
{
	if (fail_alloc) return NULL;
	struct block *block = malloc(sizeof(*block) + bytes);
	if (block == NULL) abort();
	block->bytes = bytes;
	variants[variant].allocs++;
	variants[variant].allocated += bytes;
	return block + 1;
}
void bsd_harness_deallocate(void *pointer, size_t bytes, int variant)
{
	struct block *block = (struct block *)pointer - 1;
	variants[variant].frees++;
	variants[variant].freed += bytes;
	variants[variant].mismatches += block->bytes != bytes;
	free(block);
}
void bsd_harness_reset(void) { for (int i = 0; i < 3; ++i) variants[i] = (struct stats){0}; fail_alloc = 0; }
void bsd_harness_fail_alloc(int fail) { fail_alloc = fail; }
struct stats bsd_harness_stats(int variant) { return variants[variant]; }
__attribute__((noreturn)) void panic(const char *format, ...)
{
	va_list args;
	va_start(args, format);
	vfprintf(stderr, format, args);
	va_end(args);
	abort();
}
