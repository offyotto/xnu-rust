/*
 * Candidate Rust bridge for kern_proc.c process transition ownership.
 * Derived from XNU; see APPLE_LICENSE and kern_proc.c copyright notices.
 * Private to kern_proc.c: include after its native headers and declarations.
 */
#ifndef XNU_PROC_TRANSITION_RUST_H
#define XNU_PROC_TRANSITION_RUST_H

#ifndef XNU_RUST_PROC_TRANS
#define XNU_RUST_PROC_TRANS 0
#endif

#if XNU_RUST_PROC_TRANS
struct xnu_rust_transition_ops {
	void (*lock)(void *);
	void (*unlock)(void *);
	uint32_t (*flags)(void *);
	void (*update_flags)(void *, uint32_t, uint32_t);
	void (*set_holder)(void *, void *);
	void *(*current_thread)(void);
	int (*is_current_proc)(void *);
	void (*assert_holder)(void *);
	void (*sleep)(void *);
	void (*wake)(void *);
	uint32_t in_transit;
	uint32_t committed;
	uint32_t waiter;
	int deadlock;
};
extern int xnu_rust_proc_transstart(void *, int, int, const struct xnu_rust_transition_ops *);
extern void xnu_rust_proc_transcommit(void *, int, const struct xnu_rust_transition_ops *);
extern void xnu_rust_proc_transend(void *, int, const struct xnu_rust_transition_ops *);
extern int xnu_rust_proc_transwait(void *, int, const struct xnu_rust_transition_ops *);

_Static_assert(sizeof(((proc_t)0)->p_lflag) == sizeof(uint32_t), "proc flag ABI");
_Static_assert(sizeof(int) == 4, "Rust c_int ABI");
static void xr_pt_lock(void *p) { proc_lock((proc_t)p); }
static void xr_pt_unlock(void *p) { proc_unlock((proc_t)p); }
static uint32_t xr_pt_flags(void *p) { return ((proc_t)p)->p_lflag; }
static void xr_pt_update(void *p, uint32_t clear, uint32_t set) {
	((proc_t)p)->p_lflag = (((proc_t)p)->p_lflag & ~clear) | set;
}
static void xr_pt_holder(void *p, void *t) { ((proc_t)p)->p_transholder = (thread_t)t; }
static void *xr_pt_thread(void) { return current_thread(); }
static int xr_pt_current(void *p) { return current_proc() == (proc_t)p; }
static void xr_pt_assert(void *opaque) {
	proc_t p = (proc_t)opaque;
	assert((p->p_lflag & P_LINTRANSIT) == P_LINTRANSIT);
	assert(p->p_transholder == current_thread());
	(void)p; /* assertions may compile away */
}
static void xr_pt_sleep(void *opaque) {
	proc_t p = (proc_t)opaque;
	msleep(&p->p_lflag, &p->p_mlock, 0, "proc_signstart", NULL);
}
static void xr_pt_wake(void *p) { wakeup(&((proc_t)p)->p_lflag); }
static const struct xnu_rust_transition_ops xr_pt_ops = {
	.lock = xr_pt_lock, .unlock = xr_pt_unlock, .flags = xr_pt_flags,
	.update_flags = xr_pt_update, .set_holder = xr_pt_holder,
	.current_thread = xr_pt_thread, .is_current_proc = xr_pt_current,
	.assert_holder = xr_pt_assert, .sleep = xr_pt_sleep, .wake = xr_pt_wake,
	.in_transit = P_LINTRANSIT, .committed = P_LTRANSCOMMIT,
	.waiter = P_LTRANSWAIT, .deadlock = EDEADLK,
};
#endif /* XNU_RUST_PROC_TRANS */
#endif
