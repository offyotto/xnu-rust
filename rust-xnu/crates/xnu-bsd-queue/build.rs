use std::{env, path::PathBuf, process::Command};

fn run(command: &mut Command) {
    let status = command
        .status()
        .expect("could not invoke native C oracle tool");
    assert!(
        status.success(),
        "native C oracle command failed: {command:?}"
    );
}
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=tests/oracle");
    if env::var_os("CARGO_FEATURE_C_ORACLE").is_none() {
        return;
    }
    assert_eq!(
        env::var("HOST").unwrap(),
        env::var("TARGET").unwrap(),
        "c-oracle is host-only; disable it for kernel target builds"
    );
    let manifest = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let root = manifest.join("../../..");
    println!(
        "cargo:rerun-if-changed={}",
        root.join("bsd/sys/queue.h").display()
    );
    println!("cargo:rerun-if-env-changed=CC");
    println!("cargo:rerun-if-env-changed=AR");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let object = out.join("queue_oracle.o");
    let mut cc = Command::new(env::var_os("CC").unwrap_or_else(|| "cc".into()));
    cc.args([
        "-std=c11",
        "-Wall",
        "-Wextra",
        "-Werror",
        "-O2",
        "-fno-strict-aliasing",
        "-c",
    ])
    .arg(manifest.join("tests/oracle/queue.c"))
    .arg("-I")
    .arg(manifest.join("tests/oracle/include"))
    .arg("-I")
    .arg(root)
    .arg("-o")
    .arg(&object);
    if env::var_os("CARGO_FEATURE_QUEUE_DEBUG").is_some() {
        cc.arg("-DQUEUE_MACRO_DEBUG");
    }
    run(&mut cc);
    run(
        Command::new(env::var_os("AR").unwrap_or_else(|| "ar".into()))
            .arg("crs")
            .arg(out.join("libqueue_oracle.a"))
            .arg(object),
    );
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=queue_oracle");
}
