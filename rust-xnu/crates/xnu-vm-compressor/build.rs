// Optional host oracle compiles the actual pinned dispatcher with deterministic
// codec hooks; x86 full-stack tests additionally call original codec oracles.
use std::{env, fs, path::PathBuf, process::Command};
fn run(cmd: &mut Command) {
    assert!(
        cmd.status()
            .expect("C compiler/archive invocation")
            .success(),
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
        "reference-tests requires x86_64 Linux"
    );
    let base = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let repo = base.join("../../..");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let mut upstream = String::new();
    for path in [
        "osfmk/vm/vm_compressor_algorithms_xnu.h",
        "osfmk/vm/vm_compressor_algorithms_internal.h",
        "osfmk/vm/vm_compressor_algorithms.c",
    ] {
        let path = repo.join(path);
        println!("cargo:rerun-if-changed={}", path.display());
        for line in fs::read_to_string(path).unwrap().lines() {
            if line.trim_start().starts_with("#include ") || line.trim() == "#pragma once" {
                continue;
            }
            upstream.push_str(line);
            upstream.push('\n');
        }
    }
    println!("cargo:rerun-if-changed=tests/reference_prelude.h");
    println!("cargo:rerun-if-changed=tests/reference_wrappers.c");
    let prelude = fs::read_to_string(base.join("tests/reference_prelude.h")).unwrap();
    let wrappers = fs::read_to_string(base.join("tests/reference_wrappers.c")).unwrap();
    let mut objects = Vec::new();
    for index in 0..6 {
        let arm = index / 2 != 0;
        let size = if index / 2 == 2 { 16384 } else { 4096 };
        let mut source = format!(
            "#define REF_INDEX {index}\n#define PAGE_SIZE {size}\n#define DEVELOPMENT {}\n#define DEBUG 0\n#define C_SLOT_NO_POPCOUNT {}\n",
            index % 2,
            if arm { 0x3ffff } else { 0xffff }
        );
        if arm {
            source.push_str("#define __arm64__ 1\n");
        }
        for name in [
            "vmctune",
            "vmcstate",
            "compressor_stats",
            "vm_compressor_current_codec",
            "vm_compressor_force_sw_wkdm",
            "verbose",
            "precompy",
            "wkswhw",
            "metacompressor",
            "metadecompressor",
            "vm_compressor_get_encode_scratch_size",
            "vm_compressor_get_decode_scratch_size",
            "vm_compressor_algorithm",
            "vm_compressor_algorithm_init",
        ] {
            source.push_str(&format!("#define {name} ref{index}_{name}\n"));
        }
        source.push_str(&prelude);
        source.push_str(&upstream);
        source.push_str(&wrappers.replace("REF_", &format!("ref{index}_")));
        let c = out.join(format!("dispatch_{index}.c"));
        fs::write(&c, source).unwrap();
        let obj = out.join(format!("dispatch_{index}.o"));
        run(
            Command::new(env::var_os("CC").unwrap_or_else(|| "clang".into()))
                .args([
                    "-std=c11",
                    "-O2",
                    "-Wall",
                    "-Wextra",
                    "-Werror",
                    "-Wno-unused-function",
                    "-Wno-unknown-pragmas",
                    "-c",
                ])
                .arg(c)
                .arg("-o")
                .arg(&obj),
        );
        objects.push(obj);
    }
    run(
        Command::new(env::var_os("AR").unwrap_or_else(|| "ar".into()))
            .arg("crs")
            .arg(out.join("libxnu_vmc_reference.a"))
            .args(objects),
    );
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=xnu_vmc_reference");
}
