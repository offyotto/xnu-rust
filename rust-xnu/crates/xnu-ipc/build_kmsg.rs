use crate::{pinned, run};
use std::{env, fs, path::Path, process::Command};
fn extract<'a>(source: &'a str, marker: &str) -> &'a str {
    let start = source.find(marker).expect("pinned function marker");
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
    panic!("unterminated pinned C function")
}
pub fn build(root: &Path, manifest: &Path, out: &Path) {
    for path in [
        "tests/kmsg-host.h",
        "tests/kmsg-dispatch.c",
        "tests/kmsg-dispatch-tail.c",
        "build_kmsg.rs",
    ] {
        println!("cargo:rerun-if-changed={}", manifest.join(path).display());
    }
    for path in [
        "osfmk/ipc/ipc_kmsg.c",
        "osfmk/ipc/ipc_kmsg.h",
        "osfmk/ipc/ipc_kmsg_rust.h",
        "osfmk/ipc/ipc_kmsg_rust.inc",
    ] {
        println!("cargo:rerun-if-changed={}", root.join(path).display());
    }
    let queue = pinned(root, "osfmk/kern/queue.h");
    let circle = pinned(root, "osfmk/kern/circle_queue.h");
    let original = pinned(root, "osfmk/ipc/ipc_kmsg.c");
    let original_header = pinned(root, "osfmk/ipc/ipc_kmsg.h");
    let changed = fs::read_to_string(root.join("osfmk/ipc/ipc_kmsg.c")).unwrap();
    let changed_header = fs::read_to_string(root.join("osfmk/ipc/ipc_kmsg.h")).unwrap();
    let original_functions = &original[original
        .find("/*\n *\tRoutine:\tipc_kmsg_enqueue_qos")
        .unwrap()
        ..original.find("/*\n *\tRoutine:\tipc_kmsg_destroy").unwrap()];
    let changed_functions = &changed[changed
        .find("#if defined(CONFIG_XNU_RUST_IPC_KMSG_QUEUE)")
        .unwrap()
        ..changed.find("/*\n *\tRoutine:\tipc_kmsg_destroy").unwrap()];
    let begin = changed_functions.find("#else\n").unwrap() + 6;
    let end = changed_functions
        .rfind("#endif /* CONFIG_XNU_RUST_IPC_KMSG_QUEUE */")
        .unwrap();
    assert_eq!(
        &changed_functions[begin..end],
        original_functions,
        "kmsg default functions must remain pinned"
    );
    let header_start = "typedef circle_queue_t                  ipc_kmsg_queue_t;";
    let header_end = "extern bool ipc_kmsg_enqueue_qos(";
    let original_macros = &original_header
        [original_header.find(header_start).unwrap()..original_header.find(header_end).unwrap()];
    let changed_macros = &changed_header
        [changed_header.find(header_start).unwrap()..changed_header.find(header_end).unwrap()];
    let header_gate = changed_macros
        .find("#if defined(CONFIG_XNU_RUST_IPC_KMSG_QUEUE)")
        .unwrap();
    let header_fallback = changed_macros.find("#else\n").unwrap() + 6;
    let header_end = changed_macros
        .find("#endif /* CONFIG_XNU_RUST_IPC_KMSG_QUEUE */")
        .unwrap();
    assert_eq!(
        format!(
            "{}{}",
            &changed_macros[..header_gate],
            &changed_macros[header_fallback..header_end]
        ),
        original_macros,
        "default kmsg macros must remain byte-identical to pinned header"
    );
    let host = fs::read_to_string(manifest.join("tests/kmsg-host.h")).unwrap();
    let dispatch = fs::read_to_string(manifest.join("tests/kmsg-dispatch.c")).unwrap();
    let tail = fs::read_to_string(manifest.join("tests/kmsg-dispatch-tail.c")).unwrap();
    let mut objects = vec![];
    for (kind, functions, macros, source, gate) in [
        (
            "reference",
            original_functions,
            original_macros,
            original.as_str(),
            false,
        ),
        (
            "bridge",
            changed_functions,
            changed_macros,
            changed.as_str(),
            true,
        ),
        (
            "default",
            changed_functions,
            changed_macros,
            changed.as_str(),
            false,
        ),
    ] {
        let mut c = String::new();
        if gate {
            c.push_str("#define CONFIG_XNU_RUST_IPC_KMSG_QUEUE 1\n");
        } else {
            for name in [
                "ipc_kmsg_enqueue_qos",
                "ipc_kmsg_override_qos",
                "ipc_kmsg_delayed_destroy",
                "ipc_kmsg_delayed_destroy_queue",
            ] {
                c.push_str(&format!("#define {name} xnu20_kmsg_{kind}_{name}\n"));
            }
        }
        if kind == "reference" {
            c.push_str("#define PROVIDE_KMSG_SUPPORT 1\n");
        }
        c.push_str(&host);
        c.push('\n');
        c.push_str(extract(&queue, "static inline void\n__QUEUE_ELT_VALIDATE("));
        c.push('\n');
        c.push_str(extract(
            &queue,
            "static inline void\n__DEQUEUE_ELT_CLEANUP(",
        ));
        c.push('\n');
        for line in circle
            .lines()
            .filter(|line| !line.trim_start().starts_with("#include"))
        {
            c.push_str(line);
            c.push('\n');
        }
        c.push_str(macros);
        c.push('\n');
        c.push_str(functions);
        c.push('\n');
        c.push_str(&dispatch);
        c.push('\n');
        c.push_str(extract(source, "bool\nipc_kmsg_delayed_destroy("));
        c.push('\n');
        c.push_str(extract(source, "bool\nipc_kmsg_delayed_destroy_queue("));
        c.push('\n');
        c.push_str(&format!(
            "#define KMSG_DISPATCH xnu20_kmsg_{kind}_dispatch\n"
        ));
        c.push_str(&tail);
        let file = out.join(format!("kmsg-{kind}.c"));
        let object = out.join(format!("kmsg-{kind}.o"));
        fs::write(&file, c).unwrap();
        run(
            Command::new(env::var_os("CC").unwrap_or_else(|| "cc".into()))
                .args(["-std=gnu11", "-O2", "-Wall", "-Wextra", "-Werror", "-c"])
                .arg("-I")
                .arg(root.join("osfmk"))
                .arg(file)
                .arg("-o")
                .arg(&object),
        );
        if kind != "default" {
            objects.push(object);
        }
    }
    run(
        Command::new(env::var_os("AR").unwrap_or_else(|| "ar".into()))
            .arg("crs")
            .arg(out.join("libxnu_ipc_kmsg_reference.a"))
            .args(objects),
    );
    println!("cargo:rustc-link-lib=static=xnu_ipc_kmsg_reference");
}
