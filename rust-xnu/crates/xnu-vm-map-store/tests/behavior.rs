use xnu_vm_map_store::{Store, Tree, copy_reset, first_free, init, link, lookup, unlink};

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
struct Node {
    next: usize,
    prev: usize,
    start: u64,
    end: u64,
    left: Option<usize>,
    right: Option<usize>,
}
#[derive(Debug, PartialEq, Eq)]
enum Write {
    Next(usize, usize),
    Prev(usize, usize),
    HeaderNext(usize),
    HeaderPrev(usize),
    Delta(i32),
    Count(i32),
}
struct Model {
    nodes: [Node; 8],
    count: i32,
    writes: Vec<Write>,
}
impl Model {
    fn new() -> Self {
        Self {
            nodes: [Node::default(); 8],
            count: 0,
            writes: Vec::new(),
        }
    }
}
impl Store for Model {
    type Entry = usize;
    type Header = ();
    fn next(&mut self, e: usize) -> usize {
        self.nodes[e].next
    }
    fn prev(&mut self, e: usize) -> usize {
        self.nodes[e].prev
    }
    fn start(&mut self, e: usize) -> u64 {
        self.nodes[e].start
    }
    fn end(&mut self, e: usize) -> u64 {
        self.nodes[e].end
    }
    fn set_next(&mut self, e: usize, n: usize) {
        self.writes.push(Write::Next(e, n));
        self.nodes[e].next = n;
    }
    fn set_prev(&mut self, e: usize, p: usize) {
        self.writes.push(Write::Prev(e, p));
        self.nodes[e].prev = p;
    }
    fn set_header_next(&mut self, _: (), n: usize) {
        self.writes.push(Write::HeaderNext(n));
        self.nodes[0].next = n;
    }
    fn set_header_prev(&mut self, _: (), p: usize) {
        self.writes.push(Write::HeaderPrev(p));
        self.nodes[0].prev = p;
    }
    fn adjust_count(&mut self, _: (), d: i32) {
        self.writes.push(Write::Delta(d));
        self.count += d;
    }
    fn set_count(&mut self, _: (), n: i32) {
        self.writes.push(Write::Count(n));
        self.count = n;
    }
}
impl Tree for Model {
    type Node = usize;
    type Entry = usize;
    fn entry(&mut self, node: usize) -> usize {
        node
    }
    fn start(&mut self, e: usize) -> u64 {
        self.nodes[e].start
    }
    fn end(&mut self, e: usize) -> u64 {
        self.nodes[e].end
    }
    fn left(&mut self, node: usize) -> Option<usize> {
        self.nodes[node].left
    }
    fn right(&mut self, node: usize) -> Option<usize> {
        self.nodes[node].right
    }
}
#[test]
fn init_preserves_count_and_header_store_order() {
    let mut m = Model::new();
    m.count = 47;
    init(&mut m, (), 0);
    assert_eq!(m.count, 47);
    assert_eq!(m.writes, [Write::HeaderNext(0), Write::HeaderPrev(0)]);
}
#[test]
fn link_unlink_preserve_original_mutation_order_and_removed_links() {
    let mut m = Model::new();
    link(&mut m, (), 0, 1);
    assert_eq!(
        m.writes,
        [
            Write::Delta(1),
            Write::Prev(1, 0),
            Write::Next(1, 0),
            Write::Next(0, 1),
            Write::Prev(0, 1)
        ]
    );
    link(&mut m, (), 1, 2);
    let removed = m.nodes[1];
    m.writes.clear();
    unlink(&mut m, (), 1);
    assert_eq!(
        m.writes,
        [Write::Delta(-1), Write::Prev(2, 0), Write::Next(0, 2)]
    );
    assert_eq!(m.nodes[1], removed);
    assert_eq!(m.count, 1);
    assert_eq!((m.nodes[0].next, m.nodes[0].prev), (2, 2));
}
#[test]
fn copy_reset_does_not_invalidate_detached_entry_chain() {
    let mut m = Model::new();
    link(&mut m, (), 0, 1);
    link(&mut m, (), 1, 2);
    let before = m.nodes;
    m.writes.clear();
    copy_reset(&mut m, (), 0);
    assert_eq!(m.count, 0);
    assert_eq!(m.nodes[1..], before[1..]);
    assert_eq!(
        m.writes,
        [Write::Count(0), Write::HeaderNext(0), Write::HeaderPrev(0)]
    );
}
#[test]
fn first_free_page_equivalence_and_sentinel_wrap() {
    for mask in [4095, 16383] {
        let page = mask + 1;
        let mut m = Model::new();
        m.nodes[0].end = 4 * page;
        assert_eq!(first_free(&mut m, 0, 0, mask), 0);
        for n in 1..=4 {
            m.nodes[n].start = (n as u64 - 1) * page;
            m.nodes[n].end = n as u64 * page;
            link(&mut m, (), n - 1, n);
        }
        assert_eq!(first_free(&mut m, 0, 0, mask), 4);
        // Adjacent subpage entries are not a page-granularity hole.
        m.nodes[1].end = page / 2;
        m.nodes[2].start = page / 2;
        assert_eq!(first_free(&mut m, 0, 0, mask), 4);
        // The same-page start rule includes map minimum and same-page fragments.
        m.nodes[1].start = page / 4;
        assert_eq!(first_free(&mut m, 0, 0, mask), 4);
        m.nodes[3].start += page;
        assert_eq!(first_free(&mut m, 0, 0, mask), 2);
        // A degenerate empty ring is still finite and stops on the sentinel.
        let mut empty = Model::new();
        assert_eq!(first_free(&mut empty, 0, 0, mask), 0);
    }
}
#[test]
fn lookup_uses_half_open_ranges_and_predecessor_on_every_miss() {
    let mut m = Model::new();
    for (node, start, end) in [(1, 10, 20), (2, 30, 50), (3, u64::MAX - 2, u64::MAX)] {
        m.nodes[node].start = start;
        m.nodes[node].end = end;
    }
    m.nodes[2].left = Some(1);
    m.nodes[2].right = Some(3);
    for (address, expected) in [
        (0, (false, 0)),
        (9, (false, 0)),
        (10, (true, 1)),
        (19, (true, 1)),
        (20, (false, 1)),
        (29, (false, 1)),
        (30, (true, 2)),
        (49, (true, 2)),
        (50, (false, 2)),
        (u64::MAX - 3, (false, 2)),
        (u64::MAX - 2, (true, 3)),
        (u64::MAX - 1, (true, 3)),
        (u64::MAX, (false, 3)),
    ] {
        assert_eq!(lookup(&mut m, Some(2), 0, address), expected);
    }
    assert_eq!(lookup(&mut m, None, 0, 10), (false, 0));
    assert!(m.writes.is_empty());
}
