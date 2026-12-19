#!/usr/bin/env python3
"""Compare Rust against the actual pinned XNU C++ implementation, all variants.

Requires Python 3, Cargo, and Clang with -fblocks. No packages, SDK, network,
or transformation of the upstream algorithm are required. Run via with-rust
when using the shared local toolchain.
"""
import argparse
import os
from pathlib import Path
import random
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[4]
WORKSPACE = ROOT / "rust-xnu"
MODES = [f"{kind}-{order}" for kind in ("generic", "deadline", "scheduler", "stable")
         for order in ("min", "max")]


def rank(kind, key, stamp):
    if kind in ("generic", "deadline"):
        return key, 0
    signed_key = (key & 0x7fff) - (key & 0x8000)
    return signed_key, (stamp if key & 1 else -stamp) if kind == "stable" else 0


def make_trace(kind, seed, phases, steps):
    rng = random.Random(seed)
    result = ["P", "D"]
    active = {}

    def data():
        if kind in ("generic", "deadline"):
            key = rng.choice([0, 1, 2**64-1, rng.randrange(64), rng.getrandbits(64)])
        else:
            key = rng.choice([0, 1, 0x7fff, 0x8000, 0xffff, rng.randrange(64), rng.getrandbits(16)])
        return key, rng.choice([0, 1, 2**64-1, rng.randrange(64)])

    for phase in range(phases):
        # Populate every phase so non-root nodes with children, sibling splices,
        # odd/even pairing passes and equal-key ties are all exercised.
        for ident in rng.sample(range(256), rng.randrange(32, 192)):
            active[ident] = data()
            result.append(f"I {ident} {active[ident][0]} {active[ident][1]}")
        for _ in range(steps):
            ident = rng.randrange(256)
            if ident not in active:
                active[ident] = data()
                result.append(f"I {ident} {active[ident][0]} {active[ident][1]}")
            elif rng.randrange(4) == 0:
                result.append(f"R {ident}")
                del active[ident]
            else:
                new = data()
                op = "+" if rank(kind, *new) >= rank(kind, *active[ident]) else "-"
                active[ident] = new
                result.append(f"{op} {ident} {new[0]} {new[1]}")
        if phase % 2 == 0:
            # Includes exact breadth-first callback sequence in both outputs.
            result.append("D")
        else:
            result.extend("P" for _ in range(len(active) + 3))
        active.clear()
    result.extend(["D", "D", "P"])
    return result


def run(command, trace):
    process = subprocess.run(command, input="\n".join(trace) + "\n", text=True,
                             capture_output=True, timeout=60)
    if process.returncode:
        raise RuntimeError(f"{' '.join(map(str, command))} exited {process.returncode}:\n{process.stderr}")
    lines = process.stdout.splitlines()
    if len(lines) != len(trace):
        raise RuntimeError(f"wrong output count: {len(lines)} versus {len(trace)}")
    return lines


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--rust-binary", type=Path, help="use a prebuilt trace example")
    parser.add_argument("--c-abi", action="store_true", help="link the unchanged C header caller to Rust exported ABI symbols")
    parser.add_argument("--seeds", type=int, default=8)
    parser.add_argument("--phases", type=int, default=12)
    parser.add_argument("--steps", type=int, default=500)
    parser.add_argument("--sanitize", action="store_true", help="ASan+UBSan on the C++ oracle only")
    args = parser.parse_args()
    clang = os.environ.get("CXX") or shutil.which("clang++")
    if not clang:
        parser.error("clang++ not found; run through astra-xnu/with-rust")
    if args.c_abi and args.rust_binary:
        parser.error("--c-abi and --rust-binary are mutually exclusive")
    if args.c_abi:
        binary = None
    elif args.rust_binary:
        binary = args.rust_binary.resolve()
    else:
        cargo = os.environ.get("CARGO") or shutil.which("cargo")
        if not cargo:
            parser.error("cargo not found; run through astra-xnu/with-rust")
        subprocess.run([cargo, "build", "--manifest-path", str(WORKSPACE / "Cargo.toml"),
                        "-p", "xnu-priority-queue", "--example", "trace", "--release"], check=True)
        target = Path(os.environ.get("CARGO_TARGET_DIR", WORKSPACE / "target"))
        binary = (target / "release/examples/trace").resolve()
    total = 0
    with tempfile.TemporaryDirectory(prefix="xnu-priority-parity-") as directory:
        oracle = Path(directory) / "upstream"
        command = [clang, "-std=gnu++17", "-fblocks", "-O2", "-I", str(ROOT),
                   str(Path(__file__).with_name("upstream_adapter.cpp")), "-o", str(oracle)]
        if args.sanitize:
            command += ["-fsanitize=address,undefined", "-fno-omit-frame-pointer"]
        subprocess.run(command, check=True)
        if args.c_abi:
            cargo = os.environ.get("CARGO") or shutil.which("cargo")
            rustc = os.environ.get("RUSTC") or shutil.which("rustc")
            if not cargo or not rustc:
                parser.error("cargo/rustc not found; run through astra-xnu/with-rust")
            caller = Path(directory) / "caller.o"
            subprocess.run([clang, "-std=gnu++17", "-fblocks", "-O2", "-I", str(ROOT),
                            "-DXNU_RUST_ABI", "-c", str(Path(__file__).with_name("upstream_adapter.cpp")),
                            "-o", str(caller)], check=True)
            subprocess.run([cargo, "build", "--manifest-path", str(WORKSPACE / "Cargo.toml"),
                            "-p", "xnu-priority-queue", "--features", "c-abi", "--lib", "--release"], check=True)
            target = Path(os.environ.get("CARGO_TARGET_DIR", WORKSPACE / "target")).resolve()
            binary = Path(directory) / "ffi_trace"
            subprocess.run([rustc, "--edition=2021", "-O",
                            str(Path(__file__).parent / "support/ffi_trace.rs"),
                            "--extern", f"xnu_priority_queue={target}/release/libxnu_priority_queue.rlib",
                            "-L", f"dependency={target}/release/deps",
                            "-C", f"link-arg={caller}", "-C", "link-arg=-lstdc++",
                            "-o", str(binary)], check=True)
        for mode in MODES:
            mode_count = 0
            for seed in range(1, args.seeds + 1):
                trace = make_trace(mode.rsplit("-", 1)[0], seed, args.phases, args.steps)
                expected = run([str(oracle), mode], trace)
                actual = run([str(binary), mode], trace)
                for index, (a, b) in enumerate(zip(expected, actual)):
                    if a != b:
                        failure = Path.cwd() / f"priority-parity-{mode}-seed{seed}.trace"
                        failure.write_text("\n".join(trace[:index+1]) + "\n")
                        raise AssertionError(f"{mode} seed={seed} line={index+1} op={trace[index]!r}: "
                                             f"C++={a!r}, Rust={b!r}; prefix saved to {failure}")
                mode_count += len(trace)
            print(f"PASS {mode}: {mode_count} exact operation results")
            total += mode_count
    interface = "C header / Rust ABI" if args.c_abi else "Rust API"
    print(f"PASS ({interface}): {total} operations matched unchanged upstream; insertion/removal/update booleans, "
          "root identities, pop identities, and destruction visit order")


if __name__ == "__main__":
    main()
