use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};
const PIN: &str = "f6217f891ac0bb64f3d375211650a4c1ff8ca1ea";
const MBUF: &[(&str, &str)] = &[
    ("m_copydata", "void"),
    ("m_cat", "void"),
    ("m_adj", "void"),
    ("m_length", "unsigned int"),
    ("m_chain_capacity", "int"),
    ("m_last", "struct mbuf *"),
    ("m_fixhdr", "unsigned int"),
    ("m_length2", "unsigned int"),
    ("m_getptr", "struct mbuf *"),
    ("m_append", "int"),
    ("m_pullup", "struct mbuf *"),
    ("m_copyup", "__private_extern__ struct mbuf *"),
];
const SOCKBUF: &[(&str, &str)] = &[
    ("sbreserve", "int"),
    ("sbspace", "int"),
    ("sballoc", "void"),
    ("sbfree", "void"),
    ("sbdroprecord", "void"),
];
fn run(c: &mut Command) {
    assert!(c.status().expect("C tool").success(), "{c:?}");
}
fn pinned(root: &Path, path: &str) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .arg("show")
        .arg(format!("{PIN}:{path}"))
        .output()
        .unwrap();
    assert!(out.status.success());
    String::from_utf8(out.stdout).unwrap()
}
fn function<'a>(src: &'a str, name: &str, ret: &str) -> &'a str {
    let start = src.find(&format!("{ret}\n{name}(")).expect(name);
    let open = start + src[start..].find('{').unwrap();
    let mut depth = 0;
    for (n, ch) in src.as_bytes()[open..].iter().enumerate() {
        match ch {
            b'{' => depth += 1,
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    return &src[start..=open + n];
                }
            }
            _ => (),
        }
    }
    panic!("incomplete {name}")
}
fn macro_def(src: &str, name: &str) -> String {
    let mut lines = src.lines();
    let first = lines
        .find(|l| {
            l.starts_with(&format!("#define {name}"))
                && l.as_bytes()
                    .get(8 + name.len())
                    .is_some_and(|c| c.is_ascii_whitespace() || *c == b'(')
        })
        .expect(name);
    let mut out = format!("{first}\n");
    let mut more = first.ends_with('\\');
    while more {
        let line = lines.next().unwrap();
        out.push_str(line);
        out.push('\n');
        more = line.ends_with('\\');
    }
    out
}
fn main() {
    for key in ["CC", "AR", "CFLAGS", "XNU_NET_TEST_CONTENT_FILTER"] {
        println!("cargo:rerun-if-env-changed={key}");
    }
    if env::var_os("CARGO_FEATURE_C_ORACLE").is_none() {
        return;
    }
    assert_eq!(
        env::var("HOST").unwrap(),
        env::var("TARGET").unwrap(),
        "host oracle only"
    );
    let here = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let root = here.ancestors().nth(3).unwrap();
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    for path in ["tests/host.h", "tests/harness.c"] {
        println!("cargo:rerun-if-changed={}", here.join(path).display());
    }
    let mut headers = String::new();
    for (path, names) in [
        (
            "bsd/sys/mbuf.h",
            &[
                "M_EXT",
                "M_PKTHDR",
                "MT_DATA",
                "MT_HEADER",
                "MT_OOBDATA",
                "MFREE",
                "MCLHASREFERENCE",
                "M_WRITABLE",
                "M_START",
                "M_SIZE",
                "M_TRAILINGSPACE",
                "MGET",
                "M_COPY_PKTHDR",
                "M_DONTWAIT",
                "mtod",
                "M_EOR",
                "M_PROTO1",
                "M_PROTO2",
                "M_PROTO3",
                "M_LOOP",
                "M_PROTO5",
                "M_BCAST",
                "M_MCAST",
                "M_FRAG",
                "M_FIRSTFRAG",
                "M_LASTFRAG",
                "M_PROMISC",
                "M_HASFCS",
                "M_COPYFLAGS",
            ][..],
        ),
        (
            "bsd/sys/socketvar.h",
            &[
                "SB_LIMITED",
                "SB_KCTL",
                "SB_SNDBYTE_CNT",
                "SB_SENDHEAD",
                "SB_EMPTY_FIXUP",
            ][..],
        ),
    ] {
        let src = pinned(root, path);
        for name in names {
            headers += &macro_def(&src, name);
        }
        if path.ends_with("mbuf.h") {
            for name in [
                "m_mtod_lower_bound",
                "m_mtod_current",
                "m_mtod_end",
                "m_mtod_upper_bound",
            ] {
                headers += function(
                    &src,
                    name,
                    "__stateful_pure static inline caddr_t __header_bidi_indexable",
                );
                headers.push('\n');
            }
            headers += function(&src, "m_capacity", "static inline int");
            headers.push('\n');
            headers += function(&src, "m_has_mtype", "static inline bool");
            headers.push('\n');
        }
    }
    headers += &macro_def(&pinned(root, "bsd/sys/malloc.h"), "M_WAITOK");
    headers += &macro_def(&pinned(root, "bsd/sys/malloc.h"), "M_NOWAIT");
    let original_mbuf = pinned(root, "bsd/kern/uipc_mbuf.c");
    for name in ["_M_GET", "_MGET"] {
        headers += &macro_def(&original_mbuf, name);
    }
    fs::write(
        out.join("pinned-services.h"),
        function(&original_mbuf, "m_copy_pkthdr", "void"),
    )
    .unwrap();
    fs::write(out.join("pinned-headers.h"), headers).unwrap();
    let cf = env::var("XNU_NET_TEST_CONTENT_FILTER").unwrap_or_else(|_| "1".into());
    assert!(cf == "0" || cf == "1");
    let mut objects = Vec::new();
    for (source, entries, gate, inc) in [
        (
            "uipc_mbuf.c",
            MBUF,
            "CONFIG_XNU_RUST_MBUF_CHAIN",
            "uipc_mbuf_rust.inc",
        ),
        (
            "uipc_socket2.c",
            SOCKBUF,
            "CONFIG_XNU_RUST_SOCKBUF",
            "uipc_sockbuf_rust.inc",
        ),
    ] {
        for path in [source, inc, &inc.replace(".inc", ".h")] {
            println!(
                "cargo:rerun-if-changed={}",
                root.join("bsd/kern").join(path).display()
            );
        }
        let original = pinned(root, &format!("bsd/kern/{source}"));
        let changed = fs::read_to_string(root.join("bsd/kern").join(source)).unwrap();
        let block = format!("#if defined({gate}) && {gate}\n#include \"{inc}\"\n#endif");
        assert!(
            changed.contains(&block),
            "actual adapter include gate absent"
        );
        if source == "uipc_mbuf.c" {
            assert!(
                changed.find("#define _MGET(").unwrap() < changed.find(&block).unwrap(),
                "native allocator macros must precede adapter"
            );
        }
        for (name, ret) in entries {
            let before = function(&original, name, ret);
            let after = function(&changed, name, ret);
            let begin = after.find("\n#else").unwrap() + 6;
            let end = after.rfind(&format!("#endif /* {gate} */")).unwrap();
            let prefix = after.find('{').unwrap() + 1;
            assert_eq!(
                format!("{}{}{}", &after[..prefix], &after[begin..end], "}"),
                before,
                "default body differs: {name}"
            );
        }
        for (variant, src, enabled) in [
            ("reference", &original, 0),
            ("default", &changed, 0),
            ("candidate", &changed, 1),
        ] {
            let mut unit = format!("#define {gate} {enabled}\n#define CONTENT_FILTER {cf}\n");
            for (name, _) in MBUF.iter().chain(SOCKBUF.iter()) {
                unit += &format!("#define {name} {variant}_{name}\n");
            }
            unit += "#include \"host.h\"\n";
            if variant != "reference" {
                unit += &block;
                unit.push('\n');
            }
            for (name, ret) in entries {
                unit += function(src, name, ret);
                unit.push('\n');
            }
            let path = out.join(format!("{variant}_{source}"));
            fs::write(&path, unit).unwrap();
            let obj = path.with_extension("o");
            let mut cc = Command::new(env::var_os("CC").unwrap_or_else(|| "cc".into()));
            cc.args([
                "-std=c11",
                "-O2",
                "-Wall",
                "-Wextra",
                "-Werror",
                "-fno-strict-aliasing",
            ]);
            if let Ok(flags) = env::var("CFLAGS") {
                cc.args(flags.split_whitespace());
            }
            cc.arg("-I")
                .arg(here.join("tests"))
                .arg("-I")
                .arg(&out)
                .arg("-I")
                .arg(root.join("bsd/kern"))
                .arg("-c")
                .arg(path)
                .arg("-o")
                .arg(&obj);
            run(&mut cc);
            objects.push(obj);
        }
    }
    let obj = out.join("harness.o");
    let mut cc = Command::new(env::var_os("CC").unwrap_or_else(|| "cc".into()));
    cc.args([
        "-std=c11",
        "-O2",
        "-Wall",
        "-Wextra",
        "-Werror",
        "-fno-strict-aliasing",
    ]);
    cc.arg(format!("-DCONTENT_FILTER={cf}"));
    if let Ok(flags) = env::var("CFLAGS") {
        cc.args(flags.split_whitespace());
    }
    cc.arg("-I")
        .arg(here.join("tests"))
        .arg("-I")
        .arg(&out)
        .arg("-c")
        .arg(here.join("tests/harness.c"))
        .arg("-o")
        .arg(&obj);
    run(&mut cc);
    objects.push(obj);
    let mut ar = Command::new(env::var_os("AR").unwrap_or_else(|| "ar".into()));
    run(ar.arg("crs").arg(out.join("libnet_oracle.a")).args(objects));
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=net_oracle");
}
