#![no_std]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut,
         unused_assignments, unused_unsafe, dead_code, static_mut_refs)]
#[cfg(all(target_arch = "aarch64", target_vendor = "apple"))]
compile_error!("Shard 03 native callbacks/layouts are unverified; original C remains the native path.");
pub mod flowhash;
pub mod kctl_test;
