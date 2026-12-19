/* Candidate wait4 control-flow bridge. See kern_exit.c notices and APPLE_LICENSE. */
#ifndef XNU_WAIT4_LIFECYCLE_RUST_H
#define XNU_WAIT4_LIFECYCLE_RUST_H
#ifndef XNU_RUST_WAIT4
#define XNU_RUST_WAIT4 0
#endif
#if XNU_RUST_WAIT4
struct xnu_rust_wait4_ops {
 void (*audit)(void *a);
 int32_t (*pid)(void *a);
 void (*set_pid)(void *a, int32_t pid);
 int32_t (*pgrp)(void *p);
 void (*list_lock)(void);
 void (*list_unlock)(void);
 void * (*first)(void *q);
 void * (*next)(void *p);
 int32_t (*child_pid)(void *p);
 int (*shadow)(void *p);
 int (*waiting)(void *p);
 void (*collision)(void *p, void *args);
 void (*set_waiting)(void *p, int set);
 int (*state)(void *p);
 int (*deadparent)(void *p);
 int (*mac_wait)(void *q, void *p);
 uint64_t (*status_addr)(void *a);
 uint64_t (*rusage_addr)(void *a);
 uint32_t (*exit_status)(void *p);
 int (*copy_status)(int32_t status, uint64_t address);
 int (*copy_rusage)(void *parent, void *child, uint64_t address);
 void (*clear_sigchld)(void *parent);
 void (*reap)(void *q, void *p, int dead);
 uint32_t (*lflags)(void *p);
 int (*options)(void *a);
 void (*mark_waited)(void *p);
 int32_t (*stop_status)(void *p);
 int (*continued)(void *p);
 void (*clear_continued)(void *p);
 void (*wake)(void *p);
 int (*sleep)(void *q, void *args, int32_t *retval);
 int zombie;
 int stopped;
 int wait_any;
 int nohang;
 int untraced;
 int wcontinued;
 int continued_status;
 int invalid;
 int nochild;
 uint32_t waited;
 uint32_t traced;
};
extern int xnu_rust_wait4(void *, void *, int32_t *, const struct xnu_rust_wait4_ops *);
_Static_assert(sizeof(user_addr_t) == 8 && sizeof(int) == 4, "wait4 scalar ABI");
static void xr_w4_audit(void *a) {
 AUDIT_ARG(pid, ((struct wait4_nocancel_args *)a)->pid); (void)a;
}
static int32_t xr_w4_pid(void *a) {
 return ((struct wait4_nocancel_args *)a)->pid;
}
static void xr_w4_set_pid(void *a, int32_t pid) {
 ((struct wait4_nocancel_args *)a)->pid = pid;
}
static int32_t xr_w4_pgrp(void *p) {
 return ((proc_t)p)->p_pgrpid;
}
static void xr_w4_list_lock(void) {
 proc_list_lock();
}
static void xr_w4_list_unlock(void) {
 proc_list_unlock();
}
static void * xr_w4_first(void *q) {
 return LIST_FIRST(&((proc_t)q)->p_children);
}
static void * xr_w4_next(void *p) {
 return LIST_NEXT((proc_t)p, p_sibling);
}
static int32_t xr_w4_child_pid(void *p) {
 return proc_getpid((proc_t)p);
}
static int xr_w4_shadow(void *p) {
 return proc_is_shadow((proc_t)p);
}
static int xr_w4_waiting(void *p) {
 return !!(((proc_t)p)->p_listflag & P_LIST_WAITING);
}
static void xr_w4_collision(void *p, void *args) {
 uthread_t uth = current_uthread();
 struct _wait4_data *data = &uth->uu_save.uus_wait4_data;
 data->args = (struct wait4_nocancel_args *)args;
 thread_set_pending_block_hint(current_thread(), kThreadWaitOnProcess);
 (void)msleep(&((proc_t)p)->p_stat, &proc_list_mlock, PWAIT, "waitcoll", 0);
}
static void xr_w4_set_waiting(void *p, int set) {
 if (set) { ((proc_t)p)->p_listflag |= P_LIST_WAITING; } else { ((proc_t)p)->p_listflag &= ~P_LIST_WAITING; }
}
static int xr_w4_state(void *p) {
 return ((proc_t)p)->p_stat;
}
static int xr_w4_deadparent(void *p) {
 return !!(((proc_t)p)->p_listflag & P_LIST_DEADPARENT);
}
static int xr_w4_mac_wait(void *q, void *p) {
 #if CONFIG_MACF
 return mac_proc_check_wait((proc_t)q, (proc_t)p);
#else
 (void)q; (void)p; return 0;
#endif
}
static uint64_t xr_w4_status_addr(void *a) {
 return ((struct wait4_nocancel_args *)a)->status;
}
static uint64_t xr_w4_rusage_addr(void *a) {
 return ((struct wait4_nocancel_args *)a)->rusage;
}
static uint32_t xr_w4_exit_status(void *p) {
 return ((proc_t)p)->p_xstat;
}
static int xr_w4_copy_status(int32_t status, uint64_t address) {
 return copyout((caddr_t)&status, (user_addr_t)address, sizeof(status));
}
static int xr_w4_copy_rusage(void *parent, void *child, uint64_t address) {
 proc_t q = (proc_t)parent, p = (proc_t)child;
 if (p->p_ru == NULL) { return ENOMEM; }
 if (IS_64BIT_PROCESS(q)) {
  struct user64_rusage value = {};
  munge_user64_rusage(&p->p_ru->ru, &value);
  return copyout((caddr_t)&value, (user_addr_t)address, sizeof(value));
 } else {
  struct user32_rusage value = {};
  munge_user32_rusage(&p->p_ru->ru, &value);
  return copyout((caddr_t)&value, (user_addr_t)address, sizeof(value));
 }
}
static void xr_w4_clear_sigchld(void *parent) {
 int mask = sigmask(SIGCHLD);
 uthread_t uth = current_uthread();
 if ((uth->uu_sigmask & mask) != 0) {
  proc_lock((proc_t)parent);
  uth->uu_siglist &= ~mask;
  proc_unlock((proc_t)parent);
 }
}
static void xr_w4_reap(void *q, void *p, int dead) {
 (void)reap_child_locked((proc_t)q, (proc_t)p, dead ? REAP_REPARENTED_TO_INIT : 0);
}
static uint32_t xr_w4_lflags(void *p) {
 return ((proc_t)p)->p_lflag;
}
static int xr_w4_options(void *a) {
 return ((struct wait4_nocancel_args *)a)->options;
}
static void xr_w4_mark_waited(void *p) {
 proc_lock((proc_t)p); ((proc_t)p)->p_lflag |= P_LWAITED; proc_unlock((proc_t)p);
}
static int32_t xr_w4_stop_status(void *p) {
 return W_STOPCODE(((proc_t)p)->p_xstat);
}
static int xr_w4_continued(void *p) {
 return !!(((proc_t)p)->p_flag & P_CONTINUED);
}
static void xr_w4_clear_continued(void *p) {
 OSBitAndAtomic(~((uint32_t)P_CONTINUED), &((proc_t)p)->p_flag);
}
static void xr_w4_wake(void *p) {
 wakeup(&((proc_t)p)->p_stat);
}
static int xr_w4_sleep(void *q, void *args, int32_t *retval) {
 uthread_t uth = current_uthread();
 struct _wait4_data *data = &uth->uu_save.uus_wait4_data;
 data->args = (struct wait4_nocancel_args *)args;
 data->retval = retval;
 thread_set_pending_block_hint(current_thread(), kThreadWaitOnProcess);
 return msleep0((caddr_t)q, &proc_list_mlock, PWAIT | PCATCH | PDROP, "wait", 0, wait1continue);
}
static const struct xnu_rust_wait4_ops xr_w4_ops = {
 .audit = xr_w4_audit,
 .pid = xr_w4_pid,
 .set_pid = xr_w4_set_pid,
 .pgrp = xr_w4_pgrp,
 .list_lock = xr_w4_list_lock,
 .list_unlock = xr_w4_list_unlock,
 .first = xr_w4_first,
 .next = xr_w4_next,
 .child_pid = xr_w4_child_pid,
 .shadow = xr_w4_shadow,
 .waiting = xr_w4_waiting,
 .collision = xr_w4_collision,
 .set_waiting = xr_w4_set_waiting,
 .state = xr_w4_state,
 .deadparent = xr_w4_deadparent,
 .mac_wait = xr_w4_mac_wait,
 .status_addr = xr_w4_status_addr,
 .rusage_addr = xr_w4_rusage_addr,
 .exit_status = xr_w4_exit_status,
 .copy_status = xr_w4_copy_status,
 .copy_rusage = xr_w4_copy_rusage,
 .clear_sigchld = xr_w4_clear_sigchld,
 .reap = xr_w4_reap,
 .lflags = xr_w4_lflags,
 .options = xr_w4_options,
 .mark_waited = xr_w4_mark_waited,
 .stop_status = xr_w4_stop_status,
 .continued = xr_w4_continued,
 .clear_continued = xr_w4_clear_continued,
 .wake = xr_w4_wake,
 .sleep = xr_w4_sleep,
 .zombie = SZOMB,
 .stopped = SSTOP,
 .wait_any = WAIT_ANY,
 .nohang = WNOHANG,
 .untraced = WUNTRACED,
 .wcontinued = WCONTINUED,
 .continued_status = W_STOPCODE(SIGCONT),
 .invalid = EINVAL,
 .nochild = ECHILD,
 .waited = P_LWAITED, .traced = P_LTRACED,
};
#endif
#endif
