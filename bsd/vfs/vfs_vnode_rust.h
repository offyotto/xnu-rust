/* Private candidate ABI. Native vnode layout and all kernel locks remain C-owned. */
#ifndef _VFS_VNODE_RUST_H_
#define _VFS_VNODE_RUST_H_
#include <stdint.h>

/* Explicit scalar copy, never an overlay on struct vnode. All fields initialized
 * under the vnode lock. The copy expires at any callback that drops that lock. */
struct xnu_rust_vnode_state {
	int32_t iocount;
	int32_t usecount;
	uint32_t lflag;
	uint32_t flag;
	uint32_t vid;
	uint32_t references;
	uint32_t deadfs;
};

/* Immutable for the complete synchronous Rust call. Native callbacks may not
 * unwind or retain call-local pointers. Sleep and inactive callbacks preserve
 * the original native ownership contract. No live vnode Rust reference exists. */
struct xnu_rust_vnode_hooks {
	void (*read)(void *, struct xnu_rust_vnode_state *);
	int32_t (*owner)(void *);
	int32_t (*unmounting)(void *);
	int32_t (*istty)(void *);
	void (*set_iocount)(void *, int32_t);
	void (*set_references)(void *, uint32_t);
	void (*update_lflag)(void *, uint32_t, uint32_t);
	void (*lock_convert)(void *);
	int32_t (*sleep)(void *, uint32_t, uint32_t);
	void (*list_remove)(void *);
	void (*trace)(void *, int32_t);
	void (*wakeup)(void *);
	void (*inactive_unlock)(void *);
	void (*inactive)(void *, void *);
	void (*lock_spin)(void *);
	void (*reclaim)(void *);
	void (*async_add)(void *);
	void (*list_add)(void *);
};

/* Negative results are private invariant signals, never public errno values.
 * Panic happens in the original C entry after Rust returns, not across Rust. */
#define XNU_RUST_VNODE_OVERFLOW (-1)
#define XNU_RUST_VNODE_PUT_UNDERFLOW (-2)
#define XNU_RUST_VNODE_DROP_UNDERFLOW (-3)
int32_t xnu_rust_vnode_get_locked(const struct xnu_rust_vnode_hooks *, void *);
int32_t xnu_rust_vnode_getiocount(const struct xnu_rust_vnode_hooks *, void *, uint32_t, uint32_t);
int32_t xnu_rust_vnode_dropiocount(const struct xnu_rust_vnode_hooks *, void *);
int32_t xnu_rust_vnode_put_locked(const struct xnu_rust_vnode_hooks *, void *, uint32_t, void *);
#endif
