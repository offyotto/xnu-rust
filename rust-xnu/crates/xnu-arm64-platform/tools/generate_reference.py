#!/usr/bin/env python3
"""Extract *actual* pinned and current function bodies; never reimplement oracle.
Only header/platform scaffolding is supplied. Reference-tests only, not product.
"""
import hashlib
import json
from pathlib import Path
import re
import subprocess
import sys

HERE = Path(__file__).resolve().parent.parent
ROOT = HERE.parents[2]
PIN = "f6217f891ac0bb64f3d375211650a4c1ff8ca1ea"
OUT = Path(sys.argv[1])
OUT.mkdir(parents=True, exist_ok=True)
PATHS = ["osfmk/arm64/sleh.c", "osfmk/arm64/arm_vm_init.c",
         "osfmk/arm/pmap/pmap_pt_geometry.h", "osfmk/arm64/proc_reg.h", "osfmk/mach/vm_prot.h"]
original = {p: subprocess.check_output(["git", "show", f"{PIN}:{p}"], cwd=ROOT).decode() for p in PATHS}
current = {p: (ROOT / p).read_text() for p in PATHS}

def extract(source, signature):
    start = source.index(signature + "(")
    brace = source.index("{", start)
    depth, end = 1, brace + 1
    while depth:
        if source[end] == "{": depth += 1
        if source[end] == "}": depth -= 1
        end += 1
    return source[start:end] + "\n"

faults = ["is_vm_fault", "is_translation_fault", "is_permission_fault", "is_alignment_fault",
          "is_parity_error", "is_sync_external_abort", "is_table_walk_error"]
inspectors = ["inspect_instruction_abort", "inspect_data_abort"]
boots = ["phystokv", "phystokv_range", "ml_static_vtop"]
geometry = ["pte_is_valid", "tte_is_valid_table", "tte_is_valid_block", "tte_is_table", "tte_is_block"]
reg = original[PATHS[3]]
constants = re.search(r"typedef enum \{[^{}]*FSC_TRANSLATION_FAULT_L0[^{}]*\} fault_status_t;", reg).group()
for macro in ["ISS_IA_FSC_MASK", "ISS_IA_FSC", "ISS_DA_FSC_MASK", "ISS_DA_FSC",
              "ISS_DA_WNR_SHIFT", "ISS_DA_WNR", "ISS_DA_CM_SHIFT", "ISS_DA_CM",
              "ARM_PTE_TYPE_MASK", "ARM_PTE_TYPE_VALID", "ARM_TTE_TYPE_MASK", "ARM_TTE_VALID",
              "ARM_TTE_TYPE_TABLE", "ARM_TTE_TYPE_BLOCK"]:
    constants += "\n" + re.search(r"^#define " + macro + r"(?=\s|\().*$", reg, re.M).group()
for macro in ["VM_PROT_READ", "VM_PROT_WRITE", "VM_PROT_EXECUTE"]:
    constants += "\n" + re.search(r"^#define " + macro + r"\s.*$", original[PATHS[4]], re.M).group()

metadata = {"pin": PIN, "pinned_sources_sha256": {p: hashlib.sha256(s.encode()).hexdigest() for p,s in original.items()}, "fixtures": {}}
for variant in ["ref", "fallback", "candidate"]:
    sources = original if variant == "ref" else current
    bodies = ""
    for name in faults:
        bodies += extract(sources[PATHS[0]], "static inline int\n" + name)
    for name in inspectors:
        bodies += extract(sources[PATHS[0]], "static void\n" + name)
    for name in boots:
        bodies += extract(sources[PATHS[1]], ("vm_offset_t" if name == "ml_static_vtop" else "vm_map_address_t") + "\n" + name)
    for signature in ["pt_attr_va_valid_mask", "pt_attr_ln_index_mask", "pt_attr_ln_shift"]:
        begin = "__unused static inline uint64_t\n" if signature != "pt_attr_va_valid_mask" else "static inline uint64_t\n"
        bodies += extract(sources[PATHS[2]], begin + signature)
    bodies += extract(sources[PATHS[2]], "static inline unsigned int\nttn_index")
    for name in geometry:
        bodies += extract(sources[PATHS[2]], "static inline bool\n" + name)
    for t6020 in [0, 1]:
        prefix = f"{variant}{t6020}"
        content = f"#define CONFIG_XNU_RUST_ARM64_PLATFORM {int(variant == 'candidate')}\n#define XNU_RUST_T6020 {t6020}\n"
        if t6020: content += "#define ARM64_BOARD_CONFIG_T6020 1\n"
        for name in boots: content += f"#define {name} {prefix}_{name}\n"
        content += (HERE / "tests/reference_prelude.h").read_text() + "\n" + constants + "\n" + bodies
        content += (HERE / "tests/reference_wrappers.c").read_text().replace("PREFIX", prefix)
        (OUT / f"{prefix}.c").write_text(content)
        metadata["fixtures"][prefix] = hashlib.sha256(content.encode()).hexdigest()
(OUT / "reference-metadata.json").write_text(json.dumps(metadata, indent=2) + "\n")
