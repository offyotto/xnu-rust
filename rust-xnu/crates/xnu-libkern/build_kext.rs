//! Native tests compile immutable source and the actual default-off/on bodies.
use std::{env, fs, path::PathBuf, process::Command};

fn stripped(text: &str) -> String {
    text.lines()
        .filter(|line| !line.trim_start().starts_with("#include"))
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn build() {
    assert_eq!(
        env::var("HOST").unwrap(),
        env::var("TARGET").unwrap(),
        "kext-version-native-tests is a host-only oracle"
    );
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("../../..");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    for source in ["libkern/OSKextVersion.c", "libkern/OSKextVersion_rust.h"] {
        println!("cargo:rerun-if-changed={}", root.join(source).display());
    }
    for source in [
        "tests/kext-version/prelude.h",
        "tests/kext-version/harness.c",
    ] {
        println!("cargo:rerun-if-changed={source}");
    }
    let original = super::pinned(&root, "libkern/OSKextVersion.c");
    fs::write(out.join("pinned-OSKextVersion.c"), &original).unwrap();
    let actual = fs::read_to_string(root.join("libkern/OSKextVersion.c")).unwrap();
    // Use the actual pinned public typedef selection, not a host-only Boolean.
    let types = super::pinned(&root, "libkern/libkern/OSTypes.h");
    let begin = types
        .find("#if defined(__LP64__)\n/*")
        .expect("native Boolean start");
    let end = begin
        + types[begin..]
            .find("#endif  /* !__LP64__ */")
            .expect("native Boolean end")
        + "#endif  /* !__LP64__ */".len();
    let private = super::pinned(&root, "libkern/libkern/OSKextLibPrivate.h");
    let declarations = private
        .lines()
        .filter(|line| {
            line.starts_with("typedef int64_t OSKextVersion;")
                || line.starts_with("#define kOSKextVersionMaxLength ")
        })
        .collect::<Vec<_>>()
        .join("\n");
    assert!(declarations.contains("(20)"), "public length changed");
    let prelude = fs::read_to_string("tests/kext-version/prelude.h").unwrap()
        + "\n"
        + &types[begin..end]
        + "\n"
        + &declarations
        + "\n";
    let harness = fs::read_to_string("tests/kext-version/harness.c").unwrap();
    let mut objects = Vec::new();
    for char_mode in ["signed", "unsigned"] {
        for (variant, gate, body) in [
            ("original", 0, &original),
            ("fallback", 0, &actual),
            ("candidate", 1, &actual),
        ] {
            let prefix = format!("{variant}_{char_mode}");
            let definitions = format!(
                "#define KERNEL 1\n#define XNU_RUST_KEXT_VERSION {gate}\n#define PREFIX {prefix}\n\
                #define OSKextParseVersionString {prefix}_parse\n\
                #define OSKextVersionGetString {prefix}_format\n"
            );
            let src = out.join(format!("{prefix}.c"));
            fs::write(
                &src,
                definitions
                    + &prelude
                    + "\n#include \"OSKextVersion_rust.h\"\n"
                    + &stripped(body)
                    + &harness,
            )
            .unwrap();
            let obj = out.join(format!("{prefix}.o"));
            let mut compiler = Command::new(env::var_os("CC").unwrap_or("cc".into()));
            compiler
                .args([
                    "-std=c11",
                    "-O2",
                    "-g",
                    "-fno-builtin",
                    "-Wall",
                    "-Wextra",
                    "-Werror",
                    "-fno-strict-aliasing",
                ])
                .arg(format!("-f{char_mode}-char"))
                .arg("-I")
                .arg(root.join("libkern"))
                .arg("-c")
                .arg(src)
                .arg("-o")
                .arg(&obj);
            if let Ok(flags) = env::var("CFLAGS") {
                compiler.args(flags.split_whitespace());
            }
            assert!(
                compiler.status().unwrap().success(),
                "native {prefix} compile"
            );
            objects.push(obj);
        }
    }
    let status = Command::new(env::var_os("AR").unwrap_or("ar".into()))
        .arg("crs")
        .arg(out.join("libkext_version_native.a"))
        .args(objects)
        .status()
        .unwrap();
    assert!(status.success(), "native kext version archive");
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=kext_version_native");
}
