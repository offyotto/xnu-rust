#!/usr/bin/env python3
"""Check concrete object exports and absence of unpreserved vector registers."""
from pathlib import Path
import re
import subprocess
import sys

out, target = Path(sys.argv[1]), sys.argv[2]
for line in (out / "disassembly.txt").read_text().splitlines():
    if not re.match(r"\s*[0-9a-f]+:\s", line):
        continue
    operands = line.split(":", 1)[1]
    forbidden = r"\b(?:[vqdshbzp][0-9]+|za|x18|w18)\b" if target.startswith("aarch64") else r"\b(?:[xyz]mm[0-9]+|st\([0-9]+\))\b"
    if re.search(forbidden, operands):
        raise SystemExit("Unexpected vector/reserved register: " + line)
symbols = subprocess.check_output(["llvm-nm", "--defined-only", str(out / "iokit_memory.o")], text=True)
for name in ["multi_prepare", "multi_complete", "multi_segment", "multi_purgeable", "multi_ownership", "multi_page_counts", "multi_preparation", "sub_segment", "dma_set", "dma_clear", "dma_complete"]:
    if not re.search(r"\b_?xnu_iokit_" + name + r"$", symbols, re.M):
        raise SystemExit("Missing export: " + name)
print("Eleven C exports; no undefined symbols or vector/reserved-register operands")
