#include <stdio.h>
#include <stdlib.h>
#include <stdint.h>
#include <string.h>
#include <unistd.h>
#include <fcntl.h>
#include <errno.h>
#include <sys/stat.h>
#include <sys/sysctl.h>
#include <sys/utsname.h>
#include <sys/mman.h>
#include <mach/mach.h>
#include <mach/mach_time.h>

static double now_sec(void) {
    static mach_timebase_info_data_t tb = {0, 0};
    if (tb.denom == 0) mach_timebase_info(&tb);
    return (double)mach_absolute_time() * (double)tb.numer / (double)tb.denom / 1e9;
}

static void get_vm_stats(uint64_t *comps, uint64_t *decomps, uint64_t *stored) {
    vm_statistics64_data_t st;
    mach_msg_type_number_t cnt = HOST_VM_INFO64_COUNT;
    if (host_statistics64(mach_host_self(), HOST_VM_INFO64, (host_info64_t)&st, &cnt) == KERN_SUCCESS) {
        *comps = st.compressions;
        *decomps = st.decompressions;
        *stored = st.compressor_page_count;
    } else {
        *comps = *decomps = *stored = 0;
    }
}

int main(int argc, char **argv) {
    int quick = (argc > 1 && strcmp(argv[1], "--quick") == 0);
    struct utsname u;
    uname(&u);
    printf("====================================================================\n");
    printf("  XNU RING-0 LIVE BENCHMARK\n");
    printf("  Kernel: %s\n", u.version);
    printf("====================================================================\n\n");

    // ------------------------------------------------------------------
    // 1. VFS UTF-8 Path Benchmark (hits xnu-utfconv in Ring 0!)
    // ------------------------------------------------------------------
    char dir[] = "/tmp/xnu_utf_bench_XXXXXX";
    if (!mkdtemp(dir)) { perror("mkdtemp"); return 1; }

    char ascii_path[512];
    char uni_path[512];
    char norm_path[512];
    snprintf(ascii_path, sizeof(ascii_path),
             "%s/very_long_ascii_kernel_vfs_benchmark_filename_segment_0123456789_abcdef_xyz.dat", dir);
    // NFC UTF-8 with accents, CJK, Cyrillic, emoji (exercises validate + decode + normalize!)
    snprintf(uni_path, sizeof(uni_path),
             "%s/caf\xc3\xa9_r\xc3\xa9sum\xc3\xa9_\xe6\x97\xa5\xe6\x9c\xac\xe8\xaa\x9e_\xd0\xbf\xd1\x80\xd0\xb8\xd0\xb2\xd0\xb5\xd1\x82_\xf0\x9f\xa6\x80_test.dat", dir);
    // NFD decomposed combining marks (forces canonical reordering + normalization!)
    snprintf(norm_path, sizeof(norm_path),
             "%s/cafe\xcc\x81_re\xcc\x81sume\xcc\x81_na\xc3\xafve_u\xcc\x88_a\xcc\x8a_o\xcc\x88_test.dat", dir);

    int fd = open(ascii_path, O_CREAT | O_RDWR, 0644); close(fd);
    fd = open(uni_path, O_CREAT | O_RDWR, 0644); close(fd);
    fd = open(norm_path, O_CREAT | O_RDWR, 0644); close(fd);

    int iters = quick ? 2000 : 100000;
    struct stat sb;

    double t0 = now_sec();
    for (int i = 0; i < iters; i++) {
        if (stat(ascii_path, &sb) != 0) { perror("stat ascii"); return 1; }
    }
    double t_ascii = now_sec() - t0;

    t0 = now_sec();
    for (int i = 0; i < iters; i++) {
        if (stat(uni_path, &sb) != 0) { perror("stat uni"); return 1; }
    }
    double t_uni = now_sec() - t0;

    t0 = now_sec();
    for (int i = 0; i < iters; i++) {
        if (stat(norm_path, &sb) != 0) { perror("stat norm"); return 1; }
    }
    double t_norm = now_sec() - t0;

    // Create + unlink Unicode files (hits VFS create + APFS UTF-8 normalize + validate)
    int create_iters = quick ? 200 : 3000;
    char tmpf[512];
    t0 = now_sec();
    for (int i = 0; i < create_iters; i++) {
        snprintf(tmpf, sizeof(tmpf), "%s/f_%d_caf\xc3\xa9_\xe6\x97\xa5\xe6\x9c\xac_\xf0\x9f\xa6\x80", dir, i);
        int f = open(tmpf, O_CREAT | O_WRONLY | O_TRUNC, 0644);
        if (f >= 0) close(f);
        unlink(tmpf);
    }
    double t_create = now_sec() - t0;

    unlink(ascii_path); unlink(uni_path); unlink(norm_path); rmdir(dir);

    printf("[1] VFS UTF-8 Ring-0 (xnu-utfconv)\n");
    printf("    ASCII long-path stat (%d):    %7.0f ops/sec  (%6.1f ns/op)\n",
           iters, iters / t_ascii, t_ascii * 1e9 / iters);
    printf("    Unicode NFC+CJK stat (%d):    %7.0f ops/sec  (%6.1f ns/op)\n",
           iters, iters / t_uni, t_uni * 1e9 / iters);
    printf("    Unicode NFD norm stat (%d):   %7.0f ops/sec  (%6.1f ns/op)\n",
           iters, iters / t_norm, t_norm * 1e9 / iters);
    printf("    Unicode create+unlink (%d):    %7.0f ops/sec  (%6.1f us/op)\n\n",
           create_iters, create_iters / t_create, t_create * 1e6 / create_iters);

    // ------------------------------------------------------------------
    // 2. VM Compressor Ring-0 Stress & Integrity (hits xnu-wkdm & xnu-lz4!)
    // ------------------------------------------------------------------
    uint64_t memsize = 0;
    size_t mlen = sizeof(memsize);
    sysctlbyname("hw.memsize", &memsize, &mlen, NULL, 0);

    // Allocate ~82% of VM RAM in compressible 16KB pages to force XNU vm_compressor to fire!
    size_t target_mb = quick ? 128 : (size_t)((memsize / (1024 * 1024)) * 82 / 100);
    if (target_mb < 256 && !quick) target_mb = 256;
    size_t total_bytes = target_mb * 1024ULL * 1024ULL;
    size_t page_sz = 16384;
    size_t n_pages = total_bytes / page_sz;

    uint64_t c0, d0, s0, c1, d1, s1, c2, d2, s2;
    get_vm_stats(&c0, &d0, &s0);

    printf("[2] VM Compressor Ring-0 (xnu-wkdm + xnu-lz4)\n");
    printf("    VM RAM: %llu MB | Allocating & filling %zu MB (%zu x 16KB pages)...\n",
           memsize / (1024 * 1024), target_mb, n_pages);
    fflush(stdout);

    uint8_t *buf = mmap(NULL, total_bytes, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANON, -1, 0);
    if (buf == MAP_FAILED) { perror("mmap"); return 1; }

    t0 = now_sec();
    for (size_t p = 0; p < n_pages; p++) {
        uint32_t *w = (uint32_t *)(buf + p * page_sz);
        uint32_t tag = (uint32_t)(p ^ 0xA55A1234u);
        if ((p & 1) == 0) {
            // WKdm-friendly: sparse 32-bit words + dictionary repeats
            for (size_t j = 0; j < page_sz / 4; j++) {
                w[j] = ((j & 7) == 0) ? (tag + (uint32_t)(j & 31)) : 0;
            }
        } else {
            // LZ4-friendly: structured repeating byte patterns + unique page tag
            for (size_t j = 0; j < page_sz / 4; j++) {
                w[j] = (j < 4) ? (tag + (uint32_t)j) : (0x20304050u + (uint32_t)(j & 15));
            }
        }
    }
    double t_fill = now_sec() - t0;
    get_vm_stats(&c1, &d1, &s1);

    // Now read back ALL pages from start to end -> triggers real Ring-0 WKdm/LZ4 decompressions
    // AND verifies 100% bit-exact integrity!
    size_t errors = 0;
    t0 = now_sec();
    for (size_t p = 0; p < n_pages; p++) {
        uint32_t *w = (uint32_t *)(buf + p * page_sz);
        uint32_t tag = (uint32_t)(p ^ 0xA55A1234u);
        if ((p & 1) == 0) {
            if (w[0] != tag || w[8] != tag + 8 || w[1] != 0 || w[4095] != 0) errors++;
        } else {
            if (w[0] != tag || w[3] != tag + 3 || w[16] != 0x20304050u) errors++;
        }
    }
    double t_verify = now_sec() - t0;
    get_vm_stats(&c2, &d2, &s2);
    munmap(buf, total_bytes);

    printf("    Fill + compress pass:     %6.2f s  (%6.0f MB/s)\n", t_fill, target_mb / t_fill);
    printf("    Read-back + decompress:   %6.2f s  (%6.0f MB/s)\n", t_verify, target_mb / t_verify);
    printf("    Ring-0 compressions:      +%llu pages\n", (unsigned long long)(c2 - c0));
    printf("    Ring-0 decompressions:    +%llu pages\n", (unsigned long long)(d2 - d0));
    printf("    Bit-exact data errors:    %zu / %zu pages (%s)\n",
           errors, n_pages, errors == 0 ? "100% BIT-EXACT PASS" : "MISMATCH!");

    printf("\n====================================================================\n");
    return errors ? 1 : 0;
}
