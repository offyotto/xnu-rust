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
    let path = root.ancestors().nth(3).unwrap().join("libkern/os/hash.h");
    println!("cargo:rerun-if-changed={}", path.display());
    let source = fs::read_to_string(path).unwrap();
    let mut c = String::from("#include <stddef.h>\n#include <stdint.h>\n");
    for name in [
        "os_hash_jenkins_update",
        "os_hash_jenkins_finish",
        "os_hash_jenkins",
        "os_hash_kernel_pointer",
        "os_hash_uint64",
    ] {
        c.push_str(extract(
            &source,
            &format!("static inline uint32_t\n{name}("),
        ));
        c.push('\n');
    }
    c.push_str("\nuint32_t reference_jenkins_update(const uint8_t *p,size_t n,uint32_t h){return os_hash_jenkins_update(p,n,h);}\nuint32_t reference_jenkins_finish(uint32_t h){return os_hash_jenkins_finish(h);}\nuint32_t reference_jenkins(const uint8_t *p,size_t n,uint32_t h){return os_hash_jenkins(p,n,h);}\nuint32_t reference_kernel_pointer(uintptr_t p){return os_hash_kernel_pointer((void*)p);}\nuint32_t reference_uint64(uint64_t x){return os_hash_uint64(x);}\n");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let source = out.join("reference.c");
    let object = out.join("reference.o");
    fs::write(&source, c).unwrap();
    run(
        Command::new(env::var_os("CC").unwrap_or_else(|| "cc".into()))
            .args([
                "-std=c11", "-O2", "-Wall", "-Wextra", "-Werror", "-fwrapv", "-c",
            ])
            .arg(source)
            .arg("-o")
            .arg(&object),
    );
    run(
        Command::new(env::var_os("AR").unwrap_or_else(|| "ar".into()))
            .arg("crs")
            .arg(out.join("libxnu_hash_reference.a"))
            .arg(object),
    );
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=xnu_hash_reference");
}
