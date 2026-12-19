/* Test-only adapter: actual pinned source is included unchanged. No malformed
 * requests or unsupported count/radix values are sent to the original C. */
#include <sys/param.h>
#include "bsd/dev/dtrace/blist.c"
_Static_assert(sizeof(daddr_t) == 4, "Darwin daddr_t width");
_Static_assert(sizeof(blmeta_t) == 8, "metadata ABI");
_Static_assert(offsetof(blmeta_t,bm_bighint) == 4, "metadata ABI");
_Static_assert(BLIST_BMAP_RADIX == 32, "bitmap profile");

_Noreturn void oracle_panic(const char *message, ...) {
    va_list args; va_start(args,message); vfprintf(stderr,message,args); va_end(args);
    abort();
}
void *oracle_create(uint32_t blocks) { return blist_create((daddr_t)blocks); }
void oracle_destroy(void *list) { blist_destroy(list); }
int32_t oracle_allocate(void *list,uint32_t count) { return blist_alloc(list,(daddr_t)count); }
void oracle_free(void *list,uint32_t start,uint32_t count) { blist_free(list,(daddr_t)start,(daddr_t)count); }
void *oracle_resize(void *list,uint32_t count,int freenew) {
    blist_t value=list; blist_resize(&value,(daddr_t)count,freenew); return value;
}
uint32_t oracle_stat(void *list,int which) {
    blist_t l=list;
    switch(which) {
    case 0: return (uint32_t)l->bl_blocks;
    case 1: return (uint32_t)l->bl_radix;
    case 2: return (uint32_t)l->bl_skip;
    case 3: return (uint32_t)l->bl_rootblks;
    case 4: return (uint32_t)l->bl_free;
    default: abort();
    }
}
uint32_t oracle_value(void *list,size_t index) {
    blist_t l=list; assert(index < (size_t)l->bl_rootblks); return l->bl_root[index].u.bmu_bitmap;
}
int32_t oracle_hint(void *list,size_t index) {
    blist_t l=list; assert(index < (size_t)l->bl_rootblks); return l->bl_root[index].bm_bighint;
}

/* Complete vmem ID-allocation consumer bodies, mechanically extracted by the
 * build script. These unused compatibility inputs are exactly the original
 * constrained values, not substitutes for a general vmem implementation. */
typedef struct vmem vmem_t;
#define ASSERT assert
#define MIN(a,b) ((a)<(b)?(a):(b))
#define VMC_IDENTIFIER 0x00040000
#include "vmem-source.h"
void *oracle_ids_create(uint32_t blocks,uint32_t base) {
    return vmem_create("oracle",(void *)(uintptr_t)base,blocks,1,NULL,NULL,NULL,0,VMC_IDENTIFIER);
}
void oracle_ids_destroy(void *ids) {vmem_destroy(ids);}
uint32_t oracle_ids_allocate(void *ids,uint32_t count) {
    return (uint32_t)(uintptr_t)vmem_alloc(ids,count,0);
}
void oracle_ids_free(void *ids,uint32_t first,uint32_t count) {
    vmem_free(ids,(void *)(uintptr_t)first,count);
}
void *oracle_ids_list(void *ids) {return ((struct blist_hdl *)ids)->blist;}

/* Capture the unchanged BLIST_DEBUG traversal through a bounded host writer. */
static _Thread_local char *print_buffer;
static _Thread_local size_t print_capacity,print_length;
static int oracle_printf(const char *format,...) {
    va_list args; va_start(args,format);
    size_t remaining=print_length<print_capacity ? print_capacity-print_length : 0;
    char *dest=remaining ? print_buffer+print_length : NULL;
    int n=vsnprintf(dest,remaining,format,args);
    va_end(args);
    if(n<0)abort();
    print_length+=(size_t)n;
    return n;
}
#define printf oracle_printf
#include "debug-source.h"
#undef printf
size_t oracle_print(void *list,char *buffer,size_t capacity) {
    blist_t bl=list;print_buffer=buffer;print_capacity=capacity;print_length=0;
    oracle_printf("BLIST {\n");
    blst_radix_print(bl->bl_root,0,bl->bl_radix,bl->bl_skip,4);
    oracle_printf("}\n");
    return print_length;
}
