/* Signature/layout test only: these are fixture services, never kernel hooks. */
#include <pexpert/rust_bootargs.h>
static uint32_t no_defaults(void const **entry) { (void)entry; return 0; }
static uint32_t no_property(void const *entry, char const *name, void const **data, uint32_t *size)
{ (void)entry; (void)name; (void)data; (void)size; return 0; }
static int32_t io_value(char const *name, void *output, uint32_t size)
{ (void)name; if (size) *(uint8_t *)output = 0x55; return 0; }
static const struct xnu_bootargs_services services = { no_defaults, no_property, io_value };
int xnu27_abi_caller(void)
{
	uint8_t output[32] = {0};
	int64_t lower = 5, upper = 6;
	if (!xnu_bootargs_parse("a=0x123456", "a", output, 3, 0, 0)) return 1;
	if (output[0] != 0x56 || output[1] != 0x34 || output[2] != 0x12 || output[3]) return 2;
	if (!xnu_bootargs_range("1K_2K,7", &lower, &upper) || lower != 1024 || upper != 2048) return 3;
	if (!xnu_bootargs_get_default("key", output, sizeof(output), &services) || output[0] != 0x55) return 4;
	return 0;
}
