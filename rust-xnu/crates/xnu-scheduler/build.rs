use std::{env, path::PathBuf, process::Command};
fn main() {
    for path in [
        "src",
        "tests",
        "tools/build_reference.py",
        "tools/build_wait_reference.py",
        "../../../osfmk/kern/rust_sched_wait.h",
        "../../../osfmk/kern/rust_sched_wait_adapter.inc",
        "../../../osfmk/kern/sched_prim.c",
        "../../../osfmk/kern/sched_clutch.c",
        "../../../osfmk/kern/timer.c",
        "../../../osfmk/kern/timer.h",
        "../../../osfmk/kern/thread.c",
        "../../../osfmk/kern/rust_sched.h",
    ] {
        println!("cargo:rerun-if-changed={path}");
    }
    for variable in ["CC", "CXX", "AR", "XNU_REFERENCE_SANITIZE"] {
        println!("cargo:rerun-if-env-changed={variable}");
    }
    if env::var_os("CARGO_FEATURE_C_REFERENCE").is_none() {
        return;
    }
    assert_eq!(
        env::var("HOST").unwrap(),
        env::var("TARGET").unwrap(),
        "c-reference is host-only; do not cross-link the oracle"
    );
    let manifest = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let status = Command::new("python3")
        .arg("tools/build_reference.py")
        .arg(manifest.join("../../.."))
        .arg(&out)
        .arg(if env::var_os("CARGO_FEATURE_KERNEL_TAGGING").is_some() {
            "tagged"
        } else {
            "untagged"
        })
        .status()
        .expect("python3 builds the pinned host C reference");
    assert!(
        status.success(),
        "building pinned scheduler source/reference bridge failed"
    );
    let status = Command::new("python3")
        .arg("tools/build_wait_reference.py")
        .arg(manifest.join("../../.."))
        .arg(&out)
        .status()
        .expect("python3 builds pinned wait/handoff reference");
    assert!(status.success(), "wait/handoff source oracle build failed");
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=scheduler_reference");
    println!("cargo:rustc-link-lib=stdc++");
    if env::var_os("XNU_REFERENCE_SANITIZE").is_some()
        && env::var("XNU_REFERENCE_SANITIZE").unwrap() != "thread"
    {
        println!("cargo:rustc-link-lib=asan");
        println!("cargo:rustc-link-lib=ubsan");
    }
}
