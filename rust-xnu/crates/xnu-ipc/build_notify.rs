use crate::{pinned, run};
use std::{env, fs, path::Path, process::Command};
pub fn build(root: &Path, manifest: &Path, out: &Path) {
    for path in [
        "tests/notify-host.h",
        "tests/notify-dispatch.c",
        "build_notify.rs",
    ] {
        println!("cargo:rerun-if-changed={}", manifest.join(path).display());
    }
    for path in [
        "osfmk/ipc/ipc_notify.c",
        "osfmk/ipc/ipc_notify.h",
        "osfmk/ipc/ipc_notify_rust.h",
        "osfmk/ipc/ipc_notify_rust.inc",
    ] {
        println!("cargo:rerun-if-changed={}", root.join(path).display());
    }
    let original = pinned(root, "osfmk/ipc/ipc_notify.c");
    let changed = fs::read_to_string(root.join("osfmk/ipc/ipc_notify.c")).unwrap();
    let original_header = pinned(root, "osfmk/ipc/ipc_notify.h");
    let header = fs::read_to_string(root.join("osfmk/ipc/ipc_notify.h")).unwrap();
    let marker = "#if defined(CONFIG_XNU_RUST_IPC_NOTIFY) && CONFIG_XNU_RUST_IPC_NOTIFY";
    let start = changed.find(marker).unwrap();
    let functions = &changed[start..];
    let body_start = functions.find("#else\n").unwrap() + 6;
    let body_end = functions
        .find("#endif /* CONFIG_XNU_RUST_IPC_NOTIFY */")
        .unwrap();
    assert_eq!(
        format!("{}{}", &changed[..start], &functions[body_start..body_end]),
        original,
        "whole default ipc_notify.c differs from pin"
    );
    let hs = header.find(marker).unwrap();
    let he = header[hs..]
        .find("#endif /* CONFIG_XNU_RUST_IPC_NOTIFY */")
        .unwrap()
        + hs
        + "#endif /* CONFIG_XNU_RUST_IPC_NOTIFY */".len();
    let hgate = &header[hs..he];
    let hbs = hgate.find("#else\n").unwrap() + 6;
    let hbe = hgate.rfind("\n#endif").unwrap();
    let hbody = &hgate[hbs..hbe];
    assert_eq!(
        format!("{}{}{}", &header[..hs], hbody, &header[he..]),
        original_header,
        "whole default ipc_notify.h differs from pin"
    );
    let host = fs::read_to_string(manifest.join("tests/notify-host.h")).unwrap();
    let dispatch = fs::read_to_string(manifest.join("tests/notify-dispatch.c")).unwrap();
    let mut objects = vec![];
    for (kind, body, emit, gate) in [
        ("reference", &functions[body_start..body_end], hbody, false),
        ("bridge", functions, hgate, true),
        ("default", functions, hgate, false),
    ] {
        let mut c = String::new();
        if gate {
            c.push_str("#define CONFIG_XNU_RUST_IPC_NOTIFY 1\n");
        } else {
            for name in [
                "should_send",
                "dead_name",
                "send_possible",
                "port_deleted",
                "port_destroyed",
                "no_senders_prepare",
                "no_senders_mqueue",
                "no_senders_kobject",
                "send_once_and_unlock",
                "no_senders_emit",
            ] {
                c.push_str(&format!(
                    "#define ipc_notify_{name} xnu26_notify_{kind}_{name}\n"
                ));
            }
        }
        if kind == "reference" {
            c.push_str("#define PROVIDE_NOTIFY_SUPPORT 1\n");
        }
        c.push_str(&host);
        c.push_str(emit);
        c.push('\n');
        c.push_str(body);
        c.push_str(&format!(
            "\n#define DISPATCH xnu26_notify_{kind}_dispatch\n"
        ));
        c.push_str(&dispatch);
        let source = out.join(format!("notify-{kind}.c"));
        let object = out.join(format!("notify-{kind}.o"));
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
            .arg(out.join("libxnu_ipc_notify_reference.a"))
            .args(objects),
    );
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=xnu_ipc_notify_reference");
}
