#!/usr/bin/env python3
"""Cross-decode valid streams with actual pinned ARM64 assembly plus C workers.
Requires Unicorn 2.1.4 and LLVM clang, ld.lld, llvm-nm on PATH. This checks
format interoperability, not bit-for-bit ARM encoding or kernel execution.
Mach-O macro parameter spellings and ordinary non-arm64e return prologues are
adapted to ELF. Codec instruction bodies are otherwise unchanged.
"""
import argparse
from pathlib import Path
import struct
import subprocess
import tempfile
from unicorn import Uc, UC_ARCH_ARM64, UC_MODE_ARM
from unicorn.arm64_const import (
    UC_ARM64_REG_X0, UC_ARM64_REG_X1, UC_ARM64_REG_X2, UC_ARM64_REG_X3,
    UC_ARM64_REG_X4, UC_ARM64_REG_SP, UC_ARM64_REG_LR, UC_ARM64_REG_PC, UC_ARM64_REG_CPACR_EL1,
)
CODE, STOP = 0x100000, 0x1FF000
SOURCE, OUTPUT, SCRATCH, STACK = 0x300000, 0x500000, 0x700000, 0x800000


def build(repo, work):
    constants = (repo / "osfmk/vm/lz4_constants.h").read_text().replace("#pragma once", "")
    objects = []
    for name in ("lz4_encode_arm64", "lz4_decode_arm64"):
        source = (repo / "osfmk/arm64" / (name + ".s")).read_text()
        prelude = """#define LZ4_ENABLE_ASSEMBLY_ENCODE_ARM64 1
#define LZ4_ENABLE_ASSEMBLY_DECODE_ARM64 1
.macro ARM64_STACK_PROLOG
.endm
.macro ARM64_STACK_EPILOG symbol
ret
.endm
""" + constants
        lines = [prelude]
        copy_macro = False
        for line in source.splitlines():
            if line.lstrip().startswith("#include "):
                continue
            if line.lstrip().startswith(".macro copy_"):
                copy_macro = True
                line += " source_arg, destination_arg"
            elif line.strip() == ".endm":
                copy_macro = False
            elif copy_macro:
                line = line.replace("$0", r"\source_arg").replace("$1", r"\destination_arg")
            lines.append(line)
        assembly, obj = work / (name + ".S"), work / (name + ".o")
        assembly.write_text("\n".join(lines) + "\n")
        subprocess.run(["clang", "--target=aarch64-unknown-none", "-c", str(assembly), "-o", str(obj)], check=True)
        objects.append(str(obj))
    prelude = """#include <stdint.h>
#include <stddef.h>
#include <limits.h>
#define __improbable(x) (x)
#define assert(x) ((void)0)
#define LZ4_ENABLE_ASSEMBLY_ENCODE 1
#define LZ4_ENABLE_ASSEMBLY_DECODE 1
#define lz4_decode_asm _lz4_decode_asm
#define lz4_encode_2gb _lz4_encode_2gb
void *memcpy(void *d, const void *s, size_t n) {
    unsigned char *dp=d; const unsigned char *sp=s;
    for (size_t i=0; i<n; ++i) dp[i]=sp[i];
    return d;
}
"""
    combined = [prelude]
    for relative in ("osfmk/vm/lz4_constants.h", "osfmk/vm/lz4.h", "osfmk/vm/lz4.c"):
        for line in (repo / relative).read_text().splitlines():
            if not line.lstrip().startswith("#include ") and line.strip() != "#pragma once":
                combined.append(line)
    c, obj = work / "worker.c", work / "worker.o"
    c.write_text("\n".join(combined))
    subprocess.run(["clang", "--target=aarch64-unknown-none", "-ffreestanding", "-fno-builtin", "-O2", "-c", str(c), "-o", str(obj)], check=True)
    objects.append(str(obj))
    script = work / "oracle.ld"
    script.write_text("ENTRY(lz4raw_encode_buffer)\nSECTIONS { . = 0x100000; .text : { *(.text*) } . = ALIGN(4096); .rodata : { *(.rodata*) } }\n")
    elf = work / "oracle.elf"
    subprocess.run(["ld.lld", "-T", str(script), *objects, "-o", str(elf)], check=True)
    symbols = {}
    for line in subprocess.check_output(["llvm-nm", "--defined-only", str(elf)], text=True).splitlines():
        fields = line.split()
        if len(fields) == 3:
            symbols[fields[2]] = int(fields[0], 16)
    return elf.read_bytes(), symbols


def machine(elf):
    uc = Uc(UC_ARCH_ARM64, UC_MODE_ARM)
    uc.mem_map(CODE, 0x100000)
    for address in (SOURCE, OUTPUT):
        uc.mem_map(address, 0x100000)
    for address in (SCRATCH, STACK):
        uc.mem_map(address, 0x10000)
    assert elf[:6] == b"\x7fELF\x02\x01"
    header = struct.unpack_from("<16sHHIQQQIHHHHHH", elf)
    phoff, phsize, phnum = header[5], header[9], header[10]
    for index in range(phnum):
        ptype, _, offset, vaddr, _, filesz, _, _ = struct.unpack_from("<IIQQQQQQ", elf, phoff + index * phsize)
        if ptype == 1 and filesz:
            assert CODE <= vaddr and vaddr + filesz <= CODE + 0x100000
            uc.mem_write(vaddr, elf[offset:offset + filesz])
    uc.reg_write(UC_ARM64_REG_CPACR_EL1, 3 << 20)
    return uc


def call(uc, symbol, source_size, output_size):
    for register, value in ((UC_ARM64_REG_X0, OUTPUT), (UC_ARM64_REG_X1, output_size),
                            (UC_ARM64_REG_X2, SOURCE), (UC_ARM64_REG_X3, source_size),
                            (UC_ARM64_REG_X4, SCRATCH), (UC_ARM64_REG_SP, STACK + 0xFF00),
                            (UC_ARM64_REG_LR, STOP)):
        uc.reg_write(register, value)
    uc.emu_start(symbol, STOP, count=10_000_000)
    assert uc.reg_read(UC_ARM64_REG_PC) == STOP, "instruction limit reached before return"
    return uc.reg_read(UC_ARM64_REG_X0)


def verify(fixtures, returned, elf, symbols):
    uc = machine(elf)
    data = fixtures.read_bytes()
    assert data[:8] == b"LZ4TEST1"
    output = bytearray(b"LZ4TEST1")
    at, cases, equal = 8, 0, 0
    while at < len(data):
        size, packed = struct.unpack_from("<II", data, at)
        at += 8
        plain = data[at:at + size]
        at += size
        rust_wire = data[at:at + packed]
        at += packed
        uc.mem_write(SOURCE, rust_wire + bytes(128))
        uc.mem_write(OUTPUT, bytes([0xcc]) * (size + 128))
        result = call(uc, symbols["lz4raw_decode_buffer"], packed, size)
        assert result == size, (cases, "ARM decode size", result, size)
        assert bytes(uc.mem_read(OUTPUT, size)) == plain, (cases, "ARM decode content")
        uc.mem_write(SOURCE, plain + bytes(128))
        capacity = size + size // 255 + 512
        uc.mem_write(OUTPUT, bytes([0xcc]) * capacity)
        result = call(uc, symbols["lz4raw_encode_buffer"], size, capacity)
        assert 0 < result <= capacity, (cases, "ARM encode size", result)
        arm_wire = bytes(uc.mem_read(OUTPUT, result))
        equal += arm_wire == rust_wire
        output.extend(struct.pack("<II", size, result))
        output.extend(plain)
        output.extend(arm_wire)
        cases += 1
    assert at == len(data)
    returned.write_bytes(output)
    print(f"{cases} Rust streams decoded by original ARM64 instructions; {cases} original ARM streams written for Rust verification ({equal} happened to be byte-identical)")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("fixtures", type=Path)
    parser.add_argument("returned", type=Path)
    args = parser.parse_args()
    repo = Path(__file__).resolve().parents[4]
    with tempfile.TemporaryDirectory(prefix="xnu-lz4-arm-") as temporary:
        elf, symbols = build(repo, Path(temporary))
        verify(args.fixtures, args.returned, elf, symbols)


if __name__ == "__main__":
    main()
