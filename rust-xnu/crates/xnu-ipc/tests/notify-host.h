/* Test-only opaque port/policy/MIG ownership model, not native layout. */
#include <assert.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
typedef uint32_t mach_port_name_t, mach_port_mscount_t, ipc_object_type_t;
typedef int32_t boolean_t;
struct port;
typedef struct port *ipc_port_t;
struct port {
    uint64_t guard0;
    uint32_t id, active, locked, kind, refs, sonce;
    bool kernel_space, full;
    struct port *ip_nsrequest;
    uint32_t ip_mscount;
    uint64_t ip_reply_context, guard1;
};
typedef struct { ipc_port_t ns_notify; uint32_t ns_mscount; int32_t ns_is_kobject; } ipc_notify_nsenders_t;
struct policy { bool pol_notif_no_senders; void (*pol_kobject_no_senders)(ipc_port_t,uint32_t); };
struct fixture { struct port p[2]; struct policy policy; uint32_t flags, events_count; uint64_t events[128]; uint32_t token_port, token_count; int32_t token_kind, send_result; };
static _Thread_local struct fixture *F;
#define IP_NULL NULL
#define ipc_space_kernel 42
#define ipc_release_assert(x) assert(x)
static void event(uint32_t op,uint64_t a,uint64_t b) { assert(F->events_count+3<=128);F->events[F->events_count++]=op;F->events[F->events_count++]=a;F->events[F->events_count++]=b; }
static bool ip_active(ipc_port_t p) { event(1,p->id,p->active);return p->active; }
static void consume(ipc_port_t p,uint32_t event_id,uint32_t value) { assert(!p->locked && p->refs && p->sonce);p->refs--;p->sonce--;event(event_id,p->id,value); }
static void ipc_port_release_sonce(ipc_port_t p) { consume(p,2,0); }
static int mach_notify_dead_name(ipc_port_t p,uint32_t n) { consume(p,3,n);return F->send_result; }
static int mach_notify_send_possible(ipc_port_t p,uint32_t n) { consume(p,4,n);return F->send_result; }
static int mach_notify_port_deleted(ipc_port_t p,uint32_t n) { consume(p,5,n);return F->send_result; }
static int mach_notify_no_senders(ipc_port_t p,uint32_t n) { consume(p,6,n);return F->send_result; }
static int mach_notify_port_destroyed(ipc_port_t p,ipc_port_t right) { consume(p,7,right->id);assert(right->refs);right->refs--;return F->send_result; }
static uint32_t ip_type(ipc_port_t p) { event(8,p->id,p->kind);return p->kind; }
static void ip_mq_lock_held(ipc_port_t p) { assert(p->locked); }
static bool io_is_kobject_type(uint32_t type) { return type==2; }
static const struct policy *policy_type(uint32_t type) { (void)type;return &F->policy; }
static const struct policy *policy_port(ipc_port_t p) { (void)p;return &F->policy; }
#define ipc_policy(x) _Generic((x),ipc_port_t:policy_port,default:policy_type)(x)
static void ip_reference(ipc_port_t p) { p->refs++;event(9,p->id,0); }
static void ip_release(ipc_port_t p) { assert(p->refs);p->refs--;event(10,p->id,0); }
static void kobject_callback(ipc_port_t p,uint32_t n) { assert(!p->locked);event(11,p->id,n);if(F->flags&128){p->active=0;} }
static void ipc_port_release_sonce_and_unlock(ipc_port_t p) { assert(p->locked);p->locked=0;consume(p,12,0); }
static bool ip_in_space(ipc_port_t p,uint32_t space) { assert(p->locked && space==42);event(13,p->id,p->kernel_space);return p->kernel_space; }
static bool ip_full_kernel(ipc_port_t p) { assert(p->locked);event(14,p->id,p->full);return p->full; }
static void ipc_kobject_notify_send_once_and_unlock(ipc_port_t p) { assert(p->locked);p->locked=0;consume(p,15,0); }
static void ip_mq_unlock(ipc_port_t p) { assert(p->locked);p->locked=0;event(16,p->id,0); }
static int mach_notify_send_once(ipc_port_t p) { consume(p,17,0);return F->send_result; }
void ipc_notify_no_senders_mqueue(ipc_port_t,uint32_t);
void ipc_notify_no_senders_kobject(ipc_port_t,uint32_t);
