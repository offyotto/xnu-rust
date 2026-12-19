/* Target declaration shim, NOT the native vnode or mutex ABI. Only private
 * bridge scalars/function-pointer ABI and actual extracted entry codegen are
 * checked. Full vfs_subr.c SDK/KDK compilation remains a separate open gate. */
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#define __private_extern__
#define UNAGE_THRESHHOLD 25
#define UNAGE_DIRTYTHRESHHOLD 6
#define VBAD 8
#define PVFS 20
#define PCATCH 0x100
#define LCK_MTX_ASSERT_OWNED 1
#define os_add_overflow(a,b,p) __builtin_add_overflow((a),(b),(p))
#define os_atomic_load(p, order) __atomic_load_n((p), __ATOMIC_RELAXED)
typedef int errno_t;
struct mount;
struct vnode {
    int v_lock;
    uint32_t v_flag;
    uint16_t v_lflag;
    uint8_t v_references;
    uint8_t v_type;
    int32_t v_iocount, v_usecount, v_writecount;
    uint32_t v_id;
    void *v_owner, *v_data;
    struct mount *v_mount;
    int ubc;
};
typedef struct vnode *vnode_t;
typedef void *vfs_context_t;
extern void panic(const char *, ...) __attribute__((noreturn));
extern void vnode_lock_spin(vnode_t);
extern void vnode_lock_convert(vnode_t);
extern void vnode_unlock(vnode_t);
extern void vnode_hold(vnode_t);
extern vnode_t vnode_drop_and_unlock(vnode_t);
extern vfs_context_t vfs_context_current(void);
extern void lck_mtx_assert(int *, int);
extern void *current_thread(void);
extern int vfs_isunmount(struct mount *);
extern int vnode_istty(vnode_t);
extern int msleep(void *, int *, int, const char *, void *);
extern void wakeup(void *);
extern void record_vp(vnode_t, int);
extern void vnode_list_remove(vnode_t);
#define UBCINFOEXISTS(vp) ((vp)->ubc)
extern void ubc_cs_free_and_vnode_unlock(vnode_t);
extern int VNOP_INACTIVE(vnode_t, vfs_context_t);
extern void vnode_reclaim_internal(vnode_t, int, int, int);
extern void vnode_async_list_add(vnode_t);
extern void vnode_list_add(vnode_t);
static void vnode_dropiocount(vnode_t);
int vnode_get_locked(vnode_t);
errno_t vnode_getiocount(vnode_t, unsigned int, int);
