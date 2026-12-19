
/* Use the real native entry address with its actual public C bool return type. */
static OSKextVersion (*const native_parse)(const char *) = OSKextParseVersionString;
static Boolean (*const native_format)(OSKextVersion, char *, uint32_t) = OSKextVersionGetString;
int64_t FN(_call_parse)(const char *text) { return native_parse(text); }
uint8_t FN(_call_format)(int64_t version, char *buffer, uint32_t length) {
    return native_format(version,buffer,length) ? 1 : 0;
}
uint32_t FN(_abi)(uint32_t field) {
    switch (field) {
    case 0: return sizeof(OSKextVersion);
    case 1: return _Alignof(OSKextVersion);
    case 2: return sizeof(Boolean);
    case 3: return _Alignof(Boolean);
    case 4: return kOSKextVersionMaxLength;
    default: abort();
    }
}
