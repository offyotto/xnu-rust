#!/usr/bin/env python3
"""Check scheduler/dependency product objects inside a generated archive.
Adapted from xnu19's integer-only ARM64 disassembly audit. This deliberately
reports unresolved kernel/Rust dependencies instead of claiming a final link.
Core/compiler_builtins archive members and a whole-kernel call graph are not
certified by this check; no stack bound, PAC, native execution or boot claim.
"""
import re, subprocess, sys, tempfile
from pathlib import Path
archive=Path(sys.argv[1]).resolve()
members=subprocess.check_output(["llvm-ar","t",str(archive)],text=True).splitlines()
products=[n for n in members if n.startswith(("xnu_scheduler-","xnu_scheduler_kernel_static-","xnu_bitmap-","xnu_priority_queue-","xnu_libkern-"))]
assert len(products)>=5,products
all_symbols="";undefined=set()
with tempfile.TemporaryDirectory(prefix="scheduler-audit-") as d:
    for number,member in enumerate(products):
        obj=Path(d)/f"part-{number}.o"
        obj.write_bytes(subprocess.check_output(["llvm-ar","p",str(archive),member]))
        listing=subprocess.check_output(["llvm-objdump","--disassemble","--no-show-raw-insn",str(obj)],text=True)
        for line in listing.splitlines():
            if not re.match(r"\s*[0-9a-f]+:\s",line):continue
            instruction=line.split(":",1)[1]
            if re.search(r"\b(?:[vqdshbzp][0-9]+|za|x18|w18)\b|%[xyz]mm\d+|%st\(",instruction):
                raise SystemExit("Forbidden register in integer-only product: "+member+": "+line)
        all_symbols+=subprocess.check_output(["llvm-nm","--defined-only",str(obj)],text=True)
        undefined.update(subprocess.check_output(["llvm-nm","--undefined-only",str(obj)],text=True).splitlines())
expected=["runq_init","runq_enqueue","runq_dequeue","runq_remove","runq_peek","stats_update","timer_init","timer_start","timer_stop","timer_update"]
expected += ["wait_timer_expire", "wait_unblock", "wait_allowed_handoff", "wait_go", "wait_mark", "wait_interrupt_level", "wait_remove_handoff", "wait_prepare_handoff", "wait_quantum_init"]
for name in expected:
    assert re.search(r"\b_?xnu_sched_"+name+r"$",all_symbols,re.M),name
for name in ["insert","remove"]:
    assert re.search(r"\b_?xnu_sched_clutch_"+name+r"_(?:un)?tagged$",all_symbols,re.M),name
print(f"PASS {len(products)} product objects: 21 scheduler C exports; no FP/SIMD/SVE/SME/x18 register operands")
print("Unresolved product references (some resolve elsewhere in this archive):")
print("\n".join(sorted(undefined)))
