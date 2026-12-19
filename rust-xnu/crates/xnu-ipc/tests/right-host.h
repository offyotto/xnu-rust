/* Test-only lock/ref/SMR/service model; NOT native XNU layout or concurrency.
 * The optional deterministic scheduler models legal mock-space interleavings,
 * not live kernel timing, a vulnerability trigger, or weak-memory semantics. */
#include <assert.h>
#include <stdbool.h>
#include <stdint.h>
#include <stddef.h>
#include <stdlib.h>
#include <string.h>
#define XNU_KERNEL_PRIVATE 1
#define __improbable(x) (x)
typedef uint32_t mach_port_name_t, mach_port_index_t, mach_port_type_t;
typedef uint32_t mach_port_right_t, mach_port_urefs_t, mach_port_mscount_t;
typedef uint32_t ipc_entry_bits_t, ipc_port_request_index_t;
typedef uint16_t ipc_copyin_op_t;
typedef int32_t kern_return_t;
#define MACH_PORT_UREFS_MAX 0xffffu
#define IPC_COPYIN_REASON_NONE 0
#define IPC_COPYIN_KMSG_DESTINATION 1
#define KERN_SUCCESS 0
#define KERN_INVALID_NAME 15
#define KERN_INVALID_TASK 16
#define KERN_INVALID_RIGHT 17
#define KERN_INVALID_CAPABILITY 20
#define kGUARD_EXC_INVALID_NAME 11
#define kGUARD_EXC_DESTROY 12
#define MPG_FLAGS_MOD_REFS_PINNED_DESTROY 13
#define IE_NULL NULL
#define IS_NULL NULL
#define IP_NULL NULL
#define IPS_NULL NULL
#define IPC_OBJECT_NULL NULL
#define IP_VALID(p) ((p) != NULL)
struct port;
struct space;
struct entry;
typedef struct port *ipc_port_t, *ipc_object_t, *ipc_pset_t;
typedef struct space *ipc_space_t;
typedef struct entry *ipc_entry_t;
struct entry {
    uint64_t guard0;
    uint32_t ie_bits, ie_request;
    union { ipc_port_t ie_port; ipc_object_t ie_object; ipc_pset_t ie_pset; ipc_object_t volatile ie_volatile_object; };
    uint64_t hash_words, guard1;
};
struct table { uint64_t guard; uint32_t count; struct entry entries[8]; };
typedef struct table *ipc_entry_table_t;
struct space { uint64_t guard; ipc_entry_table_t is_table; uint32_t locked, hashed, modified, dealloc; };
struct port {
    uint64_t guard0;
    uint32_t id, locked, active, lockable, ip_srights, sorights, refs;
    bool ip_guarded;
    uint64_t ip_context;
    ipc_space_t receiver;
    uint32_t receiver_name, request_type;
    ipc_port_t request, nsnotify;
    uint32_t mscount, ns_kobj;
    uint64_t guard1;
};
typedef struct { ipc_port_t ns_notify; uint32_t ns_mscount; int32_t ns_is_kobject; } ipc_notify_nsenders_t;
struct fixture {
    struct table a, b;
    struct space space;
    struct port ports[4];
    uint32_t phase, loads, smr, event_count;
    uint64_t events[256];
    uint32_t out_bits, out_name, out_refs, out_entry, out_entry2, out_object;
    uint32_t scheduled, growth_at, mutation_at, mutation_kind;
    uint32_t growth_done, mutation_done, mutation_blocked, checkpoints;
    uint32_t first_table, second_table, original_bits;
};
static _Thread_local struct fixture *F;
static void event(uint32_t code, uint64_t a, uint64_t b) {
    assert(F->event_count + 3 <= 256);
    F->events[F->event_count++] = code;
    F->events[F->event_count++] = a;
    F->events[F->event_count++] = b;
}
static uint32_t port_id(ipc_port_t p) { return p ? p->id : 0; }
static uint32_t entry_id(ipc_entry_t e) {
    if (!e) return 0;
    for (uint32_t i=0;i<8;i++) { if (e==&F->a.entries[i]) return i+1; if (e==&F->b.entries[i]) return i+17; }
    abort();
}
/* Reader checkpoints: before A, after A, after object-read/barrier, after L,
 * after table reload, after SMR leave. G takes the space lock; M takes both
 * space and the original object lock. A blocked writer does not run through a
 * held reader lock. The retired table stays allocated until fixture teardown. */
static void schedule_step(uint32_t at) {
    if (!F->scheduled) return;
    F->checkpoints |= 1u << at;
    event(31, at, F->ports[0].locked);
    if (F->growth_at == at) {
        assert(!F->growth_done && !F->space.locked);
        F->space.locked = 1;
        assert(F->space.is_table == &F->a);
        F->b = F->a;
        F->b.count = 8;
        F->space.is_table = &F->b;
        F->growth_done = 1;
        event(32, F->smr, F->ports[0].locked);
        F->space.locked = 0;
    }
    if (F->mutation_at == at) {
        assert(!F->mutation_done && !F->mutation_blocked);
        if (F->space.locked || F->ports[0].locked) {
            F->mutation_blocked = 1;
            event(33, at, F->ports[0].locked);
            return;
        }
        F->space.locked = 1;
        F->ports[0].locked = 1;
        ipc_entry_t e = &F->space.is_table->entries[1];
        assert(e->ie_object == &F->ports[0] && e->ie_request == 0);
        switch (F->mutation_kind) {
        case 1: /* Add a user reference, no additional object reference. */
            e->ie_bits += 1;
            break;
        case 2: /* Remove this mock entry, consuming its send/object reference. */
            e->ie_bits &= IE_BITS_GEN_MASK | IE_BITS_ROLL_MASK;
            e->ie_object = NULL;
            assert(F->ports[0].ip_srights && F->ports[0].refs);
            F->ports[0].ip_srights--;
            F->ports[0].refs--;
            break;
        case 3: /* Abstract remove/recreate with same object, different generation. */
            e->ie_bits ^= 0x04000000;
            break;
        default: abort();
        }
        F->mutation_done = 1;
        event(34, F->mutation_kind, e->ie_bits);
        F->ports[0].locked = 0;
        F->space.locked = 0;
    }
}
static void smr_ipc_enter(void) { assert(F->smr++ == 0); event(1,0,0); }
static void smr_ipc_leave(void) { assert(F->smr-- == 1); event(2,0,0); schedule_step(5); }
static ipc_entry_table_t host_table(ipc_entry_table_t *p) {
    assert(F->smr);
    if (F->loads == 0) schedule_step(0);
    ipc_entry_table_t captured = *p;
    F->loads++; event(3,F->loads,0);
    if (F->scheduled) {
        uint32_t id = captured == &F->a ? 1 : captured == &F->b ? 2 : 0;
        if (F->loads == 1) { F->first_table = id; schedule_step(1); }
        else { F->second_table = id; schedule_step(4); }
    }
    return captured;
}
#define smr_entered_load(p) host_table(p)
static ipc_entry_t ipc_entry_table_get(ipc_entry_table_t t, uint32_t i) { return i<t->count ? &t->entries[i] : NULL; }
static ipc_entry_t ipc_entry_table_get_nocheck(ipc_entry_table_t t, uint32_t i) { assert(i<t->count); return &t->entries[i]; }
static void os_atomic_barrier_before_lock_acquire(void) { event(4,0,0); schedule_step(2); }
static bool io_lock_allow_invalid(ipc_object_t p) {
    event(5,p->id,0); if (!p->lockable) return false;
    assert(!p->locked); p->locked=1;
    schedule_step(3);
    /* Scheduled legitimate transition between hazardous load and object lock. */
    if (F->phase == 1) { F->b=F->a; F->space.is_table=&F->b; }
    if (F->phase == 2) { F->space.is_table=NULL; }
    if (F->phase == 3) { F->b=F->a; F->b.entries[1].ie_object=&F->ports[1]; F->space.is_table=&F->b; }
    if (F->phase == 4) { F->b=F->a; F->b.entries[1].ie_bits ^= 0x04000000; F->space.is_table=&F->b; }
    if (F->phase == 5) { F->b=F->a; F->b.entries[1].ie_bits &= ~IE_BITS_TYPE_MASK; F->b.entries[1].ie_object=NULL; F->space.is_table=&F->b; }
    return true;
}
static void io_unlock(ipc_object_t p) { assert(p->locked); p->locked=0; event(6,p->id,0); }
static void is_write_lock(ipc_space_t s) { assert(!s->locked); s->locked=1; event(7,0,0); }
static void is_write_unlock(ipc_space_t s) { assert(s->locked); s->locked=0; event(8,0,0); }
static bool is_active(ipc_space_t s) { return s->is_table != NULL; }
static ipc_entry_t ipc_entry_lookup(ipc_space_t s, uint32_t n) {
    assert(s->locked && is_active(s)); event(9,n,0);
    uint32_t i=MACH_PORT_INDEX(n); if (!i || i>=s->is_table->count) return NULL;
    ipc_entry_t e=&s->is_table->entries[i];
    return IE_BITS_GEN(e->ie_bits)==MACH_PORT_GEN(n) && IE_BITS_TYPE(e->ie_bits) ? e : NULL;
}
static void ip_mq_lock(ipc_port_t p) { assert(!p->locked); p->locked=1; event(10,p->id,0); }
static void ip_mq_unlock(ipc_port_t p) { assert(p->locked); p->locked=0; event(11,p->id,0); }
static bool ip_active(ipc_port_t p) { return p->active; }
static void require_ip_active(ipc_port_t p) { assert(p->active); }
static void ip_mq_lock_held(ipc_port_t p) { assert(p->locked); }
static bool ip_in_space(ipc_port_t p, ipc_space_t s) { return p->active && p->receiver==s; }
static uint32_t ip_get_receiver_name(ipc_port_t p) { return p->receiver_name; }
static ipc_object_t ip_to_object(ipc_port_t p) { return p; }
static ipc_object_t ips_to_object(ipc_pset_t p) { return p; }
static bool ipc_hash_lookup(ipc_space_t s, ipc_object_t p, uint32_t *name, ipc_entry_t *entry) {
    assert(s->locked && p->locked); event(12,p->id,0);
    if (!s->hashed) return false;
    *entry=&s->is_table->entries[1]; *name=MACH_PORT_MAKE(1, IE_BITS_GEN((*entry)->ie_bits)); return true;
}
static void ipc_hash_delete(ipc_space_t s, ipc_object_t p, uint32_t n, ipc_entry_t e) {
    assert(s->locked && p->locked && s->hashed && e->ie_object==p); s->hashed--; event(13,n,p->id);
}
static ipc_port_t ipc_port_request_cancel(ipc_port_t p, uint32_t n, uint32_t r) {
    assert(p->locked && p->active && r); ipc_port_t v=p->request; p->request=NULL; event(14,n,r); return v;
}
static uint32_t ipc_port_request_type(ipc_port_t p, uint32_t n, uint32_t r) {
    assert(p->locked && r); event(15,n,r); return p->request_type;
}
static uint32_t ip_srights_dec(ipc_port_t p) { assert(p->locked && p->ip_srights); event(16,p->id,p->ip_srights); return --p->ip_srights; }
static void ip_sorights_dec(ipc_port_t p) { assert(p->locked && p->sorights); event(17,p->id,p->sorights); p->sorights--; }
static void ipc_entry_modified(ipc_space_t s,uint32_t n,ipc_entry_t e) { assert(s->locked); s->modified++; event(18,n,e->ie_bits); }
static void ipc_entry_dealloc(ipc_space_t s,ipc_object_t p,uint32_t n,ipc_entry_t e) {
    assert(s->locked && (!p || p->locked)); assert(e->ie_request==0); assert(e->ie_object==p);
    s->dealloc++; e->ie_bits &= IE_BITS_GEN_MASK|IE_BITS_ROLL_MASK; e->ie_object=NULL; event(19,n,port_id(p));
}
static void ips_mq_lock(ipc_pset_t p) { assert(!p->locked); p->locked=1; event(20,p->id,0); }
static bool ips_active(ipc_pset_t p) { return p->active; }
static void ipc_pset_destroy(ipc_space_t s,ipc_pset_t p) { (void)s; assert(p->locked && p->refs); p->locked=0;p->refs--;p->active=0;event(21,p->id,0); }
static void ipc_port_destroy(ipc_port_t p) { assert(p->locked && p->refs);p->locked=0;p->refs--;p->active=0;p->receiver=NULL;p->receiver_name=0;event(22,p->id,0); }
static void ipc_notify_send_once_and_unlock(ipc_port_t p) { assert(p->locked && p->sorights && p->refs);p->locked=0;p->sorights--;p->refs--;event(23,p->id,0); }
static void ip_release(ipc_port_t p) { assert(p->refs);p->refs--;event(24,p->id,0); }
static ipc_notify_nsenders_t ipc_notify_no_senders_prepare(ipc_port_t p) {
    assert(p->locked);event(25,p->id,p->mscount);
    ipc_notify_nsenders_t req={p->nsnotify,p->mscount,(int32_t)p->ns_kobj};
    p->nsnotify=NULL;return req;
}
static void ipc_notify_no_senders_emit(ipc_notify_nsenders_t n) {
    event(26,port_id(n.ns_notify),((uint64_t)n.ns_mscount<<32)|(uint32_t)n.ns_is_kobject);
    if(n.ns_notify) { assert(n.ns_notify->refs); n.ns_notify->refs--; }
}
static void ipc_notify_port_deleted(ipc_port_t p,uint32_t n) { assert(p->refs && p->sorights);p->refs--;p->sorights--;event(27,p->id,n); }
static void mach_port_guard_exception(uint32_t n,uint64_t guard,uint32_t r) { event(28,n,guard);event(29,r,0); }
static void mach_port_guard_exception_pinned(ipc_space_t s,uint32_t n,uint32_t r) { assert(!s->locked);event(30,n,r); }
#define ipc_unreachable(message) do { (void)(message); abort(); } while(0)
