use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::panic::{AssertUnwindSafe, catch_unwind};
use xnu_ipc::*;
use xnu_ipc_hash::{Entry as HashEntry, ReverseTable, TYPE_MASK, entry_generation, make_name};

#[derive(Clone, Debug)]
enum Grow {
    Expand(usize),
    Terminate,
    Fail(i32),
    Wake,
}
#[derive(Clone)]
struct Model {
    entries: Vec<HashEntry>,
    state: State,
    locked: bool,
    active: bool,
    random: u32,
    entropy_calls: usize,
    events: Vec<&'static str>,
    grow: VecDeque<Grow>,
}
impl Model {
    fn new(count: usize) -> Self {
        let mut entries = vec![HashEntry::default(); count];
        for (i, entry) in entries.iter_mut().enumerate() {
            *entry = HashEntry::new(
                0,
                if i == 0 { 0 } else { 0xfc000000 },
                if i + 1 < count { (i + 1) as u32 } else { 0 },
            );
        }
        Self {
            entries,
            state: State {
                count: count as u32,
                free: count as u32 - 1,
                hashed: 0,
                low_mod: count as u32,
                high_mod: 0,
            },
            locked: false,
            active: true,
            random: 0x12345678,
            entropy_calls: 0,
            events: vec![],
            grow: VecDeque::new(),
        }
    }
    fn update(&mut self, i: u32, object: Option<usize>, bits: Option<u32>, request: Option<u32>) {
        assert!(self.locked);
        let e = self.entries[i as usize];
        self.entries[i as usize] = HashEntry::from_parts(
            object.unwrap_or(e.object()),
            bits.unwrap_or(e.bits()),
            request.unwrap_or(e.request()),
            e.bucket_distance(),
            e.bucket_index(),
        );
    }
    fn install_send(&mut self, entry: Claimed, object: usize, refs: u32) {
        self.set_bits(
            entry.index,
            self.entries[entry.index as usize].bits() | 0x10000 | refs,
        );
        self.set_object(entry.index, object);
        let mut reverse = ReverseTable::from_entries(&mut self.entries).unwrap();
        assert_eq!(reverse.insert(entry.index).unwrap().name, entry.name);
        self.state.hashed = reverse.len() as u32;
        modified(self, entry.name);
    }
    fn remove_send(&mut self, name: u32, object: usize) {
        let index = xnu_ipc_hash::name_index(name);
        let mut reverse = ReverseTable::from_entries(&mut self.entries).unwrap();
        reverse.remove(index).unwrap();
        self.state.hashed = reverse.len() as u32;
        deallocate(self, object, name);
    }
    fn verify(&mut self, expected: &BTreeMap<u32, (usize, u32)>) {
        assert!(self.locked);
        let mut free = BTreeSet::new();
        let mut index = self.entries[0].request();
        while index != 0 {
            assert!(free.insert(index), "freelist repeats index");
            let e = self.entries[index as usize];
            assert_eq!(e.object(), 0);
            assert_eq!(e.bits() & TYPE_MASK, 0);
            index = e.request();
        }
        assert_eq!(free.len() as u32, self.state.free);
        assert_eq!(free.len() + expected.len() + 1, self.entries.len());
        for (&name, &(object, refs)) in expected {
            let index = lookup(self, name).expect("live name resolves");
            assert!(!free.contains(&index));
            let e = self.entries[index as usize];
            assert_eq!(e.object(), object);
            assert_eq!(e.bits() & 0xffff, refs);
        }
        let reverse = ReverseTable::from_entries(&mut self.entries).unwrap();
        assert_eq!(reverse.len(), expected.len());
        for (&name, &(object, _)) in expected {
            assert_eq!(reverse.lookup(object).unwrap().name, name);
        }
    }
}
impl Space for Model {
    type Object = usize;
    fn null_object() -> usize {
        0
    }
    fn lock(&mut self) {
        assert!(!self.locked);
        self.locked = true;
        self.events.push("lock");
    }
    fn unlock(&mut self) {
        assert!(self.locked);
        self.locked = false;
        self.events.push("unlock");
    }
    fn active(&self) -> bool {
        assert!(self.locked);
        self.active
    }
    fn state(&self) -> State {
        assert!(self.locked);
        self.state
    }
    fn maximum_count(&self) -> u32 {
        4096
    }
    fn entry(&self, i: u32) -> Option<Entry<usize>> {
        assert!(self.locked);
        self.entries.get(i as usize).map(|e| Entry {
            object: e.object(),
            bits: e.bits(),
            request: e.request(),
        })
    }
    fn set_bits(&mut self, i: u32, b: u32) {
        self.update(i, None, Some(b), None)
    }
    fn set_request(&mut self, i: u32, r: u32) {
        self.update(i, None, None, Some(r))
    }
    fn set_object(&mut self, i: u32, o: usize) {
        self.update(i, Some(o), None, None)
    }
    fn set_free(&mut self, f: u32) {
        assert!(self.locked);
        self.state.free = f;
    }
    fn set_modified_bounds(&mut self, l: u32, h: u32) {
        assert!(self.locked);
        self.state.low_mod = l;
        self.state.high_mod = h;
    }
    fn random_roll_bits(&mut self) -> u32 {
        self.entropy_calls += 1;
        next(&mut self.random) & 3
    }
    fn check_object_claim_lock(&mut self, _: usize) {
        self.events.push("object-claim-check");
    }
    fn check_object_dealloc_lock(&mut self, _: usize) {
        self.events.push("object-dealloc-check");
    }
    fn check_limit_exceeded(&mut self) {
        self.events.push("limit-check");
    }
    fn trace_modified(&mut self, _: u32, _: u32) {
        self.events.push("modified");
    }
    fn grow(&mut self, target: u32) -> i32 {
        assert!(self.locked && self.active);
        self.events.push("grow");
        self.unlock();
        match self.grow.pop_front().unwrap_or(Grow::Fail(KERN_NO_SPACE)) {
            Grow::Fail(error) => return error,
            Grow::Terminate => self.active = false,
            Grow::Wake => {}
            Grow::Expand(size) => {
                assert!(size > self.entries.len());
                assert!(target == GROW_DEFAULT || size >= target as usize);
                // Reuse the previously verified reverse-map rehash helper. The
                // real concurrent SMR growth protocol is intentionally NOT this
                // serialized model; that remains the pinned C dependency.
                let old_count = self.entries.len();
                let mut new = vec![HashEntry::default(); size];
                {
                    let old = ReverseTable::from_entries(&mut self.entries).unwrap();
                    old.rehash_into(&mut new).unwrap();
                }
                self.entries = new;
                self.locked = true;
                let mut tail = 0;
                while self.entries[tail].request() != 0 {
                    tail = self.entries[tail].request() as usize;
                }
                self.set_request(tail as u32, old_count as u32);
                for i in old_count..size {
                    self.set_bits(i as u32, 0xfc000000);
                    self.set_request(i as u32, if i + 1 < size { (i + 1) as u32 } else { 0 });
                }
                self.locked = false;
                self.state.free += (size - old_count) as u32;
                self.state.count = size as u32;
                self.state.low_mod = size as u32;
                self.state.high_mod = 0;
            }
        }
        self.lock();
        KERN_SUCCESS
    }
    fn invariant_failure(&self, reason: Invariant) -> ! {
        panic!("internal invariant: {reason:?}")
    }
}
fn next(s: &mut u32) -> u32 {
    *s ^= *s << 13;
    *s ^= *s >> 17;
    *s ^= *s << 5;
    *s
}

#[test]
fn namespace_lifecycle_composes_with_existing_reverse_table() {
    for capacity in [2, 3, 8, 17, 32, 64] {
        let mut model = Model::new(capacity);
        let mut expected = BTreeMap::new();
        let mut rng = capacity as u32 ^ 0xab34cd99;
        for step in 0..6000 {
            let r = next(&mut rng);
            if expected.is_empty() || r & 1 == 0 {
                let object = (step + 1) * 16;
                let actual = allocate(&mut model, object);
                let available = expected.len() < capacity * 7 / 8 && expected.len() + 1 < capacity;
                assert_eq!(actual.is_ok(), available);
                if let Ok(entry) = actual {
                    let refs = (r & 0xffff).max(1);
                    model.install_send(entry, object, refs);
                    assert!(expected.insert(entry.name, (object, refs)).is_none());
                } else {
                    assert!(!model.locked);
                    model.lock();
                }
            } else {
                model.lock();
                let name = *expected.keys().nth(r as usize % expected.len()).unwrap();
                let (object, _) = expected.remove(&name).unwrap();
                model.remove_send(name, object);
                assert_eq!(lookup(&model, name), None);
            }
            model.verify(&expected);
            // Check free-list and hash-load threshold independently.
            let needed = r % 8;
            let available =
                expected.len() + needed as usize <= capacity * 7 / 8 && needed <= model.state.free;
            assert_eq!(hold(&mut model, needed) == KERN_SUCCESS, available);
            model.unlock();
            model.events.clear();
        }
    }
}

#[test]
fn concurrent_growth_handoff_model_exhausts_wake_termination_and_failure_paths() {
    for wakes in 0..5 {
        for ending in [
            Grow::Expand(8),
            Grow::Terminate,
            Grow::Fail(KERN_RESOURCE_SHORTAGE),
            Grow::Fail(KERN_NO_SPACE),
        ] {
            for named in [false, true] {
                let mut model = Model::new(2);
                let first = allocate(&mut model, 0x1000).unwrap();
                model.install_send(first, 0x1000, 1);
                model.unlock();
                model.events.clear();
                model.grow.extend((0..wakes).map(|_| Grow::Wake));
                model.grow.push_back(ending.clone());
                let actual = if named {
                    allocate_name(&mut model, 0x703).map(|index| Claimed { name: 0x703, index })
                } else {
                    allocate(&mut model, 0x2000)
                };
                match ending {
                    Grow::Expand(_) => {
                        assert!(actual.is_ok());
                        assert!(model.locked);
                    }
                    Grow::Terminate => {
                        assert_eq!(actual, Err(KERN_INVALID_TASK));
                        assert!(!model.locked);
                    }
                    Grow::Fail(code) => {
                        assert_eq!(actual, Err(code));
                        assert!(!model.locked);
                    }
                    Grow::Wake => unreachable!(),
                }
                assert_eq!(
                    model
                        .events
                        .iter()
                        .filter(|&&event| event == "grow")
                        .count(),
                    wakes + 1
                );
                let mut held = false;
                for event in &model.events {
                    match *event {
                        "lock" => {
                            assert!(!held);
                            held = true;
                        }
                        "unlock" => {
                            assert!(held);
                            held = false;
                        }
                        _ => assert!(held, "operation {event} must hold space lock"),
                    }
                }
                assert_eq!(held, model.locked);
            }
        }
    }
}

#[test]
fn caller_must_clear_request_and_match_identity_before_deallocation() {
    let mut model = Model::new(8);
    let allocated = allocate(&mut model, 0x1000).unwrap();
    model.set_bits(
        allocated.index,
        model.entries[allocated.index as usize].bits() | 0x10001,
    );
    model.set_request(allocated.index, 27);
    let saved = model.entries.clone();
    assert!(
        catch_unwind(AssertUnwindSafe(|| deallocate(
            &mut model,
            0x1000,
            allocated.name
        )))
        .is_err()
    );
    assert_eq!(model.entries, saved);
    model.set_request(allocated.index, 0);
    let saved = model.entries.clone();
    assert!(
        catch_unwind(AssertUnwindSafe(|| deallocate(
            &mut model,
            0x2000,
            allocated.name
        )))
        .is_err()
    );
    assert_eq!(model.entries, saved);
    assert!(
        catch_unwind(AssertUnwindSafe(|| deallocate(
            &mut model,
            0x1000,
            allocated.name ^ 4
        )))
        .is_err()
    );
    assert_eq!(model.entries, saved);
}

#[test]
fn specific_name_unlinks_interior_entry_and_marks_predecessor() {
    let mut model = Model::new(8);
    assert_eq!(allocate_name(&mut model, make_name(5, 0x3b000000)), Ok(5));
    assert_eq!(model.entries[4].request(), 6);
    assert_eq!(model.entries[5].request(), 0);
    assert_eq!(model.state.free, 6);
    assert_eq!((model.state.low_mod, model.state.high_mod), (4, 4));
    assert_eq!(entry_generation(model.entries[5].bits()), 0x3b000000);
    assert_eq!(model.entropy_calls, 1);
    assert_eq!(model.events, ["lock", "modified"]);
}
