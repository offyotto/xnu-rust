use std::{env, fs, path::Path, process::Command};

const BASELINE: &str = "f6217f891ac0bb64f3d375211650a4c1ff8ca1ea";

fn run(command: &mut Command) {
    assert!(
        command.status().expect("build command").success(),
        "{command:?}"
    );
}

fn extract<'a>(source: &'a str, marker: &str) -> &'a str {
    let start = source
        .find(marker)
        .unwrap_or_else(|| panic!("missing {marker}"));
    let open = start + source[start..].find('{').unwrap();
    let mut depth = 0;
    for (offset, byte) in source.as_bytes()[open..].iter().enumerate() {
        match byte {
            b'{' => depth += 1,
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    return &source[start..=open + offset];
                }
            }
            _ => {}
        }
    }
    panic!("unterminated {marker}");
}

fn main() {
    for var in ["CXX", "AR", "IOKIT_ORACLE_CXXFLAGS"] {
        println!("cargo:rerun-if-env-changed={var}");
    }
    if env::var_os("CARGO_FEATURE_C_REFERENCE").is_none() {
        return;
    }
    assert_eq!(
        env::var("HOST").unwrap(),
        env::var("TARGET").unwrap(),
        "host-only C++ reference"
    );
    let manifest_var = env::var("CARGO_MANIFEST_DIR").unwrap();
    let manifest = Path::new(&manifest_var);
    let root = manifest.ancestors().nth(3).unwrap();
    let out_var = env::var("OUT_DIR").unwrap();
    let out = Path::new(&out_var);
    let paths = ["libkern/c++/OSObject.cpp", "iokit/Kernel/IOService.cpp"];
    let upstream: Vec<String> = paths
        .iter()
        .map(|path| {
            let output = Command::new("git")
                .arg("-C")
                .arg(root)
                .args(["show", &format!("{BASELINE}:{path}")])
                .output()
                .unwrap();
            assert!(output.status.success(), "pinned Apple source unavailable");
            String::from_utf8(output.stdout).unwrap()
        })
        .collect();
    let current: Vec<String> = paths
        .iter()
        .map(|path| {
            println!("cargo:rerun-if-changed={}", root.join(path).display());
            fs::read_to_string(root.join(path)).unwrap()
        })
        .collect();
    let prelude_path = manifest.join("tests/native-prelude.h");
    let wrapper_path = manifest.join("tests/native-wrapper.cpp");
    for path in [
        &prelude_path,
        &wrapper_path,
        &manifest.join("include/xnu_iokit_runtime.h"),
    ] {
        println!("cargo:rerun-if-changed={}", path.display());
    }
    let prelude = fs::read_to_string(prelude_path).unwrap();
    let wrapper = fs::read_to_string(wrapper_path).unwrap();
    let archive = out.join("libiokit_native_paths.a");
    let mut objects = Vec::new();
    // reference is immutable upstream; fallback is changed source with the
    // Rust gate disabled; migrated links the changed method bodies to Rust.
    for (flavor, source, enabled) in [
        ("reference", &upstream, false),
        ("fallback", &current, false),
        ("migrated", &current, true),
    ] {
        for debug in [0, 1] {
            let prefix = format!("{flavor}_{debug}");
            let mut generated = format!(
                "#define DEBUG {debug}\n#define XNU_RUST_IOKIT_RUNTIME {}\n#define TEST_PREFIX {prefix}\n#include \"xnu_iokit_runtime.h\"\n",
                u32::from(enabled)
            );
            generated.push_str(&prelude);
            generated.push_str(&format!("\nnamespace {prefix} {{\n"));
            generated.push_str(&fs::read_to_string(manifest.join("tests/native-model.h")).unwrap());
            println!(
                "cargo:rerun-if-changed={}",
                manifest.join("tests/native-model.h").display()
            );
            for marker in [
                "int\nOSObject::getRetainCount() const",
                "bool\nOSObject::taggedTryRetain(const void *tag) const",
                "void\nOSObject::taggedRetain(const void *tag) const",
                "void\nOSObject::taggedRelease(const void *tag) const",
                "void\nOSObject::taggedRelease(const void *tag, const int when) const",
                "void\nOSObject::release() const",
                "void\nOSObject::retain() const",
                "void\nOSObject::release(int when) const",
            ] {
                generated.push_str(extract(&source[0], marker));
                generated.push('\n');
            }
            // C wrappers must be renamed to coexist in the native differential
            // executable. Their bodies are otherwise exact upstream/current.
            for name in ["osobject_retain", "osobject_release"] {
                generated.push_str(
                    &extract(&source[0], &format!("extern \"C\" void\n{name}("))
                        .replace(name, &format!("{prefix}_{name}")),
                );
                generated.push('\n');
            }
            if enabled {
                let start = source[1]
                    .find("/* BEGIN XNU_RUST_IOKIT_MATCH_ADAPTERS")
                    .unwrap();
                let marker = "/* END XNU_RUST_IOKIT_MATCH_ADAPTERS */";
                let end = source[1].find(marker).unwrap() + marker.len();
                generated.push_str(&source[1][start..end]);
                generated.push('\n');
            }
            for marker in [
                "bool\nIOService::compareProperty( OSDictionary * matching,\n    const char *   key )",
                "bool\nIOService::compareProperty( OSDictionary *   matching,\n    const OSString * key )",
                "bool\nIOService::compareProperties( OSDictionary * matching,\n    OSCollection * keys )",
            ] {
                generated.push_str(extract(&source[1], marker));
                generated.push('\n');
            }
            generated.push_str(&wrapper);
            generated.push_str("\n}\n");
            let cpp = out.join(format!("{prefix}.cpp"));
            let object = out.join(format!("{prefix}.o"));
            fs::write(&cpp, generated).unwrap();
            let mut command = Command::new(env::var_os("CXX").unwrap_or_else(|| "c++".into()));
            command
                .args(["-std=c++17", "-O2", "-Wall", "-Wextra", "-Werror", "-c"])
                .arg("-I")
                .arg(manifest.join("include"))
                .arg(cpp)
                .arg("-o")
                .arg(&object);
            if let Ok(flags) = env::var("IOKIT_ORACLE_CXXFLAGS") {
                command.args(flags.split_whitespace());
            }
            run(&mut command);
            objects.push(object);
        }
    }
    run(
        Command::new(env::var_os("AR").unwrap_or_else(|| "ar".into()))
            .arg("crs")
            .arg(archive)
            .args(objects),
    );
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=iokit_native_paths");
    println!("cargo:rustc-link-lib=dylib=stdc++");
}
