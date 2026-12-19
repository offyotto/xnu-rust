#!/bin/sh
# Instrument both selected Rust algorithms and host C oracles/adapters.
# The shipped std/core and actual XNU kernel runtime are not instrumented here.
set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/../../../.." && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT HUP INT TERM
cat > "$work/cc" <<'CC'
#!/bin/sh
# Clang diagnoses unused static test helpers GCC accepts; only this host-shim
# warning is disabled. All other caller -Werror diagnostics remain enabled.
exec "${XNU_TEST_CLANG:-clang}" -fsanitize=address -fno-omit-frame-pointer "$@" -Wno-unused-function
CC
chmod +x "$work/cc"
export CC="$work/cc"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$root/rust-xnu/target/lifecycle-asan}"
export ASAN_OPTIONS="${ASAN_OPTIONS:-detect_leaks=0}"
export RUSTC_BOOTSTRAP=1
export RUSTFLAGS="${RUSTFLAGS:+$RUSTFLAGS }-Zsanitizer=address -Cforce-frame-pointers=yes"
cargo test --manifest-path "$root/rust-xnu/Cargo.toml" -p xnu-ipc --all-features \
    --target x86_64-unknown-linux-gnu --test right_differential --test notify_differential \
    --test right_interleaving
