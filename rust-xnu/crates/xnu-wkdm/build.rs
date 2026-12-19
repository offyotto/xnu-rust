// The default library is entirely Rust. This optional build compiles the actual
// pinned upstream assembly for valid-input interoperability tests, not a clone.
use std::{env, fs, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=CC");
    println!("cargo:rerun-if-env-changed=AR");
    if env::var_os("CARGO_FEATURE_UPSTREAM_ORACLE").is_none() {
        return;
    }
    let target = env::var("TARGET").unwrap();
    let host = env::var("HOST").unwrap();
    assert!(
        target == host && target.starts_with("x86_64-") && target.contains("linux"),
        "upstream-oracle requires a native x86_64 Linux test host"
    );
    let repo = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("../../..");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let mut objects = Vec::new();
    for name in ["WKdmCompress_new", "WKdmDecompress_new", "WKdmData_new"] {
        let source = repo.join(format!("osfmk/x86_64/{name}.s"));
        println!("cargo:rerun-if-changed={}", source.display());
        let original = fs::read_to_string(source).unwrap();
        let mut adapted = String::new();
        for line in original.lines() {
            let line = if line.trim() == ".const" {
                "\t.section .rodata".to_owned()
            } else if line.trim_start().starts_with(".align") {
                // Mach-O .align is power-of-two; ELF .align is byte alignment.
                line.replacen(".align", ".p2align", 1)
            } else {
                line.to_owned()
            };
            adapted.push_str(&line);
            adapted.push('\n');
        }
        adapted.push_str("\n.section .note.GNU-stack,\"\",@progbits\n");
        let assembly = out.join(format!("{name}.S"));
        let object = out.join(format!("{name}.o"));
        fs::write(&assembly, adapted).unwrap();
        let status = Command::new(env::var_os("CC").unwrap_or_else(|| "cc".into()))
            .arg("-c")
            .arg(&assembly)
            .arg("-o")
            .arg(&object)
            .status()
            .expect("run host assembler through CC");
        assert!(status.success(), "building original {name} failed");
        objects.push(object);
    }
    if env::var_os("CARGO_FEATURE_FFI").is_some() {
        let source =
            PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("tests/abi_smoke.c");
        println!("cargo:rerun-if-changed={}", source.display());
        println!("cargo:rerun-if-changed=include/xnu_wkdm.h");
        let object = out.join("abi_smoke.o");
        let status = Command::new(env::var_os("CC").unwrap_or_else(|| "cc".into()))
            .args(["-std=c11", "-Wall", "-Wextra", "-Werror", "-Iinclude", "-c"])
            .arg(&source)
            .arg("-o")
            .arg(&object)
            .status()
            .unwrap();
        assert!(status.success(), "C ABI smoke consumer failed to compile");
        objects.push(object);
    }
    let status = Command::new(env::var_os("AR").unwrap_or_else(|| "ar".into()))
        .arg("crs")
        .arg(out.join("libwkdm_upstream.a"))
        .args(objects)
        .status()
        .expect("run host archiver");
    assert!(status.success());
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=wkdm_upstream");
}
