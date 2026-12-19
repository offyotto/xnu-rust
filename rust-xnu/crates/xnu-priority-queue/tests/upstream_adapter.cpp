// Host-only adapter around the unchanged pinned XNU priority queue sources.
// This file does not reproduce the heap algorithm. Clang compiles the actual
// header and .cpp via the repository-root include path supplied by differential.py.
#include <cassert>
#include <cstddef>
#include <cstdint>
#include <cstdlib>
#include <iostream>
#include <string>
#include <type_traits>
#include <vector>

#define KERNEL 0
#define CONFIG_KERNEL_TAGGING 0
#define OS_NOINLINE __attribute__((noinline))
#define __unused __attribute__((unused))
#define __enum_decl(name, type, ...) enum name : type __VA_ARGS__
#define MACRO_BEGIN do {
#define MACRO_END } while (false)
#define __container_of(p, type, field) ((type *)((char *)(p) - offsetof(type, field)))

// Global and stack blocks are borrowed and invoked directly by Clang; no copy,
// release, or other runtime operation is used. These class markers match
// libkern/libclosure/libclosuredata.c and supply missing host runtime symbols.
extern "C" {
void *_NSConcreteGlobalBlock[32] = {};
void *_NSConcreteStackBlock[32] = {};
}

#include "osfmk/kern/priority_queue.h"
#ifndef XNU_RUST_ABI
#include "libkern/c++/priority_queue.cpp"
#endif

template<class E> struct Node { size_t id; uint64_t key; E entry; };
template<class E> Node<E> *node(E *entry) {
    return reinterpret_cast<Node<E> *>(reinterpret_cast<char *>(entry) - offsetof(Node<E>, entry));
}
static bool linked[256];
static int destroyed;
static std::vector<size_t> destroyed_ids;

static priority_queue_compare_fn_t generic_compare = ^int(priority_queue_entry_t a, priority_queue_entry_t b) {
    auto ka = node(a)->key;
    auto kb = node(b)->key;
    return ka < kb ? 1 : ka > kb ? -1 : 0;
};

template<class Q, class E> void initialize(Q &queue, priority_queue_compare_fn_t cmp) {
    if constexpr (std::is_same_v<E, priority_queue_entry>) {
        priority_queue_init(&queue, cmp);
    } else {
        priority_queue_init(&queue);
    }
}

template<class Q, class E> int run() {
    Q queue;
    Node<E> nodes[256] = {};
    for (size_t i = 0; i < 256; ++i) nodes[i].id = i;
    int cookie = std::rand() | 1;
    auto comparator = ^int(priority_queue_entry_t a, priority_queue_entry_t b) {
        assert(cookie != 0); // Scalar capture verifies the block self argument.
        return generic_compare(a, b);
    };
    initialize<Q, E>(queue, comparator);
    std::string op;
    while (std::cin >> op) {
        long long result;
        destroyed_ids.clear();
        if (op == "I" || op == "+" || op == "-") {
            size_t id; uint64_t key, stamp;
            std::cin >> id >> key >> stamp;
            assert(id < 256 && linked[id] == (op != "I"));
            auto &n = nodes[id];
            n.key = key;
            if constexpr (std::is_same_v<E, priority_queue_entry_deadline>) n.entry.deadline = key;
            if constexpr (std::is_same_v<E, priority_queue_entry_sched> || std::is_same_v<E, priority_queue_entry_stable>) n.entry.key = static_cast<uint16_t>(key);
            if constexpr (std::is_same_v<E, priority_queue_entry_stable>) n.entry.stamp = stamp;
            if (op == "I") { linked[id] = true; result = priority_queue_insert(&queue, &n.entry); }
            else if (op == "+") result = priority_queue_entry_increased(&queue, &n.entry);
            else result = priority_queue_entry_decreased(&queue, &n.entry);
        } else if (op == "R") {
            size_t id; std::cin >> id;
            assert(id < 256 && linked[id]);
            result = priority_queue_remove(&queue, &nodes[id].entry);
            linked[id] = false;
        } else if (op == "P") {
            if (queue.pq_root) {
                auto *n = node(_priority_queue_remove_root(&queue));
                linked[n->id] = false; result = n->id;
            } else result = -1;
        } else if (op == "D") {
            destroyed = 0;
            auto *count = &destroyed;
            _priority_queue_destroy(&queue, offsetof(Node<E>, entry), ^(void *ptr) {
                auto *n = static_cast<Node<E> *>(ptr);
                assert(linked[n->id]); linked[n->id] = false; ++*count; destroyed_ids.push_back(n->id);
            });
            result = destroyed;
            initialize<Q, E>(queue, comparator);
        } else { std::cerr << "bad operation\n"; return 2; }
        auto root = queue.pq_root ? static_cast<long long>(node(queue.pq_root)->id) : -1;
        std::cout << result << ' ' << root;
        for (auto id : destroyed_ids) std::cout << ' ' << id;
        std::cout << '\n';
    }
    return 0;
}

#ifdef XNU_RUST_ABI
extern "C" int xnu_c_trace_main(int argc, char **argv) {
#else
int main(int argc, char **argv) {
#endif
    if (argc != 2) return 2;
    std::string mode = argv[1];
    if (mode == "generic-min") return run<priority_queue_min, priority_queue_entry>();
    if (mode == "generic-max") return run<priority_queue_max, priority_queue_entry>();
    if (mode == "deadline-min") return run<priority_queue_deadline_min, priority_queue_entry_deadline>();
    if (mode == "deadline-max") return run<priority_queue_deadline_max, priority_queue_entry_deadline>();
    if (mode == "scheduler-min") return run<priority_queue_sched_min, priority_queue_entry_sched>();
    if (mode == "scheduler-max") return run<priority_queue_sched_max, priority_queue_entry_sched>();
    if (mode == "stable-min") return run<priority_queue_sched_stable_min, priority_queue_entry_stable>();
    if (mode == "stable-max") return run<priority_queue_sched_stable_max, priority_queue_entry_stable>();
    return 2;
}
