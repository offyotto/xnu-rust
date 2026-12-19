use std::{env, fs, path::PathBuf, process::Command};

fn run(command: &mut Command) {
    assert!(
        command
            .status()
            .expect("native C compiler invocation")
            .success(),
        "failed: {command:?}"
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
        "native-host oracle only"
    );
    let crate_root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let root = crate_root
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .parent()
        .unwrap();
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let prelude = fs::read_to_string(crate_root.join("tests/reference_prelude.h")).unwrap();
    println!("cargo:rerun-if-changed=tests/reference_prelude.h");
    let mut objects = Vec::new();
    for (index, relative) in [
        "libkern/net/inet_aton.c",
        "libkern/net/inet_ntoa.c",
        "libkern/net/inet_pton.c",
        "libkern/net/inet_ntop.c",
        "iokit/Kernel/IOStringFuncs.c",
    ]
    .iter()
    .enumerate()
    {
        let source = root.join(relative);
        println!("cargo:rerun-if-changed={}", source.display());
        let original = fs::read_to_string(source).unwrap();
        let body = original
            .lines()
            .filter(|line| !line.trim_start().starts_with("#include <"))
            .collect::<Vec<_>>()
            .join("\n");
        let c_file = out.join(format!("reference_{index}.c"));
        fs::write(&c_file, format!("{prelude}\n{body}\n")).unwrap();
        let object = out.join(format!("reference_{index}.o"));
        run(
            Command::new(env::var_os("CC").unwrap_or_else(|| "cc".into()))
                .args([
                    "-std=c11",
                    "-O2",
                    "-Wall",
                    "-Wextra",
                    "-Wno-sign-compare",
                    "-Werror",
                    "-fno-builtin",
                    "-c",
                ])
                .arg(c_file)
                .arg("-o")
                .arg(&object),
        );
        objects.push(object);
    }
    run(
        Command::new(env::var_os("AR").unwrap_or_else(|| "ar".into()))
            .arg("crs")
            .arg(out.join("libxnu_inet_reference.a"))
            .args(objects),
    );
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=xnu_inet_reference");
}
