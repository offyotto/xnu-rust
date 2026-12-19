// Host oracle compiles the actual pinned and changed pager entry bodies. Only
// kernel dependencies are replaced by a state/trace shim; control flow is not.
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};
fn run(command: &mut Command) {
    assert!(
        command.status().expect("native compiler").success(),
        "{command:?}"
    );
}
fn function(source: &str, name: &str) -> String {
    let start = source
        .find(&format!("\nkern_return_t\n{name}("))
        .expect(name)
        + 1;
    let end = start + source[start..].find("\n}\n").expect("function end") + 3;
    source[start..end].to_owned()
}
fn pinned(root: &Path, path: &str) -> String {
    let result = Command::new("git")
        .current_dir(root)
        .args([
            "show",
            &format!("f6217f891ac0bb64f3d375211650a4c1ff8ca1ea:{path}"),
        ])
        .output()
        .expect("pinned upstream git blob");
    assert!(
        result.status.success(),
        "pinned upstream commit required: {path}"
    );
    String::from_utf8(result.stdout).unwrap()
}
fn main() {
    if env::var_os("CARGO_FEATURE_REFERENCE_TESTS").is_none() {
        return;
    }
    assert_eq!(
        env::var("HOST"),
        env::var("TARGET"),
        "native-host oracle only"
    );
    let base = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let root = base.join("../../..");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let path = "osfmk/vm/vm_compressor_pager.c";
    let original = pinned(&root, path);
    let changed = fs::read_to_string(root.join(path)).unwrap();
    let begin = changed.find("/* XNU_RUST_VM_PAGER_ADAPTER_BEGIN").unwrap();
    let end = changed.find("/* XNU_RUST_VM_PAGER_ADAPTER_END */").unwrap();
    let bridge = &changed[begin..end];
    println!("cargo:rerun-if-changed={}", root.join(path).display());
    println!(
        "cargo:rerun-if-changed={}",
        root.join("osfmk/vm/vm_compressor_pager_rust.h").display()
    );
    for f in ["tests/reference_prelude.h", "tests/reference_wrapper.c"] {
        println!("cargo:rerun-if-changed={f}");
    }
    println!("cargo:rerun-if-env-changed=CC");
    println!("cargo:rerun-if-env-changed=AR");
    println!("cargo:rerun-if-env-changed=XNU_PAGER_CFLAGS");
    // Use constants directly from the real pinned headers, not parallel values.
    let mut constants = String::new();
    for (path, prefixes) in [
        ("osfmk/mach/kern_return.h", vec!["#define KERN_"]),
        (
            "bsd/sys/kdebug.h",
            vec![
                "#define DBG_COMPRESSOR_FAULT",
                "#define DBG_COMPRESSOR_SWAPIN_FAULT",
            ],
        ),
    ] {
        println!("cargo:rerun-if-changed={}", root.join(path).display());
        for line in pinned(&root, path).lines() {
            if prefixes.iter().any(|prefix| line.starts_with(prefix)) {
                constants.push_str(line);
                constants.push('\n');
            }
        }
    }
    for (path, prefix) in [
        ("osfmk/vm/vm_compressor_pager_xnu.h", "C_"),
        ("osfmk/vm/vm_compressor_pager_internal.h", "DECOMPRESS_"),
    ] {
        println!("cargo:rerun-if-changed={}", root.join(path).display());
        constants.push_str("enum {\n");
        for line in pinned(&root, path).lines() {
            if line.trim_start().starts_with(prefix) {
                constants.push_str(line);
                constants.push('\n');
            }
        }
        constants.push_str("};\n");
    }
    let prelude = fs::read_to_string(base.join("tests/reference_prelude.h")).unwrap();
    let wrapper = fs::read_to_string(base.join("tests/reference_wrapper.c")).unwrap();
    let names = [
        "compressor_memory_object_data_request",
        "vm_compressor_pager_get",
        "vm_compressor_pager_put",
    ];
    let mut objects = Vec::new();
    for index in 0..12 {
        let rust = index % 3 == 1;
        let baseline = index % 3 == 0;
        let page_size = if index / 6 == 0 { 4096 } else { 16384 };
        let assertions = (index / 3) % 2;
        let mut source = format!(
            "#define PAGE_SIZE {page_size}u\n#define TEST_ASSERTIONS {assertions}\n#define XNU_USE_RUST_VM_PAGER {}\n",
            u32::from(rust)
        );
        source.push_str(&constants);
        source.push_str(&prelude);
        for name in names {
            source.push_str(&format!("#define {name} ref{index}_{name}\n"));
        }
        if !baseline {
            source.push_str(bridge);
        }
        for name in names {
            source.push_str(&function(if baseline { &original } else { &changed }, name));
        }
        source.push_str(&wrapper.replace("REF_", &format!("ref{index}_")));
        let c = out.join(format!("pager_{index}.c"));
        let object = out.join(format!("pager_{index}.o"));
        fs::write(&c, source).unwrap();
        let mut command = Command::new(env::var_os("CC").unwrap_or_else(|| "clang".into()));
        command
            .args([
                "-std=c11",
                "-O2",
                "-Wall",
                "-Wextra",
                "-Werror",
                "-Wno-unused-function",
                "-c",
            ])
            .arg(c)
            .arg("-I")
            .arg(root.join("osfmk/vm"))
            .arg("-o")
            .arg(&object);
        if let Ok(flags) = env::var("XNU_PAGER_CFLAGS") {
            command.args(flags.split_whitespace());
        }
        run(&mut command);
        objects.push(object);
    }
    run(
        Command::new(env::var_os("AR").unwrap_or_else(|| "ar".into()))
            .arg("crs")
            .arg(out.join("libxnu_vm_pager_reference.a"))
            .args(objects),
    );
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=xnu_vm_pager_reference");
}
