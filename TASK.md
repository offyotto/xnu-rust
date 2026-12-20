# XNU to Rust: 15-worker run

Goal: change at least 1 million lines of XNU C/C++ that are not yet in Rust into Rust.

You are one of 15 workers. Your shard number is in the instruction that launched you. Your files are listed under that shard in `SHARDS.md`. Work only on those files so no two workers collide. The 15 shards cover about 1.42 million lines together, so the 1 million line goal is met only if most shards get most of their files done. Do the whole shard, not a sample of it.

## Method

1. Work on a branch named `shard-NN` (your number).
2. Follow the pattern already in `rust-xnu/` from the zlib checkpoint (`d0432b1`): translated Rust lives in the workspace, the C stays the default, and the Rust path is opt-in. Do not delete the C.
3. Use C2Rust where it works, then clean up the output so it compiles. Where C2Rust fails, port the function by hand.
4. C2Rust needs compile commands. XNU's own build writes them: `make` runs the `do_build_compile_commands_json` target in `makedefs/MakeInc.kernel`, which emits `compile_commands.json`. If you cannot run Apple's build, reconstruct the flags from `makedefs/MakeInc.def` (`DEFINES` at line 128, `CFLAGS_GEN` at line 360): `-nostdlibinc`, `-DAPPLE -DKERNEL -DKERNEL_PRIVATE -DXNU_KERNEL_PRIVATE`, the per-component `*_KERNEL_PRIVATE` defines, `--target=arm64e-apple-macos`, and include paths for `osfmk`, `bsd`, `iokit`, `libkern`, `libsa`, `pexpert`, `security` and `EXTERNAL_HEADERS`. Generate missing MIG headers if a `mig` tool is available; otherwise stub only what the parser needs.
5. Do not spend the run on setup. If one file blocks, move on to the next and come back.
6. Commit after every few files so progress survives a timeout.

## Done means

- Every file in your shard has a Rust translation that compiles with `cargo build` in `rust-xnu/`, or is listed as blocked with the exact error.
- Your final message ends with one table: file, C lines, Rust status (compiles / blocked), and a total of C lines translated. Count only files whose Rust compiles. Generated or duplicated lines do not count.
