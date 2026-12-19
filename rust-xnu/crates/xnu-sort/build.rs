use std::{env, fs, path::PathBuf, process::Command};

fn run(command: &mut Command) {
    assert!(
        command.status().expect("run C tool").success(),
        "{command:?}"
    );
}

fn extract_function<'a>(source: &'a str, marker: &str) -> &'a str {
    let start = source.find(marker).expect("pinned function marker");
    let open = start + source[start..].find('{').unwrap();
    let mut depth = 0usize;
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
    panic!("unclosed pinned C function");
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
        "c-oracle is a native-host test feature, not a kernel dependency"
    );
    let crate_root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let root = crate_root.ancestors().nth(3).unwrap();
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let sort_path = root.join("bsd/kern/qsort.c");
    let search_path = root.join("bsd/dev/dtrace/dtrace_glue.c");
    let header_path = root.join("bsd/kern/qsort.h");
    for path in [&sort_path, &search_path, &header_path] {
        println!("cargo:rerun-if-changed={}", path.display());
    }
    println!("cargo:rerun-if-changed=tests/abi_caller.c");
    println!("cargo:rerun-if-changed=include/xnu_sort.h");
    let qsort = fs::read_to_string(sort_path)
        .unwrap()
        .lines()
        .filter(|line| !line.trim_start().starts_with("#include"))
        .collect::<Vec<_>>()
        .join("\n");
    let dtrace = fs::read_to_string(search_path).unwrap();
    let bsearch = extract_function(&dtrace, "const void*\nbsearch(");
    let header = fs::read_to_string(header_path).unwrap();
    let c_path = out.join("reference.c");
    fs::write(
        &c_path,
        format!(
            "#include <stddef.h>\n\
             #define __private_extern__\n\
             #ifndef __BEGIN_DECLS\n#define __BEGIN_DECLS\n#define __END_DECLS\n#endif\n\
             #define qsort xnu_reference_qsort\n\
             #define kx_qsort xnu_reference_kx_qsort\n\
             #define bsearch xnu_reference_bsearch\n\
             {header}\n{qsort}\n{bsearch}\n"
        ),
    )
    .unwrap();
    let mut sources = vec![c_path];
    if env::var_os("CARGO_FEATURE_C_ABI").is_some() {
        sources.push(crate_root.join("tests/abi_caller.c"));
    }
    let mut objects = Vec::new();
    for (index, source) in sources.iter().enumerate() {
        let object = out.join(format!("reference_{index}.o"));
        run(
            Command::new(env::var_os("CC").unwrap_or_else(|| "cc".into()))
                .args([
                    "-std=c11",
                    "-O2",
                    "-Wall",
                    "-Wextra",
                    "-Wno-sign-compare",
                    "-Werror",
                    "-fno-builtin",
                    "-fno-strict-aliasing",
                    "-c",
                ])
                .arg(source)
                .arg("-I")
                .arg(crate_root.join("include"))
                .arg("-o")
                .arg(&object),
        );
        objects.push(object);
    }
    run(
        Command::new(env::var_os("AR").unwrap_or_else(|| "ar".into()))
            .arg("crs")
            .arg(out.join("libxnu_sort_reference.a"))
            .args(objects),
    );
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=xnu_sort_reference");
}
