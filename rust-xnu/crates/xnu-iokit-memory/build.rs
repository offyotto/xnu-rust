use std::{env, fs, path::PathBuf, process::Command};
const PIN: &str = "f6217f891ac0bb64f3d375211650a4c1ff8ca1ea";
fn run(cmd: &mut Command) {
    assert!(cmd.status().expect("compiler").success(), "{cmd:?}");
}
fn function<'a>(source: &'a str, marker: &str) -> &'a str {
    let s = source.find(marker).expect(marker);
    let line = source[..s].rfind('\n').unwrap();
    let start = source[..line].rfind('\n').unwrap() + 1;
    let open = s + source[s..].find('{').unwrap();
    let mut depth = 0;
    for (i, b) in source.as_bytes()[open..].iter().enumerate() {
        match b {
            b'{' => depth += 1,
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    return &source[start..=open + i];
                }
            }
            _ => (),
        }
    }
    panic!("unclosed {marker}")
}
fn main() {
    if env::var_os("CARGO_FEATURE_C_REFERENCE").is_none() {
        return;
    }
    assert_eq!(
        env::var("HOST"),
        env::var("TARGET"),
        "native oracle is host-only"
    );
    let base = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let root = base.join("../../..");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let paths = [
        "iokit/Kernel/IOMultiMemoryDescriptor.cpp",
        "iokit/Kernel/IOSubMemoryDescriptor.cpp",
        "iokit/Kernel/IODMACommand.cpp",
    ];
    let current: Vec<_> = paths
        .iter()
        .map(|p| {
            println!("cargo:rerun-if-changed={}", root.join(p).display());
            fs::read_to_string(root.join(p)).unwrap()
        })
        .collect();
    let old: Vec<_> = paths
        .iter()
        .map(|p| {
            let r = Command::new("git")
                .current_dir(&root)
                .args(["show", &format!("{PIN}:{p}")])
                .output()
                .unwrap();
            assert!(r.status.success());
            String::from_utf8(r.stdout).unwrap()
        })
        .collect();
    for p in [
        "tests/native-prelude.h",
        "tests/native-model.h",
        "tests/native-wrapper.cpp",
        "include/xnu_iokit_memory.h",
    ] {
        println!("cargo:rerun-if-changed={p}");
    }
    for p in ["CXX", "AR", "XNU_IOKIT_MEMORY_CXXFLAGS"] {
        println!("cargo:rerun-if-env-changed={p}");
    }
    let prelude = fs::read_to_string(base.join("tests/native-prelude.h")).unwrap();
    let model = fs::read_to_string(base.join("tests/native-model.h")).unwrap();
    let wrapper = fs::read_to_string(base.join("tests/native-wrapper.cpp")).unwrap();
    let markers=[
        (0,"IOMultiMemoryDescriptor::prepare(IODirection"),
        (0,"IOMultiMemoryDescriptor::complete(IODirection"),
        (0,"IOMultiMemoryDescriptor::getPhysicalSegment(IOByteCount"),
        (0,"IOMultiMemoryDescriptor::setPurgeable( IOOptionBits"),
        (0,"IOMultiMemoryDescriptor::setOwnership( task_t"),
        (0,"IOMultiMemoryDescriptor::getPageCounts(IOByteCount * pResidentPageCount,\n    IOByteCount * pDirtyPageCount, IOByteCount * pSwappedPageCount)"),
        (0,"IOMultiMemoryDescriptor::getPreparationID( void )"),
        (1,"IOSubMemoryDescriptor::getPhysicalSegment(IOByteCount"),
        (2,"IODMACommand::setMemoryDescriptor(const IOMemoryDescriptor *mem, bool autoPrepare)"),
        (2,"IODMACommand::clearMemoryDescriptor(bool autoComplete)"),
        (2,"IODMACommand::complete(bool invalidateCache, bool synchronize)"),
    ];
    let mut objects = Vec::new();
    for page_shift in [12, 14] {
        for assertions in [0, 1] {
            for (flavor, src, enabled) in [
                ("reference", &old, 0),
                ("fallback", &current, 0),
                ("migrated", &current, 1),
            ] {
                let name = format!("{flavor}_{page_shift}_{assertions}");
                let mut code=format!("#define XNU_RUST_IOKIT_MEMORY {enabled}\n#define TEST_ASSERTIONS {assertions}\n#define TEST_PAGE_SHIFT {page_shift}\n#define NATIVE_RUN {name}_run\n#include \"xnu_iokit_memory.h\"\n");
                code.push_str(&prelude);
                code.push_str(&format!("\nnamespace {name} {{\n"));
                code.push_str(&model);
                if enabled == 1 {
                    let a = src[0]
                        .find("/* BEGIN XNU_RUST_IOKIT_MULTI_ADAPTERS */")
                        .unwrap();
                    let b = src[0]
                        .find("/* END XNU_RUST_IOKIT_MULTI_ADAPTERS */")
                        .unwrap();
                    code.push_str(&src[0][a..b]);
                }
                for (p, m) in markers {
                    code.push_str(function(&src[p], m));
                    code.push('\n');
                }
                code.push_str(&wrapper);
                code.push_str("\n}\n");
                let cpp = out.join(format!("{name}.cpp"));
                let obj = out.join(format!("{name}.o"));
                fs::write(&cpp, code).unwrap();
                let mut cmd = Command::new(env::var_os("CXX").unwrap_or_else(|| "c++".into()));
                cmd.args(["-std=c++17", "-O2", "-Wall", "-Wextra", "-Werror", "-c"])
                    .arg("-I")
                    .arg(base.join("include"))
                    .arg(&cpp)
                    .arg("-o")
                    .arg(&obj);
                if let Ok(flags) = env::var("XNU_IOKIT_MEMORY_CXXFLAGS") {
                    cmd.args(flags.split_whitespace());
                }
                run(&mut cmd);
                objects.push(obj);
            }
        }
    }
    run(
        Command::new(env::var_os("AR").unwrap_or_else(|| "ar".into()))
            .arg("crs")
            .arg(out.join("libiokit_memory_native.a"))
            .args(objects),
    );
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=iokit_memory_native");
    println!("cargo:rustc-link-lib=dylib=stdc++");
}
