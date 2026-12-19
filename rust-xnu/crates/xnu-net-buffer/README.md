# xnu-net-buffer: connected mbuf and socket-buffer candidates

Pinned Apple XNU: `f6217f891ac0bb64f3d375211650a4c1ff8ca1ea`.
This is **not a completed network stack migration or a bootable kernel**.
Seventeen existing production entry points have opt-in Rust implementations;
original C remains the default and unlisted functions remain unported.

## Production entry and source selection

- `CONFIG_XNU_RUST_MBUF_CHAIN=1`: `m_copydata`, `m_cat`, `m_adj`, `m_length`,
  `m_chain_capacity`, `m_last`, `m_fixhdr`, `m_length2`, `m_getptr`, `m_append`,
  `m_pullup`, `m_copyup` in
  `bsd/kern/uipc_mbuf.c` dispatch to the Rust `mbuf-ffi` feature.
- `CONFIG_XNU_RUST_SOCKBUF=1`: `sbreserve`, `sbspace`, `sballoc`, `sbfree`, `sbdroprecord` in
  `bsd/kern/uipc_socket2.c` dispatch to the Rust `sockbuf-ffi` feature.
- Features/gates are independent. Enable the matching Rust feature/archive
  and C gate together. Enabling a C gate without its archive fails linkage.
- Existing UDP/TCP/IP/socket callers use the same public signatures. No
  alternate public APIs, packet formats or syscall contracts are introduced.
  The actual public `sbdroprecord` entry exercises the connected Rust accounting
  and record-drop path, native free callbacks and final record cleanup.
- The production Makefiles do not yet select/link this crate. `kernel/` is a
  target-link probe with a local panic handler, not a full-kernel runtime.
  A combined kernel must supply one shared no-unwind panic implementation.

`source-map.tsv` lists exactly which entry implementations moved.
`domain-inventory.tsv` records all paths in the declared networking lane:
`bsd/{net,netinet,netinet6,netkey,skywalk}`, socket/mbuf/uipc/mcache kernel
families and their specific public headers. The check script reconstructs that
set from the pin. It is an open task ledger, not a completion percentage.
Cross-domain process/VFS/VM/driver/build files stay in their owners' inventories.

## Ownership, ABI and synchronization

Rust uses opaque raw pointers and scalar C callbacks. It does **not** overlay
`mbuf`, `sockbuf`, `socket`, packet headers, protocol, allocator, VM or lock
structures. Native C handles field offsets, signed/authenticated pointers,
`mtod`, data-bound calculations, `m_capacity`, `m_has_mtype`, `bcopy`, `m_free`,
`m_get(M_WAITOK, type)`, M_DONTWAIT MGET/_MGET, `M_TRAILINGSPACE`,
readonly-cluster policy, m_copy_pkthdr/tag ownership and m_freem,
content filters and protocol/send-byte accounting. C asserts scalar widths.
No buffer references over possibly uninitialized storage are formed in Rust.
The copies retain native overlap semantics; Rust does not substitute memcpy.

Callers must keep finite live chains stationary and serialized as required by
original functions. Mutations require exclusive ownership or existing
socket/protocol locks. Read-only calls retain native caller synchronization;
`sbspace` may be an approximate unlocked peer-space observation in the existing
UNIX socket path. Raw C loads do not turn that into a Rust reference or an atomic
snapshot. No lock acquisition, unlock, wait/wakeup, retain, VM mapping or IOKit
interface is introduced. Interrupt/concurrency proofs remain open.

- `m_copydata` checks negative offset/length and missing nodes at the original
  points, preserving partial output before a later missing-node panic. Native
  panic retains the `m_copydata` diagnostic and never unwinds through Rust.
- `m_cat` retains the **strict** internal-capacity comparison, native free order
  and unchanged packet-header length. It never absorbs into an external mbuf.
- `m_adj` never frees/unlinks nodes. Whole-node head trims leave data pointers
  untouched; partial head trims advance data. Tail trimming leaves zero-length
  nodes linked and updates only the first packet header when present.
- `m_length` trusts the first packet header; `m_length2` sums actual nodes.
  `m_getptr` retains exact-end location and unchanged output offset on failure.
  `m_fixhdr` retains its native `VERIFY(M_PKTHDR)` before entering Rust.
- `m_append` consumes native writable trailing space, then allocates with the
  native M_WAITOK/type. Allocation failure retains the successfully appended
  prefix and increments packet length by actual bytes. Zero-length input does
  not allocate; readonly external storage is not written. It may sleep exactly
  where native m_get may sleep, so caller context requirements are unchanged.
- `m_pullup`/`m_copyup` preserve native validation/logs/VERIFY, strict in-place
  room checks, MHLEN refusal, allocator modes, max_protohdr extra copying and
  native packet-header/tag/classifier movement. Source nodes are freed in the
  same order; failure destroys the entire consumed chain, not a partial return.
  Copies preserve bcopy for pullup and memcpy for copyup. The native bridge is
  included after the original _MGET definitions, not a cloned allocator.
- `sbdroprecord` advances the record head before releasing nodes, calls Rust
  sbfree before each native MFREE and retains native SB_EMPTY_FIXUP. It consumes
  only the first record; later records and native allocator metadata stay valid.
- `sbreserve` retains limit refusal/clamping, uint32 multiplication and lowwater
  clamping. `sbspace` performs unsigned subtraction then signed comparison,
  KCTL/preconnect limiting, zero clamping and native pending-filter subtraction.
- `sballoc`/`sbfree` preserve byte/control/storage widths and callback order.
  Alloc updates total and unsent send bytes; free updates total only. Native
  protocol memory callbacks still see the counters after their mutations.
  Sendhead is cleared only under the original flag and pointer equality.
- No authorization/filter verdict, packet security label, checksum/tag/driver
  state, next-packet record link or notification branch is removed.

Signed overflow, negative node lengths, cyclic/dangling chains and invalid raw
pointer storage remain outside the original valid-call contract. Rust uses
explicit wrapping arithmetic where scalar translation requires it; this is not
an assertion that undefined original-C inputs are now supported. Tests do not
exercise invalid addresses or develop exploits.

## Behavioral evidence

`c-oracle` extracts the selected exact original function bodies and relevant
macros from the pinned git commit. It compiles three variants: pinned original,
actual changed default-gate C, and actual changed gate-on entries plus native
bridge includes. It checks each default body is byte-identical to the pin.
**These are function excerpts, not complete giant kernel translation units.**
The C-only host model intentionally has different field offsets. This checks
that Rust does not depend on guessed layouts; it is not an SDK layout proof.
Native allocator and accounting endpoints are logged model services, not a
replacement test of real zones/protocol atomics. No external packets are sent.

- 30,000 seeded chain cases: lengths, capacity, location, copying/zero lengths,
  copied tails/guards, overlapping copies, head/tail trim and fixed headers.
- 30,000 coalescing cases: exact capacity boundary, payload flattening, unchanged
  headers/record links and native free ordering.
- 100,000 reserve/space/accounting cases: limits, unsigned width edges, control
  mbuf types, KCTL/preconnect, filters, callback counts/order and sendhead.
- 20,000 two-record lifecycles through actual `sbdroprecord` entries, accounting,
  native free callback and actual `SB_EMPTY_FIXUP` macro.
- 30,000 append cases with native M_TRAILINGSPACE/M_WRITABLE policy, exact
  allocation wait/type logs, zero/no-space cases, successful growth and each
  allocation-failure point. Partial payload/header changes and all pool nodes
  are compared; native memory allocation is an injected model, not zone stress.
- 60,000 pullup/copyup cases: in-place versus new head, M_DONTWAIT modes,
  allocation failure, insufficient chains, zero/negative/too-large lengths,
  exact bounds, offset and max_protohdr combinations, returned head and copied
  payload, header movement, tag/classifier/scratch clearing and all free order.
  The pinned original m_copy_pkthdr body is a shared native service in these
  tests; its platform tag operations are logged/model endpoints, not live tags.
- Independent flattened-byte and counter expectations supplement three-way
  C differential comparisons. Every node's payload, metadata/guards, links,
  data position and free marker is compared, along with counters and callbacks.
- Eight documented fatal-input/VERIFY cases run in child processes. No longjmp
  or unwind crosses Rust. These are functional argument-validation checks.
- Both `CONTENT_FILTER=0` and `=1` are executable host configurations.

## Reproduction

Run from the worktree root with the shared compiler wrapper:

```sh
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-net-buffer
for cf in 0 1; do
  XNU_NET_TEST_CONTENT_FILTER=$cf ../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-net-buffer --all-features
  XNU_NET_TEST_CONTENT_FILTER=$cf ../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-net-buffer --all-features --release
done
../../with-rust cargo clippy --manifest-path rust-xnu/Cargo.toml -p xnu-net-buffer --all-targets --all-features -- -D warnings
../../with-rust cargo fmt --manifest-path rust-xnu/Cargo.toml -p xnu-net-buffer -- --check
../../with-rust sh rust-xnu/crates/xnu-net-buffer/tools/check-asan.sh
../../with-rust python3 rust-xnu/crates/xnu-net-buffer/tools/check-targets.py
python3 rust-xnu/crates/xnu-net-buffer/tools/check-source-ledger.py
```

ASan instruments both C variants/adapters and Rust. Leak detection is disabled
because container ptrace restrictions prevent LeakSanitizer startup; no leak
claim is made. Target checks build Rust staticlibs and exact C excerpts/adapters
for ARM64 softfloat ELF, x86_64 ELF, ARM64 Darwin and x86_64 Darwin, with CF/gates
both values. ARM64 reserves x18 (including rebuilt core); x86 uses no redzone.
ELF relocatable C-to-Rust links report their remaining dependency externals.
In these excerpts, sb_efficiency and m_get_common stand in for original-TU
statics; they are not new kernel exports. Real TUs retain those definitions.
The field callbacks are currently out-of-line; native performance is unproved.

Open gates: full native TUs and SDK/KDK build; actual C bounds annotations;
real struct/layout, 32-bit configurations and ARM64e/PAC checks; Mach-O kernel
linking; whole-kernel
panic/runtime/sections; target boot, network traffic, concurrency/interrupts,
allocator/refcount stress and performance. All remaining socket lifecycle,
protocol/route/Skywalk/driver source stays original. Neither target codegen nor
host differential success is a verified kernel replacement.
