# ARM64 source and architecture handoff

The ownership is ARM64 platform, not merely the selected 18 functions. The
machine-readable source ledger keeps original-active/unported rows for every
pinned path under the ARM/ARM64 machine directories and associated public ARM
ABI/platform headers. Other subsystem ownership is not taken over implicitly.

## Implemented production-path checkpoint

| Pinned source | Selected bodies | Original active / candidate / verified kernel |
|---|---|---|
| `osfmk/arm64/sleh.c` | `is_vm_fault`, `is_translation_fault`, `is_permission_fault`, `is_alignment_fault`, `is_parity_error`, `is_sync_external_abort`, `is_table_walk_error`, `inspect_instruction_abort`, `inspect_data_abort` | default C / gated Rust / no |
| `osfmk/arm/pmap/pmap_pt_geometry.h` | `ttn_index`, `pte_is_valid`, `tte_is_valid_table`, `tte_is_valid_block`, `tte_is_table`, `tte_is_block` | default C / gated Rust / no |
| `osfmk/arm64/arm_vm_init.c` | `phystokv`, `phystokv_range`, `ml_static_vtop` | default C / gated Rust / no |
| `osfmk/arm64/Makefile` | exports the new internal `rust_platform.h` build header | original build with extra header / no object-link selection / no |

## VM / pmap contract, coordinated with xnu18

- VM-facing `pmap_t` remains opaque to Rust. Its layout, locks, references,
  ASID/VMID and ledger ownership remain under `osfmk/arm/pmap/pmap.h`,
  `pmap_internal.h`, `pmap_data.h` and `osfmk/vm/pmap.h`.
- `arm_fast_fault(pmap_t, vm_map_address_t, vm_prot_t, bool, bool)` and all
  VM callbacks remain original C. `handle_user_abort` / `handle_kernel_abort`
  still select whether and how to call VM. Only their existing classifiers
  and inspector outputs can flow through the candidate.
- `pmap_ttne` retains min/max checks, target-level assertions, root/leaf bounds,
  block-demotion panic, table load ordering and physical table dereference.
  Geometry getters/`page_table_attr` are still C; Rust gets only scalar mask,
  shift and descriptor values. Stage-1/stage-2 AP fields are not changed.
- All mapping mutations (`pmap_enter`, remove/protect, nested maps), PV lists,
  memory accounting, page-table allocation/reclamation, page size transitions,
  concurrent walker synchronization and permission enforcement remain unported.
- `pmap.c`, `pmap_misc.c`, `pmap_cs.c`, `pmap_data.c`, `pmap_iommu.c`,
  `pmap_ppl_interface.c` and any SPTM counterparts remain active original code.
  TLB/cache protocols depend on `osfmk/arm64/tlb.h`, `caches_asm.s`,
  `osfmk/arm/caches.c`, `atomic.h`, `locks_arm.c`, barriers and CPU rendezvous.
  None is replaced or emulated by a successful integer decoder test.

## CPU context / scheduler contract, coordinated with xnu21

- `osfmk/mach/arm/thread_status.h` is authoritative. `arm_saved_state64` has
  x0..x28, fp, lr, sp, pc, cpsr/reserved, far, esr and conditional `jophash`.
  `arm_saved_state` is a flavor/count header plus a 32/64-bit state union,
  aligned to 16; `arm_context` also contains NEON saved state. The complete
  conditional ABI is **not duplicated into a guessed Rust struct**.
- `osfmk/arm64/genassym.c` generates offsets used by `locore.s`, `cswitch.s`,
  `exception_asm.h` and `start.s`. Configuration-specific offsets, SME, PAC,
  bounds instrumentation and 32-bit user context remain unverified in Rust.
- `cswitch.s` preserves x19..x29/SP/LR, d8..d15/FPCR, conditional SSBS/DIT/UAO
  and authenticated return/context behavior. `set_thread_registers` writes
  TPIDR_EL1=current thread, CPU_ACTIVE_THREAD, TPIDR_EL0=encoded CPU info,
  TPIDRRO_EL0=cthread self, CONTEXTIDR_EL1=low 32 thread-id bits.
- x18 remains reserved for platform/vector usage, not a new Rust per-CPU global.
  Low-level vector entry/return, exception stack checks, AST/preemption, DAIF,
  interrupt masking, user-state sanitization and speculation mitigations stay
  in original code. `pcb.c`, `cpu.c`, `sleh.c` handlers, `sme.c`, `arm/thread.h`,
  `cpu_data*.h` and machine routines still require full migration.
- The new object has no allocator, TLS, unwinder/panic handler or unresolved
  runtime dependency. C handles invalid-address panic. This does not establish
  a universal panic policy for the other Rust subsystems.

## Boot and platform boundary

- `start.s` enters original `arm_init`/`arm_init_cpu` and eventually original
  `arm_vm_init`; the boot trampoline also calls `phystokv`. Bootstrap table
  initialization, physical/virtual layout, device tree and kernelcache segment
  mapping remain in `arm_init.c`, `arm_vm_init.c`, `pexpert/arm` and ARM64 platform
  headers. Read-only-late globals retain their storage and protections.
- `osfmk/arm64/sptm/arm_init_sptm.c`, `start_sptm.s`, hibernation and secure
  resume paths, CPU bring-up, MMU/system registers, firmware/hypervisor calls,
  platform errors and implementation errata remain separate original paths.
- Apple platform register headers, `boot_args`, generated `assym.s`, config
  headers, section/link maps and SDK/KDK tooling are required to build/boot the
  real kernel. SDK/KDK and target devices are unavailable on this Linux host.
  The source's reference `doc/arm/arm_pmap.md` is absent from the pinned tree;
  no unavailable proprietary document is fabricated or marked complete.
- Original PAC, PPL, SPTM, PAN, kernel text protection, boot security and cache
  maintenance are not weakened. Gate rejection is explicit until authenticated
  calls and protected-section placement can be verified on appropriate targets.

## Next required checkpoints

1. Independently review the bridge and pinned-source fixtures; integrate without
   selecting the gate in any shipping build.
2. Establish a reviewed XNU-specific Rust compiler/ABI target and make/link rule,
   including protected text/data placement and all arm64e instrumentation.
3. Compile complete ARM64 C translation units with Apple headers/configuration,
   compare generated assym/layouts and link an actual development kernel.
4. Extend ownership through pmap traversal/mutations and full trap context while
   retaining concurrency, fault/recovery, PPL/SPTM and VM/scheduler invariants.
5. Only then select candidates for supported development targets and run actual
   boot, resume, SMP/VM stress, security regression and performance tests.

All other ARM64 source rows remain outstanding. This checkpoint must not be
used to mark whole `sleh.c`, `arm_vm_init.c`, pmap, boot, or XNU as rewritten.
