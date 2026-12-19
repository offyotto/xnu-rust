#!/usr/bin/env python3
"""Compile pinned/current original production bodies, never copied models."""
from pathlib import Path
import hashlib
import json
import re
import subprocess
import sys

HERE = Path(__file__).resolve().parents[1]
ROOT = HERE.parents[2]
UPSTREAM = "f6217f891ac0bb64f3d375211650a4c1ff8ca1ea"
SOURCE = "pexpert/gen/bootargs.c"
NAMES = ["PE_boot_args", "SecureDTLookupEntry", "SecureDTGetProperty", "IODTGetDefault",
         "PE_parse_boot_argn", "PE_parse_boot_arg_str", "PE_boot_arg_uint64_eq",
         "PE_get_default", "PE_imgsrc_mount_supported", "get_range_bounds"]

def generate(out):
    out.mkdir(parents=True, exist_ok=True)
    baseline = subprocess.check_output(["git", "show", f"{UPSTREAM}:{SOURCE}"], cwd=ROOT).decode()
    current = (ROOT / SOURCE).read_text()
    hashes = {"upstream": UPSTREAM, "source": SOURCE,
              "pinned_sha256": hashlib.sha256(baseline.encode()).hexdigest(),
              "candidate_sha256": hashlib.sha256(current.encode()).hexdigest()}
    for kind, source in [("ref", baseline), ("fallback", current), ("candidate", current)]:
        source = re.sub(r"^#include <pexpert/(pexpert|device_tree)\.h>\n", "", source, flags=re.M)
        for arch in ["x86", "arm"]:
            prefix = f"{kind}_{arch}"
            prelude = (HERE / "tests/reference_prelude.h").read_text()
            symbols = "\n".join(f"#define {n} {prefix}_{n}" for n in NAMES)
            # Prelude declaration names must receive the same symbol prefixes.
            text = symbols + "\n" + prelude
            if arch == "arm":
                text += "\n#undef __x86_64__\n#define __aarch64__ 1\n"
            text += f"\n#define CONFIG_XNU_RUST_BOOTARGS {int(kind == 'candidate')}\n"
            text += f"#define ENTRY(n) {prefix}_##n\n"
            text += f'\n#line 1 "{SOURCE}:{kind}"\n' + source
            text += "\n" + (HERE / "tests/reference_wrappers.c").read_text()
            (out / f"{prefix}.c").write_text(text)
    (out / "reference-inputs.json").write_text(json.dumps(hashes, indent=2) + "\n")

if __name__ == "__main__":
    generate(Path(sys.argv[1]))
