#[path = "../../build_support/mach_assert.rs"]
mod mach_assert;

mod build_kmsg;
mod build_notify;
mod build_right;

use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

const PIN: &str = "f6217f891ac0bb64f3d375211650a4c1ff8ca1ea";
fn run(command: &mut Command) {
    assert!(
        command.status().expect("host C tool").success(),
        "{command:?}"
    );
}
fn pinned(root: &Path, path: &str) -> String {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .arg("show")
        .arg(format!("{PIN}:{path}"))
        .output()
        .expect("read pinned git source");
    assert!(output.status.success(), "missing pinned source {path}");
    String::from_utf8(output.stdout).unwrap()
}
fn main() {
    mach_assert::configure();
    println!("cargo:rerun-if-env-changed=CC");
    println!("cargo:rerun-if-env-changed=AR");
    if env::var_os("CARGO_FEATURE_C_ORACLE").is_none() {
        return;
    }
    assert_eq!(
        env::var("HOST").unwrap(),
        env::var("TARGET").unwrap(),
        "c-oracle is host-only"
    );
    let manifest = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let root = manifest.ancestors().nth(3).unwrap();
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    for path in ["tests/host.h", "tests/dispatch.c"] {
        println!("cargo:rerun-if-changed={}", manifest.join(path).display());
    }
    for path in [
        "osfmk/ipc/ipc_entry.c",
        "osfmk/ipc/ipc_entry_rust.h",
        "osfmk/ipc/ipc_entry_rust.inc",
    ] {
        println!("cargo:rerun-if-changed={}", root.join(path).display());
    }
    let mut macros = String::new();
    for (path, names) in [
        (
            "osfmk/ipc/ipc_entry.h",
            &[
                "IE_REQ_NONE",
                "IE_BITS_TYPE_MASK",
                "IE_BITS_TYPE(",
                "IE_BITS_GEN_MASK",
                "IE_BITS_ROLL_MASK",
                "IE_BITS_GEN(",
                "IE_BITS_GEN_ONE",
                "IE_BITS_ROLL_BITS",
            ][..],
        ),
        (
            "osfmk/mach/port.h",
            &[
                "MACH_PORT_NULL",
                "MACH_PORT_DEAD",
                "MACH_PORT_VALID(",
                "MACH_PORT_INDEX(",
                "MACH_PORT_GEN(",
                "MACH_PORT_MAKE(",
            ][..],
        ),
        (
            "osfmk/mach/kern_return.h",
            &[
                "KERN_SUCCESS",
                "KERN_NO_SPACE",
                "KERN_FAILURE",
                "KERN_RESOURCE_SHORTAGE",
                "KERN_INVALID_TASK",
                "KERN_INVALID_VALUE",
            ][..],
        ),
    ] {
        let source = pinned(root, path);
        for name in names {
            let marker = format!("#define {name}");
            let mut lines = source.lines();
            let line = lines
                .find(|line| {
                    line.starts_with(&marker)
                        && !(*name == "MACH_PORT_NULL" && line.trim_end().ends_with("NULL"))
                })
                .expect("pinned macro");
            macros.push_str(line);
            macros.push('\n');
            let mut continued = line.ends_with('\\');
            while continued {
                let line = lines.next().expect("continued macro");
                macros.push_str(line);
                macros.push('\n');
                continued = line.ends_with('\\');
            }
        }
    }
    let names = [
        "ipc_entry_name_mask",
        "ipc_entry_lookup",
        "ipc_entries_hold",
        "ipc_entry_claim",
        "ipc_entry_alloc",
        "ipc_entry_alloc_name",
        "ipc_entry_dealloc",
        "ipc_entry_modified",
    ];
    let original = pinned(root, "osfmk/ipc/ipc_entry.c");
    let original = &original[original
        .find("/*\n *\tRoutine:\tipc_entry_name_mask")
        .unwrap()
        ..original.find("#define IPC_ENTRY_GROW_STATS").unwrap()];
    let changed = fs::read_to_string(root.join("osfmk/ipc/ipc_entry.c")).unwrap();
    let changed = &changed[changed
        .find("#if defined(CONFIG_XNU_RUST_IPC_ENTRY)")
        .unwrap()
        ..changed.find("#define IPC_ENTRY_GROW_STATS").unwrap()];
    let fallback_start = changed.find("#else\n").unwrap() + "#else\n".len();
    let fallback_end = changed
        .rfind("#endif /* CONFIG_XNU_RUST_IPC_ENTRY */")
        .unwrap();
    assert_eq!(
        &changed[fallback_start..fallback_end],
        original,
        "default production C branch must remain byte-identical to pinned source"
    );
    let host = fs::read_to_string(manifest.join("tests/host.h")).unwrap();
    let dispatch = fs::read_to_string(manifest.join("tests/dispatch.c")).unwrap();
    let mut objects = Vec::new();
    for (kind, body, gate, limits) in [
        ("reference", original, false, 1),
        ("bridge", changed, true, 1),
        ("default", changed, false, 1),
        ("reference_nolimits", original, false, 0),
        ("bridge_nolimits", changed, true, 0),
    ] {
        // Each candidate needs its own symbol family so both configurations
        // coexist in one host test binary, including adapter callbacks.
        // The second bridge is compile-only; linked bridge is limits=1.
        let mut c = format!("#define CONFIG_PROC_RESOURCE_LIMITS {limits}\n{macros}");
        if !gate {
            for name in names {
                c.push_str(&format!("#define {name} xnu20_{kind}_{name}\n"));
            }
        }
        if kind == "reference" {
            c.push_str("#define PROVIDE_HOST_SUPPORT 1\n");
        }
        if gate {
            c.push_str("#define CONFIG_XNU_RUST_IPC_ENTRY 1\n");
        }
        c.push_str(&host);
        c.push('\n');
        c.push_str(body);
        c.push('\n');
        c.push_str(&format!("#define DISPATCH xnu20_{kind}_dispatch\n"));
        c.push_str(&dispatch);
        let source = out.join(format!("{kind}.c"));
        let object = out.join(format!("{kind}.o"));
        fs::write(&source, c).unwrap();
        run(
            Command::new(env::var_os("CC").unwrap_or_else(|| "cc".into()))
                .args(["-std=gnu11", "-O2", "-Wall", "-Wextra", "-Werror", "-c"])
                .arg("-I")
                .arg(root.join("osfmk"))
                .arg(&source)
                .arg("-o")
                .arg(&object),
        );
        if limits == 1 {
            objects.push(object);
        }
    }
    let archive = out.join("libxnu_ipc_entry_reference.a");
    run(
        Command::new(env::var_os("AR").unwrap_or_else(|| "ar".into()))
            .arg("crs")
            .arg(archive)
            .args(objects),
    );
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=xnu_ipc_entry_reference");
    build_kmsg::build(root, &manifest, &out);
    build_right::build(root, &manifest, &out);
    build_notify::build(root, &manifest, &out);
}
