/* Native declarations/layout fixtures only; never used by the production build. */
#include <stdint.h>
#include <stddef.h>
#include <limits.h>
#define CAT2(a,b) a##b
#define CAT(a,b) CAT2(a,b)
#define FN(a) CAT(PREFIX,a)
#define wait4 FN(wait4)
#define wait4_nocancel FN(wait4_nocancel)
#define wait1continue FN(wait1continue)
#define munge_user64_rusage FN(munge_user64_rusage)
#define munge_user32_rusage FN(munge_user32_rusage)
#define __private_extern__
#define __unused __attribute__((unused))
typedef uint64_t user_addr_t;
typedef int64_t user64_long_t;
typedef int32_t user32_long_t;
typedef int32_t user32_time_t;
typedef uint32_t reap_flags_t;
typedef char *caddr_t;
typedef void *thread_t;
struct kernel_timeval { int64_t tv_sec; int32_t tv_usec; };
struct user64_timeval { int64_t tv_sec; int32_t tv_usec; };
struct user32_timeval { int32_t tv_sec; int32_t tv_usec; };
#define timeval kernel_timeval
#define __DARWIN_C_LEVEL 1
#define __DARWIN_C_FULL 1
#include "resource_shims.h"
struct rusage_superset { struct rusage ru; };
struct proc;
#define LIST_FIRST(h) ((h)->lh_first)
#define LIST_NEXT(p,f) ((p)->f.le_next)
#define PCHILDREN_FOREACH(q,p) for ((p)=LIST_FIRST(&(q)->p_children); (p)!=NULL; (p)=LIST_NEXT(p,p_sibling))
struct proc {
    int p_pgrpid, pid; unsigned int p_listflag,p_lflag,p_flag,p_xstat;
    char p_stat; int shadow,caller64;
    struct { struct proc *le_next; } p_sibling;
    struct { struct proc *lh_first; } p_children;
    struct rusage_superset *p_ru;
};
typedef struct proc *proc_t;
struct wait4_args { int pid; user_addr_t status; int options; user_addr_t rusage; };
struct wait4_nocancel_args { int pid; user_addr_t status; int options; user_addr_t rusage; };
struct _wait4_data { struct wait4_nocancel_args *args; int *retval; };
struct uthread { unsigned int uu_sigmask,uu_siglist; struct {struct _wait4_data uus_wait4_data;} uu_save; };
typedef struct uthread *uthread_t;
#define IS_64BIT_PROCESS(q) ((q)->caller64)
#define sigmask(s) (1U << ((s)-1))
#define kThreadWaitOnProcess 1
#ifdef WAIT_TARGET
#define SERVICE extern
extern int proc_list_mlock;
#else
#define SERVICE static __attribute__((unused))
static int proc_list_mlock;
#endif
SERVICE void wait_audit_pid(int);
#define AUDIT_ARG(name,value) wait_audit_pid(value)
SERVICE void proc_list_lock(void),proc_list_unlock(void),proc_lock(proc_t),proc_unlock(proc_t);
SERVICE int proc_getpid(proc_t),proc_is_shadow(proc_t),mac_proc_check_wait(proc_t,proc_t);
SERVICE uthread_t current_uthread(void);
SERVICE thread_t current_thread(void);
SERVICE proc_t current_proc(void);
SERVICE void *get_bsdthread_info(thread_t);
SERVICE void thread_set_pending_block_hint(thread_t,int);
SERVICE int msleep(void *,void *,int,const char *,void *);
SERVICE int msleep0(void *,void *,int,const char *,int,int (*)(int));
SERVICE void wakeup(void *);
SERVICE int copyout(caddr_t,user_addr_t,size_t);
SERVICE void OSBitAndAtomic(uint32_t,uint32_t *);
SERVICE void reap_child_locked(proc_t,proc_t,reap_flags_t);
SERVICE void __pthread_testcancel(int);
extern void bzero(void *,size_t);
void munge_user64_rusage(struct rusage *,struct user64_rusage *);
void munge_user32_rusage(struct rusage *,struct user32_rusage *);
int wait4(proc_t,struct wait4_args *,int32_t *);
int wait4_nocancel(proc_t,struct wait4_nocancel_args *,int32_t *);
int wait1continue(int);
