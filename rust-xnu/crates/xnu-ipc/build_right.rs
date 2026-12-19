use crate::{pinned, run};
use std::{env, fs, path::Path, process::Command};
const NAMES: [&str; 10] = [
    "lookup_read",
    "lookup_write",
    "lookup_two_write",
    "reverse",
    "request_cancel",
    "inuse",
    "check",
    "terminate",
    "destroy",
    "info",
];
fn function<'a>(source: &'a str, name: &str) -> &'a str {
    let marker = format!("\nipc_right_{name}(");
    let j = source.find(&marker).expect("pinned function");
    let start = source[..j].rfind('\n').unwrap() + 1;
    let open = source[j..].find('{').unwrap() + j;
    let mut depth = 0;
    for (n, b) in source.as_bytes()[open..].iter().enumerate() {
        match b {
            b'{' => depth += 1,
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    return &source[start..=open + n];
                }
            }
            _ => {}
        }
    }
    panic!("function unclosed")
}
fn macros(source: &str, names: &[&str]) -> String {
    let mut out = String::new();
    for name in names {
        let marker = format!("#define {name}");
        let mut lines = source.lines();
        let line = lines
            .find(|line| {
                line.starts_with(&marker)
                    && !(name == &"MACH_PORT_NULL" && line.trim_end().ends_with("NULL"))
            })
            .expect("pinned macro");
        out.push_str(line);
        out.push('\n');
        let mut continued = line.ends_with('\\');
        while continued {
            let line = lines.next().unwrap();
            out.push_str(line);
            out.push('\n');
            continued = line.ends_with('\\');
        }
    }
    out
}
pub fn build(root: &Path, manifest: &Path, out: &Path) {
    for path in [
        "tests/right-host.h",
        "tests/right-dispatch.c",
        "build_right.rs",
    ] {
        println!("cargo:rerun-if-changed={}", manifest.join(path).display());
    }
    for path in [
        "osfmk/ipc/ipc_right.c",
        "osfmk/ipc/ipc_right_rust.h",
        "osfmk/ipc/ipc_right_rust.inc",
    ] {
        println!("cargo:rerun-if-changed={}", root.join(path).display());
    }
    let original = pinned(root, "osfmk/ipc/ipc_right.c");
    let changed = fs::read_to_string(root.join("osfmk/ipc/ipc_right.c")).unwrap();
    let host = fs::read_to_string(manifest.join("tests/right-host.h")).unwrap();
    let dispatch = fs::read_to_string(manifest.join("tests/right-dispatch.c")).unwrap();
    let mut original_functions = String::new();
    let mut changed_functions = String::new();
    let mut reconstructed = changed.clone();
    for name in NAMES {
        let pin = function(&original, name);
        let begin = format!("/* XNU_RUST_IPC_RIGHT {name} BEGIN */");
        let end = format!("/* XNU_RUST_IPC_RIGHT {name} END */");
        let start = changed.find(&begin).unwrap();
        let finish = changed.find(&end).unwrap() + end.len();
        let gate = &changed[start..finish];
        let off = gate.find("#else\n").unwrap() + 6;
        let off_end = gate
            .rfind("\n#endif /* CONFIG_XNU_RUST_IPC_RIGHT */")
            .unwrap();
        assert_eq!(
            &gate[off..off_end],
            pin,
            "default {name} body differs from pin"
        );
        original_functions.push_str(pin);
        original_functions.push('\n');
        changed_functions.push_str(gate);
        changed_functions.push('\n');
        reconstructed = reconstructed.replace(gate, pin);
    }
    let start = reconstructed
        .find("\n\n/* XNU_RUST_IPC_RIGHT ADAPTER BEGIN */")
        .unwrap();
    let marker = "/* XNU_RUST_IPC_RIGHT ADAPTER END */";
    let end = reconstructed.find(marker).unwrap() + marker.len();
    reconstructed.replace_range(start..end, "");
    assert_eq!(
        reconstructed, original,
        "entire default ipc_right.c must remain byte-identical to pin"
    );
    let mut defs = macros(
        &pinned(root, "osfmk/ipc/ipc_entry.h"),
        &[
            "IE_REQ_NONE",
            "IE_BITS_UREFS_MASK",
            "IE_BITS_UREFS(",
            "IE_BITS_TYPE_MASK",
            "IE_BITS_TYPE(",
            "IE_BITS_PINNED_SEND",
            "IE_BITS_ROLL_MASK",
            "IE_BITS_GEN_MASK",
            "IE_BITS_GEN(",
        ],
    );
    defs.push_str(&macros(
        &pinned(root, "osfmk/mach/port.h"),
        &[
            "MACH_PORT_NULL",
            "MACH_PORT_INDEX(",
            "MACH_PORT_GEN(",
            "MACH_PORT_MAKE(",
            "MACH_PORT_RIGHT_SEND ",
            "MACH_PORT_RIGHT_RECEIVE ",
            "MACH_PORT_RIGHT_SEND_ONCE ",
            "MACH_PORT_RIGHT_PORT_SET ",
            "MACH_PORT_RIGHT_DEAD_NAME ",
            "MACH_PORT_TYPE(",
            "MACH_PORT_TYPE_NONE ",
            "MACH_PORT_TYPE_SEND ",
            "MACH_PORT_TYPE_RECEIVE ",
            "MACH_PORT_TYPE_SEND_ONCE ",
            "MACH_PORT_TYPE_PORT_SET ",
            "MACH_PORT_TYPE_DEAD_NAME ",
            "MACH_PORT_TYPE_SEND_RECEIVE ",
            "MACH_PORT_TYPE_SEND_RIGHTS ",
        ],
    ));
    let mut objects = Vec::new();
    for (kind, body, gate) in [
        ("reference", &original_functions, false),
        ("bridge", &changed_functions, true),
        ("default", &changed_functions, false),
    ] {
        let mut c = String::new();
        if gate {
            c.push_str("#define CONFIG_XNU_RUST_IPC_RIGHT 1\n");
        } else {
            for name in NAMES {
                c.push_str(&format!(
                    "#define ipc_right_{name} xnu26_right_{kind}_{name}\n"
                ));
            }
        }
        if kind == "reference" {
            c.push_str("#define PROVIDE_RIGHT_SUPPORT 1\n");
        }
        c.push_str(&defs);
        c.push_str(&host);
        c.push_str("\n#include <ipc/ipc_right_rust.h>\n");
        if gate {
            c.push_str("#include <ipc/ipc_right_rust.inc>\n");
        }
        c.push_str(body);
        c.push_str(&format!("\n#define DISPATCH xnu26_right_{kind}_dispatch\n"));
        c.push_str(&dispatch);
        let source = out.join(format!("right-{kind}.c"));
        let object = out.join(format!("right-{kind}.o"));
        fs::write(&source, c).unwrap();
        run(
            Command::new(env::var_os("CC").unwrap_or_else(|| "cc".into()))
                .args(["-std=gnu11", "-O2", "-Wall", "-Wextra", "-Werror", "-c"])
                .arg("-I")
                .arg(root.join("osfmk"))
                .arg(source)
                .arg("-o")
                .arg(&object),
        );
        objects.push(object);
    }
    run(
        Command::new(env::var_os("AR").unwrap_or_else(|| "ar".into()))
            .arg("crs")
            .arg(out.join("libxnu_ipc_right_reference.a"))
            .args(objects),
    );
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=xnu_ipc_right_reference");
}
