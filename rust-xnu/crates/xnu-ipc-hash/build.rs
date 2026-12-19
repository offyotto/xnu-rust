use std::{env, fs, path::PathBuf, process::Command};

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
    panic!("unterminated C function");
}

fn run(command: &mut Command) {
    assert!(
        command.status().expect("execute C build tool").success(),
        "{command:?}"
    );
}

fn main() {
    println!("cargo:rerun-if-env-changed=CC");
    println!("cargo:rerun-if-env-changed=AR");
    if env::var_os("CARGO_FEATURE_C_ORACLE").is_none() {
        return;
    }
    assert_eq!(
        env::var("HOST").unwrap(),
        env::var("TARGET").unwrap(),
        "c-oracle is a native-only test feature"
    );
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let upstream = root.ancestors().nth(3).unwrap();
    let hash_path = upstream.join("libkern/os/hash.h");
    let ipc_path = upstream.join("osfmk/ipc/ipc_hash.c");
    let entry_path = upstream.join("osfmk/ipc/ipc_entry.h");
    let port_path = upstream.join("osfmk/mach/port.h");
    for path in [
        &hash_path,
        &ipc_path,
        &entry_path,
        &port_path,
        &root.join("tests/reference.h"),
        &root.join("tests/reference.c"),
    ] {
        println!("cargo:rerun-if-changed={}", path.display());
    }
    let hash = fs::read_to_string(hash_path).unwrap();
    let ipc = fs::read_to_string(ipc_path).unwrap();
    let mut c = fs::read_to_string(root.join("tests/reference.h")).unwrap();
    for (path, names) in [
        (
            &entry_path,
            &[
                "IPC_ENTRY_DIST_BITS",
                "IPC_ENTRY_DIST_MAX",
                "IE_BITS_GEN_MASK",
                "IE_BITS_ROLL_MASK",
                "IE_BITS_GEN(",
            ][..],
        ),
        (
            &port_path,
            &["MACH_PORT_INDEX(", "MACH_PORT_GEN(", "MACH_PORT_MAKE("][..],
        ),
    ] {
        let header = fs::read_to_string(path).unwrap();
        for name in names {
            let marker = format!("#define {name}");
            let line = header
                .lines()
                .find(|line| line.starts_with(&marker))
                .expect("pinned macro");
            assert!(!line.ends_with('\\'), "selected macros are single-line");
            c.push_str(line);
            c.push('\n');
        }
    }
    c.push_str(extract(
        &hash,
        "static inline uint32_t\nos_hash_kernel_pointer(",
    ));
    c.push('\n');
    for line in ipc
        .lines()
        .filter(|line| !line.trim_start().starts_with("#include"))
    {
        c.push_str(line);
        c.push('\n');
    }
    c.push_str(&fs::read_to_string(root.join("tests/reference.c")).unwrap());
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let source = out.join("reference.c");
    let object = out.join("reference.o");
    fs::write(&source, c).unwrap();
    run(
        Command::new(env::var_os("CC").unwrap_or_else(|| "cc".into()))
            .args([
                "-std=gnu11",
                "-O2",
                "-Wall",
                "-Wextra",
                "-Werror",
                "-fwrapv",
                "-c",
            ])
            .arg(source)
            .arg("-o")
            .arg(&object),
    );
    run(
        Command::new(env::var_os("AR").unwrap_or_else(|| "ar".into()))
            .arg("crs")
            .arg(out.join("libxnu_ipc_hash_reference.a"))
            .arg(object),
    );
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=xnu_ipc_hash_reference");
}
