static char *current_boot_args;
char *PE_boot_args(void) { return current_boot_args; }

uint32_t ENTRY(parse)(char *args, char const *name, void *out, int32_t len, uint32_t force)
{
	current_boot_args = args;
	return force ? PE_parse_boot_arg_str(name, out, len) : PE_parse_boot_argn(name, out, len);
}
uint32_t ENTRY(equals)(char *args, char const *name, uint64_t value)
{
	current_boot_args = args;
	return PE_boot_arg_uint64_eq(name, value);
}
uint32_t ENTRY(range)(char *s, int64_t *lower, int64_t *upper)
{
	return get_range_bounds(s, lower, upper);
}
struct default_scenario {
	int32_t lookup_result, property_result, io_result;
	uint32_t property_size, io_size, count, events[3];
};
static struct default_scenario scenario;
static uint8_t fixture_data[128];
static void record(uint32_t event)
{
	assert(scenario.count < 3);
	scenario.events[scenario.count++] = event;
}
int SecureDTLookupEntry(DTEntry root, char const *path, DTEntry *entry)
{
	assert(!root && !strcmp(path, "/defaults"));
	record(1);
	*entry = (void const *)0x100;
	return scenario.lookup_result;
}
int SecureDTGetProperty(DTEntry entry, char const *name, void const **data, unsigned int *size)
{
	assert(entry == (void const *)0x100 && !strcmp(name, "fixture-property"));
	record(2);
	*size = scenario.property_size;
	*data = fixture_data;
	return scenario.property_result;
}
int IODTGetDefault(char const *key, void *out, unsigned int max)
{
	assert(!strcmp(key, "fixture-property"));
	record(3);
	/* Native errors may still have observable output side effects. */
	unsigned int n = scenario.io_size < max ? scenario.io_size : max;
	memcpy(out, fixture_data, n);
	return scenario.io_result;
}
uint32_t ENTRY(defaults)(struct default_scenario *input, void *out, uint32_t max)
{
	scenario = *input;
	scenario.count = 0;
	memset(scenario.events, 0, sizeof(scenario.events));
	for (unsigned i = 0; i < sizeof(fixture_data); i++) fixture_data[i] = i ^ 0x5a;
	uint32_t result = PE_get_default("fixture-property", out, max);
	*input = scenario;
	return result;
}
