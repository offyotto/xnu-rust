#!/bin/sh
# Only for the native differential C fixtures, never the kernel candidate.
exec clang -fsanitize=address -fno-omit-frame-pointer "$@"
