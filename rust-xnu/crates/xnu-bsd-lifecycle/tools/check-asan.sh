#!/bin/sh
# Instrument actual C reference/gated/default bodies and Rust simultaneously.
set -eu
ulimit -c 0
here=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
root=$(CDPATH= cd -- "$here/../../.." && pwd)
cc=$(command -v clang)
wrapper=$(mktemp "${TMPDIR:-/tmp}/xnu22-asan-cc.XXXXXX")
trap 'rm -f "$wrapper"' EXIT HUP INT TERM
printf '#!/bin/sh\nexec "%s" -fsanitize=address -fno-omit-frame-pointer "$@"\n' "$cc" > "$wrapper"
chmod +x "$wrapper"
export CC="$wrapper" RUSTC_BOOTSTRAP=1
export RUSTFLAGS='-Z sanitizer=address -C force-frame-pointers=yes'
export CARGO_TARGET_DIR="${XNU22_ASAN_TARGET:-/tmp/xnu22-asan-target}"
# ptrace restrictions prevent LeakSanitizer; no successful leak check claimed.
export ASAN_OPTIONS=detect_leaks=0
cargo test --manifest-path "$root/rust-xnu/Cargo.toml" -p xnu-bsd-lifecycle --all-features --target x86_64-unknown-linux-gnu --offline
