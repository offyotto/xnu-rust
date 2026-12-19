/* Declaration-only target fixture. These are not native proc/task layouts and
 * this file cannot establish whole-kernel ABI correctness or a bootable image. */
#include <stdint.h>
#include <stddef.h>
#define __unused __attribute__((unused))
#define OS_FALLTHROUGH __attribute__((fallthrough))
#define TASK_NULL NULL
#define assert(e) do { if (!(e)) panic("lifecycle assertion"); } while (0)
typedef uint32_t uid_t;
typedef int32_t pid_t;
typedef uint64_t rlim_t;
typedef void *coalition_t;
typedef struct thread *thread_t;
typedef struct task *task_t;
typedef struct proc { unsigned int p_lflag; thread_t p_transholder; int p_mlock; unsigned int p_listflag, p_acflag; } *proc_t;
struct fork_args;
extern int nprocs, maxproc;
extern __attribute__((noreturn)) void panic(const char *, ...);
extern void proc_lock(proc_t),proc_unlock(proc_t);
extern thread_t current_thread(void);
extern proc_t current_proc(void);
extern int msleep(void *,void *,int,const char *,void *);
extern void wakeup(void *);
extern uid_t kauth_getruid(void);
extern void proc_list_lock(void),proc_list_unlock(void),tablefull(const char *);
extern size_t chgproccnt(uid_t,int);
extern rlim_t proc_limitgetcur(proc_t,int);
extern int mac_proc_check_fork(proc_t);
extern task_t proc_task(proc_t);
extern thread_t cloneproc(task_t,coalition_t *,proc_t,int);
extern task_t get_threadtask(thread_t);
extern proc_t get_bsdtask_info(task_t),get_bsdthreadtask_info(thread_t);
extern void thread_dup(thread_t);
extern void *proc_ucred_unsafe(proc_t);
extern void mac_cred_label_associate_fork(void *,proc_t);
extern void set_security_token(proc_t,void *);
extern pid_t proc_getpid(proc_t);
extern void fixture_audit_pid(pid_t);
#define AUDIT_ARG(kind,value) fixture_audit_pid(value)
extern void thread_set_child(thread_t,int);
extern void dtrace_proc_fork(proc_t,proc_t,int);
extern void task_bank_init(task_t);
extern void task_copyout_control_port(task_t);
extern void *get_task_map(task_t);
extern void vm_map_setup(void *,task_t);
extern void ipc_task_enable(task_t);
extern void proc_signalend(proc_t,int);
extern void proc_knote(proc_t,long);
extern void fixture_dtrace_create(proc_t);
#if CONFIG_DTRACE
#define DTRACE_PROC1(a,b,c) fixture_dtrace_create(c)
extern void (*dtrace_proc_waitfor_exec_ptr)(proc_t);
static void (*dtrace_proc_waitfor_hook)(proc_t);
#else
#define DTRACE_PROC1(a,b,c) ((void)0)
#endif
extern int thread_is_active(thread_t);
extern void task_terminate_internal(task_t),task_clear_return_wait(task_t,int),task_deallocate(task_t);
extern void thread_deallocate(thread_t);
extern int fork1(proc_t,thread_t *,int,coalition_t *);
extern int fork(proc_t,struct fork_args *,int32_t *);
extern int proc_transstart(proc_t,int,int),proc_transwait(proc_t,int);
extern void proc_transcommit(proc_t,int),proc_transend(proc_t,int);
