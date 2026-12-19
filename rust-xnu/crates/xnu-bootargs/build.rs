use std::{env, path::PathBuf, process::Command};
fn run(cmd: &mut Command) {
    assert!(
        cmd.status().expect("reference compiler").success(),
        "{cmd:?}"
    );
}
fn main() {
    for name in ["CC", "AR"] {
        println!("cargo:rerun-if-env-changed={name}");
    }
    if env::var_os("CARGO_FEATURE_REFERENCE_TESTS").is_none() {
        return;
    }
    assert_eq!(env::var("HOST").unwrap(), env::var("TARGET").unwrap());
    assert!(env::var("HOST").unwrap().contains("linux"));
    let base = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let root = base.join("../../..");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    for path in ["pexpert/gen/bootargs.c", "pexpert/pexpert/rust_bootargs.h"] {
        println!("cargo:rerun-if-changed={}", root.join(path).display());
    }
    for path in [
        "tools/generate_reference.py",
        "tests/reference_prelude.h",
        "tests/reference_wrappers.c",
    ] {
        println!("cargo:rerun-if-changed={path}");
    }
    run(Command::new("python3")
        .arg(base.join("tools/generate_reference.py"))
        .arg(&out));
    let mut objects = Vec::new();
    for kind in ["ref", "fallback", "candidate"] {
        for arch in ["x86", "arm"] {
            let name = format!("{kind}_{arch}");
            let object = out.join(format!("{name}.o"));
            run(
                Command::new(env::var_os("CC").unwrap_or_else(|| "clang".into()))
                    .args([
                        "-std=c11",
                        "-O2",
                        "-Wall",
                        "-Wextra",
                        "-Werror",
                        "-Wno-unused-function",
                        "-fno-strict-aliasing",
                        "-c",
                    ])
                    .arg("-I")
                    .arg(root.join("pexpert"))
                    .arg(out.join(format!("{name}.c")))
                    .arg("-o")
                    .arg(&object),
            );
            objects.push(object);
        }
    }
    run(
        Command::new(env::var_os("AR").unwrap_or_else(|| "ar".into()))
            .arg("crs")
            .arg(out.join("libxnu_bootargs_reference.a"))
            .args(objects),
    );
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=xnu_bootargs_reference");
}
