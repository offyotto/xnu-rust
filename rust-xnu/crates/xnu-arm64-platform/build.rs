use std::{env, path::PathBuf, process::Command};
fn run(cmd: &mut Command) {
    assert!(
        cmd.status().expect("reference tool").success(),
        "failed: {cmd:?}"
    );
}
fn main() {
    for name in ["CC", "AR"] {
        println!("cargo:rerun-if-env-changed={name}");
    }
    if env::var_os("CARGO_FEATURE_REFERENCE_TESTS").is_none() {
        return;
    }
    let host = env::var("HOST").unwrap();
    assert!(
        host == env::var("TARGET").unwrap() && host.contains("linux"),
        "reference-tests requires native Linux host"
    );
    let base = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let repo = base.join("../../..");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    for path in [
        "osfmk/arm64/sleh.c",
        "osfmk/arm64/arm_vm_init.c",
        "osfmk/arm/pmap/pmap_pt_geometry.h",
        "osfmk/arm64/rust_platform.h",
        "osfmk/arm64/proc_reg.h",
        "osfmk/mach/vm_prot.h",
    ] {
        println!("cargo:rerun-if-changed={}", repo.join(path).display());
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
    for variant in ["ref", "fallback", "candidate"] {
        for t6020 in 0..2 {
            let name = format!("{variant}{t6020}");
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
                    .arg(repo.join("osfmk"))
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
            .arg(out.join("libxnu_arm64_reference.a"))
            .args(objects),
    );
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=xnu_arm64_reference");
}
