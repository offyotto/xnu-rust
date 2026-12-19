#!/usr/bin/env python3
"""Execute the actual pinned ARM64 WKdm instructions on valid Rust fixtures.

Requires Unicorn 2.1.4 and LLVM clang/ld.lld/llvm-nm on PATH. Uses a temporary
build directory. Changes only Mach-O section/relocation syntax to ELF, not
instruction semantics. This is an emulator interoperability test, not an Apple
kernel/hardware/SDK test. Rust fixtures contain only compressor-produced data.
"""
import argparse
from pathlib import Path
import re
import struct
import subprocess
import tempfile

from unicorn import Uc, UC_ARCH_ARM64, UC_MODE_ARM
from unicorn.arm64_const import (
    UC_ARM64_REG_X0, UC_ARM64_REG_X1, UC_ARM64_REG_X2, UC_ARM64_REG_X3,
    UC_ARM64_REG_SP, UC_ARM64_REG_LR, UC_ARM64_REG_CPACR_EL1,
)

CODE, STOP = 0x100000, 0x1FF000
SOURCE, OUTPUT, SCRATCH, STACK = 0x300000, 0x400000, 0x500000, 0x600000


def build_original(repo, work):
    objects = []
    for name in ("WKdmCompress_4k", "WKdmCompress_16k", "WKdmDecompress_4k", "WKdmDecompress_16k", "WKdmData"):
        source = (repo / "osfmk/arm64" / (name + ".s")).read_text()
        source = source.replace("\t.const", "\t.section .rodata")
        source = re.sub(r"(\w+)@GOTPAGEOFF", r":got_lo12:\1", source)
        source = re.sub(r"(\w+)@GOTPAGE", r":got:\1", source)
        assembly = work / (name + ".S")
        assembly.write_text(source)
        obj = work / (name + ".o")
        subprocess.run(["clang", "--target=aarch64-unknown-linux-gnu", "-c", str(assembly), "-o", str(obj)], check=True)
        objects.append(str(obj))
    script = work / "oracle.ld"
    script.write_text("""ENTRY(_WKdm_compress_4k)
SECTIONS {
 . = 0x100000;
 .text : { *(.text) }
 . = ALIGN(4096);
 .rodata : { *(.rodata) }
 . = ALIGN(4096);
 .got : { *(.got*) }
}
""")
    elf = work / "oracle.elf"
    subprocess.run(["ld.lld", "-T", str(script), *objects, "-o", str(elf)], check=True)
    symbols = {}
    listing = subprocess.check_output(["llvm-nm", "--defined-only", str(elf)], text=True)
    for line in listing.splitlines():
        fields = line.split()
        if len(fields) == 3 and fields[2].startswith("_WKdm"):
            symbols[fields[2]] = int(fields[0], 16)
    return elf.read_bytes(), symbols


def load_machine(elf):
    uc = Uc(UC_ARCH_ARM64, UC_MODE_ARM)
    uc.mem_map(CODE, 0x100000)
    for address in (SOURCE, OUTPUT, SCRATCH, STACK):
        uc.mem_map(address, 0x10000)
    assert elf[:6] == b"\x7fELF\x02\x01", "expected little-endian ELF64"
    header = struct.unpack_from("<16sHHIQQQIHHHHHH", elf)
    phoff, phsize, phnum = header[5], header[9], header[10]
    for index in range(phnum):
        ptype, _, offset, vaddr, _, filesz, _, _ = struct.unpack_from("<IIQQQQQQ", elf, phoff + index * phsize)
        if ptype == 1 and filesz:
            assert CODE <= vaddr and vaddr + filesz <= CODE + 0x100000
            uc.mem_write(vaddr, elf[offset:offset + filesz])
    uc.reg_write(UC_ARM64_REG_CPACR_EL1, 3 << 20)  # enable SIMD instructions
    return uc


def call(uc, function, fourth):
    for register, value in (
        (UC_ARM64_REG_X0, SOURCE), (UC_ARM64_REG_X1, OUTPUT),
        (UC_ARM64_REG_X2, SCRATCH), (UC_ARM64_REG_X3, fourth),
        (UC_ARM64_REG_SP, STACK + 0xFF00), (UC_ARM64_REG_LR, STOP),
    ):
        uc.reg_write(register, value)
    uc.emu_start(function, STOP, count=2_000_000)
    value = uc.reg_read(UC_ARM64_REG_X0) & 0xFFFFFFFF
    return value if value < 0x80000000 else value - 0x100000000


def verify(fixtures, elf, symbols):
    uc = load_machine(elf)
    data = fixtures.read_bytes()
    assert data[:8] == b"WKDMT01\0"
    offset, cases, streams = 8, 0, 0
    while offset < len(data):
        words, budget, expected = struct.unpack_from("<IIi", data, offset)
        offset += 12
        assert words in (1024, 4096)
        page = data[offset:offset + words * 4]
        offset += words * 4
        stream = data[offset:offset + max(0, expected)]
        offset += max(0, expected)
        label = f"case={cases}, page={words * 4}, budget={budget}"
        uc.mem_write(SOURCE, page)
        uc.mem_write(OUTPUT, b"\xa5" * 0x5000)
        uc.mem_write(SCRATCH, b"\xca" * 0x5000)
        suffix = "4k" if words == 1024 else "16k"
        result = call(uc, symbols["_WKdm_compress_" + suffix], budget)
        assert result == expected, f"{label}: original={result}, Rust={expected}"
        if result > 0:
            actual = bytes(uc.mem_read(OUTPUT, result))
            assert actual == stream, f"{label}: encoded bytes differ"
            uc.mem_write(SOURCE, stream)
            uc.mem_write(OUTPUT, b"\xa5" * (words * 4))
            call(uc, symbols["_WKdm_decompress_" + suffix], result)
            decoded = bytes(uc.mem_read(OUTPUT, words * 4))
            assert decoded == page, f"{label}: original decoder differs"
            streams += 1
        cases += 1
    assert offset == len(data)
    print(f"ARM64 original-instruction oracle: {cases} cases passed; {streams} exact streams decoded (4K and 16K)")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("fixtures", type=Path)
    args = parser.parse_args()
    repo = Path(__file__).resolve().parents[4]
    with tempfile.TemporaryDirectory(prefix="wkdm-arm64-oracle-") as temporary:
        elf, symbols = build_original(repo, Path(temporary))
        verify(args.fixtures, elf, symbols)


if __name__ == "__main__":
    main()
