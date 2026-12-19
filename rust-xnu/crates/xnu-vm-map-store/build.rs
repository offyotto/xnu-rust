// Compile pinned upstream and both real production gate selections against an
// intentionally opaque native fixture. Never substitute handwritten C logic.
use std::{env, fs, path::Path, path::PathBuf, process::Command};
const PIN: &str = "f6217f891ac0bb64f3d375211650a4c1ff8ca1ea";
fn run(cmd: &mut Command) {
    assert!(cmd.status().expect("native compiler").success(), "{cmd:?}");
}
fn pinned(root: &Path, path: &str) -> String {
    let r = Command::new("git")
        .current_dir(root)
        .args(["show", &format!("{PIN}:{path}")])
        .output()
        .unwrap();
    assert!(r.status.success(), "pinned source unavailable: {path}");
    String::from_utf8(r.stdout).unwrap()
}
fn function(source: &str, name: &str) -> String {
    let n = source.find(&format!("\n{name}(")).expect(name);
    let start = source[..n].rfind('\n').unwrap_or(0) + 1;
    let end = n + source[n..].find("\n}\n").unwrap() + 3;
    source[start..end].to_owned()
}
fn adapter<'a>(source: &'a str, kind: &str) -> &'a str {
    let a = source
        .find(&format!("/* XNU_RUST_VM_MAP_{kind}_ADAPTER_BEGIN */"))
        .unwrap();
    let b = source
        .find(&format!("/* XNU_RUST_VM_MAP_{kind}_ADAPTER_END */"))
        .unwrap();
    &source[a..b]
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
    let ll_path = "osfmk/vm/vm_map_store_ll.c";
    let rb_path = "osfmk/vm/vm_map_store_rb.c";
    let ll_old = pinned(&root, ll_path);
    let rb_old = pinned(&root, rb_path);
    let ll = fs::read_to_string(root.join(ll_path)).unwrap();
    let rb = fs::read_to_string(root.join(rb_path)).unwrap();
    let prelude = fs::read_to_string(base.join("tests/reference_prelude.h")).unwrap();
    let wrapper = fs::read_to_string(base.join("tests/reference_wrapper.c")).unwrap();
    let names = [
        "first_free_is_valid_ll",
        "vm_map_store_init_ll",
        "vm_map_store_entry_link_ll",
        "vm_map_store_entry_unlink_ll",
        "vm_map_store_copy_reset_ll",
        "update_first_free_ll",
        "vm_map_store_lookup_entry_rb",
    ];
    for path in [ll_path, rb_path, "osfmk/vm/vm_map_store_rust.h"] {
        println!("cargo:rerun-if-changed={}", root.join(path).display());
    }
    for path in ["tests/reference_prelude.h", "tests/reference_wrapper.c"] {
        println!("cargo:rerun-if-changed={path}");
    }
    for name in ["CC", "AR", "XNU_MAP_STORE_CFLAGS"] {
        println!("cargo:rerun-if-env-changed={name}");
    }
    let mut objects = Vec::new();
    for index in 0..6 {
        let baseline = index % 3 == 0;
        let rust = index % 3 == 1;
        let mut text = format!(
            "#define XNU_USE_RUST_VM_MAP_STORE {}\n#define TEST_ASSERTIONS {}\n",
            u32::from(rust),
            index / 3
        );
        text.push_str(&prelude);
        for name in names {
            text.push_str(&format!("#define {name} ref{index}_{name}\n"));
        }
        if !baseline {
            text.push_str(adapter(&ll, "LL"));
            text.push_str(adapter(&rb, "RB"));
        }
        for name in &names[..6] {
            text.push_str(&function(if baseline { &ll_old } else { &ll }, name));
        }
        text.push_str(&function(if baseline { &rb_old } else { &rb }, names[6]));
        text.push_str(&wrapper.replace("REF_", &format!("ref{index}_")));
        let source = out.join(format!("map_store_{index}.c"));
        let object = out.join(format!("map_store_{index}.o"));
        fs::write(&source, text).unwrap();
        let mut cmd = Command::new(env::var_os("CC").unwrap_or_else(|| "clang".into()));
        cmd.args([
            "-std=c11",
            "-O2",
            "-Wall",
            "-Wextra",
            "-Werror",
            "-Wno-unused-function",
            "-c",
        ])
        .arg(&source)
        .arg("-I")
        .arg(root.join("osfmk"))
        .arg("-o")
        .arg(&object);
        if let Ok(flags) = env::var("XNU_MAP_STORE_CFLAGS") {
            cmd.args(flags.split_whitespace());
        }
        run(&mut cmd);
        objects.push(object);
    }
    run(
        Command::new(env::var_os("AR").unwrap_or_else(|| "ar".into()))
            .arg("crs")
            .arg(out.join("libxnu_vm_map_reference.a"))
            .args(&objects),
    );
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=xnu_vm_map_reference");
}
