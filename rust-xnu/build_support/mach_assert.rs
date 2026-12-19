//! Build-time bridge for the native MACH_ASSERT setting. This is deliberately
//! independent of Cargo debug/release profiles and rustc debug_assertions.
pub fn configure() {
    println!("cargo:rerun-if-env-changed=MACH_ASSERT");
    println!("cargo:rerun-if-changed=../../build_support/mach_assert.rs");
    println!("cargo:rustc-check-cfg=cfg(xnu_mach_assert)");
    match std::env::var("MACH_ASSERT") {
        Ok(value) if value == "1" => println!("cargo:rustc-cfg=xnu_mach_assert"),
        Ok(value) if value == "0" => {}
        Err(std::env::VarError::NotPresent) => {}
        _ => {
            eprintln!("MACH_ASSERT must be exactly 0 or 1; unset means 0");
            std::process::exit(1);
        }
    }
}
