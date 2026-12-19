//! Optional, host-only executable reference built from the actual upstream
//! algorithm. The default no_std crate does not compile or link any C code.
use std::env;
use std::fs;
use std::path::Path;
use std::process::Command;

fn inline_function(source: &str, name: &str) -> String {
    let signature = source.find(&format!("\n{name}(")).expect(name);
    let start = source[..signature]
        .rfind("static inline")
        .expect("inline function start");
    let open = source[signature..].find('{').unwrap() + signature;
    let mut depth = 0;
    for (offset, byte) in source[open..].bytes().enumerate() {
        match byte {
            b'{' => depth += 1,
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    return source[start..=open + offset].to_owned();
                }
            }
            _ => {}
        }
    }
    panic!("unterminated upstream function {name}")
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=CC");
    println!("cargo:rerun-if-env-changed=AR");
    if env::var_os("CARGO_FEATURE_UPSTREAM_REFERENCE").is_none() {
        return;
    }
    assert_eq!(
        env::var("HOST").unwrap(),
        env::var("TARGET").unwrap(),
        "upstream-reference is a host-only test feature; cross-compile without it"
    );
    let manifest = env::var("CARGO_MANIFEST_DIR").unwrap();
    let root = Path::new(&manifest).ancestors().nth(3).unwrap();
    let header_path = root.join("osfmk/kern/mpsc_queue.h");
    let source_path = root.join("osfmk/kern/mpsc_queue.c");
    println!("cargo:rerun-if-changed={}", header_path.display());
    println!("cargo:rerun-if-changed={}", source_path.display());
    println!("cargo:rerun-if-changed=tests/reference_shim.c");
    let header = fs::read_to_string(header_path).unwrap();
    let source = fs::read_to_string(source_path).unwrap();
    let mut generated =
        fs::read_to_string(Path::new(&manifest).join("tests/reference_shim.c")).unwrap();
    for name in [
        "mpsc_queue_init",
        "__mpsc_queue_append_update_tail",
        "__mpsc_queue_append_was_empty",
        "__mpsc_queue_append_update_prev",
        "mpsc_queue_append_list",
        "mpsc_queue_append",
    ] {
        generated.push_str(&inline_function(&header, name));
        generated.push('\n');
    }
    let start = source.find("#pragma mark Single Consumer calls").unwrap();
    let end = source.find("#pragma mark \"GCD\"-like facilities").unwrap();
    generated.push_str(&source[start..end]);
    generated.push_str(r#"
void reference_init(mpsc_queue_head_t q) { mpsc_queue_init(q); }
bool reference_append(mpsc_queue_head_t q, mpsc_queue_chain_t e) { return mpsc_queue_append(q, e); }
bool reference_append_list(mpsc_queue_head_t q, mpsc_queue_chain_t f, mpsc_queue_chain_t l) { return mpsc_queue_append_list(q, f, l); }
mpsc_queue_chain_t reference_begin(mpsc_queue_head_t q, mpsc_queue_chain_t last) { return __mpsc_queue_append_update_tail(q, last); }
void reference_complete(mpsc_queue_chain_t previous, mpsc_queue_chain_t first) { __mpsc_queue_append_update_prev(previous, first); }
mpsc_queue_chain_t reference_dequeue(mpsc_queue_head_t q, mpsc_queue_chain_t *last) { return mpsc_queue_dequeue_batch(q, last, (os_atomic_dependency_t){0}); }
mpsc_queue_chain_t reference_next(mpsc_queue_chain_t cur, mpsc_queue_chain_t tail) { return mpsc_queue_batch_next(cur, tail); }
void reference_restore(mpsc_queue_head_t q, mpsc_queue_chain_t first, mpsc_queue_chain_t last) { mpsc_queue_restore_batch(q, first, last); }
size_t reference_queue_size(void) { return sizeof(struct mpsc_queue_head); }
size_t reference_chain_size(void) { return sizeof(struct mpsc_queue_chain); }
size_t reference_tail_offset(void) { return offsetof(struct mpsc_queue_head, mpqh_tail); }
"#);
    let out = env::var("OUT_DIR").unwrap();
    let out = Path::new(&out);
    let c = out.join("upstream_mpsc_reference.c");
    let object = out.join("upstream_mpsc_reference.o");
    if env::var_os("CARGO_FEATURE_C_ABI").is_some() {
        generated.push_str(
            &fs::read_to_string(Path::new(&manifest).join("tests/ffi_driver.c")).unwrap(),
        );
        println!("cargo:rerun-if-changed=tests/ffi_driver.c");
    }
    fs::write(&c, generated).unwrap();
    let cc = env::var("CC").unwrap_or_else(|_| "cc".to_owned());
    let ar = env::var("AR").unwrap_or_else(|_| "ar".to_owned());
    assert!(
        Command::new(cc)
            .args([
                "-std=gnu11",
                "-O2",
                "-Wall",
                "-Wextra",
                "-Werror",
                "-Wno-unknown-pragmas"
            ])
            .arg("-c")
            .arg(c)
            .arg("-o")
            .arg(&object)
            .status()
            .unwrap()
            .success(),
        "upstream reference compiler failed"
    );
    assert!(
        Command::new(ar)
            .arg("crs")
            .arg(out.join("libxnu_mpsc_reference.a"))
            .arg(object)
            .status()
            .unwrap()
            .success(),
        "reference archiver failed"
    );
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=xnu_mpsc_reference");
}
