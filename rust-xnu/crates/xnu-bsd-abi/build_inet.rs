use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

pub fn build(here: &Path, root: &PathBuf, out: &Path) {
    let prelude_path = root.join("rust-xnu/crates/xnu-inet/tests/reference_prelude.h");
    let prelude = fs::read_to_string(&prelude_path).unwrap().replace(
        "static inline size_t reference_strlcpy",
        "static inline __attribute__((unused)) size_t reference_strlcpy",
    );
    println!("cargo:rerun-if-changed={}", prelude_path.display());
    let mut objects = Vec::new();
    for (prefix, gate, use_original) in [
        ("net_reference_", 0, true),
        ("net_integrated_", 1, false),
        ("net_disabled_", 0, false),
    ] {
        for (index, path) in [
            "libkern/net/inet_aton.c",
            "libkern/net/inet_ntoa.c",
            "libkern/net/inet_pton.c",
            "libkern/net/inet_ntop.c",
            "iokit/Kernel/IOStringFuncs.c",
        ]
        .into_iter()
        .enumerate()
        {
            let source = if use_original || index == 4 {
                super::pinned(root, path)
            } else {
                fs::read_to_string(root.join(path)).unwrap()
            };
            let body = source
                .lines()
                .filter(|line| !line.trim_start().starts_with("#include <"))
                .collect::<Vec<_>>()
                .join("\n");
            let unit = format!(
                "#define XNU_RUST_INET {gate}\n{}\n{body}",
                prelude.replace("reference_", prefix)
            );
            let c = out.join(format!("{prefix}{index}.c"));
            let object = out.join(format!("{prefix}{index}.o"));
            fs::write(&c, unit).unwrap();
            super::run(
                Command::new(env::var_os("CC").unwrap_or_else(|| "cc".into()))
                    .args([
                        "-std=c11",
                        "-O2",
                        "-Wall",
                        "-Wextra",
                        "-Werror",
                        "-Wno-sign-compare",
                        "-fno-builtin",
                        "-c",
                    ])
                    .arg(c)
                    .arg("-I")
                    .arg(root.join("libkern/net"))
                    .arg("-o")
                    .arg(&object),
            );
            objects.push(object);
            println!("cargo:rerun-if-changed={}", root.join(path).display());
        }
    }
    super::run(
        Command::new(env::var_os("AR").unwrap_or_else(|| "ar".into()))
            .arg("crs")
            .arg(out.join("libbsd_net_integration.a"))
            .args(objects),
    );
    println!(
        "cargo:rerun-if-changed={}",
        root.join("libkern/net/inet_rust.h").display()
    );
    println!(
        "cargo:rerun-if-changed={}",
        here.join("build_inet.rs").display()
    );
    println!("cargo:rustc-link-lib=static=bsd_net_integration");
}
