#!/usr/bin/env python3
"""Codegen actual gated VFS/network C translation units and the Rust archive. NOT an SDK link/boot test."""
import argparse
import os
from pathlib import Path
import subprocess

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--target', action='append', help='Rust target, repeatable')
parser.add_argument('--out', type=Path, default=Path('/tmp/xnu16-targets'))
args = parser.parse_args()
here = Path(__file__).resolve().parents[1]
root = here.parents[2]
args.out.mkdir(parents=True, exist_ok=True)
out = args.out.resolve()
def run(command, **kwargs):
    print('+', ' '.join(map(str, command)), flush=True)
    return subprocess.run(list(map(str, command)), check=True, **kwargs)
def no_includes(text):
    return '\n'.join(line for line in text.splitlines() if not line.startswith('#include <'))
prelude = (here / 'tests/prelude.h').read_text()
abi = no_includes((root / 'bsd/sys/utfconv.h').read_text())
source = no_includes((root / 'bsd/vfs/vfs_utfconv.c').read_text())
# No functions are extracted or rewritten here: this compiles the entire actual
# production translation unit, with only unavailable platform declarations shimmed.
unit = '#define PREFIX \n#define VARIANT 1\n#define XNU_RUST_UTFCONV 1\n' + prelude + '\n' + abi + '\n' + source
c = out / 'vfs_utfconv_candidate.c'
c.write_text(unit)
net_prelude = """#include <stdint.h>
#include <stddef.h>
#include <limits.h>
extern size_t strlen(const char *);
extern void *memcpy(void *, const void *, size_t);
extern void *memset(void *, int, size_t);
extern char *strchr(const char *, int);
extern int snprintf(char *, size_t, const char *, ...);
""" + no_includes((root / 'rust-xnu/crates/xnu-inet/tests/reference_prelude.h').read_text())
net_prelude = net_prelude.replace('reference_inet_', 'inet_').replace('static inline size_t reference_strlcpy', 'static inline __attribute__((unused)) size_t reference_strlcpy')
net_units = []
for name in ['aton', 'ntoa', 'pton', 'ntop']:
    body = no_includes((root / ('libkern/net/inet_' + name + '.c')).read_text())
    path = out / ('inet_' + name + '_candidate.c')
    path.write_text('#define XNU_RUST_INET 1\n' + net_prelude + '\n' + body)
    net_units.append((name, path))
for target in args.target or ['aarch64-unknown-none-softfloat', 'x86_64-unknown-none', 'aarch64-apple-darwin', 'x86_64-apple-darwin']:
    env = os.environ.copy()
    env['RUSTC_BOOTSTRAP'] = '1'
    env.setdefault('CARGO_HOME', '/tmp/xnu-04-cargo')
    env['CARGO_TARGET_DIR'] = str(out / 'cargo')
    flags = '-C panic=abort -C no-redzone=yes -C force-frame-pointers=yes'
    if target.startswith('aarch64'):
        flags += ' -Z fixed-x18=yes'
    env['RUSTFLAGS'] = flags
    run(['cargo', 'build', '--manifest-path', here/'kernel/Cargo.toml', '--release', '--target', target, '-Z', 'build-std=core', '--offline'], env=env)
    archive = out/'cargo'/target/'release/libxnu_bsd_kernel.a'
    symbols = subprocess.check_output(['llvm-nm', '--defined-only', str(archive)], text=True)
    for name in ['unicode_combinable', 'unicode_decomposeable', 'utf8_encodelen', 'utf8_encodestr', 'utf8_decodestr', 'utf8_validatestr', 'utf8_normalizestr', 'inet_aton', 'inet_pton', 'inet_ntop', 'inet_ntoa_r']:
        assert 'xnu_rust_' + name in symbols, (target, name)
    triple = {'aarch64-unknown-none-softfloat':'aarch64-none-elf', 'x86_64-unknown-none':'x86_64-none-elf'}.get(target, target)
    cflags = ['-mgeneral-regs-only', '-ffixed-x18'] if target.startswith('aarch64') else ['-mno-red-zone']
    if 'apple' in target: cflags += ['-mkernel']
    obj = out / (target + '-vfs_utfconv.o')
    run(['clang', '--target='+triple, '-ffreestanding', '-fno-builtin', '-fno-stack-protector', '-std=c11', '-O2', '-Wall', '-Wextra', '-Werror', '-Wno-sign-compare', '-fno-strict-aliasing', *cflags, '-c', c, '-I', root/'bsd/vfs', '-o', obj])
    undefined = subprocess.check_output(['llvm-nm', '--undefined-only', str(obj)], text=True)
    for name in ['utf8_encodestr', 'utf8_decodestr', 'utf8_validatestr', 'utf8_normalizestr']:
        assert 'xnu_rust_' + name in undefined, (target, name)
    net_objects = []
    for name, path in net_units:
        net_obj = out / (target + '-inet_' + name + '.o')
        run(['clang', '--target='+triple, '-ffreestanding', '-fno-builtin', '-fno-stack-protector', '-std=c11', '-O2', '-Wall', '-Wextra', '-Werror', '-Wno-sign-compare', *cflags, '-c', path, '-I', root/'libkern/net', '-o', net_obj])
        refs = subprocess.check_output(['llvm-nm', '--undefined-only', str(net_obj)], text=True)
        expected = 'xnu_rust_inet_' + ('ntoa_r' if name == 'ntoa' else name)
        assert expected in refs, (target, expected)
        net_objects.append(net_obj)
    if 'apple' not in target:
        linked = out / (target + '-candidate-relocatable.o')
        run(['ld.lld', '-r', obj, *net_objects, archive, '-o', linked])
        unresolved = subprocess.check_output(['llvm-nm', '--undefined-only', str(linked)], text=True)
        allowed = {'bsd_harness_allocate', 'bsd_harness_deallocate', 'panic', 'memcpy', 'memset', 'memcmp', 'memmove', 'bcmp'}
        names = {line.split()[-1] for line in unresolved.splitlines() if line.strip()}
        assert names <= allowed, (target, names - allowed)
        print('Relocatable candidate link; remaining external services:', sorted(names))
    print(target, 'archive exports and actual C-to-Rust references verified; not kernel-linked')
