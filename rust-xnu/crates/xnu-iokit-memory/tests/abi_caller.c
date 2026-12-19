/* Freestanding C/C++ callers of every private export; no Apple layout model. */
#include "xnu_iokit_memory.h"
#if XNU_RUST_IOKIT_MEMORY
#ifdef __cplusplus
#define CHECK static_assert
extern "C" {
#else
#define CHECK _Static_assert
#endif
CHECK(sizeof(xnu_iokit_multi_ops) == 8 * sizeof(void *), "multi layout");
CHECK(sizeof(xnu_iokit_dma_set_ops) == 6 * sizeof(void *), "set layout");
CHECK(sizeof(xnu_iokit_dma_clear_ops) == 4 * sizeof(void *), "clear layout");
CHECK(sizeof(xnu_iokit_dma_complete_ops) == 10 * sizeof(void *), "complete layout");
struct Context { uint32_t active, memory, calls, mapped; };
static int32_t prepare(void *c, uint32_t i, uint32_t d) { ((struct Context *)c)->calls += d; return i == 2 ? -7 : 0; }
static int32_t complete(void *c, uint32_t i, uint32_t d) { ((struct Context *)c)->calls += i + d; return 0; }
static uint64_t length(void *c, uint32_t i) { (void)c; return i + 7; }
static uint64_t segment(void *c, uint32_t i, uint64_t off, uint64_t *len, uint32_t opts) {
    (void)c; (void)opts; if (len) *len = 99; return 0x1000 + i * 0x100 + off;
}
static int32_t purge(void *c, uint32_t i, uint32_t state, uint32_t *old) { (void)c; (void)state; *old = i ? 4 : 3; return 0; }
static int32_t owner(void *c, uint32_t i, void *o, int32_t tag, uint32_t opts) { (void)c; (void)i; (void)o; return tag == -1 && opts == 3 ? 0 : -1; }
static int32_t pages(void *c, uint32_t i, uint64_t *r, uint64_t *d, uint64_t *s) { (void)c; *r=i+1; *d=i+2; *s=i+3; return 0; }
static uint64_t preparation(void *c, uint32_t i) { (void)c; return i ? 1 : 42; }
static uint64_t subseg(void *c, uint64_t off, uint64_t *len, uint32_t opts) { return segment(c,0,off,len,opts); }
static uint32_t active(void *c) { return ((struct Context *)c)->active; }
static uint32_t decrement(void *c) { return --((struct Context *)c)->active; }
static void capture(void *c) { ((struct Context *)c)->calls++; }
static uint32_t yes(void *c) { (void)c; return 1; }
static uint32_t no(void *c) { (void)c; return 0; }
static void flush(void *c) { ((struct Context *)c)->calls+=2; }
static int32_t walk(void *c, uint32_t op) { ((struct Context *)c)->calls+=op; return -8; }
static uint32_t mapped(void *c) { return ((struct Context *)c)->mapped; }
static int32_t unmap(void *c) { ((struct Context *)c)->mapped=0; return -9; }
static void finish(void *c) { ((struct Context *)c)->calls+=4; }
static const xnu_iokit_dma_complete_ops dc = { active, decrement, capture, yes, flush, no, walk, mapped, unmap, finish };
static int32_t done(void *c) { return xnu_iokit_dma_complete(c,1,1,&dc); }
static uint32_t has_memory(void *c) { return ((struct Context *)c)->memory; }
static void release(void *c) { ((struct Context *)c)->memory=0; }
static const xnu_iokit_dma_clear_ops clear_ops = { active, has_memory, done, release };
static int32_t clear(void *c) { return xnu_iokit_dma_clear(c,1,&clear_ops); }
static const void *memory(void *c) { return ((struct Context *)c)->memory ? c : (const void *)0; }
static int32_t install(void *c, const void *m) { (void)m; ((struct Context *)c)->memory=1; return 0; }
static int32_t prep(void *c) { ((struct Context *)c)->active++; return -10; }
static const xnu_iokit_dma_set_ops set_ops = { memory, active, done, clear, install, prep };
static const xnu_iokit_multi_ops multi = { prepare, complete, length, segment, purge, owner, pages, preparation };
uint32_t xnu29_abi_caller(uint64_t ignored) {
    (void)ignored;
    struct Context c = {0,0,0,0};
    uint32_t errors=0, old=0; uint64_t len=0,r=0,d=0,s=0;
    if (xnu_iokit_multi_prepare(&c,3,1,&multi)!=-7 || c.calls!=6) errors|=1;
    if (xnu_iokit_multi_complete(&c,2,3,&multi)!=0 || c.calls!=13) errors|=2;
    if (xnu_iokit_multi_segment(&c,2,7,&len,0,&multi)!=0x1100 || len!=99) errors|=4;
    if (xnu_iokit_multi_purgeable(&c,2,2,&old,&multi)!=0 || old!=4) errors|=8;
    if (xnu_iokit_multi_ownership(&c,2,0,-1,3,&multi)!=0) errors|=16;
    if (xnu_iokit_multi_page_counts(&c,2,&r,&d,&s,&multi)!=0 || r!=3 || d!=5 || s!=7) errors|=32;
    if (xnu_iokit_multi_preparation(&c,2,&multi)!=1) errors|=64;
    if (xnu_iokit_sub_segment(&c,100,8,3,&len,0,subseg)!=0x1067 || len!=5) errors|=128;
    if (xnu_iokit_dma_set(&c,&c,1,&set_ops)!=-10 || c.memory || c.active) errors|=256;
    c.active=1; c.memory=1;
    if (xnu_iokit_dma_clear(&c,1,&clear_ops)!=0 || c.active || c.memory) errors|=512;
    c.active=1; c.mapped=1;
    if (xnu_iokit_dma_complete(&c,1,1,&dc)!=-9 || c.mapped || c.active) errors|=1024;
    return errors;
}
#ifdef __cplusplus
}
#endif
#endif
