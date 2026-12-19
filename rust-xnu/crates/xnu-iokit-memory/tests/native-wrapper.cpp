#undef fMDSummary
static uint64_t next(uint64_t &x) {
    x += UINT64_C(0x9e3779b97f4a7c15); uint64_t z=x;
    z=(z^(z>>30))*UINT64_C(0xbf58476d1ce4e5b9); z=(z^(z>>27))*UINT64_C(0x94d049bb133111eb);
    return z^(z>>31);
}
static uint64_t value(uint64_t &x) {
    uint64_t v=next(x);
    switch(v&7) { case 0:return 0; case 1:return 1; case 2:return UINT64_MAX; case 3:return UINT64_C(1)<<63;
    case 4:return (UINT64_C(1)<<TEST_PAGE_SHIFT)-1; case 5:return (UINT64_C(1)<<TEST_PAGE_SHIFT); default:return v; }
}
static IOReturn status(uint64_t &x) { auto v=next(x); return (v&3) ? 0 : (IOReturn)(0xe0000000 | (v&255)); }
extern "C" void NATIVE_RUN(uint64_t seed, uint32_t mode, NativeResult *result) {
    memset(result,0,sizeof(*result));
    events=nullptr;
    IOMemoryDescriptor child[5]; IOMemoryDescriptor *ptrs[5];
    for(unsigned i=0;i<5;i++) {
        ptrs[i]=&child[i]; child[i].id=i+1; child[i].length=next(seed)%8193;
        child[i].address=value(seed); child[i].actual=value(seed); child[i].preparation=next(seed)%5;
        child[i].state=next(seed)%6; child[i].highest=(next(seed)&1) ? (uint32_t)next(seed) : 0;
        child[i].direction=next(seed)%4;
        for(auto &v:child[i].pages) v=value(seed);
        for(auto &v:child[i].status) v=status(seed);
    }
    uint64_t flags=next(seed), a=value(seed), b=value(seed), c=value(seed);
    IOMultiMemoryDescriptor multi; multi.id=6; multi._descriptors=ptrs;
    multi._descriptorsCount=flags%6; multi.direction=(flags>>3)&3; multi.reserve_ok=(flags>>5)&1;
    for(unsigned i=0;i<multi._descriptorsCount;i++) multi._length+=child[i].length;
    uint64_t offset=next(seed)%(multi._length+1);
    auto direction=(flags>>7)&3; uint32_t opts=(uint32_t)next(seed), old=0xdeadbeef;
    iokit_iomd_setownership_enabled=(flags>>9)&1;
    IOSubMemoryDescriptor sub; sub._parent=&child[0]; sub._start=value(seed); sub._length=next(seed)%16385;
    uint64_t suboffset=next(seed)%(sub._length+1);
    IOMapper mapper; mapper.id=8;
    IODMACommandInternal state; OverrideDMACommand cmd; cmd.reserved=&state;
    IODMACommandMapSegment segments[3];
    cmd.fActive=(flags>>10)%4; cmd.fMappingOptions=(flags>>12)&3;
    const uint32_t bits[]={0,TEST_PAGE_SHIFT,TEST_PAGE_SHIFT+1,32,40,63,64};
    cmd.fNumAddressBits=bits[(flags>>14)%7];
    if ((flags>>17)&1) cmd.fMemory.reset(&child[0],OSRetain);
    if ((flags>>18)&1) cmd.fMapper.reset(&mapper,OSRetain);
    if ((flags>>19)&1) state.fCopyMD.reset(&child[1],OSRetain);
    state.fSetActiveNoMapper=(flags>>20)&1; state.fCursor=(flags>>21)&1;
    state.fLocalMapperAllocValid=(flags>>22)&1; state.fPrepared=(flags>>23)&1;
    state.fPreparedOffset=value(seed); state.fPreparedLength=value(seed);
    state.fLocalMapperAlloc=value(seed); state.fLocalMapperAllocLength=value(seed);
    if ((flags>>24)&1) { state.fMapSegments=segments; state.fMapSegmentsCount=3; }
    cmd.prepare_status=status(seed); cmd.walk_status=status(seed);
    // Memory/copy validity is required for flush/unmap; do not create invalid
    // native states merely to make the tests exercise null dereferences.
    if (!cmd.fMemory && !state.fCopyMD && mode>=8) cmd.fMemory.reset(&child[0],OSRetain);
    const IOMemoryDescriptor *incoming=((flags>>25)%3==0) ? nullptr : ptrs[(flags>>25)%3==1?0:2];
    bool flag1=(flags>>27)&1, flag2=(flags>>28)&1;
    uint64_t *oa=(flags>>29)&1?&a:nullptr;
    uint64_t *ob=(flags>>30)&1?&b:nullptr;
    uint64_t *oc=(flags>>31)&1?&c:nullptr;
    if ((flags>>32)&1) { ob=oa; oc=oa; } // Aliased optional outputs are legal.
    events=result;
    switch(mode) {
    case 0: result->out[0]=(uint32_t)multi.prepare(direction); break;
    case 1: result->out[0]=(uint32_t)multi.complete(direction); break;
    case 2: result->out[0]=multi.getPhysicalSegment(offset,oa,opts); break;
    case 3: result->out[0]=(uint32_t)multi.setPurgeable(opts,flag1?&old:nullptr); break;
    case 4: result->out[0]=(uint32_t)multi.setOwnership((void*)(uintptr_t)0x1234,(int)opts,(uint32_t)a); break;
    case 5: result->out[0]=(uint32_t)multi.getPageCounts(oa,ob,oc); break;
    case 6: result->out[0]=multi.getPreparationID(); break;
    case 7: result->out[0]=sub.getPhysicalSegment(suboffset,oa,opts); break;
    case 8: result->out[0]=(uint32_t)cmd.setMemoryDescriptor(incoming,flag1); break;
    case 9: result->out[0]=(uint32_t)cmd.clearMemoryDescriptor(flag1); break;
    case 10: result->out[0]=(uint32_t)cmd.complete(flag1,flag2); break;
    case 12:
        result->out[30]=(uint32_t)multi.prepare(direction);
        if (result->out[30]) break;
        result->out[31]=(uint32_t)cmd.setMemoryDescriptor(&multi,true);
        result->out[32]=(uint32_t)cmd.complete(flag1,flag2);
        result->out[33]=(uint32_t)cmd.clearMemoryDescriptor(true);
        result->out[34]=(uint32_t)multi.complete(direction);
        break;
    case 11:
        result->out[0]=(uint32_t)cmd.setMemoryDescriptor(incoming,flag1);
        result->out[1]=(uint32_t)cmd.complete(flag1,flag2);
        result->out[2]=(uint32_t)cmd.clearMemoryDescriptor(flag2);
        break;
    default: __builtin_trap();
    }
    result->out[3]=a; result->out[4]=b; result->out[5]=c; result->out[6]=old;
    result->out[7]=cmd.fActive; result->out[8]=cmd.fMemory?cmd.fMemory->id:0;
    result->out[9]=state.fCheckAddressing; result->out[10]=state.fNewMD;
    result->out[11]=state.fSetActiveNoMapper; result->out[12]=state.fPrepared;
    result->out[13]=state.fLocalMapperAlloc; result->out[14]=state.fLocalMapperAllocLength;
    result->out[15]=state.fLocalMapperAllocValid; result->out[16]=state.fMapSegments!=nullptr;
    result->out[17]=state.fMapSegmentsCount; result->out[18]=state.fCopyMD?state.fCopyMD->id:0;
    result->out[19]=state.fMDSummary.fLength; result->out[20]=state.fMDSummary.fHighestPage;
    result->out[21]=state.fMDSummary.fDirection;
    result->out[22]=multi.preparation;
    for(unsigned i=0;i<5;i++) result->out[23+i]=child[i].refs;
    // Do not mix fixture teardown into a production call's observable trace.
    events=nullptr;
}
