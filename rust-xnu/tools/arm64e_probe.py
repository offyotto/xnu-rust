#!/usr/bin/env python3
"""Attempt the exact requested kernel staticlib; record failures, never approve it."""
from __future__ import annotations

import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys

import aggregate
import ptrauth_guard

ROOT = aggregate.ROOT
SPEC = ROOT / "rust-xnu/kernel/targets/arm64e-apple-xnu.json"
FLAGS = ["-C", "panic=abort", "-C", "no-redzone=yes", "-C", "force-unwind-tables=no",
         "-C", "force-frame-pointers=yes", "-C", "no-vectorize-loops", "-C", "no-vectorize-slp", "-Zfixed-x18"]


def validate_spec(spec):
    required = {"llvm-target": "arm64e-apple-macosx", "arch": "aarch64", "vendor": "apple",
                "binary-format": "mach-o", "archive-format": "darwin", "disable-redzone": True,
                "code-model": "kernel", "panic-strategy": "abort", "default-uwtable": False,
                "requires-uwtable": False, "dynamic-linking": False, "has-thread-local": False,
                "relocation-model": "static", "target-pointer-width": 64}
    for key, value in required.items():
        if spec.get(key) != value:
            raise ValueError(f"Target constraint changed: {key} must be {value!r}")
    features = set(spec.get('features', '').split(','))
    if features != {'+v8.3a', '-neon', '-fp-armv8', '+strict-align', '+pauth'}:
        raise ValueError("Do not re-enable SIMD/FP or remove pointer authentication to make this target compile")
    if any(spec.get(k) for k in ('abi', 'rustc-abi', 'llvm-floatabi')):
        raise ValueError("An unverified softfloat ABI must not be substituted for the requested Apple ABI")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--out', type=Path, required=True)
    args = parser.parse_args()
    forbidden = [k for k, v in os.environ.items() if v and (
        k in ('RUSTFLAGS', 'CARGO_ENCODED_RUSTFLAGS', 'RUSTC_WRAPPER', 'RUSTC_WORKSPACE_WRAPPER')
        or (k.startswith('CARGO_TARGET_') and k != 'CARGO_TARGET_DIR') or k.startswith('CARGO_PROFILE_'))]
    if forbidden:
        raise ValueError('Unset unreviewed build environment: ' + ', '.join(sorted(forbidden)))
    validate_spec(json.loads(SPEC.read_text()))
    out = args.out.resolve()
    out.mkdir(parents=True, exist_ok=True)
    manifest = aggregate.load_manifest()
    aggregate.inventory(manifest)
    selected = [c for c in manifest['components'] if c['architecture'] in ('lp64', 'aarch64')]
    aggregate.generate_project(selected, out / 'project', False)
    pac = ptrauth_guard.inventory()
    (out / 'ptrauth-inventory.json').write_text(json.dumps(pac, indent=2) + '\n')
    try:
        ptrauth_guard.require_c_shims(pac)
    except ValueError as error:
        pac_error = str(error)
        print('PAC BLOCKER: ' + pac_error, flush=True)
    # The generated aggregate and every callback-bearing module have hard
    # compile_error gates. Running Cargo here is a genuine build attempt, not
    # permission to use its output, even if future target parsing succeeds.
    env = os.environ.copy()
    env.update(RUSTC_BOOTSTRAP='1', CARGO_ENCODED_RUSTFLAGS='\x1f'.join(FLAGS),
               CARGO_TARGET_DIR=str(out / 'cargo'), CARGO_INCREMENTAL='0')
    command = ['cargo', 'build', '--manifest-path', str(out / 'project/Cargo.toml'), '--release',
               '--target', str(SPEC), '-Zjson-target-spec', '-Zbuild-std=core,compiler_builtins', '--offline']
    print('+ ' + ' '.join(command), flush=True)
    result = subprocess.run(command, env=env, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    (out / 'build.log').write_text(result.stdout)
    print(result.stdout, end='')
    archive = out / 'cargo/arm64e-apple-xnu/release/libxnu_kernel_aggregate.a'
    report = {'schema': 1, 'status': 'blocked-not-an-approved-kernel-target', 'cargo_exit': result.returncode,
              'command': command, 'rustflags': FLAGS, 'staticlib_exists': archive.exists(),
              'ptrauth_blocker': pac_error, 'native_kernel_verified': False,
              'source_commit': aggregate.output(['git', '-C', ROOT, 'rev-parse', 'HEAD']).strip(),
              'rustc': aggregate.output(['rustc', '-vV']), 'target_spec_sha256': hashlib.sha256(SPEC.read_bytes()).hexdigest(),
              'build_log_sha256': hashlib.sha256(result.stdout.encode()).hexdigest(),
              'components': [c['name'] for c in selected]}
    (out / 'result.json').write_text(json.dumps(report, indent=2) + '\n')
    print(f"BLOCKED: cargo exit {result.returncode}; staticlib exists: {archive.exists()}; no native link/boot performed")
    return 1


if __name__ == '__main__':
    try:
        sys.exit(main())
    except (ValueError, subprocess.CalledProcessError) as error:
        print('arm64e-probe: ' + str(error), file=sys.stderr)
        sys.exit(1)
