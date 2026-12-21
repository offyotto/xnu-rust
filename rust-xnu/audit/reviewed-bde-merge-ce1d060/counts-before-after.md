| Crate | Unsafe before | Unsafe after | Explicit panic sites before | After | Missing SAFETY before | After |
|---|---:|---:|---:|---:|---:|---:|
| (shared runtime) | 1 | 1 | 0 | 0 | 1 | 0 |
| xnu-arm64-platform | 10 | 10 | 0 | 0 | 10 | 0 |
| xnu-bitmap | 0 | 0 | 0 | 0 | 0 | 0 |
| xnu-blist | 0 | 0 | 1 | 0 | 0 | 0 |
| xnu-bootargs | 15 | 15 | 5 | 5 | 14 | 0 |
| xnu-bsd-abi | 26 | 26 | 2 | 2 | 20 | 0 |
| xnu-bsd-lifecycle | 10 | 10 | 0 | 0 | 9 | 0 |
| xnu-bsd-queue | 72 | 72 | 0 | 0 | 72 | 0 |
| xnu-hash | 0 | 0 | 0 | 0 | 0 | 0 |
| xnu-inet | 0 | 0 | 3 | 1 | 0 | 0 |
| xnu-iokit-memory | 11 | 11 | 4 | 4 | 10 | 0 |
| xnu-iokit-runtime | 5 | 5 | 2 | 2 | 2 | 0 |
| xnu-ipc | 49 | 49 | 40 | 40 | 49 | 0 |
| xnu-ipc-hash | 0 | 0 | 1 | 0 | 0 | 0 |
| xnu-libkern | 36 | 36 | 2 | 0 | 31 | 0 |
| xnu-logmem | 0 | 0 | 6 | 5 | 0 | 0 |
| xnu-logmem-abi | 3 | 3 | 4 | 4 | 0 | 0 |
| xnu-lz4 | 18 | 18 | 1 | 0 | 0 | 0 |
| xnu-mpsc | 22 | 22 | 7 | 7 | 0 | 0 |
| xnu-mpsc-ring | 0 | 0 | 1 | 1 | 0 | 0 |
| xnu-net-buffer | 1 | 1 | 0 | 0 | 0 | 0 |
| xnu-priority-queue | 29 | 29 | 10 | 10 | 29 | 0 |
| xnu-refcnt | 0 | 0 | 36 | 36 | 0 | 0 |
| xnu-scheduler | 51 | 51 | 9 | 9 | 51 | 0 |
| xnu-sort | 7 | 7 | 0 | 0 | 0 | 0 |
| xnu-tree | 38 | 38 | 0 | 0 | 38 | 0 |
| xnu-utfconv | 0 | 0 | 1 | 1 | 0 | 0 |
| xnu-vfs-vnode | 14 | 14 | 5 | 5 | 4 | 0 |
| xnu-vm-compressor | 0 | 0 | 4 | 0 | 0 | 0 |
| xnu-vm-map-store | 22 | 22 | 18 | 18 | 2 | 0 |
| xnu-vm-pager | 14 | 14 | 10 | 10 | 3 | 0 |
| xnu-wkdm | 4 | 4 | 1 | 0 | 0 | 0 |
| **Total** | **458** | **458** | **173** | **160** | **345** | **0** |
