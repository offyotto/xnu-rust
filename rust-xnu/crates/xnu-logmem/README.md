# XNU logging memory allocator

A real, allocation-free `no_std` port of the buddy-tree allocator in
`libkern/os/log_mem.c` and `log_mem.h` at upstream
`f6217f891ac0bb64f3d375211650a4c1ff8ca1ea`. It reuses the shared `xnu-bitmap`
crate for byte bit operations. The product crate forbids unsafe Rust.

This is part of the complete XNU rewrite, **not** a replacement for the logging
subsystem or a bootable kernel. Original callers and build files remain intact.

## Implemented behavior

- Caller supplies a power-of-two arena plus page-rounded tree storage. Page
  size is explicit, supporting both 4 KiB and 16 KiB configurations.
- Initialization zeroes the **entire supplied slice**, including any surplus,
  and records its full size for `log_queue.c`'s eventual caller migration.
- Requests round up to the smallest supported power of two. Allocation selects
  the lowest free block at that level, reserves its ancestor path and all its
  descendants, and maintains the exact MSB-first tree-byte representation.
- Free releases/coalesces the same tree and preserves freed data, as upstream.
- Allocation attempts, invalid-size/full/disabled failures and free bytes keep
  upstream `u32` counter behavior, including wrapping arithmetic.
- Disabled readiness/emptiness/maximum-size behavior matches a zeroed C object.
- Checked `Layout` rejects invalid orders/page sizes, arithmetic overflow and
  capacities outside the 32-bit free-byte counter's range. Initialization
  rejects insufficient storage without modifying it.

## Rust ownership contract

`Allocation` is opaque, non-Clone and non-Copy. It reports its rounded size and
byte offset; freeing consumes it. A wrong-allocator free returns the handle
intact without changing either arena. A phantom storage lifetime prevents a
handle from surviving reinitialization of its original backing memory. Borrowed
views cannot outlive exclusive access needed for free or another mutation.

```rust
use xnu_logmem::{Layout, LogMemory};
let layout = Layout::new(8, 3, 6, 16).unwrap();
let mut storage = [0_u8; 512];
let mut memory = LogMemory::new(&mut storage, layout).unwrap();
let allocation = memory.allocate(17).unwrap();
assert_eq!(allocation.size(), 32);
memory.get_mut(&allocation).unwrap()[..4].copy_from_slice(b"log!");
assert_eq!(&memory.get(&allocation).unwrap()[..4], b"log!");
memory.free(allocation).unwrap();
assert!(memory.is_empty());
```

Dropping a handle without freeing it leaves its reservation allocated until
its arena is dropped. This is intentional; handles do not perform hidden frees
while slices may still be borrowed. Both the handle and `Result` are must-use.

All mutations require `&mut LogMemory`. This replaces the original *core*
allocator's caller-synchronization obligation, **not the kernel spinlock ABI**.
Concurrent kernel callers need an external, reviewed locking adapter. No
fake `logmem_alloc_locked` symbol is exported without a real platform lock.

## Source/API correspondence

| Upstream | Rust |
| --- | --- |
| `logmem_required_size` | Same-name checked function, explicit page size |
| `logmem_init` | `Layout::new` + `LogMemory::new` |
| `logmem_ready` / `logmem_empty` / `logmem_max_size` | `is_ready` / `is_empty` / `maximum_size` |
| `logmem_alloc` | `allocate`, rounded size and offset in an opaque handle |
| `logmem_free` | `free`, consuming the exact allocation handle |
| `logmem_alloc_locked` / `logmem_free_locked` | Core operation plus outstanding platform locking adapter |
| `lm_mem_size` and orders | `backing_size`, `layout`, `Layout` getters |
| allocation/failure/free counters | `statistics` snapshot |

## Verified evidence

On Linux x86_64 with Rust 1.97.0 and the native GCC C oracle:

- 1 counter-boundary unit test and 6 behavioral tests.
- 2 opt-in differential tests compiling the **actual pinned upstream C source**.
  The corpus compares offsets, rounded sizes, all counters and every tree byte
  across 40,000 valid allocation/free operations, alternating original locked
  and unlocked entry points in sequential execution.
- 2 compile-fail ownership tests covering stale handles after reinitialization
  and consumed handles being freed twice.
- Debug and release test runs, strict Clippy, formatting and rustdoc checks.
- Rust library cross-codegen for `aarch64-apple-darwin` and
  `x86_64-apple-darwin` with `core` built from matching bundled Rust sources.

The C oracle's kernel locks are no-ops **only inside its single-threaded host
harness**. This verifies allocator logic, not locking. Its corpus uses
`maximum_order < capacity_order`; equal-order roots and single-leaf arenas
are independently tested against the Rust allocation model, not the C oracle.
No original C undefined behavior is intentionally reproduced.

```sh
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-logmem --all-features
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-logmem --all-features --release
../../with-rust cargo clippy --manifest-path rust-xnu/Cargo.toml -p xnu-logmem --all-features --all-targets -- -D warnings
CARGO_HOME=/tmp/xnu-04-cargo RUSTC_BOOTSTRAP=1 ../../with-rust cargo build \
  --manifest-path rust-xnu/Cargo.toml -p xnu-logmem --no-default-features \
  --target aarch64-apple-darwin -Z build-std=core --offline
```

`c-oracle` is host-only and requires a native C compiler/archiver. Default
builds do not compile C and have no platform SDK or global allocator dependency.
The standard-library build flag is only needed because this host lacks
prebuilt Rust libraries for the Apple targets.

## Not yet integrated or verified

- No `logmem_t` binary-layout compatibility, raw-pointer allocation bridge,
  XNU spinlock implementation, interrupt/preemption-context test or atomic
  statistic-reading adapter has been supplied.
- No original log/log-queue callers, logging subsystem, Apple build files or
  kernel entry points have been replaced.
- Cross-codegen is **not** an Apple SDK/KDK link, target execution or boot test.
  Those steps and full-kernel parity remain outstanding.

## Native allocator follow-on (worker30)

The same safe tree algorithm is now factored into `BuddyTree`, used by both
`LogMemory` and `xnu-logmem-abi`. Its low-level `release(offset, size)` checks
geometry but relies on the caller for allocation ownership. It does not create
payload references or replace the checked `Allocation` ownership interface.
See the sibling ABI crate for the default-off actual native entry switch,
real-lock/native-counter contract and tests. Apple kernel verification remains
open. No new unsafe code was added to this safe crate.
