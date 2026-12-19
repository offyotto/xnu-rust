use std::{env, fs, path::PathBuf, process::Command};
fn run(c: &mut Command) {
    assert!(
        c.status()
            .expect("native C compiler/archive tool required for c-oracle")
            .success(),
        "oracle command failed: {c:?}"
    );
}
fn main() {
    for var in ["CC", "AR", "BLIST_ORACLE_CFLAGS"] {
        println!("cargo:rerun-if-env-changed={var}");
    }
    println!("cargo:rerun-if-changed=tests/oracle");
    if env::var_os("CARGO_FEATURE_C_ORACLE").is_none() {
        return;
    }
    assert_eq!(
        env::var("HOST").unwrap(),
        env::var("TARGET").unwrap(),
        "c-oracle is host-only"
    );
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("../../..");
    for p in [
        "bsd/dev/dtrace/blist.c",
        "bsd/dev/dtrace/blist.h",
        "bsd/dev/dtrace/dtrace_glue.c",
    ] {
        println!("cargo:rerun-if-changed={}", root.join(p).display());
    }
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    // Extract complete, unchanged bodies, omitting only unrelated kernel glue.
    let glue = fs::read_to_string(root.join("bsd/dev/dtrace/dtrace_glue.c")).unwrap();
    let begin = glue.find("struct blist_hdl {").unwrap();
    let end = begin + glue[begin..].find("/*\n * Timing").unwrap();
    fs::write(out.join("vmem-source.h"), &glue[begin..end]).unwrap();
    let source = fs::read_to_string(root.join("bsd/dev/dtrace/blist.c")).unwrap();
    let begin = source.find("static void\nblst_radix_print(").unwrap();
    let end = begin + source[begin..].find("\n#endif").unwrap();
    fs::write(out.join("debug-source.h"), &source[begin..end]).unwrap();
    let object = out.join("blist-oracle.o");
    let mut cc = Command::new(env::var_os("CC").unwrap_or_else(|| "cc".into()));
    cc.args([
        "-std=gnu11",
        "-O2",
        "-Wall",
        "-Wextra",
        "-Werror",
        "-Wno-sign-compare",
        "-Wno-unknown-pragmas",
        "-Wno-unused-parameter",
        "-Wno-unused-but-set-variable",
        "-fno-strict-aliasing",
        "-Itests/oracle/shims",
        "-I",
    ])
    .arg(&root);
    cc.arg("-I").arg(&out);
    if let Ok(flags) = env::var("BLIST_ORACLE_CFLAGS") {
        cc.args(flags.split_whitespace());
    }
    cc.args(["-c", "tests/oracle/oracle.c", "-o"]).arg(&object);
    run(&mut cc);
    run(
        Command::new(env::var_os("AR").unwrap_or_else(|| "ar".into()))
            .arg("crs")
            .arg(out.join("libblist_oracle.a"))
            .arg(object),
    );
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=blist_oracle");
}
