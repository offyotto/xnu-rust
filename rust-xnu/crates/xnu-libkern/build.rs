//! Host-only upstream reference build. Default crate builds invoke no C compiler.
use std::{env, fs, path::Path, process::Command};

fn main() {
    println!("cargo:rerun-if-env-changed=CC");
    println!("cargo:rerun-if-env-changed=AR");
    if env::var_os("CARGO_FEATURE_C_REFERENCE").is_none() {
        return;
    }
    assert_eq!(
        env::var("HOST").unwrap(),
        env::var("TARGET").unwrap(),
        "c-reference is a host-only test oracle, not a target implementation"
    );
    let manifest = env::var("CARGO_MANIFEST_DIR").unwrap();
    let root = Path::new(&manifest).join("../../..");
    let out_dir = env::var("OUT_DIR").unwrap();
    let out = Path::new(&out_dir);
    let mut reference = fs::read_to_string("tests/reference-prelude.h").unwrap();
    println!("cargo:rerun-if-changed=tests/reference-prelude.h");
    println!("cargo:rerun-if-changed=tests/reference-queue.c");
    for source in [
        "bsd/libkern/bcd.c",
        "bsd/libkern/memchr.c",
        "bsd/libkern/scanc.c",
        "bsd/libkern/strsep.c",
        "bsd/libkern/url_encode.c",
        "libkern/OSKextVersion.c",
        "osfmk/kern/queue.h",
    ] {
        let path = root.join(source);
        println!("cargo:rerun-if-changed={}", path.display());
        reference.push_str(&format!("\n#line 1 \"{source}\"\n"));
        let text = fs::read_to_string(path).unwrap();
        // Only platform includes are removed; algorithms and notices stay intact.
        for line in text.lines() {
            if !line.trim_start().starts_with("#include") {
                reference.push_str(line);
            }
            reference.push('\n');
        }
    }
    reference.push_str(&fs::read_to_string("tests/reference-queue.c").unwrap());
    let source = out.join("xnu-reference.c");
    let object = out.join("xnu-reference.o");
    fs::write(&source, reference).unwrap();
    let cc = env::var("CC").unwrap_or_else(|_| "cc".into());
    let status = Command::new(cc)
        .args([
            "-std=gnu11",
            "-O2",
            "-fno-builtin",
            "-Wall",
            "-Wextra",
            "-Werror",
            "-c",
        ])
        .arg(&source)
        .arg("-o")
        .arg(&object)
        .status()
        .unwrap();
    assert!(status.success(), "upstream C reference compilation failed");
    let ar = env::var("AR").unwrap_or_else(|_| "ar".into());
    let status = Command::new(ar)
        .arg("crs")
        .arg(out.join("libxnu_reference.a"))
        .arg(object)
        .status()
        .unwrap();
    assert!(status.success(), "reference archive failed");
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=xnu_reference");
}
