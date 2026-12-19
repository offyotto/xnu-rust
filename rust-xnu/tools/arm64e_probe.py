#!/usr/bin/env python3
"""Attempt the guarded arm64e staticlib and inspect real emitted Mach-O artifacts."""
from __future__ import annotations

import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

import aggregate
import arm64e_audit
import ptrauth_guard

ROOT = aggregate.ROOT
SPEC = ROOT / "rust-xnu/kernel/targets/arm64e-apple-xnu.json"
WITNESS = ROOT / "rust-xnu/kernel/verification/arm64e-softfloat/witness.rs"
FLAGS = ["-C", "panic=abort", "-C", "no-redzone=yes", "-C", "force-unwind-tables=no",
         "-C", "force-frame-pointers=yes", "-C", "no-vectorize-loops", "-C", "no-vectorize-slp",
         "-Zfixed-x18", "-Zbranch-protection=pac-ret,b-key"]


def validate_spec(spec):
    required = {"llvm-target": "arm64e-apple-macosx", "arch": "aarch64", "vendor": "apple",
                "os": "macos", "cpu": "apple-m1", "abi": "softfloat", "rustc-abi": "softfloat",
                "binary-format": "mach-o", "archive-format": "darwin", "disable-redzone": True,
                "code-model": "small", "panic-strategy": "abort", "default-uwtable": False,
                "requires-uwtable": False, "dynamic-linking": False, "has-thread-local": False,
                "relocation-model": "static", "target-pointer-width": 64}
    for key, value in required.items():
        if spec.get(key) != value:
            raise ValueError(f"Target constraint changed: {key} must be {value!r}")
    if spec.get('features') != '+v8a,+strict-align,-neon' or spec.get('llvm-floatabi'):
        raise ValueError('Use the exact arm64e softfloat feature contract; no conflicting LLVM float ABI override')


def run_logged(command, log, env):
    print('+ ' + ' '.join(map(str, command)), flush=True)
    result = subprocess.run(command, env=env, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    log.write_text(result.stdout)
    print(result.stdout, end='', flush=True)
    return result


def witness_command(deps, out):
    core = list(deps.glob('libcore-*.rlib'))
    builtins = list(deps.glob('libcompiler_builtins-*.rlib'))
    if len(core) != 1 or len(builtins) != 1:
        return None
    return ['rustc', '--edition=2024', '--crate-type', 'rlib', '--crate-name', 'xnu_arm64e_witness',
            '--emit=obj', '-Copt-level=3', '-Ccodegen-units=1', '-Zunstable-options', *FLAGS,
            '--target', str(SPEC), '--extern', f'core={core[0]}', '--extern', f'compiler_builtins={builtins[0]}',
            '-L', f'dependency={deps}', str(WITNESS), '-o', str(out)]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--out', type=Path, required=True)
    args = parser.parse_args()
    forbidden = [k for k, v in os.environ.items() if v and (
        k in ('RUSTFLAGS', 'CARGO_ENCODED_RUSTFLAGS', 'RUSTC', 'RUSTC_WRAPPER', 'RUSTC_WORKSPACE_WRAPPER', 'RUST_TARGET_PATH')
        or (k.startswith('CARGO_TARGET_') and k != 'CARGO_TARGET_DIR') or k.startswith('CARGO_PROFILE_'))]
    if forbidden:
        raise ValueError('Unset unreviewed build environment: ' + ', '.join(sorted(forbidden)))
    validate_spec(json.loads(SPEC.read_text()))
    out = args.out.resolve()
    out.mkdir(parents=True, exist_ok=True)
    # Do not mistake stale dependencies/archives for output of this attempt.
    run_dir = Path(tempfile.mkdtemp(prefix='run-', dir=out))
    manifest = aggregate.load_manifest()
    aggregate.inventory(manifest)
    selected = [c for c in manifest['components'] if c['architecture'] in ('lp64', 'aarch64')]
    aggregate.generate_project(selected, run_dir / 'project', False)
    ffi = arm64e_audit.check_ffi_sources(ROOT, selected, [run_dir / 'project/lib.rs', WITNESS])
    print(f"FFI source gate: {ffi['rust_sources_checked']} Rust sources, {ffi['native_bridge_headers_checked']} bridge headers; no floating-point types", flush=True)
    pac = ptrauth_guard.inventory()
    (run_dir / 'ptrauth-inventory.json').write_text(json.dumps(pac, indent=2) + '\n')
    if pac['native_protected_tokens'] or any(not row['guarded'] for row in pac['callbacks']):
        raise ValueError('Unguarded PAC boundary; refusing even a diagnostic Cargo invocation')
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
               CARGO_TARGET_DIR=str(run_dir / 'cargo'), CARGO_INCREMENTAL='0')
    cfg_command = ['rustc', '-Zunstable-options', *FLAGS, '--target', str(SPEC), '--print', 'cfg']
    cfg = run_logged(cfg_command, run_dir / 'cfg.log', env)
    required_cfg = {'panic="abort"', 'target_abi="softfloat"', 'target_arch="aarch64"',
                    'target_os="macos"', 'target_vendor="apple"', 'target_feature="paca"'}
    cfg_lines = set(cfg.stdout.splitlines())
    if cfg.returncode or not required_cfg <= cfg_lines or 'target_feature="neon"' in cfg_lines:
        raise ValueError('Rust target did not confirm the requested Apple softfloat/PAuth cfg; not building')
    command = ['cargo', 'build', '--manifest-path', str(run_dir / 'project/Cargo.toml'), '--release',
               '--target', str(SPEC), '-Zjson-target-spec', '-Zbuild-std=core,compiler_builtins',
               '--offline', '--keep-going', '--jobs', '2']
    result = run_logged(command, run_dir / 'build.log', env)
    release = run_dir / 'cargo/arm64e-apple-xnu/release'
    archive = release / 'libxnu_kernel_aggregate.a'
    deps = release / 'deps'
    witness = run_dir / 'integer-witness.o'
    wc = witness_command(deps, witness)
    witness_result = run_logged(wc, run_dir / 'witness.log', env) if wc else None
    witness_status = witness_result.returncode if witness_result else None
    # Disassemble everything the invocation genuinely produced. None of these
    # individual rlibs or the standalone integer object is a substitute archive.
    artifacts = sorted(deps.glob('*.rlib'))
    if witness_status == 0 and witness.exists():
        artifacts.append(witness)
    if archive.exists():
        artifacts.append(archive)
    audits = []
    for artifact in artifacts:
        try:
            audits.append(arm64e_audit.audit_path(artifact, run_dir / 'disassembly'))
        except subprocess.CalledProcessError as error:
            audits.append({'artifact': str(artifact), 'strict_policy_pass': False, 'tool_failure': str(error)})
            print(f"DISASSEMBLY FAILED: {artifact.name}: {error}", flush=True)
    blocked_crates = sorted(set(re.findall(r'^error: could not compile `([^`]+)`', result.stdout, re.M)))
    report = {'schema': 1, 'status': 'blocked-not-an-approved-kernel-target', 'cargo_exit': result.returncode,
              'command': command, 'rustflags': FLAGS, 'staticlib_exists': archive.exists(),
              'ptrauth_blocker': pac_error, 'native_kernel_verified': False,
              'source_commit': aggregate.output(['git', '-C', ROOT, 'rev-parse', 'HEAD']).strip(),
              'rustc': aggregate.output(['rustc', '-vV']), 'target_spec_sha256': hashlib.sha256(SPEC.read_bytes()).hexdigest(),
              'build_log_sha256': hashlib.sha256(result.stdout.encode()).hexdigest(),
              'components': [c['name'] for c in selected], 'run_directory': str(run_dir),
              'cfg_command': cfg_command, 'ffi_source_gate': ffi, 'blocked_crates': blocked_crates,
              'integer_witness_command': wc, 'integer_witness_exit': witness_status,
              'strict_lr_policy': 'each LR-saving symbol block has prior PACIBSP and RETAB, not any other return',
              'artifact_audits': audits}
    serialized = json.dumps(report, indent=2) + '\n'
    (run_dir / 'result.json').write_text(serialized)
    (out / 'result.json').write_text(serialized)
    print(f"Evidence: {run_dir}", flush=True)
    print(f"BLOCKED: cargo exit {result.returncode}; staticlib exists: {archive.exists()}; no native link/boot performed")
    return 1


if __name__ == '__main__':
    try:
        sys.exit(main())
    except (ValueError, subprocess.CalledProcessError) as error:
        print('arm64e-probe: ' + str(error), file=sys.stderr)
        sys.exit(1)
