#!/usr/bin/env python3
"""Four-target candidate codegen + ELF relocatable link, NOT native kernel proof."""
import argparse
import os
import re
from pathlib import Path
import subprocess

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--target', action='append')
parser.add_argument('--out', type=Path, default=Path('/tmp/xnu23-targets'))
args = parser.parse_args()
here = Path(__file__).resolve().parents[1]
root = here.parents[2]
out = args.out.resolve()
out.mkdir(parents=True, exist_ok=True)
def run(command, **kw):
    print('+', ' '.join(map(str, command)), flush=True)
    return subprocess.run(list(map(str, command)), check=True, **kw)
def pinned(path):
    return subprocess.check_output(['git', 'show', 'f6217f891ac0bb64f3d375211650a4c1ff8ca1ea:' + path], cwd=root, text=True)
def function(source, name):
    pos = source.index('\n' + name + '(')
    start = source.rindex('\n', 0, pos) + 1
    end = source.index('\n}\n', pos) + 3
    return source[start:end]
constants = ''
for path, prefixes in [('bsd/sys/vnode.h', ('#define VNODE_',)), ('bsd/sys/vnode_internal.h', ('#define VL_', '#define VISDIRTY')), ('bsd/sys/errno.h', ('#define ENOENT', '#define ENODEV', '#define EINVAL'))]:
    constants += '\n'.join(line for line in pinned(path).splitlines() if line.startswith(prefixes)) + '\n'
source = (root/'bsd/vfs/vfs_subr.c').read_text()
bridge = source[source.index('/* XNU_RUST_VNODE_ADAPTER_BEGIN */'):source.index('/* XNU_RUST_VNODE_ADAPTER_END */')]
names = ['vget_internal', 'vnode_get', 'vnode_get_locked', 'vnode_getwithvid', 'vnode_getwithvid_drainok', 'vnode_getwithref', 'vnode_getwithref_noblock', 'vnode_getalways', 'vnode_getalways_from_pager', 'vnode_put_internal_locked', 'vnode_put_locked', 'vnode_put', 'vnode_put_from_pager', 'vnode_getiocount', 'vnode_dropiocount']
unit = '#define XNU_RUST_VNODE 1\n#define DIAGNOSTIC 1\n#define CONFIG_IOCOUNT_TRACE 1\n' + constants + (here/'tests/target_prelude.h').read_text() + bridge + ''.join(function(source, name) for name in names)
c = out/'vnode_candidate.c'
c.write_text(unit)
exports = ['xnu_rust_vnode_' + name for name in ['get_locked', 'getiocount', 'dropiocount', 'put_locked']]
for target in args.target or ['aarch64-unknown-none-softfloat', 'x86_64-unknown-none', 'aarch64-apple-darwin', 'x86_64-apple-darwin']:
    env = os.environ.copy()
    env['RUSTC_BOOTSTRAP'] = '1'
    env.setdefault('CARGO_HOME', '/tmp/xnu-04-cargo')
    env['CARGO_TARGET_DIR'] = str(out/'cargo')
    env['RUSTFLAGS'] = '-C panic=abort -C no-redzone=yes -C force-frame-pointers=yes' + (' -Z fixed-x18=yes' if target.startswith('aarch64') else '')
    run(['cargo', 'build', '--manifest-path', here/'kernel/Cargo.toml', '--release', '--target', target, '-Z', 'build-std=core', '--offline'], env=env)
    archive = out/'cargo'/target/'release/libxnu_vfs_vnode_kernel.a'
    symbols = subprocess.check_output(['llvm-nm', '--defined-only', archive], text=True)
    for symbol in exports:
        assert symbol in symbols, (target, symbol)
    triple = {'aarch64-unknown-none-softfloat': 'aarch64-none-elf', 'x86_64-unknown-none': 'x86_64-none-elf'}.get(target, target)
    flags = ['-mgeneral-regs-only', '-ffixed-x18'] if target.startswith('aarch64') else ['-mno-red-zone']
    if 'apple' in target:
        flags += ['-mkernel']
    obj = out/(target + '-vnode.o')
    run(['clang', '--target='+triple, '-ffreestanding', '-fno-builtin', '-fno-stack-protector', '-std=c11', '-O2', '-Wall', '-Wextra', '-Werror', '-Wno-unused-function', *flags, '-c', c, '-I', root/'bsd/vfs', '-o', obj])
    refs = subprocess.check_output(['llvm-nm', '--undefined-only', obj], text=True)
    # dropiocount is static and in this extracted slice only reached from the
    # original-disabled put branch, so its C wrapper can be removed by clang.
    for symbol in [exports[0], exports[1], exports[3]]:
        assert symbol in refs, (target, symbol)
    if 'apple' not in target:
        linked = out/(target + '-vnode-linked.o')
        run(['ld.lld', '-r', obj, archive, '-o', linked])
        undefined = subprocess.check_output(['llvm-nm', '--undefined-only', linked], text=True)
        names = {line.split()[-1] for line in undefined.splitlines() if line.strip()}
        allowed = {'panic', 'memset', 'memcpy', 'memcmp', 'bcmp', 'memmove', 'VNOP_INACTIVE', 'current_thread', 'lck_mtx_assert', 'msleep', 'record_vp', 'ubc_cs_free_and_vnode_unlock', 'vfs_context_current', 'vfs_isunmount', 'vnode_async_list_add', 'vnode_drop_and_unlock', 'vnode_hold', 'vnode_istty', 'vnode_list_add', 'vnode_list_remove', 'vnode_lock_convert', 'vnode_lock_spin', 'vnode_reclaim_internal', 'vnode_unlock', 'wakeup'}
        assert names <= allowed, (target, names - allowed)
        assert not any(name.startswith('xnu_rust') for name in names)
        disassembly = subprocess.check_output(['llvm-objdump', '-d', '--no-show-raw-insn', linked], text=True)
        instructions = '\n'.join(line.split(':', 1)[1] for line in disassembly.splitlines() if re.match(r'\s*[0-9a-f]+:', line))
        forbidden = r'\b(?:[qds][0-9]+|[wx]18)\b|\bv[0-9]+\.[0-9]*[bhsdq]\b' if target.startswith('aarch64') else r'\b(?:[xyz]mm|mm)[0-9]+\b'
        assert re.search(forbidden, instructions) is None, (target, 'forbidden FP/SIMD/reserved register')
        (out/(target + '-vnode.dis')).write_text(disassembly)
        print('ELF relocatable link and FP/SIMD/reserved-register scan passed. Remaining native services:', sorted(names))
    print(target, 'private ABI + actual entry codegen passed; native SDK/link/boot OPEN')
