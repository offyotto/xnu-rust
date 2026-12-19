/* Host-only kernel-service model. No real kernel layouts are asserted here. */
#include <stdint.h>
#include <stddef.h>
#include <stdlib.h>
#include <stdio.h>
#include <string.h>
#define __unused __attribute__((unused))
#define OS_FALLTHROUGH __attribute__((fallthrough))
#define TASK_NULL NULL
#define CAT2(a,b) a##b
#define CAT(a,b) CAT2(a,b)
#define FN(a) CAT(PREFIX,a)
#define fork1 FN(fork1)
#define fork FN(fork)
#define proc_transstart FN(proc_transstart)
#define proc_transcommit FN(proc_transcommit)
#define proc_transend FN(proc_transend)
#define proc_transwait FN(proc_transwait)
typedef uint64_t rlim_t;
typedef uint32_t uid_t;
typedef int32_t pid_t;
typedef void *coalition_t;
struct thread;
struct task;
struct proc {
    unsigned int p_lflag;
    struct thread *p_transholder;
    int p_mlock;
    unsigned int p_listflag;
    unsigned int p_acflag;
    int pid;
    struct task *task;
};
typedef struct proc *proc_t;
typedef struct thread *thread_t;
typedef struct task *task_t;
struct thread { task_t task; int active; };
struct task { proc_t proc; };
struct fork_args { int ignored; };
static struct proc parent_object, child_object;
static struct task parent_task, child_task;
static struct thread caller_thread, child_thread_object, other_thread;
static proc_t current_proc_value;
static int nprocs, maxproc, list_owned, signal_owned, task_refs, thread_refs;
static int control_copied, map_ready, ipc_enabled, security_set, return_cleared, terminated;
static size_t user_count;
static int process_lock_owned;
struct event { uint32_t kind; int32_t arg; uint32_t flags, acflag, listflag, holder, proc_lock, list_lock; };
struct input {
    int32_t operation, locked, nonblock;
    uint32_t flags;
    int32_t holder, current;
    uint32_t sleep_count, sleep_flags[4];
    uint32_t uid;
    int32_t nprocs, maxproc;
    uint64_t user_count, limit;
    int32_t mac_error, clone_fail, parent_dead, thread_inactive, dtrace_hook, kind;
};
struct output {
    int32_t error, retval0, retval1, child_out;
    uint32_t flags, acflag, listflag, holder;
    int32_t process_lock, list_lock, task_refs, thread_refs, signal_owned;
    uint32_t sleep_count;
    uint64_t user_count;
    uint32_t event_count;
    struct event events[128];
};
static struct input in;
static struct output out;
static unsigned sleep_index;
static void require(int expr, const char *msg) { if (!expr) { fprintf(stderr, "fixture invariant: %s\n", msg); abort(); } }
#define CHECK(x) require(!!(x), #x)
static uint32_t holder_id(thread_t t) { return t == NULL ? 0 : t == &caller_thread ? 1 : t == &other_thread ? 2 : 3; }
static void event(unsigned kind, int arg) {
    CHECK(out.event_count < 128);
    out.events[out.event_count++] = (struct event){kind,arg,child_object.p_lflag,child_object.p_acflag,child_object.p_listflag,holder_id(child_object.p_transholder),(uint32_t)process_lock_owned,(uint32_t)list_owned};
}
static __attribute__((noreturn)) void panic(const char *s, ...) { fprintf(stderr, "native panic: %s\n", s); abort(); }
#undef assert
#if TEST_ASSERT
#define assert(e) do { if (!(e)) { fprintf(stderr, "native assertion: %s\n", #e); abort(); } } while (0)
#else
#define assert(e) ((void)0)
#endif
static __attribute__((unused)) void proc_lock(proc_t p) { CHECK(p==&child_object); CHECK(!process_lock_owned); process_lock_owned=1; event(1,0); }
static __attribute__((unused)) void proc_unlock(proc_t p) { CHECK(p==&child_object); CHECK(process_lock_owned); event(2,0); process_lock_owned=0; }
static __attribute__((unused)) thread_t current_thread(void) { event(3,0); return &caller_thread; }
static __attribute__((unused)) proc_t current_proc(void) { event(4,0); return current_proc_value; }
static __attribute__((unused)) int msleep(void *eventp, void *lock, int pri, const char *why, void *timeout) {
    CHECK(eventp == &child_object.p_lflag); CHECK(lock == &child_object.p_mlock);
    CHECK(pri==0 && !strcmp(why,"proc_signstart") && timeout==NULL); CHECK(process_lock_owned);
    event(5,0); CHECK(sleep_index < in.sleep_count && sleep_index < 4);
    /* The native sleep atomically drops/reacquires the mutex. This script only
       models wake observations; it is not a real concurrency implementation. */
    child_object.p_lflag = in.sleep_flags[sleep_index++];
    return -9; /* ignored by the pinned transition implementation */
}
static __attribute__((unused)) void wakeup(void *eventp) { CHECK(eventp==&child_object.p_lflag); CHECK(process_lock_owned); event(6,0); }
static __attribute__((unused)) uint32_t kauth_getruid(void) { event(10,0); return in.uid; }
static void proc_list_lock(void) { CHECK(!list_owned); list_owned=1; event(11,0); }
static void proc_list_unlock(void) { CHECK(list_owned); event(12,0); list_owned=0; }
static __attribute__((unused)) void tablefull(const char *s) { CHECK(!strcmp(s,"proc")); event(13,0); }
static __attribute__((unused)) size_t chgproccnt(uint32_t uid, int change) { CHECK(uid==in.uid && !list_owned); user_count += change; event(14,change); return user_count; }
static __attribute__((unused)) rlim_t proc_limitgetcur(proc_t p, int which) { CHECK(p==&parent_object && which==RLIMIT_NPROC); event(15,0); return in.limit; }
static __attribute__((unused)) int mac_proc_check_fork(proc_t p) { CHECK(p==&parent_object); event(16,0); return in.mac_error; }
static __attribute__((unused)) task_t proc_task(proc_t p) { CHECK(p==&parent_object); event(17,0); return p->task; }
static __attribute__((unused)) thread_t cloneproc(task_t t, coalition_t *coalitions, proc_t p, int flags) {
    CHECK(t==&parent_task && p==&parent_object); CHECK(coalitions == (flags==CLONEPROC_SPAWN ? (coalition_t *)&in : NULL));
    event(18,flags); return in.clone_fail ? NULL : &child_thread_object;
}
static task_t get_threadtask(thread_t t) { CHECK(t==&child_thread_object); event(19,0); return t->task; }
static __attribute__((unused)) proc_t get_bsdtask_info(task_t t) { CHECK(t==&child_task); event(20,0); return t->proc; }
static __attribute__((unused)) void thread_dup(thread_t t) { CHECK(t==&child_thread_object); event(21,0); }
static void *proc_ucred_unsafe(proc_t p) { CHECK(p==&child_object); event(22,0); return p; }
static __attribute__((unused)) void mac_cred_label_associate_fork(void *c, proc_t p) { CHECK(c==p && p==&child_object); event(23,0); }
static __attribute__((unused)) void set_security_token(proc_t p, void *c) { CHECK(c==p && p==&child_object); security_set=1; event(24,0); }
static int proc_getpid(proc_t p) { CHECK(p==&parent_object || p==&child_object); event(25,p->pid); return p->pid; }
#define AUDIT_ARG(kind,value) event(26,(value))
static __attribute__((unused)) void thread_set_child(thread_t t, int pid) { CHECK(t==&child_thread_object && pid==child_object.pid); event(27,pid); }
static __attribute__((unused)) void dtrace_proc_fork(proc_t p, proc_t c, int spawn) { CHECK(p==&parent_object && c==&child_object); event(28,spawn); }
static __attribute__((unused)) void task_bank_init(task_t t) { CHECK(t==&child_task); CHECK(child_object.p_lflag&P_LINTRANSIT); event(29,0); }
static __attribute__((unused)) proc_t get_bsdthreadtask_info(thread_t t) { CHECK(t==&child_thread_object); event(30,0); return t->task->proc; }
static __attribute__((unused)) void task_copyout_control_port(task_t t) { CHECK(t==&child_task && signal_owned && (child_object.p_lflag&P_LINTRANSIT)); CHECK(security_set); control_copied=1; event(31,0); }
static void *get_task_map(task_t t) { CHECK(t==&child_task); event(32,0); return t; }
static __attribute__((unused)) void vm_map_setup(void *map, task_t t) { CHECK(t==&child_task && map==t && control_copied); map_ready=1; event(33,0); }
static __attribute__((unused)) void ipc_task_enable(task_t t) { CHECK(t==&child_task && map_ready); ipc_enabled=1; event(34,0); }
static __attribute__((unused)) void proc_signalend(proc_t p, int locked) { CHECK(p==&child_object && !locked && signal_owned && ipc_enabled); signal_owned=0; event(35,0); }
static __attribute__((unused)) void proc_knote(proc_t p, long note) { CHECK(p==&parent_object && note==(NOTE_FORK|child_object.pid)); event(36,0); }
#if CONFIG_DTRACE
#define DTRACE_PROC1(a,b,c) event(37,(c)->pid)
#else
#define DTRACE_PROC1(a,b,c) ((void)0)
#endif
static void wait_hook(proc_t p) { CHECK(p==&child_object); event(38,0); }
static __attribute__((unused)) void (*dtrace_proc_waitfor_exec_ptr)(proc_t);
static __attribute__((unused)) void (*dtrace_proc_waitfor_hook)(proc_t);
static __attribute__((unused)) int thread_is_active(thread_t t) { CHECK(t==&caller_thread); event(39,0); return t->active; }
static __attribute__((unused)) void task_terminate_internal(task_t t) { CHECK(t==&child_task); terminated=1; event(40,0); }
static __attribute__((unused)) void task_clear_return_wait(task_t t, int flags) { CHECK(t==&child_task && flags==TCRW_CLEAR_ALL_WAIT); CHECK(!signal_owned && !(child_object.p_lflag&P_LINTRANSIT) && ipc_enabled && security_set); CHECK(!terminated || (child_object.p_listflag&P_LIST_DEADPARENT)); return_cleared=1; event(41,0); }
static __attribute__((unused)) void task_deallocate(task_t t) { CHECK(t==&child_task && return_cleared && task_refs==1); --task_refs; event(42,0); }
static __attribute__((unused)) void thread_deallocate(thread_t t) { CHECK(t==&child_thread_object && return_cleared && thread_refs==1); --thread_refs; event(43,0); }
int fork1(proc_t, thread_t *, int, coalition_t *);
int fork(proc_t, struct fork_args *, int32_t *);
int proc_transstart(proc_t, int, int);
void proc_transcommit(proc_t, int);
void proc_transend(proc_t, int);
int proc_transwait(proc_t, int);
