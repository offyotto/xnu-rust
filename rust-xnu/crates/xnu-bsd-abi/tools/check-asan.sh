#!/bin/sh
# Run both the actual C candidate/pinned oracle and Rust with AddressSanitizer.
set -eu
here=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
root=$(CDPATH= cd -- "$here/../../.." && pwd)
cc=$(command -v clang)
wrapper=$(mktemp "${TMPDIR:-/tmp}/xnu16-asan-cc.XXXXXX")
trap 'rm -f "$wrapper"' EXIT HUP INT TERM
printf '#!/bin/sh\nexec "%s" -fsanitize=address -fno-omit-frame-pointer "$@"\n' "$cc" > "$wrapper"
chmod +x "$wrapper"
export CC="$wrapper"
export RUSTC_BOOTSTRAP=1
export RUSTFLAGS='-Z sanitizer=address -C force-frame-pointers=yes'
export CARGO_TARGET_DIR="${XNU16_ASAN_TARGET:-/tmp/xnu16-asan-target}"
# Container ptrace restrictions prevent LeakSanitizer startup even on empty tests.
export ASAN_OPTIONS=detect_leaks=0
cargo test --manifest-path "$root/rust-xnu/Cargo.toml" -p xnu-bsd-abi --features c-integration --target x86_64-unknown-linux-gnu
