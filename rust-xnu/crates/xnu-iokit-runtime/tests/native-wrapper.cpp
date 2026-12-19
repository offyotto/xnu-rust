extern "C" void TEST_NAME(_object)(uint32_t raw, uint32_t operation,
    uint32_t collection, int32_t when, ObjectResult *result)
{
    OSObject object;
    object.retainCount = (int)raw;
    events = nullptr;
    result->returned = -1;
    result->panic = 0;
    const void *tag = collection ? OSTypeID(OSCollection) : nullptr;
    try {
        switch (operation) {
            case 0: result->returned = object.getRetainCount(); break;
            case 1: result->returned = object.taggedTryRetain(tag); break;
            case 2: object.taggedRetain(tag); break;
            case 3: object.taggedRelease(tag); break;
            case 4: object.taggedRelease(tag, when); break;
            case 5: object.retain(); break;
            case 6: object.release(); break;
            case 7: object.release(when); break;
            case 8: TEST_NAME(_osobject_retain)(&object); break;
            case 9: TEST_NAME(_osobject_release)(&object); break;
        }
    } catch (const TestPanic &panic) { result->panic = panic.code; }
    result->raw = (uint32_t)object.retainCount;
    result->freed = object.freed;
}

// flags: missing matching, missing keys, iterator failure, missing value,
// missing property, unequal, equal-to-null; kind: char/string/collection.
extern "C" void TEST_NAME(_matching)(uint32_t kind, uint32_t flags,
    uint32_t count, uint32_t nonstring_at, uint32_t fail_at, MatchResult *result)
{
    memset(result, 0, sizeof(*result));
    events = result;
    OSObject value, property, nonstring;
    value.id = 1;
    value.equal_null = (flags & 64) != 0;
    property.id = (flags & 32) ? 2 : 1;
    OSDictionary matching;
    matching.value = (flags & 8) ? nullptr : &value;
    OSString strings[4];
    OSCollection keys;
    keys.id = 3;
    keys.count = count;
    keys.fail_iterator = (flags & 4) != 0;
    OSCollectionIterator iterator;
    iterator.id = 4;
    keys.iterator = &iterator;
    for (uint32_t i = 0; i < count; ++i) {
        keys.entries[i] = nonstring_at == i + 1 ? &nonstring : &strings[i];
    }
    OverrideService service;
    service.property = (flags & 16) ? nullptr : &property;
    service.fail_at = fail_at;
    OSDictionary *matching_ptr = (flags & 1) ? nullptr : &matching;
    if (kind == 0) {
        result->returned = service.IOService::compareProperty(&matching, "key");
    } else if (kind == 1) {
        result->returned = service.IOService::compareProperty(&matching, &strings[0]);
    } else if (kind == 3) {
        result->returned = service.IOService::compareProperty(&matching, (const OSString *)nullptr);
    } else {
        result->returned = service.compareProperties(matching_ptr, (flags & 2) ? nullptr : &keys);
    }
    result->keys_raw = (uint32_t)keys.retainCount;
    result->keys_freed = keys.freed;
    result->iterator_raw = (uint32_t)iterator.retainCount;
    result->iterator_freed = iterator.freed;
    result->property_raw = (uint32_t)property.retainCount;
    result->property_freed = property.freed;
    events = nullptr;
}
