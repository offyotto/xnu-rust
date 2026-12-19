// Product code is Rust-only. The optional oracle compiles actual pinned C/asm.
use std::{env, fs, path::PathBuf, process::Command};
fn run(cmd: &mut Command) {
    assert!(
        cmd.status().expect("native compiler/archiver").success(),
        "failed: {cmd:?}"
    );
}
fn main() {
    println!("cargo:rerun-if-env-changed=CC");
    println!("cargo:rerun-if-env-changed=AR");
    if env::var_os("CARGO_FEATURE_REFERENCE_TESTS").is_none() {
        return;
    }
    let host = env::var("HOST").unwrap();
    assert!(
        host == env::var("TARGET").unwrap()
            && host.starts_with("x86_64-")
            && host.contains("linux"),
        "reference-tests requires native x86_64 Linux"
    );
    let crate_root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let repo = crate_root.join("../../..");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let compiler = env::var_os("CC").unwrap_or_else(|| "clang".into());
    let mut combined = String::from(
        "#include <assert.h>\n#include <limits.h>\n#include <stddef.h>\n#include <stdint.h>\n#include <string.h>\n#define __improbable(x) (x)\n#define LZ4_ENABLE_ASSEMBLY_ENCODE 0\n#define LZ4_ENABLE_ASSEMBLY_DECODE 1\n#define lz4raw_encode_buffer ref_encode\n#define lz4raw_decode_buffer ref_decode\n#define lz4_encode_2gb ref_encode_block\n#define lz4_decode ref_decode_block\n#define lz4_decode_asm _lz4_decode_asm\n",
    );
    for file in [
        "osfmk/vm/lz4_constants.h",
        "osfmk/vm/lz4.h",
        "osfmk/vm/lz4.c",
    ] {
        let path = repo.join(file);
        println!("cargo:rerun-if-changed={}", path.display());
        for line in fs::read_to_string(path).unwrap().lines() {
            if line.trim_start().starts_with("#include ") || line.trim() == "#pragma once" {
                continue;
            }
            combined.push_str(line);
            combined.push('\n');
        }
    }
    // Compile a second raw decoder selecting only the exact C worker.
    combined.push_str("\nsize_t ref_decode_c(uint8_t *d, size_t dn, const uint8_t *s, size_t sn) { uint8_t *dp=d; const uint8_t *sp=s; return ref_decode_block(&dp,d,d+dn,&sp,s+sn) ? 0 : (size_t)(dp-d); }\n");
    let c = out.join("original.c");
    fs::write(&c, &combined).unwrap();
    let object = out.join("original.o");
    run(Command::new(&compiler)
        .args([
            "-O2",
            "-std=c11",
            "-Wall",
            "-Wextra",
            "-Werror",
            "-Wno-unknown-pragmas",
            "-Wno-unused-function",
            "-Wno-unused-const-variable",
            "-fno-strict-aliasing",
            "-c",
        ])
        .arg(&c)
        .arg("-o")
        .arg(&object));
    let path = repo.join("osfmk/x86_64/lz4_decode_x86_64.s");
    println!("cargo:rerun-if-changed={}", path.display());
    let mut assembly = String::from("#define LZ4_ENABLE_ASSEMBLY_DECODE_X86_64 1\n");
    let mut copy_macro = false;
    for line in fs::read_to_string(path).unwrap().lines() {
        if line.trim_start().starts_with("#include ") {
            continue;
        }
        let mut line = line.replace(".align", ".p2align");
        if line.trim_start().starts_with(".macro copy_") {
            copy_macro = true;
            line.push_str(" source_arg, destination_arg");
        } else if line.trim() == ".endm" {
            copy_macro = false;
        } else if copy_macro {
            line = line
                .replace("$$", "IMMEDIATE_DOLLAR")
                .replace("$0", "\\source_arg")
                .replace("$1", "\\destination_arg")
                .replace("IMMEDIATE_DOLLAR", "$");
        }
        assembly.push_str(&line);
        assembly.push('\n');
    }
    assembly.push_str("\n.section .note.GNU-stack,\"\",@progbits\n");
    let asm = out.join("original.S");
    fs::write(&asm, assembly).unwrap();
    let asm_object = out.join("decode.o");
    run(Command::new(&compiler)
        .arg("-c")
        .arg(&asm)
        .arg("-o")
        .arg(&asm_object));
    let abort_c = out.join("early_abort.c");
    let abort_object = out.join("early_abort.o");
    fs::write(&abort_c, format!("#define LZ4_EARLY_ABORT 1\n{}\nint ref_abort_count(void) {{ return lz4_early_aborts; }}\n", combined.replace("ref_", "ref_abort_"))).unwrap();
    run(Command::new(&compiler)
        .args([
            "-O2",
            "-std=c11",
            "-Wall",
            "-Wextra",
            "-Werror",
            "-Wno-unknown-pragmas",
            "-Wno-unused-function",
            "-Wno-unused-const-variable",
            "-fno-strict-aliasing",
            "-c",
        ])
        .arg(&abort_c)
        .arg("-o")
        .arg(&abort_object));
    let mut objects = vec![object, asm_object, abort_object];
    if env::var_os("CARGO_FEATURE_FFI").is_some() {
        println!("cargo:rerun-if-changed=tests/abi.c");
        println!("cargo:rerun-if-changed=include/xnu_lz4.h");
        let abi_object = out.join("abi.o");
        run(Command::new(&compiler)
            .args([
                "-O2",
                "-std=c11",
                "-Wall",
                "-Wextra",
                "-Werror",
                "-Iinclude",
                "-c",
                "tests/abi.c",
                "-o",
            ])
            .arg(&abi_object));
        objects.push(abi_object);
    }
    run(
        Command::new(env::var_os("AR").unwrap_or_else(|| "ar".into()))
            .arg("crs")
            .arg(out.join("libxnu_lz4_reference.a"))
            .args(objects),
    );
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=xnu_lz4_reference");
}
