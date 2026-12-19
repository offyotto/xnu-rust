#include "xnu_iokit_runtime.h"
#include <stddef.h>
#ifdef __cplusplus
#define CHECK static_assert
#else
#define CHECK _Static_assert
#endif
CHECK(sizeof(uint32_t) == 4, "counter ABI");
CHECK(sizeof(int32_t) == 4, "signed threshold ABI");
CHECK(sizeof(xnu_iokit_property_ops) == 4 * sizeof(void (*)(void)), "property ABI");
CHECK(sizeof(xnu_iokit_properties_ops) == 4 * sizeof(void (*)(void)), "properties ABI");
CHECK(offsetof(xnu_iokit_property_ops, copy_property) == sizeof(void (*)(void)), "copy callback ABI");
CHECK(offsetof(xnu_iokit_property_ops, release) == 3 * sizeof(void (*)(void)), "release callback ABI");
CHECK(offsetof(xnu_iokit_properties_ops, compare) == 2 * sizeof(void (*)(void)), "compare callback ABI");
CHECK(XNU_IOKIT_RELEASE_CORRUPT == 3 && XNU_IOKIT_RELEASE_FREE == 1, "release status ABI");
CHECK(XNU_IOKIT_RETAIN_FREED == 0 && XNU_IOKIT_RETAIN_PEGGED == 2, "retain status ABI");
