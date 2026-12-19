//! Native-only functional oracle; product builds compile no C.
use std::{env, fs, path::PathBuf, process::Command};

fn run(command: &mut Command) {
    assert!(
        command
            .status()
            .expect("host compiler or archiver")
            .success(),
        "oracle command failed: {command:?}"
    );
}
fn without_includes(text: &str) -> String {
    text.lines()
        .filter(|line| !line.trim_start().starts_with("#include"))
        .map(|line| format!("{line}\n"))
        .collect()
}
fn main() {
    println!("cargo:rerun-if-env-changed=CC");
    println!("cargo:rerun-if-env-changed=AR");
    if env::var_os("CARGO_FEATURE_C_ORACLE").is_none() {
        return;
    }
    assert_eq!(
        env::var("HOST").unwrap(),
        env::var("TARGET").unwrap(),
        "c-oracle is host-only; disable it for cross-target builds"
    );
    let manifest = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let root = manifest.join("../../..");
    let header = root.join("osfmk/kern/mpsc_ring.h");
    let source = root.join("osfmk/kern/mpsc_ring.c");
    for file in [
        &header,
        &source,
        &manifest.join("tests/oracle-prelude.h"),
        &manifest.join("tests/oracle.c"),
    ] {
        println!("cargo:rerun-if-changed={}", file.display());
    }
    let mut generated = fs::read_to_string(manifest.join("tests/oracle-prelude.h")).unwrap();
    generated += &without_includes(&fs::read_to_string(header).unwrap());
    generated += &without_includes(&fs::read_to_string(source).unwrap());
    generated += &fs::read_to_string(manifest.join("tests/oracle.c")).unwrap();
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let c = out.join("mpsc-ring-oracle.c");
    let object = out.join("mpsc-ring-oracle.o");
    fs::write(&c, generated).unwrap();
    run(
        Command::new(env::var_os("CC").unwrap_or_else(|| "cc".into()))
            .args([
                "-std=gnu11",
                "-O2",
                "-Wall",
                "-Wextra",
                "-Werror",
                "-Wno-sign-compare",
                "-Wno-unused-parameter",
                "-c",
            ])
            .arg(c)
            .arg("-o")
            .arg(&object),
    );
    run(
        Command::new(env::var_os("AR").unwrap_or_else(|| "ar".into()))
            .arg("crs")
            .arg(out.join("libmpsc_ring_oracle.a"))
            .arg(object),
    );
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=mpsc_ring_oracle");
}
