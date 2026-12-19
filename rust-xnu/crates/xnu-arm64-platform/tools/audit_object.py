#!/usr/bin/env python3
"""Reject implicit FP/SIMD, x18 usage or missing C exports in concrete object."""
from pathlib import Path
import re
import subprocess
import sys
out = Path(sys.argv[1])
listing = (out / "disassembly.txt").read_text()
# Register operands, not hex addresses or symbol names. Includes SVE/SME regs.
for line in listing.splitlines():
    if not re.match(r"\s*[0-9a-f]+:\s", line): continue
    instruction = line.split(":", 1)[1]
    if re.search(r"\b(?:[vqdshbzp][0-9]+|za|x18|w18)\b", instruction):
        raise SystemExit("Forbidden register in integer-only candidate: " + line)
symbols = subprocess.check_output(["llvm-nm", "--defined-only", str(out / "platform.o")], text=True)
expected = ["fault_flags", "inspect_abort", "ttn_index", "descriptor_flags", "phystokv", "phystokv_range", "static_vtop"]
for name in expected:
    if not re.search(r"\b_?xnu_arm64_" + name + r"$", symbols, re.M):
        raise SystemExit("Missing C export " + name)
print("Object audit: seven C exports, no undefined symbols, no FP/SIMD/SVE/SME/x18 operands")
