/* Native-layout/service model only; all tested entry control flow is extracted. */
#include <stdint.h>
#include <stdbool.h>
#include <stddef.h>
#include <string.h>
#include <stdlib.h>
#include <setjmp.h>
#define __private_extern__
#define UNAGE_THRESHHOLD 25
#define UNAGE_DIRTYTHRESHHOLD 6
#define VBAD 8
#define PVFS 20
#define PCATCH 0x100
#define LCK_MTX_ASSERT_OWNED 1
#define os_add_overflow(a,b,p) __builtin_add_overflow((a),(b),(p))
#define os_atomic_load(p, order) (*(p))
typedef int errno_t;
struct mount { int unmounting; };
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
    int ubc, tty, holdcount, onlist;
};
typedef struct vnode *vnode_t;
typedef void *vfs_context_t;
struct transition {
    uint32_t lflag, vid;
    int32_t iocount, usecount;
    uint32_t deadfs, owner;
    int32_t error;
    uint32_t mounted, unmounting, tty, references, flag;
};
struct scenario {
    uint32_t operation, vid, vflags;
    int32_t iocount, usecount, writecount;
    uint32_t lflag, flag, vnodeid, references, deadtype, nulldata;
    uint32_t owner, mounted, unmounting, tty, ubc;
    uint32_t sleeps, inactives;
    int32_t reclaim_iocount;
    struct transition after_sleep[3], after_inactive[3];
};
struct snapshot {
    int32_t result, panic, iocount, usecount;
    uint32_t lflag, flag, vid, references;
    int32_t locked, holds, onlist;
    uint32_t events, sleeps, inactives;
    uint64_t trace[160];
};
static struct scenario input;
static struct snapshot output;
static struct vnode node;
static struct mount mount;
static jmp_buf escape;
static void record(uint32_t event, uint32_t value) {
    if (output.events == 160) abort();
    output.trace[output.events++] = ((uint64_t)event << 32) | value;
}
static void require_lock(void) { if (!node.v_lock) abort(); }
static void record_panic(const char *format, ...) {
    if (strstr(format, "overflow")) output.panic = 1;
    else if (strstr(format, "vnode_put")) output.panic = 2;
    else if (strstr(format, "dropiocount")) output.panic = 3;
    else output.panic = 4;
    record(90, output.panic);
    /* Only original C entry guards or post-Rust returned invariant signals
     * reach here. Never longjmp/unwind across an active Rust stack frame. */
    longjmp(escape, 1);
}
#define panic(...) record_panic(__VA_ARGS__)
static void vnode_lock_spin(vnode_t vp) {
    if (vp->v_lock) abort(); vp->v_lock = 1; record(1, 0);
}
static void vnode_lock_convert(vnode_t vp) { (void)vp; require_lock(); record(2, 0); }
static void vnode_unlock(vnode_t vp) { require_lock(); vp->v_lock = 0; record(3, 0); }
static void vnode_hold(vnode_t vp) { require_lock(); vp->holdcount++; record(4, 0); }
static vnode_t vnode_drop_and_unlock(vnode_t vp) {
    require_lock(); vp->holdcount--; vp->v_lock = 0; record(5, 0); return vp;
}
static vfs_context_t vfs_context_current(void) { record(6, 0); return (void *)(uintptr_t)3; }
static void lck_mtx_assert(int *lock, int expected) {
    if (*lock != 1 || expected != 1) abort(); record(7, 0);
}
static void *current_thread(void) { require_lock(); record(8, 0); return (void *)(uintptr_t)2; }
static int vfs_isunmount(struct mount *mp) { require_lock(); record(9, 0); return mp->unmounting; }
static int vnode_istty(vnode_t vp) { require_lock(); record(10, 0); return vp->tty; }
static void transition(const struct transition *t) {
    node.v_lflag = (uint16_t)t->lflag; node.v_id = t->vid;
    node.v_iocount = t->iocount; node.v_usecount = t->usecount;
    node.v_type = t->deadfs ? VBAD : 1;
    node.v_data = t->deadfs ? NULL : (void *)(uintptr_t)4;
    node.v_owner = (void *)(uintptr_t)(t->owner ? 2 : 1);
    node.v_mount = t->mounted ? &mount : NULL; mount.unmounting = t->unmounting;
    node.tty = t->tty; node.v_references = (uint8_t)t->references; node.v_flag = t->flag;
}
static int msleep(void *channel, int *lock, int priority, const char *message, void *timeout) {
    require_lock();
    if (lock != &node.v_lock || timeout != NULL) abort();
    if (channel == &node.v_lflag) {
        if (strcmp(message, "vnode getiocount")) abort();
        record(11, priority);
    } else {
        if (channel != &node.v_iocount || strcmp(message, "vnode_getiocount")) abort();
        record(12, priority);
    }
    record(31, node.v_lflag);
    if (output.sleeps >= input.sleeps || output.sleeps >= 3) abort();
    const struct transition *t = &input.after_sleep[output.sleeps++];
    node.v_lock = 0; transition(t); node.v_lock = 1;
    return t->error;
}
static void wakeup(void *channel) { require_lock(); if (channel != &node.v_iocount) abort(); record(13, node.v_iocount); }
static void record_vp(vnode_t vp, int delta) {
    require_lock(); record(14, (uint32_t)delta); record(32, vp->v_iocount);
}
static void vnode_list_remove(vnode_t vp) { require_lock(); record(15, vp->v_references); vp->onlist = 0; }
#define UBCINFOEXISTS(vp) ((vp)->ubc)
static void ubc_cs_free_and_vnode_unlock(vnode_t vp) { require_lock(); vp->v_lock = 0; record(16, 0); }
static int VNOP_INACTIVE(vnode_t vp, vfs_context_t ctx) {
    if (vp->v_lock || ctx != (void *)(uintptr_t)3) abort();
    record(17, vp->v_lflag);
    if (output.inactives >= input.inactives || output.inactives >= 3) abort();
    transition(&input.after_inactive[output.inactives++]);
    return 77; /* Deliberately ignored by the original API. */
}
static void vnode_reclaim_internal(vnode_t vp, int locked, int reuse, int flags) {
    require_lock(); if (locked != 1 || reuse != 1 || flags != 0) abort(); record(18, 0);
    vp->v_lflag = (uint16_t)((vp->v_lflag | VL_DEAD) & ~(VL_MARKTERM | VL_TERMINATE));
    vp->v_type = VBAD; vp->v_data = NULL;
    if (input.reclaim_iocount >= 0) vp->v_iocount = input.reclaim_iocount;
}
static void vnode_async_list_add(vnode_t vp) { require_lock(); record(19, 0); vp->onlist = 2; }
static void vnode_list_add(vnode_t vp) { require_lock(); record(20, 0); vp->onlist = 1; }
