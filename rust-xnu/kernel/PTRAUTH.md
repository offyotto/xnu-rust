# Pointer-authenticated boundary inventory

## Status: blocked, not an arm64e ABI certification

The scanner finds **170 C-function-pointer declarations/stored aliases in 12 Rust source modules**. All are listed below. 166 occur in aggregate-relevant modules; the two optional priority-queue Block fields and the sort alias/stored copy are outside the selected aggregate features. There is no permission to load those signed values in Rust on Apple AArch64: each module now has a compile-time rejection, and the aggregate runtime has an independent rejection. The C-call-thunk migration remains **unimplemented and blocked**.

Ordinary C function pointers are signed under arm64e even when the source has no explicit `__ptrauth`. Therefore pointing a Rust callback table at C functions does not put the callback load/call itself behind a C shim. Object opacity and matching size/offset assertions are insufficient. [Clang ABI documentation](https://clang.llvm.org/docs/PointerAuthentication.html#c-function-pointers)

## Direct C callback types and fields

Each table field below is read/called directly by the existing Rust implementation. Type aliases also cross as function arguments; stored aliases are separate rows. These original implementations remain usable only for their already-supported non-Apple-AArch64 candidate checks. No PAC operation is reimplemented, removed or emulated.

| Rust source | Owner/type | Fields or aliases |
|---|---|---|
| `xnu-bootargs/src/ffi.rs` | `Services` | `lookup_defaults`, `get_property`, `io_default` |
| `xnu-bsd-abi/src/lib.rs` | `<type alias>` | `Allocate`, `Deallocate` |
| `xnu-bsd-abi/src/lib.rs` | `Scratch` | `free` |
| `xnu-bsd-lifecycle/src/fork.rs` | `ForkOps` | `ruid`, `list_lock`, `list_unlock`, `counts`, `global_limit`, `tablefull`, `chgproccnt`, `nproc_limit`, `user_limit`, `mac_check`, `clone`, `fork1_proc`, `thread_dup`, `associate`, `security_token`, `audit_pid`, `set_child`, `set_forked`, `trace_fork`, `bank_init`, `bad_kind`, `create`, `fork_proc`, `pid`, `thread_task`, `assert_task`, `copyout_port`, `map_setup`, `ipc_enable`, `signal_end`, `trans_end`, `knote`, `trace_create`, `dtrace_wait`, `parent_dead`, `terminate`, `mark_dead`, `clear_wait`, `task_dealloc`, `thread_dealloc` |
| `xnu-bsd-lifecycle/src/transition.rs` | `TransitionOps` | `lock`, `unlock`, `flags`, `update_flags`, `set_holder`, `current_thread`, `is_current_proc`, `assert_holder`, `sleep`, `wake` |
| `xnu-bsd-lifecycle/src/wait4.rs` | `Wait4Ops` | `audit`, `pid`, `set_pid`, `pgrp`, `list_lock`, `list_unlock`, `first`, `next`, `child_pid`, `shadow`, `waiting`, `collision`, `set_waiting`, `state`, `deadparent`, `mac_wait`, `status_addr`, `rusage_addr`, `exit_status`, `copy_status`, `copy_rusage`, `clear_sigchld`, `reap`, `lflags`, `options`, `mark_waited`, `stop_status`, `continued`, `clear_continued`, `wake`, `sleep` |
| `xnu-iokit-memory/src/lib.rs` | `MultiOps` | `prepare`, `complete`, `length`, `segment`, `purgeable`, `ownership`, `page_counts`, `preparation_id` |
| `xnu-iokit-memory/src/lib.rs` | `<type alias>` | `SegmentFn` |
| `xnu-iokit-memory/src/lib.rs` | `DmaSetOps` | `memory`, `active`, `complete`, `clear`, `install`, `prepare` |
| `xnu-iokit-memory/src/lib.rs` | `DmaClearOps` | `active`, `has_memory`, `complete`, `release_memory` |
| `xnu-iokit-memory/src/lib.rs` | `DmaCompleteOps` | `active`, `decrement`, `capture_copy`, `noncoherent`, `flush`, `cursor`, `walk`, `mapped`, `unmap`, `finish` |
| `xnu-iokit-runtime/src/matching.rs` | `PropertyOps` | `lookup`, `copy_property`, `equal`, `release` |
| `xnu-iokit-runtime/src/matching.rs` | `PropertiesOps` | `create_iterator`, `next_string`, `compare`, `release` |
| `xnu-priority-queue/src/c_abi.rs` | `CompareBlock` | `invoke` |
| `xnu-priority-queue/src/c_abi.rs` | `DestroyBlock` | `invoke` |
| `xnu-sort/src/ffi.rs` | `<type alias>` | `CompareFn` |
| `xnu-sort/src/ffi.rs` | `Raw` | `compare` |
| `xnu-vfs-vnode/src/ffi.rs` | `Hooks` | `read`, `owner`, `unmounting`, `istty`, `set_iocount`, `set_references`, `update_lflag`, `lock_convert`, `sleep`, `list_remove`, `trace`, `wakeup`, `inactive_unlock`, `inactive`, `lock_spin`, `reclaim`, `async_add`, `list_add` |
| `xnu-vm-map-store/src/ffi.rs` | `StoreHooks` | `next`, `prev`, `start`, `end`, `set_next`, `set_prev`, `set_header_next`, `set_header_prev`, `adjust_count`, `set_count` |
| `xnu-vm-map-store/src/ffi.rs` | `TreeHooks` | `entry`, `start`, `end`, `left`, `right` |
| `xnu-vm-pager/src/ffi.rs` | `Hooks` | `lookup`, `slot_count`, `occupied`, `compressed`, `read`, `write`, `free`, `triage`, `assert_dont_block` |

Alias uses: `xnu-bsd-abi::Allocate` is the `allocate` parameter to `xnu_rust_utf8_normalizestr`; `Deallocate` is its `free` parameter and `Scratch.free`, written when constructing scratch storage and called by Drop. `xnu-iokit-memory::SegmentFn` is the `segment` parameter of `xnu_iokit_sub_segment`. `xnu-sort::CompareFn` is passed as `compare` through `sort_raw`, `bsearch_raw`, `qsort`, `kx_qsort` and `bsearch`, and stored/read as `Raw.compare`.

The corresponding C records are declared in `bsd/kern/{fork_lifecycle,proc_transition,wait4_lifecycle}_rust.h`, `osfmk/vm/{vm_compressor_pager,vm_map_store}_rust.h`, `bsd/vfs/vfs_vnode_rust.h`, `pexpert/pexpert/rust_bootargs.h`, and the two IOKit crate `include/` headers. UTF callbacks appear in `bsd/vfs/vfs_utfconv_rust.h`; sort callbacks in `bsd/kern/qsort.h`/the sort bridge header. `CompareBlock.invoke` and `DestroyBlock.invoke` overlay `Block_layout.invoke` (`BlockInvokeFunction`) in `libkern/libkern/Block_private.h`. That is a storage-signed Block invocation value, not an ordinary raw address. The Rust prefixes also declare `descriptor` fields, but existing methods do not read/write them; signed Block descriptor handling remains entirely uncertified.

## Native signed data kept on the C side

These inspected native accesses already use named C accessors or native C callback bodies. The second category still needs **named C call thunks** because Rust currently loads the signed callback table entry to reach that C body. This list distinguishes the source-level data boundary from callback safety.

| Native type/field | Observed boundary |
|---|---|
| `ipc_entry.ie_object`, `ie_port`, `ie_pset`, `ie_volatile_object` | `osfmk/ipc/ipc_entry_rust.inc` and `ipc_right_rust.inc`: named read/set/clear/accessor functions. Rust uses opaque handles or an ordinary pointer in a copied snapshot. |
| `ipc_entry.ie_self` | Entry-table C operations retain ownership. The entry snapshot deliberately does not load entry zero as `ie_object`; its union discriminator differs. |
| `ipc_space.is_table` | Named entry/rights C hooks and native SMR accessors. |
| `ipc_space.is_task` | C-only `xnu_ipc_entry_trace` reads the native field. |
| `ipc_port.ip_receiver` | Named `xnu_ipc_right_in_space` / `xnu_ipc_notify_kernel_space`, through native `ip_in_space`. |
| `ipc_port.ip_nsrequest` | Named `xnu_ipc_notify_get_request` / `clear_request`; native no-senders helpers. |
| `ipc_policy.pol_kobject_no_senders` (signed C function pointer) | Named `xnu_ipc_notify_kobject_no_senders`; the field load and invocation remain in C. |
| `vnode.v_owner`, `vnode.v_mount` | C callback bodies `rust_vnode_owner` / `rust_vnode_unmounting`; data access stays C-side, but reaching these via `Hooks` remains blocked. |
| IOKit C++ objects, their vtables/virtual methods | C++ matching/memory callbacks retain layout/virtual dispatch. Rust still reads signed bridge callback tables, so arm64e remains blocked. |

Additional native fields reached transitively by IPC/C++ services, including manually signed `ipc_port.ip_kobject` and `ipc_space.is_policy`, have **not** received a complete transitive native AST/call-graph audit. The 225-line source census includes qualifier macros and their known aliases, not 225 proven Rust accesses. It records `__ptrauth`, `XNU/OS_PTRAUTH_SIGNED_*`, Mach descriptor/port aliases and Block signed wrapper declarations. Full declarations with file/line evidence are in [native-qualifier-census.tsv](verification/arm64e/native-qualifier-census.tsv).

## What the check proves and does not prove

`make rust-ptrauth-check` exits nonzero on the 170 declarations, and would also flag known prefixed native protected-field identifiers if copied into Rust. There are currently zero such identifier hits. That is **not proof of zero direct native signed-data access**: renamed fields, integer/byte offsets, aliases, generated code and transitive C helper accesses require the actual preprocessed native AST and Rust access analysis. An empty scan still fails closed. `make rust-candidate-test` checks that all current callback-bearing files have the rejection and verifies its behavior with the real `arm64e-apple-darwin` rustc target.

The per-module guard conservatively rejects **all Apple AArch64** because the built-in arm64e target exposes `target_arch="aarch64"` and `target_abi=""`, not a distinct stable arm64e cfg. Ordinary Darwin ARM64 FFI is therefore also held closed in these modules. Native activation was already unapproved. The guard is deliberately not a regex-based security claim or a waiver mechanism.

Pure Rust function-pointer forms also exist: `xnu-priority-queue::CompareFn` and the `op` parameters of `xnu-bitmap::bitmap::{combine,combine_assign}`. They are not C-supplied signed pointer storage and are not counted in the 170. Their native arm64e code generation remains blocked by the aggregate target/runtime gates.

## Required resolution before activation

1. Verify the actual Apple kernel ABI and no-FP/no-SIMD output. The custom arm64e softfloat target now rebuilds `core` and `compiler_builtins`, but its acceptance is not evidence of native ABI compatibility or a complete aggregate.
2. Replace every direct native callback boundary above with named C/C++ call thunks, taking opaque context and scalar/data arguments. Keep signed storage and native declarations in C. Do not strip PAC or copy its bits into Rust.
3. Complete native AST/alias/offset inventory, including macro-derived and manually signed data, and validate all C shims with the real Apple headers/toolchain and build flags.
4. Validate no-FP/SIMD, code model, x18, red zone, unwind, linkage and authenticated call/return behavior in the complete aggregate. A separate integer-only witness confirms signed returns for those two functions, not for the blocked kernel build.

The installed compiler already lists a tier-3 `arm64e-apple-darwin` target. Its existence is not evidence for this XNU kernel target or custom signed-storage qualifiers. [Rust target documentation](https://doc.rust-lang.org/rustc/platform-support/arm64e-apple-darwin.html)
