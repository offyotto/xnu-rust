#[path = "../../build_support/mach_assert.rs"]
mod mach_assert;

use std::{env, fs, path::Path, process::Command};
fn main() {
    mach_assert::configure();
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=CC");
    println!("cargo:rerun-if-env-changed=AR");
    if env::var_os("CARGO_FEATURE_C_REFERENCE").is_none() {
        return;
    }
    assert_eq!(
        env::var("HOST").unwrap(),
        env::var("TARGET").unwrap(),
        "c-reference is host-only"
    );
    let manifest = env::var("CARGO_MANIFEST_DIR").unwrap();
    let root = Path::new(&manifest).ancestors().nth(3).unwrap();
    let out_var = env::var("OUT_DIR").unwrap();
    let out = Path::new(&out_var);
    let mut generated = String::new();
    for path in [
        "tests/reference-prelude.h",
        "../../../libkern/os/refcnt.h",
        "../../../libkern/os/refcnt_internal.h",
        "../../../libkern/os/refcnt.c",
        "tests/reference-wrapper.c",
    ] {
        let path = if let Some(file) = path.strip_prefix("../../../") {
            root.join(file)
        } else {
            Path::new(&manifest).join(path)
        };
        println!("cargo:rerun-if-changed={}", path.display());
        let text = fs::read_to_string(&path).unwrap();
        if path.starts_with(root.join("libkern")) {
            generated.push_str(
                &text
                    .lines()
                    .filter(|line| !line.trim_start().starts_with("#include"))
                    .collect::<Vec<_>>()
                    .join("\n")
                    .replace(
                        "section(\"__DATA,__refgrps\")",
                        "section(\"reference_refgrps\")",
                    ),
            );
        } else {
            generated.push_str(&text);
        }
        generated.push('\n');
    }
    let source = out.join("reference.c");
    let object = out.join("reference.o");
    fs::write(&source, generated).unwrap();
    let result = Command::new(env::var("CC").unwrap_or_else(|_| "cc".into()))
        .args([
            "-std=gnu11",
            "-O2",
            "-Wall",
            "-Wextra",
            "-Werror",
            "-Wno-unknown-pragmas",
            "-Wno-unused-function",
            "-Wno-attributes",
            "-c",
        ])
        .arg(source)
        .arg("-o")
        .arg(&object)
        .status()
        .unwrap();
    assert!(result.success(), "C reference compile failed");
    assert!(Command::new(env::var("AR").unwrap_or_else(|_| "ar".into()))
        .arg("crs")
        .arg(out.join("libxnu_refcnt_reference.a"))
        .arg(object)
        .status()
        .unwrap()
        .success());
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=xnu_refcnt_reference");
}
