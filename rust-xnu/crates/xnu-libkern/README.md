# xnu-libkern

An allocation-free, `no_std` implementation of kernel support algorithms for the
shared full-XNU Rust rewrite. Baseline: Apple XNU
`f6217f891ac0bb64f3d375211650a4c1ff8ca1ea`.

This crate is **not a bootable kernel or a completed XNU migration**. The upstream
source/build is retained as the parity baseline. Nothing here automatically
replaces existing kernel symbols. Other Rust migration units can depend on this
crate by path without C, a global allocator, or third-party runtime crates.

## Source-to-interface map

| Upstream | Rust interface | Coverage |
| --- | --- | --- |
| `bsd/libkern/bcd.c` | `bytes::{BCD2BIN_DATA,BIN2BCD_DATA,HEX2ASCII_DATA,bcd2bin,bin2bcd}` | All three tables, checked lookup alternatives |
| `bsd/libkern/memchr.c` | `bytes::memchr_c` | Plain-`char` versus `int` semantics; ABI signedness explicit |
| `bsd/libkern/scanc.c` | `bytes::scanc` | Remaining-length scan contract |
| `bsd/libkern/strsep.c` | `bytes::StrSep` | Empty fields, in-place terminators, changing delimiter sets |
| `bsd/libkern/url_encode.c` | `bytes::url_decode` | Complete in-place printable-percent-decoding behavior |
| `libkern/OSKextVersion.c` | `version::{parse,format_into}` | Kernel-mode parser and panic-context formatter |
| `osfmk/kern/queue.h` | `queue::{QueueEntry,linkage,elements,Cursor}` | Both linkage conventions, validation, insertion, removal, requeue, head rebasing and deletion-tolerant traversal |

The safe `bytes::memchr` convenience function uses ordinary unsigned-byte matching;
it is intentionally distinct from `memchr_c`. Out-of-table BCD indices and missing
string terminators return errors rather than reproducing undefined C accesses.
For URL decoding only bytes through the new NUL are specified: irrelevant tail
bytes may differ because Rust compacts in one linear pass rather than repeatedly
moving the suffix. No URL normalization, plus-sign translation, Unicode decoding,
or recursive decoding is added.

Kext versions deliberately retain the upstream non-SemVer grammar, including empty
minor/revision components, whitespace termination, a consumed dot after exactly
four revision digits, candidate-zero rejection and the 20-byte formatter minimum.
`OSKextParseVersionCFString` is a **non-kernel** convenience wrapper and is not
implemented here. CoreFoundation input conversion still needs its separate port.

## Queue contract and integration

`QueueEntry` is `repr(C)` and exactly two pointers in next/prev order. The two
styles cannot be mixed:

- `queue::linkage` points directly to embedded links. `dequeue_*` returns null on
  empty. `move_queue` resets the source head.
- `queue::elements` points to enclosing objects. Pass
  `core::mem::offset_of!(ObjectType, link_field)` to every operation. `remove_*`
  returns the head sentinel on empty. `new_head`/`assign` deliberately leave the
  source head stale, matching the C macros; reinitialize it before further use.

The private-kernel cleanup contract is used: removed links are nulled. C builds
without `KERNEL_PRIVATE` can leave detached method-1 links untouched; that alternate
configuration is not emulated. Live-link validation failures return `QueueError`
before mutation instead of calling `ml_fatal_trap_invalid_list_linkage`. The kernel
integration layer must supply that trap policy. Invalid non-null addresses are not
made safe by consistency checks; callers must meet every documented unsafe
precondition. Same-head rebasing and empty `assign` return explicit errors instead
of accepting C operations without a valid precondition.

All queue operations are unsafe because external memory lifetime, pointer
provenance, stable addresses, field offsets and synchronization are outside this
crate's control. Avoid making fresh exclusive references to objects with active
raw aliases: take raw addresses once, keep storage stationary, and manipulate the
queue only through those pointers until removal. `Cursor::next` is intentionally
unsafe and does not pretend to be a lifetime-safe standard Iterator. It saves the
following pointer before yielding the current one, allowing current-node removal.

Compiler publication/cleanup fences are retained. They are **not** atomic access,
locking, SMP barriers, or proof of debugger/stackshot safety under interruption.
The allocator, panic/trap handler, foreign ABI exports and every production caller
must be wired and verified separately. C-style alias macros and typed peek helpers
can be expressed using the corresponding Rust methods and pointer comparisons;
there is no automatic C-preprocessor or Mach header replacement.

## Validation commands

From the checkout root, with a Rust toolchain on PATH:

```sh
cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-libkern
cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-libkern --features c-reference
cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-libkern --release --features c-reference
cargo clippy --manifest-path rust-xnu/Cargo.toml -p xnu-libkern --all-targets --features c-reference -- -D warnings
cargo fmt --manifest-path rust-xnu/Cargo.toml --all -- --check
cargo build --manifest-path rust-xnu/Cargo.toml -p xnu-libkern --release --no-default-features
cargo doc --manifest-path rust-xnu/Cargo.toml -p xnu-libkern --no-deps
```

The shared session supplies `astra-xnu/with-rust` to prefix these commands.

The `c-reference` feature is strictly a **host-only test oracle**. `build.rs` reads
the pinned upstream files, removes only platform include lines, prepends documented
host definitions in `tests/reference-prelude.h`, and compiles their actual bodies
with `cc`. A compile-only C wrapper invokes the real upstream queue macros. This
feature must never be enabled for the kernel target. Default product code is Rust
only and invokes no C compiler.

The oracle substitutes standard `snprintf` for `scnprintf` only where all valid
buffers hold the full output, and provides host `strlcpy`/`strlcat` equivalents.
These adaptations and platform ABI differences limit what a host test proves.

Tests include:

- 12 focused unit tests for boundary/invalid inputs and queue ownership semantics.
- 262,144 comparisons across all byte values and `memchr` needles -512..511.
- 20,000 table scans and 10,000 tokenizations with changing delimiters.
- All 65,536 percent-escape byte pairs plus 50,000 generated strings.
- 70,560 component/stage/boundary version strings plus 100,000 byte strings.
- 50,005 packed version values at five output lengths, comparing the full buffer.
- 100,000 deterministic operation steps for each queue family, comparing both
  directions, order, removal results, detach state and host C layout.

Passing these tests demonstrates host functional parity for their corpus, not
complete semantic equivalence, target ABI parity, memory-model verification or a
kernel boot. Miri, hardware concurrency, Darwin caller integration, Apple SDK/KDK
linking, ARM64e pointer authentication and device boot remain unverified.

Full source copyright and permission notices are retained in `NOTICE.md`; the
repository root `APPLE_LICENSE` contains the Apple Public Source License.

## Cross-target compile evidence

On the session's Rust 1.97.0 toolchain with bundled `rust-src`, the following
compile checks passed by building `core` from source:

```sh
CARGO_HOME=/path/to/writable/cargo-home RUSTC_BOOTSTRAP=1 \
  cargo check --manifest-path rust-xnu/Cargo.toml -p xnu-libkern \
  -Z build-std=core --no-default-features --target aarch64-unknown-none
```

The same command passed for `x86_64-unknown-none`, `aarch64-apple-darwin` and
`x86_64-apple-darwin`. This uses an unstable Cargo build-std path to bootstrap
missing target libraries. It is **compile checking only**, not linking a Darwin
kernel, verification against an Apple SDK/KDK, or execution on either CPU.

## OSKextVersion production follow-on (worker30)

The two original kernel version entry points now have an opt-in production
bridge using this crate's `kext-version-ffi` feature. The default remains C and
the ordinary crate exports no foreign entry symbols. The parser and bridge
share a demand-driven reader algorithm; the formatter accepts uninitialized
native output without borrowing it as an initialized Rust slice. Exact pinned
native/fallback/candidate tests and cross-target/public Boolean ABI evidence
are described in [KEXT-VERSION-INTEGRATION.md](KEXT-VERSION-INTEGRATION.md).
All other source/queue integration limitations above remain open.
