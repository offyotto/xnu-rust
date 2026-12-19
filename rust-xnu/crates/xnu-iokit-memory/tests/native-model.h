// Explicit boundary doubles, NOT native Apple layouts or hardware execution.
using UInt = unsigned;
using UInt32 = uint32_t;
using UInt64 = uint64_t;
using IOByteCount = uint64_t;
using IOOptionBits = uint32_t;
using IODirection = uint32_t;
using IOReturn = int32_t;
using addr64_t = uint64_t;
using ppnum_t = uint32_t;
using task_t = void *;
using std::min;
static constexpr IOReturn kIOReturnSuccess = 0;
static constexpr IOReturn kIOReturnInternalError = (int32_t)0xe00002c9;
static constexpr IOReturn kIOReturnBusy = (int32_t)0xe00002d5;
static constexpr IOReturn kIOReturnNotReady = (int32_t)0xe00002d8;
static constexpr IOReturn kIOReturnUnsupported = (int32_t)0xe00002c7;
static constexpr uint32_t kIODirectionNone = 0;
static constexpr uint32_t kIOMemoryPurgeableNonVolatile = 2, kIOMemoryPurgeableVolatile = 3, kIOMemoryPurgeableEmpty = 4;
static constexpr uint64_t kIOPreparationIDUnprepared = 0, kIOPreparationIDUnsupported = 1;
static constexpr uint32_t kMapped = 0, kNonCoherent = 2;
static constexpr uint32_t kIOMDGetCharacteristics = 0x100, kIOMDSetDMAActive = 0x200, kIOMDSetDMAInactive = 0x201, kIOMDDMAUnmap = 0x300;
static constexpr uint32_t kIOMemoryIncoherentIOFlush = 0x10, kWalkComplete = 0x40, kWalkSyncIn = 1;
static uint32_t gIOLastPage = 0xfffff;
static thread_local bool iokit_iomd_setownership_enabled;
#define FALSE false
#define PAGE_SHIFT TEST_PAGE_SHIFT
#define MAPTYPE(v) ((v) & 0xf)
#define IS_NONCOHERENT(v) (MAPTYPE(v) == kNonCoherent)
#define fInternalState reserved
static thread_local NativeResult *events;
static void trace(uint64_t op, uint64_t a=0, uint64_t b=0, uint64_t c=0) {
    if (!events) return;
    if (events->trace_len + 4 > 512) __builtin_trap();
    auto n = events->trace_len;
    events->trace[n] = op; events->trace[n+1] = a; events->trace[n+2] = b; events->trace[n+3] = c;
    events->trace_len += 4;
}
// Assertion calls are a logged no-unwind boundary. Fatal kernel panic semantics
// are not emulated. Both failed and successful assertions can be compared.
#define assert(v) do { if (TEST_ASSERTIONS) trace(999, (v) ? 1 : 0); } while (0)
#define IODeleteData(p,t,n) trace(301, (n), sizeof(t))
struct Object {
    uint32_t id = 0;
    mutable uint32_t refs = 1;
    void retain() const { trace(90,id,refs); ++refs; }
    void release() const { trace(91,id,refs); --refs; }
};
struct RetainTag {};
static constexpr RetainTag OSRetain{};
template<class T> class OSSharedPtr {
    T *p = nullptr;
public:
    OSSharedPtr() = default;
    OSSharedPtr(const OSSharedPtr &other): p(other.p) { if(p) p->retain(); }
    ~OSSharedPtr() { if(p) p->release(); }
    OSSharedPtr &operator=(const OSSharedPtr &other) { reset(other.p,OSRetain); return *this; }
    void reset(T *v, RetainTag) { if(v) v->retain(); T *old=p; p=v; if(old) old->release(); }
    void reset() { T *old=p; p=nullptr; if(old) old->release(); }
    T *get() const { return p; }
    T *operator->() const { return p; }
    explicit operator bool() const { return p; }
    friend bool operator==(const T *v, const OSSharedPtr &s) { return v==s.p; }
};
struct Summary { uint64_t fLength; uint32_t fHighestPage; uint32_t fDirection; };
struct IOMDDMAMapArgs { void *fMapper; void *fCommand; uint64_t fAlloc, fAllocLength, fOffset; };
struct IODMACommandMapSegment { uint64_t a,b,c; };
struct IOMemoryDescriptor: Object {
    uint64_t length = 0, address = 0, actual = 0, preparation = 2;
    uint64_t pages[3] = {};
    IOReturn status[6] = {};
    uint32_t state=2, highest=0, direction=3;
    bool reserve_ok=true;
    virtual ~IOMemoryDescriptor() = default;
    virtual uint64_t getLength() { trace(1,id,length); return length; }
    virtual uint32_t getDirection() { trace(2,id,direction); return direction; }
    virtual IOReturn prepare(IODirection d=0) { trace(3,id,d); return status[0]; }
    virtual IOReturn complete(IODirection d=0) { trace(4,id,d); return status[1]; }
    virtual addr64_t getPhysicalSegment(IOByteCount off, IOByteCount *len, IOOptionBits opts) {
        trace(5,id,off,opts); if(len) *len=actual; return address;
    }
    virtual IOReturn setPurgeable(IOOptionBits n, IOOptionBits *old) { trace(6,id,n); if(old) *old=state; return status[2]; }
    virtual IOReturn setOwnership(task_t o, int tag, IOOptionBits opts) { trace(7,id,(uintptr_t)o,opts); trace(8,(uint32_t)tag); return status[3]; }
    virtual IOReturn getPageCounts(IOByteCount *r, IOByteCount *d, IOByteCount *s) { trace(9,id); *r=pages[0]; *d=pages[1]; *s=pages[2]; return status[4]; }
    virtual uint64_t getPreparationID() { trace(10,id,preparation); return preparation; }
    bool getKernelReserved() { trace(11,id,reserve_ok); return reserve_ok; }
    void setPreparationID() { trace(12,id); preparation=42; }
    virtual IOReturn dmaCommandOperation(uint32_t op, void *data, unsigned size) const {
        trace(20,id,op,size);
        if ((op & ~1u) == kIOMDGetCharacteristics) {
            auto s=static_cast<Summary *>(data); s->fLength=length; s->fHighestPage=highest; s->fDirection=direction;
            return status[5];
        }
        if (op == kIOMDDMAUnmap) {
            auto a=static_cast<IOMDDMAMapArgs *>(data); trace(21,a->fAlloc,a->fAllocLength,a->fOffset);
            trace(22,a->fMapper != nullptr,a->fCommand != nullptr);
            return status[5];
        }
        return status[5];
    }
    virtual IOReturn performOperation(uint32_t op, uint64_t offset, uint64_t len) { trace(23,id,op,offset); trace(24,len); return status[5]; }
};
struct IOMultiMemoryDescriptor: IOMemoryDescriptor {
    IOMemoryDescriptor **_descriptors = nullptr;
    uint32_t _descriptorsCount = 0;
    uint64_t _length = 0;
    IOReturn prepare(IODirection d=0) override;
    IOReturn complete(IODirection d=0) override;
    addr64_t getPhysicalSegment(IOByteCount, IOByteCount *, IOOptionBits) override;
    IOReturn setPurgeable(IOOptionBits,IOOptionBits *) override;
    IOReturn setOwnership(task_t,int,IOOptionBits) override;
    IOReturn getPageCounts(IOByteCount *,IOByteCount *,IOByteCount *) override;
    uint64_t getPreparationID() override;
};
struct IOSubMemoryDescriptor: IOMemoryDescriptor {
    IOMemoryDescriptor *_parent = nullptr;
    uint64_t _start=0, _length=0;
    addr64_t getPhysicalSegment(IOByteCount, IOByteCount *, IOOptionBits) override;
};
struct IOMapper: Object {};
struct IODMACommandInternal {
    Summary fMDSummary{};
    bool fCheckAddressing=false, fNewMD=false, fSetActiveNoMapper=false;
    OSSharedPtr<IOMemoryDescriptor> fCopyMD;
    uint64_t fPreparedOffset=0, fPreparedLength=0;
    bool fCursor=false, fLocalMapperAllocValid=false, fPrepared=false;
    uint64_t fLocalMapperAlloc=0, fLocalMapperAllocLength=0;
    IODMACommandMapSegment *fMapSegments=nullptr;
    uint32_t fMapSegmentsCount=0;
};
struct IODMACommand {
    IODMACommandInternal *reserved=nullptr;
    OSSharedPtr<IOMemoryDescriptor> fMemory;
    OSSharedPtr<IOMapper> fMapper;
    uint32_t fActive=0, fMappingOptions=0, fNumAddressBits=0;
    IOReturn prepare_status=0, walk_status=0;
    virtual ~IODMACommand() = default;
    virtual IOReturn setMemoryDescriptor(const IOMemoryDescriptor *,bool=true);
    virtual IOReturn clearMemoryDescriptor(bool=true);
    virtual IOReturn complete(bool=true,bool=true);
    virtual IOReturn prepare() { trace(30); ++fActive; reserved->fPrepared=true; return prepare_status; }
    IOReturn walkAll(uint32_t op) { trace(31,op); reserved->fCopyMD.reset(); return walk_status; }
};
struct OverrideDMACommand: IODMACommand {
    IOReturn complete(bool invalidate=true, bool sync=true) override {
        trace(37,invalidate,sync); return IODMACommand::complete(invalidate,sync);
    }
    IOReturn clearMemoryDescriptor(bool automatic=true) override {
        trace(36,automatic); return IODMACommand::clearMemoryDescriptor(automatic);
    }
    IOReturn prepare() override { trace(35); return IODMACommand::prepare(); }
};
#define super IOMemoryDescriptor

#define fMDSummary reserved->fMDSummary
