#!/usr/bin/env python3
"""Execute actual original-entry C -> Rust objects on x86_64/AArch64 in Unicorn.
This is instruction/ABI parity, NOT native firmware, privileged boot or hardware.
"""
from pathlib import Path
import hashlib
import json
import random
import struct
import subprocess
import sys

from unicorn import Uc, UC_ARCH_ARM64, UC_ARCH_X86, UC_MODE_ARM, UC_MODE_64
import unicorn.arm64_const as arm
import unicorn.x86_const as x86
import check_codegen as codegen
import generate_reference

HERE, ROOT = codegen.HERE, codegen.ROOT
CODE, STOP, DATA, STACK = 0x100000, 0x1ff000, 0x300000, 0x400000
MASK = (1 << 64) - 1

def build(target, out):
    fixtures = out / "oracles"
    generate_reference.generate(fixtures)
    arch = "arm" if target.startswith("aarch64") else "x86"
    flags = codegen.compile_flags(target)
    objects = [out / "bootargs.o", out / "abi-c.o"]
    for variant in ["ref", "fallback", "candidate"]:
        path = fixtures / f"{variant}_{arch}.c"
        text = path.read_text().replace("#include <string.h>", "void *memcpy(void *, const void *, size_t);\nvoid *memset(void *, int, size_t);\nsize_t strlen(char const *);\nint strcmp(char const *, char const *);\nint strncmp(char const *, char const *, size_t);")
        text = text.replace("#include <assert.h>", "#define assert(c) do { if (!(c)) __builtin_trap(); } while (0)")
        text = text.replace("#include <stdlib.h>", "")
        target_c = path.with_suffix(".target.c")
        target_c.write_text(text)
        obj = path.with_suffix(".o")
        codegen.run(["clang", *flags, "-c", target_c, "-o", obj])
        objects.append(obj)
    support = fixtures / "fixture-memory.c"
    support.write_text('''/* Emulator fixture only, never linked into a kernel. */
#include <stddef.h>
void *memcpy(void *d, const void *s, size_t n) { unsigned char *a=d; const unsigned char *b=s; for(size_t i=0;i<n;i++)a[i]=b[i]; return d; }
void *memset(void *d, int v, size_t n) { unsigned char *a=d; for(size_t i=0;i<n;i++)a[i]=v; return d; }
size_t strlen(const char *s) { size_t n=0; while(s[n])n++; return n; }
int strcmp(const char *a,const char *b) { while(*a && *a==*b){a++;b++;} return (unsigned char)*a-(unsigned char)*b; }
int strncmp(const char *a,const char *b,size_t n) { while(n){int d=(unsigned char)*a-(unsigned char)*b;if(d || !*a)return d;a++;b++;n--;}return 0; }
__attribute__((noreturn)) void panic(const char *fmt,...) { (void)fmt;__builtin_trap(); }
''')
    support_o = support.with_suffix(".o")
    codegen.run(["clang", *flags, "-c", support, "-o", support_o])
    objects.append(support_o)
    combined = out / "emulator-combined.o"
    codegen.run(["ld.lld", "-r", *objects, "-o", combined])
    audit = codegen.shared.audit_object(combined, ["xnu27_abi_caller", "xnu_bootargs_parse", "xnu_bootargs_range", "xnu_bootargs_get_default"], set(), target)
    script = out / "emulator.ld"
    script.write_text('''ENTRY(xnu27_abi_caller)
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
''')
    elf = out / "emulator.elf"
    codegen.run(["ld.lld", "-T", script, combined, "-o", elf])
    symbols = {}
    for line in codegen.shared.output(["llvm-nm", "--defined-only", elf]).splitlines():
        parts = line.split()
        if len(parts) == 3:
            symbols[parts[2]] = int(parts[0], 16)
    return elf.read_bytes(), symbols, audit

class Machine:
    def __init__(self, target, elf, symbols):
        self.arm = target.startswith("aarch64")
        self.symbols, self.calls = symbols, 0
        self.uc = Uc(UC_ARCH_ARM64, UC_MODE_ARM) if self.arm else Uc(UC_ARCH_X86, UC_MODE_64)
        if self.arm:
            self.args = [getattr(arm, f"UC_ARM64_REG_X{i}") for i in range(8)]
            self.saved = [getattr(arm, f"UC_ARM64_REG_X{i}") for i in range(18, 30)]
            self.sp, self.pc, self.result = arm.UC_ARM64_REG_SP, arm.UC_ARM64_REG_PC, arm.UC_ARM64_REG_X0
            self.uc.reg_write(arm.UC_ARM64_REG_CPACR_EL1, 0)
        else:
            self.args = [getattr(x86, f"UC_X86_REG_{r}") for r in ["RDI", "RSI", "RDX", "RCX", "R8", "R9"]]
            self.saved = [getattr(x86, f"UC_X86_REG_{r}") for r in ["RBX", "RBP", "R12", "R13", "R14", "R15"]]
            self.sp, self.pc, self.result = x86.UC_X86_REG_RSP, x86.UC_X86_REG_RIP, x86.UC_X86_REG_RAX
        for address, size in [(CODE, 0x100000), (DATA, 0x10000), (STACK, 0x10000)]:
            self.uc.mem_map(address, size)
        header = struct.unpack_from("<16sHHIQQQIHHHHHH", elf)
        assert header[0][:6] == b"\x7fELF\x02\x01"
        for i in range(header[10]):
            typ, _, offset, address, _, filesz, memsz, _ = struct.unpack_from("<IIQQQQQQ", elf, header[5] + i * header[9])
            if typ == 1 and memsz:
                assert CODE <= address and address + memsz <= STOP
                self.uc.mem_write(address, elf[offset:offset+filesz])
    def call(self, name, *args):
        for register in self.args:
            self.uc.reg_write(register, 0xa5a5a5a5)
        for register, value in zip(self.args, args):
            self.uc.reg_write(register, value & MASK)
        for i, register in enumerate(self.saved):
            self.uc.reg_write(register, 0x81818000 + i)
        top = STACK + 0xff00
        if self.arm:
            self.uc.reg_write(self.sp, top)
            self.uc.reg_write(arm.UC_ARM64_REG_LR, STOP)
        else:
            self.uc.reg_write(self.sp, top - 8)
            self.uc.mem_write(top - 8, struct.pack("<Q", STOP))
        self.uc.emu_start(self.symbols[name], STOP, count=1_000_000)
        self.calls += 1
        assert self.uc.reg_read(self.pc) == STOP, (name, "instruction budget")
        assert self.uc.reg_read(self.sp) == top, (name, "SP not restored")
        for i, register in enumerate(self.saved):
            assert self.uc.reg_read(register) == 0x81818000 + i, (name, "callee-saved/reserved register", register)
        return self.uc.reg_read(self.result) & 0xffffffff
    def put(self, address, value):
        self.uc.mem_write(address, value)
    def get(self, address, size):
        return bytes(self.uc.mem_read(address, size))

def verify(m):
    arch = "arm" if m.arm else "x86"
    assert m.call("xnu27_abi_caller") == 0
    rng = random.Random(272727)
    values = [b"0", b"7", b"-3G", b"0b101", b"077", b"0x123456", b"0x", b"08", b"1KB", b"hello", b"", b"18446744073709551615", b"18446744073709551616"]
    names = [b"a", b"-a", b"_a", b"ab"]
    parser_cases = 0
    for i in range(1600):
        name = rng.choice(names)
        args = b"\t".join(rng.choice(names) + b"=" + rng.choice(values) for _ in range(1 + i % 6))
        width = rng.choice([-3, -1, 0, 1, 2, 3, 4, 5, 8, 16, 17, 32])
        force = i & 1
        m.put(DATA, args + b"\0"*8)
        m.put(DATA + 0x400, name + b"\0")
        results = []
        for kind in ["ref", "fallback", "candidate"]:
            m.put(DATA + 0x1000, b"\xa5"*256)
            found = m.call(f"{kind}_{arch}_parse", DATA, DATA+0x400, DATA+0x1008, width, force)
            results.append((found, m.get(DATA+0x1000, 256)))
        assert results[0] == results[1] == results[2], (args, name, width, force, results)
        parser_cases += 1
    range_cases = 0
    for i in range(600):
        text = rng.choice(values) + rng.choice([b"_", b",", b" "]) + rng.choice(values) + b",7_8"
        m.put(DATA, text + b"\0"*8)
        results = []
        for kind in ["ref", "fallback", "candidate"]:
            m.put(DATA+0x1000, struct.pack("<qq", 731, -249))
            lo = DATA + 0x1000
            hi = lo if i & 1 else lo + 8
            found = m.call(f"{kind}_{arch}_range", DATA, lo, hi)
            results.append((found, m.get(DATA+0x1000, 16)))
        assert results[0] == results[1] == results[2], (text, results)
        range_cases += 1
    default_cases = 0
    for i in range(600):
        input = struct.pack("<iiiIIIIII", rng.choice([-1, 0, 1, 2]), rng.choice([-1, 0, 1, 2]), rng.choice([-1, 0, 1]), rng.choice([0, 1, 16, 127, 0xffffffff]), 7, 0, 0, 0, 0)
        maximum = rng.choice([0, 1, 4, 32, 128])
        results = []
        for kind in ["ref", "fallback", "candidate"]:
            m.put(DATA, input)
            m.put(DATA + 0x1000, b"\xa5"*256)
            found = m.call(f"{kind}_{arch}_defaults", DATA, DATA+0x1008, maximum)
            results.append((found, m.get(DATA, 36), m.get(DATA+0x1000, 256)))
        assert results[0] == results[1] == results[2], (input, maximum, results)
        default_cases += 1
    return {"calls": m.calls, "parser_cases": parser_cases, "range_cases": range_cases, "default_callback_cases": default_cases, "original_C_fallback_and_candidate_agree": True, "callee_saved_sp_preserved": True, "arm_reserved_x18_preserved_fp_disabled": m.arm, "kernel_boot_or_hardware_validation": False}

if __name__ == "__main__":
    target = sys.argv[1]
    assert target in codegen.shared.ELF_TARGETS
    out = ROOT / "rust-xnu/target/bootargs-codegen" / target
    elf, symbols, audit = build(target, out)
    report = verify(Machine(target, elf, symbols))
    report.update(target=target, emulator="Unicorn 2.1.4", executable_sha256=hashlib.sha256(elf).hexdigest(), linked_test_object_audit=audit)
    (out / "emulator-results.json").write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps(report, indent=2))
