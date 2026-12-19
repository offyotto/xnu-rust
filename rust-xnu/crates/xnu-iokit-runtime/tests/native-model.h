using UInt16 = uint16_t;
using UInt32 = uint32_t;
static int collectionTag;
static thread_local MatchResult *events;
static void trace(uint32_t event) {
    if (events && events->trace_len < 96) events->trace[events->trace_len++] = event;
}
struct TestPanic { uint32_t code; };
[[noreturn]] static void panic(const char *format, ...) {
    if (strstr(format, "corrupted")) throw TestPanic{3};
    if (strstr(format, "Attempting to retain")) throw TestPanic{4};
    throw TestPanic{2};
}
[[maybe_unused]] static bool OSCompareAndSwap(UInt32 old, UInt32 next, volatile UInt32 *p) {
    __atomic_signal_fence(__ATOMIC_RELEASE);
    bool result = __atomic_compare_exchange_n(p, &old, next, false, __ATOMIC_ACQ_REL, __ATOMIC_RELAXED);
    __atomic_signal_fence(__ATOMIC_ACQUIRE);
    return result;
}
class OSObject {
public:
    mutable int retainCount = 1;
    uint32_t freed = 0;
    uint32_t id = 0;
    bool equal_null = false;
    virtual ~OSObject() = default;
    virtual int getRetainCount() const;
    virtual bool taggedTryRetain(const void *tag) const;
    virtual void taggedRetain(const void *tag) const;
    virtual void taggedRelease(const void *tag) const;
    virtual void taggedRelease(const void *tag, int when) const;
    virtual void retain() const;
    virtual void release() const;
    virtual void release(int when) const;
    virtual void free() { ++freed; trace(80 + id); }
    virtual bool isEqualTo(const OSObject *other) const {
        if (events) ++events->equals;
        trace(other ? 30 : 31);
        return other ? id == other->id : equal_null;
    }
};
static const char *getClassName(const OSObject *) { return "test class"; }
class OSString : public OSObject { public: const char *key = "key"; };
class OSDictionary : public OSObject {
public:
    OSObject *value = nullptr;
    OSObject *getObject(const char *) {
        if (events) ++events->lookups;
        trace(10);
        return value;
    }
    OSObject *getObject(const OSString *) {
        if (events) ++events->lookups;
        trace(11);
        return value;
    }
};
class OSCollectionIterator;
class OSCollection : public OSObject {
public:
    OSObject *entries[4] = {};
    uint32_t count = 0;
    bool fail_iterator = false;
    OSCollectionIterator *iterator = nullptr;
};
class OSCollectionIterator : public OSObject {
public:
    OSCollection *keys = nullptr;
    uint32_t index = 0;
    static OSCollectionIterator *withCollection(OSCollection *collection) {
        trace(40);
        if (collection->fail_iterator) return nullptr;
        collection->iterator->keys = collection;
        collection->retain(); // upstream OSSharedPtr holds the collection
        return collection->iterator;
    }
    void free() override {
        keys->release(); // upstream resets collection before super::free()
        OSObject::free();
    }
    OSObject *getNextObject() {
        trace(41);
        return index < keys->count ? keys->entries[index++] : nullptr;
    }
};
class IOService : public OSObject {
public:
    OSObject *property = nullptr;
    virtual OSObject *copyProperty(const char *) const {
        if (events) ++events->copies;
        trace(20);
        if (property) property->retain();
        return property;
    }
    virtual OSObject *copyProperty(const OSString *) const {
        if (events) ++events->copies;
        trace(21);
        if (property) property->retain();
        return property;
    }
    virtual bool compareProperty(OSDictionary *, const char *);
    virtual bool compareProperty(OSDictionary *, const OSString *);
    virtual bool compareProperties(OSDictionary *, OSCollection *);
};
class OverrideService : public IOService {
public:
    uint32_t fail_at = 0;
    bool compareProperty(OSDictionary *matching, const OSString *key) override {
        ++events->compares;
        trace(50);
        if (fail_at && events->compares == fail_at) return false;
        return IOService::compareProperty(matching, key);
    }
};
