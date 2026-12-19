// The Rust product never needs C. This opt-in native-host oracle builds the
// exact pinned source with a small allocation/byte-order/platform shim.
use std::{env, fs, path::PathBuf, process::Command};

fn run(command: &mut Command) {
    let status = command
        .status()
        .expect("could not execute native C reference compiler");
    assert!(
        status.success(),
        "native C reference command failed: {command:?}"
    );
}

fn main() {
    println!("cargo:rerun-if-env-changed=CC");
    println!("cargo:rerun-if-env-changed=AR");
    if env::var_os("CARGO_FEATURE_REFERENCE_TESTS").is_none() {
        return;
    }
    assert_eq!(
        env::var("HOST").unwrap(),
        env::var("TARGET").unwrap(),
        "reference-tests is native-host only; cross-check the Rust product without this feature"
    );
    let crate_root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let root = crate_root
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .parent()
        .unwrap();
    let source = root.join("bsd/vfs/vfs_utfconv.c");
    let data = root.join("bsd/vfs/vfs_utfconvdata.h");
    println!("cargo:rerun-if-changed={}", source.display());
    println!("cargo:rerun-if-changed={}", data.display());
    println!("cargo:rerun-if-changed=tests/reference_prelude.h");
    let original = fs::read_to_string(source).unwrap();
    let body = original
        .lines()
        .filter(|line| !line.starts_with("#include <"))
        .collect::<Vec<_>>()
        .join("\n");
    let mut translated = fs::read_to_string(crate_root.join("tests/reference_prelude.h")).unwrap();
    translated.push_str(&body);
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let c_file = out.join("vfs_utfconv_reference.c");
    let object = out.join("vfs_utfconv_reference.o");
    fs::write(&c_file, translated).unwrap();
    run(
        Command::new(env::var_os("CC").unwrap_or_else(|| "cc".into()))
            .args([
                "-std=c11",
                "-O2",
                "-Wall",
                "-Wextra",
                "-Wno-sign-compare",
                "-Werror",
                "-fno-strict-aliasing",
                "-c",
            ])
            .arg(&c_file)
            .arg("-I")
            .arg(root.join("bsd/vfs"))
            .arg("-o")
            .arg(&object),
    );
    run(
        Command::new(env::var_os("AR").unwrap_or_else(|| "ar".into()))
            .arg("crs")
            .arg(out.join("libxnu_utfconv_reference.a"))
            .arg(object),
    );
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=xnu_utfconv_reference");
}
