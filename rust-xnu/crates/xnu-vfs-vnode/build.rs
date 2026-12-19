// Compile exact pinned and modified production entry bodies, not reimplemented
// oracle logic. Kernel services/layout are the explicitly documented test model.
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};
fn run(command: &mut Command) {
    assert!(
        command.status().expect("native tool").success(),
        "{command:?}"
    );
}
fn pinned(root: &Path, path: &str) -> String {
    let out = Command::new("git")
        .current_dir(root)
        .args([
            "show",
            &format!("f6217f891ac0bb64f3d375211650a4c1ff8ca1ea:{path}"),
        ])
        .output()
        .expect("pinned upstream");
    assert!(out.status.success(), "pinned upstream required: {path}");
    String::from_utf8(out.stdout).unwrap()
}
fn function(source: &str, name: &str) -> String {
    let pos = source.find(&format!("\n{name}(")).expect(name);
    let start = source[..pos].rfind('\n').unwrap() + 1;
    let end = pos + source[pos..].find("\n}\n").unwrap() + 3;
    source[start..end].to_owned()
}
fn main() {
    if env::var_os("CARGO_FEATURE_REFERENCE_TESTS").is_none() {
        return;
    }
    assert_eq!(env::var("HOST"), env::var("TARGET"), "native oracle only");
    let base = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let root = base.join("../../..");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let path = "bsd/vfs/vfs_subr.c";
    let original = pinned(&root, path);
    let changed = fs::read_to_string(root.join(path)).unwrap();
    let bridge_start = changed.find("/* XNU_RUST_VNODE_ADAPTER_BEGIN */").unwrap();
    let bridge_end = changed.find("/* XNU_RUST_VNODE_ADAPTER_END */").unwrap();
    let bridge = &changed[bridge_start..bridge_end];
    for file in [
        path,
        "bsd/vfs/vfs_vnode_rust.h",
        "bsd/sys/vnode.h",
        "bsd/sys/vnode_internal.h",
    ] {
        println!("cargo:rerun-if-changed={}", root.join(file).display());
    }
    for file in ["tests/reference_prelude.h", "tests/reference_wrapper.c"] {
        println!("cargo:rerun-if-changed={file}");
    }
    for var in ["CC", "AR", "XNU_VNODE_CFLAGS"] {
        println!("cargo:rerun-if-env-changed={var}");
    }
    let mut constants = String::new();
    for (path, prefixes) in [
        ("bsd/sys/vnode.h", vec!["#define VNODE_"]),
        (
            "bsd/sys/vnode_internal.h",
            vec!["#define VL_", "#define VISDIRTY"],
        ),
        (
            "bsd/sys/errno.h",
            vec!["#define ENOENT", "#define ENODEV", "#define EINVAL"],
        ),
    ] {
        for line in pinned(&root, path).lines() {
            if prefixes.iter().any(|prefix| line.starts_with(prefix)) {
                constants.push_str(line);
                constants.push('\n');
            }
        }
    }
    let prelude = fs::read_to_string(base.join("tests/reference_prelude.h")).unwrap();
    let wrapper = fs::read_to_string(base.join("tests/reference_wrapper.c")).unwrap();
    let names = [
        "vget_internal",
        "vnode_get",
        "vnode_get_locked",
        "vnode_getwithvid",
        "vnode_getwithvid_drainok",
        "vnode_getwithref",
        "vnode_getwithref_noblock",
        "vnode_getalways",
        "vnode_getalways_from_pager",
        "vnode_put_internal_locked",
        "vnode_put_locked",
        "vnode_put",
        "vnode_put_from_pager",
        "vnode_getiocount",
        "vnode_dropiocount",
    ];
    let prototypes = "static void vnode_dropiocount(vnode_t);\nint vnode_get_locked(vnode_t);\nerrno_t vnode_getiocount(vnode_t, unsigned int, int);\n";
    let mut objects = vec![];
    for index in 0..12 {
        let baseline = index % 3 == 0;
        let rust = index % 3 == 1;
        let mut source = format!(
            "#define DIAGNOSTIC {}\n#define XNU_RUST_VNODE {}\n",
            (index / 3) % 2,
            u32::from(rust)
        );
        if index / 6 != 0 {
            source.push_str("#define CONFIG_IOCOUNT_TRACE 1\n");
        }
        source.push_str(&constants);
        source.push_str(&prelude);
        for name in names {
            source.push_str(&format!("#define {name} ref{index}_{name}\n"));
        }
        source.push_str(prototypes);
        if !baseline {
            source.push_str(bridge);
        }
        for name in names {
            source.push_str(&function(if baseline { &original } else { &changed }, name));
        }
        source.push_str(&wrapper.replace("REF_", &format!("ref{index}_")));
        let c = out.join(format!("vnode_{index}.c"));
        let object = out.join(format!("vnode_{index}.o"));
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
            .arg(root.join("bsd/vfs"))
            .arg("-o")
            .arg(&object);
        if let Ok(flags) = env::var("XNU_VNODE_CFLAGS") {
            command.args(flags.split_whitespace());
        }
        run(&mut command);
        objects.push(object);
    }
    run(
        Command::new(env::var_os("AR").unwrap_or_else(|| "ar".into()))
            .arg("crs")
            .arg(out.join("libvnode_reference.a"))
            .args(objects),
    );
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=vnode_reference");
}
