#!/bin/sh
# Instrument both C entry/oracle/service model and Rust with AddressSanitizer.
set -eu
here=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
root=$(CDPATH= cd -- "$here/../../.." && pwd)
cc=$(command -v clang)
wrapper=$(mktemp "${TMPDIR:-/tmp}/xnu23-asan-cc.XXXXXX")
trap 'rm -f "$wrapper"' EXIT HUP INT TERM
printf '#!/bin/sh\nexec "%s" -fsanitize=address -fno-omit-frame-pointer "$@"\n' "$cc" > "$wrapper"
chmod +x "$wrapper"
export CC="$wrapper" RUSTC_BOOTSTRAP=1
export RUSTFLAGS='-Z sanitizer=address -C force-frame-pointers=yes'
export CARGO_TARGET_DIR="${XNU23_ASAN_TARGET:-/tmp/xnu23-asan-target}"
# LeakSanitizer cannot initialize under this container's ptrace restrictions.
export ASAN_OPTIONS=detect_leaks=0
cargo test --manifest-path "$root/rust-xnu/Cargo.toml" -p xnu-vfs-vnode --all-features --target x86_64-unknown-linux-gnu --offline
