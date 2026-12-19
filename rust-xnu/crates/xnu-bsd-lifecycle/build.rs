use std::{env, path::PathBuf, process::Command};
fn main() {
    for key in ["CC", "AR"] {
        println!("cargo:rerun-if-env-changed={key}");
    }
    if env::var_os("CARGO_FEATURE_C_INTEGRATION").is_none() {
        return;
    }
    assert_eq!(
        env::var("HOST").unwrap(),
        env::var("TARGET").unwrap(),
        "host oracle only"
    );
    let here = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let status = Command::new("python3")
        .arg(here.join("tools/build_oracle.py"))
        .arg(&out)
        .status()
        .expect("python3 oracle builder");
    assert!(status.success(), "C oracle compilation failed");
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=bsd_lifecycle_oracle");
    for path in [
        "tests/wait_common.h",
        "tests/wait_runtime.h",
        "tools/build_wait_oracle.py",
        "../../../bsd/kern/kern_exit.c",
        "../../../bsd/kern/wait4_lifecycle_rust.h",
        "tests/oracle_prelude.h",
        "tests/oracle_runner.c",
        "tools/build_oracle.py",
        "../../../bsd/kern/kern_proc.c",
        "../../../bsd/kern/kern_fork.c",
        "../../../bsd/kern/proc_transition_rust.h",
        "../../../bsd/kern/fork_lifecycle_rust.h",
        "../../../bsd/sys/proc_internal.h",
        "../../../bsd/sys/proc.h",
        "../../../bsd/sys/errno.h",
        "../../../bsd/sys/resource.h",
        "../../../bsd/sys/acct.h",
        "../../../bsd/sys/event.h",
        "../../../bsd/sys/wait.h",
        "../../../bsd/sys/signal.h",
        "../../../bsd/sys/param.h",
        "../../../osfmk/kern/task.h",
    ] {
        println!("cargo:rerun-if-changed={}", here.join(path).display());
    }
}
