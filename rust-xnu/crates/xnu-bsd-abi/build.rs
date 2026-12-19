mod build_inet;

use std::{env, fs, path::PathBuf, process::Command};

fn run(command: &mut Command) {
    assert!(
        command.status().expect("C tool unavailable").success(),
        "failed: {command:?}"
    );
}
fn function(source: &str, name: &str) -> String {
    let start = source
        .find(&format!("\nint\n{name}("))
        .expect("caller missing")
        + 1;
    let body = source[start..].find('{').unwrap() + start;
    let mut depth = 0;
    for (offset, byte) in source.as_bytes()[body..].iter().enumerate() {
        if *byte == b'{' {
            depth += 1;
        }
        if *byte == b'}' {
            depth -= 1;
            if depth == 0 {
                return source[start..=body + offset].to_owned();
            }
        }
    }
    panic!("unclosed function")
}
fn pinned(root: &PathBuf, path: &str) -> String {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args([
            "show",
            &format!("f6217f891ac0bb64f3d375211650a4c1ff8ca1ea:{path}"),
        ])
        .output()
        .expect("pinned git oracle");
    assert!(output.status.success());
    String::from_utf8(output.stdout).unwrap()
}
fn main() {
    println!("cargo:rerun-if-env-changed=CC");
    println!("cargo:rerun-if-env-changed=AR");
    if env::var_os("CARGO_FEATURE_C_INTEGRATION").is_none() {
        return;
    }
    assert_eq!(
        env::var("HOST").unwrap(),
        env::var("TARGET").unwrap(),
        "C integration harness is native-host only"
    );
    let here = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let root = here.ancestors().nth(3).unwrap().to_owned();
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let original = pinned(&root, "bsd/vfs/vfs_utfconv.c");
    let data = pinned(&root, "bsd/vfs/vfs_utfconvdata.h");
    assert_eq!(
        data,
        fs::read_to_string(root.join("bsd/vfs/vfs_utfconvdata.h")).unwrap(),
        "candidate tables differ from pinned oracle"
    );
    let abi = fs::read_to_string(root.join("bsd/sys/utfconv.h")).unwrap();
    assert_eq!(
        abi,
        pinned(&root, "bsd/sys/utfconv.h"),
        "public ABI changed without re-review"
    );
    let abi = abi
        .lines()
        .filter(|line| !line.starts_with("#include <"))
        .collect::<Vec<_>>()
        .join("\n");
    fs::write(out.join("vfs_utfconvdata.h"), data).unwrap();
    let current = fs::read_to_string(root.join("bsd/vfs/vfs_utfconv.c")).unwrap();
    let xattr_original = function(&pinned(&root, "bsd/vfs/vfs_xattr.c"), "xattr_validatename");
    let xattr_current = function(
        &fs::read_to_string(root.join("bsd/vfs/vfs_xattr.c")).unwrap(),
        "xattr_validatename",
    );
    let prelude = fs::read_to_string(here.join("tests/prelude.h")).unwrap();
    let mut objects = vec![];
    for (index, prefix, enabled, source, caller) in [
        (0, "bsd_reference_", 0, &original, &xattr_original),
        (1, "bsd_integrated_", 1, &current, &xattr_current),
        (2, "bsd_disabled_", 0, &current, &xattr_current),
    ] {
        let body = source
            .lines()
            .filter(|line| !line.starts_with("#include <"))
            .collect::<Vec<_>>()
            .join("\n");
        let unit = format!(
            "#define PREFIX {prefix}\n#define VARIANT {index}\n#define XNU_RUST_UTFCONV {enabled}\n{prelude}\n{abi}\n{body}\n{caller}\n"
        );
        let c = out.join(format!("{prefix}utfconv.c"));
        fs::write(&c, unit).unwrap();
        let object = out.join(format!("{prefix}utfconv.o"));
        let mut command = Command::new(env::var_os("CC").unwrap_or_else(|| "cc".into()));
        command
            .args([
                "-std=c11",
                "-O2",
                "-Wall",
                "-Wextra",
                "-Werror",
                "-Wno-sign-compare",
                "-fno-strict-aliasing",
                "-c",
            ])
            .arg(c)
            .arg("-I")
            .arg(root.join("bsd/vfs"))
            .arg("-o")
            .arg(&object);
        run(&mut command);
        objects.push(object);
    }
    let runtime = out.join("runtime.o");
    run(
        Command::new(env::var_os("CC").unwrap_or_else(|| "cc".into()))
            .args(["-std=c11", "-O2", "-Wall", "-Wextra", "-Werror", "-c"])
            .arg(here.join("tests/runtime.c"))
            .arg("-o")
            .arg(&runtime),
    );
    objects.push(runtime);
    run(
        Command::new(env::var_os("AR").unwrap_or_else(|| "ar".into()))
            .arg("crs")
            .arg(out.join("libbsd_integration.a"))
            .args(objects),
    );
    for path in [
        "bsd/sys/utfconv.h",
        "bsd/vfs/vfs_utfconv.c",
        "bsd/vfs/vfs_utfconvdata.h",
        "bsd/vfs/vfs_utfconv_rust.h",
        "bsd/vfs/vfs_xattr.c",
    ] {
        println!("cargo:rerun-if-changed={}", root.join(path).display());
    }
    println!("cargo:rerun-if-changed=tests/prelude.h");
    println!("cargo:rerun-if-changed=tests/runtime.c");
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=bsd_integration");
    build_inet::build(&here, &root, &out);
}
