#!/bin/sh
# Private bridge declaration excerpt only, NOT a native Apple translation unit.
set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/../../../.." && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT HUP INT TERM
cat > "$work/abi.c" <<'C'
#include <stddef.h>
#include <ipc/ipc_right_rust.h>
#include <ipc/ipc_notify_rust.h>
_Static_assert(offsetof(struct xnu_ipc_right_nsenders,port)==0,"pointer offset");
_Static_assert(offsetof(struct xnu_ipc_right_nsenders,mscount)==sizeof(void *),"count offset");
_Static_assert(offsetof(struct xnu_ipc_right_nsenders,is_kobject)==sizeof(void *)+4,"kind offset");
_Static_assert(sizeof(struct xnu_ipc_right_nsenders)==sizeof(void *)+8,"size");
_Static_assert(_Alignof(struct xnu_ipc_right_nsenders)==_Alignof(void *),"alignment");
C
for target in aarch64-none-elf x86_64-none-elf arm64-apple-darwin arm64e-apple-darwin x86_64-apple-darwin i686-unknown-linux-gnu; do
    "${CC:-clang}" -target "$target" -ffreestanding -std=c11 -Wall -Wextra -Werror \
        -fsyntax-only -I "$root/osfmk" "$work/abi.c"
    echo "private bridge declaration ABI: $target passed"
done
