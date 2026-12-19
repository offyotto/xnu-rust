/* Candidate fork lifecycle bridge; see kern_fork.c notices and APPLE_LICENSE. */
#ifndef XNU_FORK_LIFECYCLE_RUST_H
#define XNU_FORK_LIFECYCLE_RUST_H
#ifndef XNU_RUST_FORK
#define XNU_RUST_FORK 0
#endif
#if XNU_RUST_FORK
struct xnu_rust_fork_ops {
	uint32_t (*ruid)(void);
	void (*list_lock)(void);
	void (*list_unlock)(void);
	void (*counts)(int *n, int *m);
	void (*global_limit)(void *parent);
	void (*tablefull)(void);
	size_t (*chgproccnt)(uint32_t uid, int delta);
	uint64_t (*nproc_limit)(void *p);
	void (*user_limit)(void *parent, uint32_t uid);
	int (*mac_check)(void *p);
	void * (*clone)(void *p, void *coalitions, int spawn);
	void * (*fork1_proc)(void *t);
	void (*thread_dup)(void *t);
	void (*associate)(void *p);
	void (*security_token)(void *p);
	void (*audit_pid)(void *p);
	void (*set_child)(void *t, void *p);
	void (*set_forked)(void *p);
	void (*trace_fork)(void *parent, void *child, int spawn);
	void (*bank_init)(void *t);
	void (*bad_kind)(int kind);
	int (*create)(void *p, void **t);
	void * (*fork_proc)(void *t);
	int32_t (*pid)(void *p);
	void * (*thread_task)(void *t);
	void (*assert_task)(void *t);
	void (*copyout_port)(void *t);
	void (*map_setup)(void *t);
	void (*ipc_enable)(void *t);
	void (*signal_end)(void *p);
	void (*trans_end)(void *p);
	void (*knote)(void *parent, void *child);
	void (*trace_create)(void *p);
	void (*dtrace_wait)(void *p);
	int (*parent_dead)(void *p);
	void (*terminate)(void *t);
	void (*mark_dead)(void *p);
	void (*clear_wait)(void *t);
	void (*task_dealloc)(void *t);
	void (*thread_dealloc)(void *t);
	int fork_kind;
	int spawn_kind;
	int again;
};
extern int xnu_rust_fork1(void *, void **, int, void *, const struct xnu_rust_fork_ops *);
extern int xnu_rust_fork(void *, int32_t *, const struct xnu_rust_fork_ops *);
_Static_assert(sizeof(uid_t) == 4 && sizeof(rlim_t) == 8, "fork scalar ABI");
_Static_assert(sizeof(int) == 4 && sizeof(pid_t) == 4, "fork return ABI");
static uint32_t xr_fk_ruid(void) {
return kauth_getruid();
}
static void xr_fk_list_lock(void) {
proc_list_lock();
}
static void xr_fk_list_unlock(void) {
proc_list_unlock();
}
static void xr_fk_counts(int *n, int *m) {
*n = nprocs; *m = maxproc;
}
static void xr_fk_global_limit(void *parent) {
#if (DEVELOPMENT || DEBUG) && !defined(XNU_TARGET_OS_OSX)
 panic("The process table is full; parent pid=%d", proc_getpid((proc_t)parent));
#else
 (void)parent;
#endif
}
static void xr_fk_tablefull(void) {
tablefull("proc");
}
static size_t xr_fk_chgproccnt(uint32_t uid, int delta) {
return chgproccnt(uid, delta);
}
static uint64_t xr_fk_nproc_limit(void *p) {
return proc_limitgetcur((proc_t)p, RLIMIT_NPROC);
}
static void xr_fk_user_limit(void *parent, uint32_t uid) {
#if (DEVELOPMENT || DEBUG) && !defined(XNU_TARGET_OS_OSX)
 panic("The per-user process limit has been hit; parent pid=%d, uid=%d", proc_getpid((proc_t)parent), uid);
#else
 (void)parent; (void)uid;
#endif
}
static int xr_fk_mac_check(void *p) {
#if CONFIG_MACF
 return mac_proc_check_fork((proc_t)p);
#else
 (void)p; return 0;
#endif
}
static void * xr_fk_clone(void *p, void *coalitions, int spawn) {
return cloneproc(proc_task((proc_t)p), spawn ? (coalition_t *)coalitions : NULL, (proc_t)p, spawn ? CLONEPROC_SPAWN : CLONEPROC_FORK);
}
static void * xr_fk_fork1_proc(void *t) {
return get_bsdtask_info(get_threadtask((thread_t)t));
}
static void xr_fk_thread_dup(void *t) {
thread_dup((thread_t)t);
}
static void xr_fk_associate(void *p) {
#if CONFIG_MACF
 mac_cred_label_associate_fork(proc_ucred_unsafe((proc_t)p), (proc_t)p);
#else
 (void)p;
#endif
}
static void xr_fk_security_token(void *p) {
set_security_token((proc_t)p, proc_ucred_unsafe((proc_t)p));
}
static void xr_fk_audit_pid(void *p) {
AUDIT_ARG(pid, proc_getpid((proc_t)p)); (void)p;
}
static void xr_fk_set_child(void *t, void *p) {
thread_set_child((thread_t)t, proc_getpid((proc_t)p));
}
static void xr_fk_set_forked(void *p) {
((proc_t)p)->p_acflag = AFORK;
}
static void xr_fk_trace_fork(void *parent, void *child, int spawn) {
#if CONFIG_DTRACE
 dtrace_proc_fork((proc_t)parent, (proc_t)child, spawn);
#else
 (void)parent; (void)child; (void)spawn;
#endif
}
static void xr_fk_bank_init(void *t) {
task_bank_init(get_threadtask((thread_t)t));
}
static __attribute__((noreturn)) void xr_fk_bad_kind(int kind) {
panic("fork1 called with unknown kind %d", kind);
}
static int xr_fk_create(void *p, void **t) {
thread_t child; int err = fork1((proc_t)p, &child, PROC_CREATE_FORK, NULL); if (err == 0) { *t = child; } return err;
}
static void * xr_fk_fork_proc(void *t) {
return get_bsdthreadtask_info((thread_t)t);
}
static int32_t xr_fk_pid(void *p) {
return proc_getpid((proc_t)p);
}
static void * xr_fk_thread_task(void *t) {
return get_threadtask((thread_t)t);
}
static void xr_fk_assert_task(void *t) {
assert((task_t)t != TASK_NULL); (void)t;
}
static void xr_fk_copyout_port(void *t) {
task_copyout_control_port((task_t)t);
}
static void xr_fk_map_setup(void *t) {
vm_map_setup(get_task_map((task_t)t), (task_t)t);
}
static void xr_fk_ipc_enable(void *t) {
ipc_task_enable((task_t)t);
}
static void xr_fk_signal_end(void *p) {
proc_signalend((proc_t)p, 0);
}
static void xr_fk_trans_end(void *p) {
proc_transend((proc_t)p, 0);
}
static void xr_fk_knote(void *parent, void *child) {
proc_knote((proc_t)parent, NOTE_FORK | proc_getpid((proc_t)child));
}
static void xr_fk_trace_create(void *p) {
DTRACE_PROC1(create, proc_t, (proc_t)p); (void)p;
}
static void xr_fk_dtrace_wait(void *p) {
#if CONFIG_DTRACE
 if ((dtrace_proc_waitfor_hook = dtrace_proc_waitfor_exec_ptr) != NULL) { (*dtrace_proc_waitfor_hook)((proc_t)p); }
#else
 (void)p;
#endif
}
static int xr_fk_parent_dead(void *p) {
return (((proc_t)p)->p_lflag & P_LEXIT) || !thread_is_active(current_thread());
}
static void xr_fk_terminate(void *t) {
task_terminate_internal((task_t)t);
}
static void xr_fk_mark_dead(void *p) {
proc_list_lock(); ((proc_t)p)->p_listflag |= P_LIST_DEADPARENT; proc_list_unlock();
}
static void xr_fk_clear_wait(void *t) {
task_clear_return_wait(get_threadtask((thread_t)t), TCRW_CLEAR_ALL_WAIT);
}
static void xr_fk_task_dealloc(void *t) {
task_deallocate((task_t)t);
}
static void xr_fk_thread_dealloc(void *t) {
thread_deallocate((thread_t)t);
}
static const struct xnu_rust_fork_ops xr_fk_ops = {
	.ruid = xr_fk_ruid,
	.list_lock = xr_fk_list_lock,
	.list_unlock = xr_fk_list_unlock,
	.counts = xr_fk_counts,
	.global_limit = xr_fk_global_limit,
	.tablefull = xr_fk_tablefull,
	.chgproccnt = xr_fk_chgproccnt,
	.nproc_limit = xr_fk_nproc_limit,
	.user_limit = xr_fk_user_limit,
	.mac_check = xr_fk_mac_check,
	.clone = xr_fk_clone,
	.fork1_proc = xr_fk_fork1_proc,
	.thread_dup = xr_fk_thread_dup,
	.associate = xr_fk_associate,
	.security_token = xr_fk_security_token,
	.audit_pid = xr_fk_audit_pid,
	.set_child = xr_fk_set_child,
	.set_forked = xr_fk_set_forked,
	.trace_fork = xr_fk_trace_fork,
	.bank_init = xr_fk_bank_init,
	.bad_kind = xr_fk_bad_kind,
	.create = xr_fk_create,
	.fork_proc = xr_fk_fork_proc,
	.pid = xr_fk_pid,
	.thread_task = xr_fk_thread_task,
	.assert_task = xr_fk_assert_task,
	.copyout_port = xr_fk_copyout_port,
	.map_setup = xr_fk_map_setup,
	.ipc_enable = xr_fk_ipc_enable,
	.signal_end = xr_fk_signal_end,
	.trans_end = xr_fk_trans_end,
	.knote = xr_fk_knote,
	.trace_create = xr_fk_trace_create,
	.dtrace_wait = xr_fk_dtrace_wait,
	.parent_dead = xr_fk_parent_dead,
	.terminate = xr_fk_terminate,
	.mark_dead = xr_fk_mark_dead,
	.clear_wait = xr_fk_clear_wait,
	.task_dealloc = xr_fk_task_dealloc,
	.thread_dealloc = xr_fk_thread_dealloc,
	.fork_kind = PROC_CREATE_FORK, .spawn_kind = PROC_CREATE_SPAWN, .again = EAGAIN,
};
#endif
#endif
