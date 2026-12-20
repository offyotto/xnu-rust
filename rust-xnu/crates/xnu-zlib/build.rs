use std::{env, fs, path::PathBuf, process::Command};
fn main() {
    println!("cargo:rerun-if-env-changed=CC");
    if env::var_os("CARGO_FEATURE_ORACLE").is_none() {
        return;
    }
    assert_eq!(
        env::var("HOST").unwrap(),
        env::var("TARGET").unwrap(),
        "C oracle is host-only"
    );
    let here = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let repo = here.ancestors().nth(3).unwrap();
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    // Header edits must rebuild the pinned oracle, not reuse a stale archive.
    for path in [
        "libkern/zlib",
        "libkern/libkern/zlib.h",
        "libkern/libkern/zconf.h",
    ] {
        println!("cargo:rerun-if-changed={}", repo.join(path).display());
    }
    println!(
        "cargo:rerun-if-changed={}",
        here.join("exports.json").display()
    );
    let symbols = fs::read_to_string(here.join("exports.json")).unwrap();
    let names: Vec<_> = symbols
        .lines()
        .filter_map(|l| l.trim().strip_prefix('"').and_then(|s| s.split('"').next()))
        .collect();
    let cc = env::var("CC").unwrap_or_else(|_| "clang".into());
    let mut objects = Vec::new();
    for name in [
        "adler32", "compress", "deflate", "infback", "inffast", "inflate", "inftrees", "trees",
        "uncompr", "z_crc32", "zutil",
    ] {
        let src = repo.join(format!("libkern/zlib/{name}.c"));
        println!("cargo:rerun-if-changed={}", src.display());
        let object = out.join(format!("{name}.o"));
        let mut c = Command::new(&cc);
        c.args([
            "-std=gnu11",
            "-O2",
            "-Wno-deprecated-non-prototype",
            "-DKERNEL=1",
            "-DXNU_KERNEL_PRIVATE=1",
            "-D__abortlike=__attribute__((noreturn,cold,not_tail_called))",
            "-D__printflike(a,b)=__attribute__((format(printf,a,b)))",
        ]);
        c.arg("-I")
            .arg(repo.join("libkern"))
            .arg("-idirafter")
            .arg(repo.join("bsd"));
        for n in &names {
            c.arg(format!("-D{n}=xnu_oracle_zlib_{n}"));
        }
        c.arg("-Dpanic=xnu_oracle_zlib_panic");
        assert!(
            c.arg("-c")
                .arg(&src)
                .arg("-o")
                .arg(&object)
                .status()
                .unwrap()
                .success(),
            "C oracle compile failed: {}",
            src.display()
        );
        objects.push(object);
    }
    let bridge = here.join("tests/oracle.c");
    println!("cargo:rerun-if-changed={}", bridge.display());
    let obj = out.join("oracle.o");
    assert!(Command::new(&cc)
        .args(["-std=gnu11", "-O2", "-DKERNEL=1", "-DXNU_KERNEL_PRIVATE=1"])
        .arg("-I")
        .arg(repo.join("libkern"))
        .arg("-c")
        .arg(bridge)
        .arg("-o")
        .arg(&obj)
        .status()
        .unwrap()
        .success());
    objects.push(obj);
    assert!(Command::new("ar")
        .arg("crs")
        .arg(out.join("libxnu_zlib_oracle.a"))
        .args(objects)
        .status()
        .unwrap()
        .success());
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=xnu_zlib_oracle");
}
