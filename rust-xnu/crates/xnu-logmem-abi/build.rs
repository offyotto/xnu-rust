use std::{env, fs, path::PathBuf, process::Command};
const UPSTREAM: &str = "f6217f891ac0bb64f3d375211650a4c1ff8ca1ea";
fn run(command: &mut Command) {
    assert!(
        command.status().expect("host build tool").success(),
        "{command:?}"
    );
}
fn strip_includes(text: &str) -> String {
    text.lines()
        .filter(|s| !s.trim_start().starts_with("#include"))
        .collect::<Vec<_>>()
        .join("\n")
}
fn pinned(root: &PathBuf, file: &str) -> String {
    let result = Command::new("git")
        .args(["show", &format!("{UPSTREAM}:{file}")])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "immutable source unavailable: {file}"
    );
    String::from_utf8(result.stdout).unwrap()
}
fn main() {
    for var in ["CC", "AR", "CFLAGS"] {
        println!("cargo:rerun-if-env-changed={var}");
    }
    for path in ["tests/prelude.h", "tests/harness.c"] {
        println!("cargo:rerun-if-changed={path}");
    }
    if env::var_os("CARGO_FEATURE_C_REFERENCE").is_none() {
        return;
    }
    assert_eq!(
        env::var("HOST").unwrap(),
        env::var("TARGET").unwrap(),
        "host-only oracle"
    );
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("../../..");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    for path in [
        "libkern/os/log_mem.c",
        "libkern/os/log_mem.h",
        "libkern/os/log_mem_rust.h",
    ] {
        println!("cargo:rerun-if-changed={}", root.join(path).display());
    }
    let header = strip_includes(&pinned(&root, "libkern/os/log_mem.h"));
    let original = pinned(&root, "libkern/os/log_mem.c");
    fs::write(out.join("pinned-log_mem.c"), &original).unwrap();
    let actual = fs::read_to_string(root.join("libkern/os/log_mem.c")).unwrap();
    let mut objects = Vec::new();
    for (prefix, gate, body) in [
        ("original", 0, &original),
        ("fallback", 0, &actual),
        ("candidate", 1, &actual),
    ] {
        let mut unit = format!("#define XNU_RUST_LOGMEM {gate}\n#define PREFIX {prefix}\n");
        for entry in [
            "alloc",
            "alloc_locked",
            "free",
            "free_locked",
            "init",
            "required_size",
            "max_size",
            "empty",
            "ready",
        ] {
            unit += &format!("#define logmem_{entry} {prefix}_logmem_{entry}\n");
        }
        unit += &fs::read_to_string("tests/prelude.h").unwrap();
        unit += &header;
        unit += "\n#include \"log_mem_rust.h\"\n";
        unit += &strip_includes(body);
        unit += &fs::read_to_string("tests/harness.c").unwrap();
        let src = out.join(format!("{prefix}.c"));
        fs::write(&src, unit).unwrap();
        let obj = out.join(format!("{prefix}.o"));
        let mut cc = Command::new(env::var_os("CC").unwrap_or("cc".into()));
        cc.args([
            "-std=gnu11",
            "-O2",
            "-g",
            "-Wall",
            "-Wextra",
            "-Werror",
            "-Wno-sign-compare",
            "-fno-strict-aliasing",
            "-I",
        ])
        .arg(root.join("libkern/os"))
        .args(["-c"])
        .arg(src)
        .arg("-o")
        .arg(&obj);
        if let Ok(flags) = env::var("CFLAGS") {
            cc.args(flags.split_whitespace());
        }
        run(&mut cc);
        objects.push(obj);
    }
    run(Command::new(env::var_os("AR").unwrap_or("ar".into()))
        .arg("crs")
        .arg(out.join("liblogmem_native.a"))
        .args(objects));
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=logmem_native");
}
