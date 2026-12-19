use std::{env, path::PathBuf, process::Command};

fn run(cmd: &mut Command) {
    let status = cmd
        .status()
        .expect("could not run host C toolchain for upstream oracle");
    assert!(
        status.success(),
        "upstream C oracle command failed: {cmd:?}"
    );
}

fn main() {
    println!("cargo:rerun-if-env-changed=CC");
    println!("cargo:rerun-if-env-changed=AR");
    println!("cargo:rerun-if-changed=tests/oracle");
    if env::var_os("CARGO_FEATURE_C_ORACLE").is_none() {
        return;
    }
    assert_eq!(
        env::var("HOST").unwrap(),
        env::var("TARGET").unwrap(),
        "c-oracle is only for native host differential tests"
    );
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("../../..");
    println!(
        "cargo:rerun-if-changed={}",
        root.join("osfmk/kern/bits.h").display()
    );
    println!(
        "cargo:rerun-if-changed={}",
        root.join("bsd/sys/bitstring.h").display()
    );
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let object = out.join("bitmap-oracle.o");
    run(
        Command::new(env::var_os("CC").unwrap_or_else(|| "cc".into()))
            .args([
                "-std=gnu11",
                "-O2",
                "-Wall",
                "-Wextra",
                "-Werror",
                "-Itests/oracle/shims",
                "-I",
            ])
            .arg(&root)
            .args(["-c", "tests/oracle/oracle.c", "-o"])
            .arg(&object),
    );
    run(
        Command::new(env::var_os("AR").unwrap_or_else(|| "ar".into()))
            .arg("crs")
            .arg(out.join("libbitmap_oracle.a"))
            .arg(&object),
    );
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=bitmap_oracle");
}
