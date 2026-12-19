# Full XNU rewrite in Rust
The objective is to rewrite the complete public XNU source tree in Rust,
without dropping subsystems, supported behavior or interfaces. The upstream C,
C++, assembly and build system remain the parity baseline until a replacement
can be proved. Crates added here are parts of the same rewrite, not proof of
a bootable kernel. Build integration, source inventory, interface handoff and
validation are part of the work, not optional exclusions.
