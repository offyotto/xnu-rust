#!/usr/bin/env python3
"""Execute concrete C callers, pinned C oracles and Rust ARM64 objects.
Unicorn integer-instruction execution is NOT an Apple kernel or hardware boot.
Requires Unicorn 2.1.4 and LLVM tools on PATH; run check_codegen.sh first.
"""
import argparse
import json
from pathlib import Path
import random
import re
import struct
import subprocess

from unicorn import Uc, UC_ARCH_ARM64, UC_MODE_ARM, UC_HOOK_INTR
from unicorn.arm64_const import (UC_ARM64_REG_X0, UC_ARM64_REG_X1, UC_ARM64_REG_X2,
    UC_ARM64_REG_X3, UC_ARM64_REG_X4, UC_ARM64_REG_X5, UC_ARM64_REG_X6,
    UC_ARM64_REG_X7, UC_ARM64_REG_X18, UC_ARM64_REG_X19, UC_ARM64_REG_X20,
    UC_ARM64_REG_X21, UC_ARM64_REG_X22, UC_ARM64_REG_X23, UC_ARM64_REG_X24,
    UC_ARM64_REG_X25, UC_ARM64_REG_X26, UC_ARM64_REG_X27, UC_ARM64_REG_X28,
    UC_ARM64_REG_X29, UC_ARM64_REG_SP, UC_ARM64_REG_LR, UC_ARM64_REG_PC,
    UC_ARM64_REG_CPACR_EL1)

HERE = Path(__file__).resolve().parent.parent
ROOT = HERE.parents[2]
CODE, STOP, DATA, STACK = 0x100000, 0x1ff000, 0x300000, 0x400000
ARGS = [UC_ARM64_REG_X0, UC_ARM64_REG_X1, UC_ARM64_REG_X2, UC_ARM64_REG_X3,
        UC_ARM64_REG_X4, UC_ARM64_REG_X5, UC_ARM64_REG_X6, UC_ARM64_REG_X7]
SAVED = [UC_ARM64_REG_X18, UC_ARM64_REG_X19, UC_ARM64_REG_X20, UC_ARM64_REG_X21,
         UC_ARM64_REG_X22, UC_ARM64_REG_X23, UC_ARM64_REG_X24, UC_ARM64_REG_X25,
         UC_ARM64_REG_X26, UC_ARM64_REG_X27, UC_ARM64_REG_X28, UC_ARM64_REG_X29]
MASK = (1 << 64) - 1

def run(*args): subprocess.run(args, check=True)

def build(out):
    fixtures = out / "oracles"
    run("python3", str(HERE / "tools/generate_reference.py"), str(fixtures))
    objects = [out / "platform.o", out / "abi_caller.o"]
    flags = ["--target=aarch64-unknown-none", "-std=c11", "-O2", "-ffreestanding",
             "-fno-builtin", "-mgeneral-regs-only", "-ffixed-x18", "-fno-omit-frame-pointer",
             "-mno-red-zone", "-I" + str(ROOT / "osfmk"), "-Wno-unused-function"]
    for variant in ["ref", "fallback", "candidate"]:
        for board in [0, 1]:
            path = fixtures / f"{variant}{board}.c"
            source = path.read_text().replace("#include <setjmp.h>", "")
            source = source.replace("#include <string.h>", "void *memcpy(void *, const void *, size_t);")
            source = source.replace("static jmp_buf panic_target;", "")
            source = source.replace("longjmp(panic_target, 1);", "__builtin_trap();")
            source = source.replace("if (setjmp(panic_target)) return 0;", "")
            target_path = path.with_suffix(".target.c")
            target_path.write_text(source)
            obj = path.with_suffix(".o")
            run("clang", *flags, "-c", str(target_path), "-o", str(obj))
            objects.append(obj)
    support = fixtures / "memory.c"
    support.write_text("#include <stddef.h>\nvoid *memcpy(void *d,const void *s,size_t n) { unsigned char *p=d; const unsigned char *q=s; for(size_t i=0;i<n;i++)p[i]=q[i]; return d; }\n")
    run("clang", *flags, "-c", str(support), "-o", str(fixtures / "memory.o"))
    objects.append(fixtures / "memory.o")
    linker = out / "emulator.ld"
    linker.write_text("""ENTRY(xnu19_abi_caller)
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
    elf = out / "emulator.elf"
    run("ld.lld", "-T", str(linker), *map(str, objects), "-o", str(elf))
    undefined = subprocess.check_output(["llvm-nm", "--undefined-only", str(elf)], text=True)
    assert not undefined.strip(), undefined
    symbols = {}
    for line in subprocess.check_output(["llvm-nm", "--defined-only", str(elf)], text=True).splitlines():
        parts = line.split()
        if len(parts) == 3: symbols[parts[2]] = int(parts[0], 16)
    return elf.read_bytes(), symbols

class Machine:
    def __init__(self, elf, symbols):
        self.uc = Uc(UC_ARCH_ARM64, UC_MODE_ARM)
        self.symbols, self.calls, self.traps = symbols, 0, 0
        self.uc.mem_map(CODE, 0x100000)
        self.uc.mem_map(DATA, 0x10000)
        self.uc.mem_map(STACK, 0x10000)
        header = struct.unpack_from("<16sHHIQQQIHHHHHH", elf)
        assert header[0][:6] == b"\x7fELF\x02\x01"
        phoff, phsize, phnum = header[5], header[9], header[10]
        for i in range(phnum):
            typ, _, offset, address, _, filesz, memsz, _ = struct.unpack_from("<IIQQQQQQ", elf, phoff+i*phsize)
            if typ == 1 and memsz:
                assert CODE <= address and address+memsz <= STOP
                self.uc.mem_write(address, elf[offset:offset+filesz])
        # FP/SIMD remains disabled: the candidate is required to be integer-only.
        self.uc.reg_write(UC_ARM64_REG_CPACR_EL1, 0)
        self.uc.hook_add(UC_HOOK_INTR, self.on_trap)
    def on_trap(self, uc, number, _):
        pc = uc.reg_read(UC_ARM64_REG_PC)
        instruction, = struct.unpack("<I", uc.mem_read(pc, 4))
        # Only a C panic's BRK is an expected error-path result. Not any arbitrary
        # fault or illegal instruction (including a surprise SIMD access).
        assert instruction & 0xffe0001f == 0xd4200000, (number, pc, hex(instruction))
        self.trapped = True
        self.traps += 1
        uc.emu_stop()
    def call(self, name, *args):
        self.trapped = False
        for register in ARGS: self.uc.reg_write(register, 0xa5a5a5a5)
        for register, value in zip(ARGS, args): self.uc.reg_write(register, value & MASK)
        for i, register in enumerate(SAVED): self.uc.reg_write(register, 0x81818000+i)
        self.uc.reg_write(UC_ARM64_REG_SP, STACK+0xff00)
        self.uc.reg_write(UC_ARM64_REG_LR, STOP)
        self.uc.emu_start(self.symbols[name], STOP, count=1_000_000)
        self.calls += 1
        if self.trapped: return None
        assert self.uc.reg_read(UC_ARM64_REG_PC) == STOP, "instruction budget exhausted"
        assert self.uc.reg_read(UC_ARM64_REG_SP) == STACK+0xff00, "SP not restored"
        for i, register in enumerate(SAVED):
            assert self.uc.reg_read(register) == 0x81818000+i, (name, "callee-saved/x18 changed", i)
        return self.uc.reg_read(UC_ARM64_REG_X0)
    def put(self, address, *values): self.uc.mem_write(address, struct.pack("<"+"Q"*len(values), *values))
    def get(self, address, n=1): return struct.unpack("<"+"Q"*n, self.uc.mem_read(address, 8*n))

def verify(machine):
    assert machine.call("xnu19_abi_caller") == 0
    rng = random.Random(191919)
    for board in [0, 1]:
        for status in list(range(128)) + [rng.getrandbits(32) for _ in range(64)]:
            values = [machine.call(f"{variant}{board}_flags", status) for variant in ["ref", "fallback", "candidate"]]
            assert values[0] == values[1] == values[2], (board, status, values)
        for iss in list(range(512)) + [rng.getrandbits(32) for _ in range(64)]:
            for instruction in [0, 1]:
                values = []
                initial = MASK if iss % 2 == 0 else rng.getrandbits(64)
                for variant in ["ref", "fallback", "candidate"]:
                    machine.put(DATA, initial, initial)
                    value = machine.call(f"{variant}{board}_inspect", iss, instruction, DATA, DATA+8)
                    values.append((value, machine.get(DATA, 2)))
                assert values[0] == values[1] == values[2], (board, iss, values)
    for _ in range(512):
        args = (rng.getrandbits(64), rng.getrandbits(64), rng.getrandbits(64), rng.randrange(64))
        indices = [machine.call(f"{v}0_index", *args) for v in ["ref", "fallback", "candidate"]]
        entries = [machine.call(f"{v}0_descriptor", args[0]) for v in ["ref", "fallback", "candidate"]]
        assert indices[0] == indices[1] == indices[2]
        assert entries[0] == entries[1] == entries[2]
    for case in range(600):
        entries = []
        for i in range(8):
            if case < 300:
                entries.append((0x1000 + i*0x700, 0x10000 + i*0x1000, 0 if i == case % 9 else 0x1000))
            else: entries.append(tuple(rng.getrandbits(64) for _ in range(3)))
        ctx = (0x1000, 0xffff000000001000, 0x10000, 0x20000, 4096 if case % 2 else 16384)
        entry = entries[case % 8]
        address = [entry[0], entry[1], (entry[0]+entry[2]-1)&MASK, (entry[1]+entry[2])&MASK,
                   0xfff, 0x21000, 0xffff000000004123, rng.getrandbits(64)][case % 8]
        length = [0, MASK, rng.getrandbits(64)][case % 3]
        machine.put(DATA, *(v for entry in entries for v in entry))
        machine.put(DATA+0x100, *ctx)
        for mode in range(3):
            values = []
            for variant in ["ref", "fallback", "candidate"]:
                machine.put(DATA+0x200, length, 0xdeadbeef12345678)
                result = machine.call(f"{variant}0_translate", mode, DATA, DATA+0x100, address, DATA+0x200, DATA+0x208)
                values.append((result, machine.get(DATA+0x200, 2)))
            assert values[0] == values[1] == values[2], (case, mode, values)
    return {"target": "aarch64-unknown-none-softfloat", "emulator": "Unicorn 2.1.4",
            "calls": machine.calls, "expected_panic_traps": machine.traps,
            "callee_saved_sp_x18_preserved_on_return": True, "fp_simd_disabled": True,
            "c_to_rust_all_seven_exports": True, "kernel_boot_or_apple_sdk_link": False}

if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, default=ROOT / "rust-xnu/target/arm64-platform-codegen/aarch64-unknown-none-softfloat")
    args = parser.parse_args()
    elf, symbols = build(args.out)
    results = verify(Machine(elf, symbols))
    (args.out / "emulator-results.json").write_text(json.dumps(results, indent=2)+"\n")
    print(json.dumps(results, indent=2))
