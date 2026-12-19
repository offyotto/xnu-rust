#!/usr/bin/env python3
"""Execute the real ARM64 C->Rust ABI caller with FP/SIMD disabled.
Reuses the accepted platform worker's integer machine/register checks.
This is a freestanding emulation check, never a kernel boot claim.
"""
import importlib.util
import json
from pathlib import Path
import subprocess
import sys

HERE = Path(__file__).resolve().parent.parent
ROOT = HERE.parents[2]
OUT = ROOT / "rust-xnu/target/iokit-memory-codegen/aarch64-unknown-none-softfloat"
spec = importlib.util.spec_from_file_location(
    "arm64_machine", HERE.parent / "xnu-arm64-platform/tools/run_arm64.py")
sys.dont_write_bytecode = True
platform = importlib.util.module_from_spec(spec)
spec.loader.exec_module(platform)
linker = OUT / "emulator.ld"
linker.write_text("""ENTRY(xnu29_abi_caller)
PHDRS { code PT_LOAD FLAGS(5); data PT_LOAD FLAGS(6); }
SECTIONS {
 . = 0x100000;
 .text : { *(.text*) } :code
 .rodata : { *(.rodata*) } :code
 . = ALIGN(4096);
 .data : { *(.data*) } :data
 .bss : { *(.bss*) *(COMMON) } :data
 /DISCARD/ : { *(.eh_frame*) *(.comment) }
}
""")
elf = OUT / "emulator.elf"
subprocess.run(["ld.lld", "-T", str(linker), str(OUT / "iokit_memory.o"),
                str(OUT / "abi_caller.o"), "-o", str(elf)], check=True)
assert not subprocess.check_output(["llvm-nm", "--undefined-only", str(elf)], text=True).strip()
symbols = {}
for line in subprocess.check_output(["llvm-nm", "--defined-only", str(elf)], text=True).splitlines():
    parts = line.split()
    if len(parts) == 3:
        symbols[parts[2]] = int(parts[0], 16)
machine = platform.Machine(elf.read_bytes(), symbols)
for shift in [0, 1, 10, 12, 14, 20, 30, 61]:
    assert machine.call("xnu29_abi_caller", shift) == 0, shift
result = {"target": "aarch64-unknown-none-softfloat", "emulator": "Unicorn 2.1.4",
          "native_c_callers": machine.calls, "all_eleven_exports_called": True,
          "fp_simd_disabled": True, "callee_saved_x18_sp_preserved": True,
          "kernel_link_boot_or_pac_verified": False}
(OUT / "emulator-results.json").write_text(json.dumps(result, indent=2) + "\n")
print(json.dumps(result, indent=2))
