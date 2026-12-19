//! Radix bitmap resource lists matching XNU's DTrace `blist` allocator.
//!
//! New lists contain no free resources. Call [`Blist::free`] to make ranges
//! available, then [`Blist::allocate`] to reserve up to 32 consecutive blocks.
//! Allocations never span 32-bit leaf boundaries, even if such a run is free.
//! All metadata is caller-owned; default builds require neither an allocator
//! nor a runtime dependency. The optional `alloc` feature adds fallible owned
//! storage and the DTrace identifier-pool growth policy.
//!
//! This ports `bsd/dev/dtrace/blist.c` and `blist.h` at the pinned upstream in
//! this repository. It does not install foreign symbols or kernel allocators.
//!
//! ```
//! use xnu_blist::{Blist, Metadata};
//! let mut nodes = [Metadata::ZERO; 18];
//! let mut list = Blist::new(512, &mut nodes[..]).unwrap();
//! list.free(0, 512).unwrap();
//! assert_eq!(list.allocate(32), Ok(Some(0)));
//! list.free(0, 32).unwrap();
//! ```

#![no_std]
#![forbid(unsafe_code)]

use core::fmt;

#[cfg(feature = "alloc")]
extern crate alloc;
#[cfg(feature = "alloc")]
mod owned;
#[cfg(feature = "alloc")]
pub use owned::{Identifiers, OwnedBlist};

/// Number of children in an internal node.
pub const META_RADIX: u32 = 16;
/// Number of resources represented by a leaf bitmap.
pub const BITMAP_RADIX: u32 = 32;
/// Largest single allocation, as in the original allocator.
pub const MAX_ALLOC: u32 = BITMAP_RADIX;
/// Largest coverage radix that fits the original signed 32-bit radix field.
///
/// Higher sizes require a different representation: the next radix is 2^33,
/// not a value representable by XNU's `int`/`daddr_t`.
pub const MAX_BLOCKS: u32 = 1 << 29;

/// Checked-interface errors. Failed frees do not change any metadata.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    InvalidBlocks,
    InvalidCount,
    RangeOutsideList,
    AlreadyFree,
    InsufficientStorage {
        required: usize,
        provided: usize,
    },
    #[cfg(feature = "alloc")]
    BackingAllocationFailed,
    #[cfg(feature = "alloc")]
    Exhausted,
    #[cfg(feature = "alloc")]
    InvalidIdentifierBase,
}

/// Original eight-byte `blmeta_t` layout. A node's interpretation is determined
/// by its level. Children of all-free/all-allocated nodes can be stale.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[repr(C)]
pub struct Metadata {
    value: u32,
    big_hint: i32,
}

impl Metadata {
    pub const ZERO: Self = Self {
        value: 0,
        big_hint: 0,
    };

    /// Bitmap at leaves, available block count at internal nodes.
    pub const fn value(self) -> u32 {
        self.value
    }
    /// Upper bound on the largest allocatable run, or -1 at a terminator.
    pub const fn big_hint(self) -> i32 {
        self.big_hint
    }
}

/// Checked layout, including the original extra/terminator metadata slots.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Layout {
    blocks: u32,
    radix: u32,
    skip: usize,
    metadata_len: usize,
}

impl Layout {
    pub fn new(blocks: u32) -> Result<Self, Error> {
        if blocks == 0 || blocks > MAX_BLOCKS {
            return Err(Error::InvalidBlocks);
        }
        let mut radix = BITMAP_RADIX;
        let mut skip = 0usize;
        while radix < blocks {
            radix *= META_RADIX;
            skip = (skip + 1) * META_RADIX as usize;
        }
        // A completed child subtree ends no later than the next child's slot.
        // blst_radix_init returns that slot even for a full (unterminated) tree.
        let metadata_len = if skip == 0 {
            1
        } else {
            let child_radix = radix / META_RADIX;
            let children = blocks.div_ceil(child_radix) as usize;
            2 + children * (skip / META_RADIX as usize)
        };
        Ok(Self {
            blocks,
            radix,
            skip,
            metadata_len,
        })
    }
    pub const fn blocks(self) -> u32 {
        self.blocks
    }
    pub const fn radix(self) -> u32 {
        self.radix
    }
    pub const fn skip(self) -> usize {
        self.skip
    }
    pub const fn metadata_len(self) -> usize {
        self.metadata_len
    }
    pub const fn metadata_bytes(self) -> usize {
        self.metadata_len * core::mem::size_of::<Metadata>()
    }
}

/// Node states visible to diagnostics. Collapsed children's stale data is not
/// exposed as a logical subtree; use [`Blist::metadata`] for raw snapshots.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NodeState {
    Bitmap(u32),
    AllAllocated,
    AllFree,
    Branch { available: u32 },
    Terminator,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NodeView {
    pub metadata_index: usize,
    pub first_block: u32,
    pub radix: u32,
    pub depth: u32,
    pub big_hint: i32,
    pub state: NodeState,
}

/// A resource list backed by an exclusively owned slice, array or owned buffer.
///
/// Mutation requires `&mut self`, including failed allocation hint updates.
/// No internal locks are installed: kernel callers must serialize shared access
/// and choose appropriate interrupt/preemption and allocation policies.
pub struct Blist<S> {
    layout: Layout,
    free: u32,
    storage: S,
}

impl<S: AsRef<[Metadata]> + AsMut<[Metadata]>> Blist<S> {
    /// Initialize a fully reserved list. Validates capacity before any writes.
    /// Slots after [`Layout::metadata_len`] are untouched.
    pub fn new(blocks: u32, mut storage: S) -> Result<Self, Error> {
        let layout = Layout::new(blocks)?;
        let provided = storage.as_ref().len();
        if provided < layout.metadata_len {
            return Err(Error::InsufficientStorage {
                required: layout.metadata_len,
                provided,
            });
        }
        let data = &mut storage.as_mut()[..layout.metadata_len];
        data.fill(Metadata::ZERO);
        initialize(data, 0, layout.radix, layout.skip, blocks);
        Ok(Self {
            layout,
            free: 0,
            storage,
        })
    }

    pub const fn layout(&self) -> Layout {
        self.layout
    }
    pub const fn blocks(&self) -> u32 {
        self.layout.blocks
    }
    pub const fn free_blocks(&self) -> u32 {
        self.free
    }
    pub const fn allocated_blocks(&self) -> u32 {
        self.layout.blocks - self.free
    }
    pub fn metadata(&self) -> &[Metadata] {
        &self.storage.as_ref()[..self.layout.metadata_len]
    }
    /// Return ownership of the backing storage, ending the list's lifetime.
    pub fn into_storage(self) -> S {
        self.storage
    }

    /// Reserve the first fitting run within a leaf, or return `Ok(None)`.
    /// Count must be 1..=32. Failure may tighten big-run hints, as in XNU.
    pub fn allocate(&mut self, count: u32) -> Result<Option<u32>, Error> {
        if count == 0 || count > MAX_ALLOC {
            return Err(Error::InvalidCount);
        }
        let data = self.storage.as_mut();
        let block = if self.layout.skip == 0 {
            leaf_allocate(&mut data[0], 0, count)
        } else {
            meta_allocate(data, 0, 0, count, self.layout.radix, self.layout.skip)
        };
        if block.is_some() {
            self.free -= count;
        }
        Ok(block)
    }

    /// Release an entirely allocated nonempty range, possibly crossing leaves.
    /// Does not track allocation boundaries: any fully allocated range is valid.
    /// Invalid range and double-free errors are transactional, unlike C panics.
    pub fn free(&mut self, first: u32, count: u32) -> Result<(), Error> {
        self.check_range(first, count)?;
        if !range_allocated(
            self.storage.as_ref(),
            0,
            0,
            first,
            count,
            self.layout.radix,
            self.layout.skip,
        ) {
            return Err(Error::AlreadyFree);
        }
        self.free_known_allocated(first, count);
        Ok(())
    }

    pub fn is_free(&self, block: u32) -> Result<bool, Error> {
        self.check_range(block, 1)?;
        Ok(!range_allocated(
            self.storage.as_ref(),
            0,
            0,
            block,
            1,
            self.layout.radix,
            self.layout.skip,
        ))
    }

    /// Initialize separate storage, preserving the overlapping allocation map.
    /// If growing, `free_new` makes the added resources available. The source is
    /// unchanged and remains usable, even when construction fails.
    pub fn resized_into<T: AsRef<[Metadata]> + AsMut<[Metadata]>>(
        &self,
        blocks: u32,
        storage: T,
        free_new: bool,
    ) -> Result<Blist<T>, Error> {
        let mut new = Blist::new(blocks, storage)?;
        let common = blocks.min(self.blocks());
        copy_free(
            self.storage.as_ref(),
            0,
            0,
            self.layout.radix,
            self.layout.skip,
            &mut new,
            common,
        );
        if free_new && common < blocks {
            new.free_known_allocated(common, blocks - common);
        }
        Ok(new)
    }

    /// Visit the logical tree in original debug-print traversal order.
    pub fn inspect(&self, mut visit: impl FnMut(NodeView)) {
        walk(
            self.metadata(),
            0,
            0,
            self.layout.radix,
            self.layout.skip,
            0,
            &mut visit,
        );
    }

    /// Stream the original BLIST_DEBUG tree representation to a Rust writer.
    /// No allocation or platform console dependency is introduced.
    pub fn write_tree(&self, writer: &mut impl fmt::Write) -> fmt::Result {
        writer.write_str("BLIST {\n")?;
        format_tree(
            self.metadata(),
            0,
            0,
            self.layout.radix,
            self.layout.skip,
            4,
            writer,
        )?;
        writer.write_str("}\n")
    }

    fn check_range(&self, first: u32, count: u32) -> Result<(), Error> {
        if count == 0 {
            return Err(Error::InvalidCount);
        }
        if first >= self.blocks() || count > self.blocks() - first {
            return Err(Error::RangeOutsideList);
        }
        Ok(())
    }
    fn free_known_allocated(&mut self, first: u32, count: u32) {
        if self.layout.skip == 0 {
            leaf_free(&mut self.storage.as_mut()[0], first, count);
        } else {
            meta_free(
                self.storage.as_mut(),
                0,
                first,
                count,
                self.layout.radix,
                self.layout.skip,
                0,
            );
        }
        self.free += count;
    }
}

fn initialize(data: &mut [Metadata], index: usize, radix: u32, skip: usize, mut count: u32) {
    data[index] = Metadata::ZERO;
    if radix == BITMAP_RADIX {
        return;
    }
    let child_radix = radix / META_RADIX;
    let next = skip / META_RADIX as usize;
    for i in (1..=skip).step_by(next) {
        if count == 0 {
            data[index + i].big_hint = -1;
            break;
        }
        let n = count.min(child_radix);
        initialize(data, index + i, child_radix, next - 1, n);
        count -= n;
    }
}

fn leaf_allocate(node: &mut Metadata, first: u32, count: u32) -> Option<u32> {
    let original = node.value;
    if original == 0 {
        node.big_hint = 0;
        return None;
    }
    if count == 1 {
        let bit = original.trailing_zeros();
        node.value &= !(1u32 << bit);
        return Some(first + bit);
    }
    let mut mask = u32::MAX >> (BITMAP_RADIX - count);
    for bit in 0..=BITMAP_RADIX - count {
        if original & mask == mask {
            node.value &= !mask;
            return Some(first + bit);
        }
        mask <<= 1;
    }
    node.big_hint = (count - 1) as i32;
    None
}

fn meta_allocate(
    data: &mut [Metadata],
    index: usize,
    mut first: u32,
    count: u32,
    radix: u32,
    skip: usize,
) -> Option<u32> {
    if data[index].value == 0 {
        data[index].big_hint = count as i32;
        return None;
    }
    let child_radix = radix / META_RADIX;
    let next = skip / META_RADIX as usize;
    if data[index].value == radix {
        for i in (1..=skip).step_by(next) {
            let child = &mut data[index + i];
            if child.big_hint == -1 {
                break;
            }
            child.value = if next == 1 { u32::MAX } else { child_radix };
            child.big_hint = child_radix as i32;
        }
    }
    for i in (1..=skip).step_by(next) {
        let hint = data[index + i].big_hint;
        if count as i32 <= hint {
            let result = if next == 1 {
                leaf_allocate(&mut data[index + i], first, count)
            } else {
                meta_allocate(data, index + i, first, count, child_radix, next - 1)
            };
            if result.is_some() {
                let node = &mut data[index];
                node.value -= count;
                node.big_hint = node.big_hint.min(node.value as i32);
                return result;
            }
        } else if hint == -1 {
            break;
        }
        first += child_radix;
    }
    if data[index].big_hint >= count as i32 {
        data[index].big_hint = (count - 1) as i32;
    }
    None
}

fn bitmap_mask(first: u32, count: u32) -> u32 {
    (u32::MAX >> (BITMAP_RADIX - count)) << (first & (BITMAP_RADIX - 1))
}
fn leaf_free(node: &mut Metadata, first: u32, count: u32) {
    node.value |= bitmap_mask(first, count);
    node.big_hint = BITMAP_RADIX as i32;
}

fn meta_free(
    data: &mut [Metadata],
    index: usize,
    mut free_first: u32,
    mut count: u32,
    radix: u32,
    skip: usize,
    mut first: u32,
) {
    let next = skip / META_RADIX as usize;
    if data[index].value == 0 {
        data[index].value = count;
        data[index].big_hint = count as i32;
        if count != radix {
            for i in (1..=skip).step_by(next) {
                if data[index + i].big_hint == -1 {
                    break;
                }
                data[index + i] = Metadata::ZERO;
            }
        }
    } else {
        data[index].value += count;
    }
    if data[index].value == radix {
        return;
    }
    let child_radix = radix / META_RADIX;
    let child = (free_first - first) / child_radix;
    first += child * child_radix;
    let mut i = child as usize * next + 1;
    while count != 0 && i <= skip {
        let amount = count.min(first + child_radix - free_first);
        if next == 1 {
            leaf_free(&mut data[index + i], free_first, amount);
        } else {
            meta_free(
                data,
                index + i,
                free_first,
                amount,
                child_radix,
                next - 1,
                first,
            );
        }
        data[index].big_hint = data[index].big_hint.max(data[index + i].big_hint);
        count -= amount;
        free_first += amount;
        first += child_radix;
        i += next;
    }
}

fn range_allocated(
    data: &[Metadata],
    index: usize,
    mut first: u32,
    mut requested: u32,
    mut count: u32,
    radix: u32,
    skip: usize,
) -> bool {
    if radix == BITMAP_RADIX {
        return data[index].value & bitmap_mask(requested, count) == 0;
    }
    match data[index].value {
        0 => return true,
        value if value == radix => return false,
        _ => (),
    }
    let child_radix = radix / META_RADIX;
    let next = skip / META_RADIX as usize;
    let child = (requested - first) / child_radix;
    first += child * child_radix;
    let mut i = child as usize * next + 1;
    while count != 0 {
        let amount = count.min(first + child_radix - requested);
        if !range_allocated(
            data,
            index + i,
            first,
            requested,
            amount,
            child_radix,
            next - 1,
        ) {
            return false;
        }
        count -= amount;
        requested += amount;
        first += child_radix;
        i += next;
    }
    true
}

fn copy_free<S: AsRef<[Metadata]> + AsMut<[Metadata]>>(
    data: &[Metadata],
    index: usize,
    mut first: u32,
    radix: u32,
    skip: usize,
    dest: &mut Blist<S>,
    mut count: u32,
) {
    let value = data[index].value;
    if radix == BITMAP_RADIX {
        if value == u32::MAX {
            dest.free_known_allocated(first, count);
        } else if value != 0 {
            for bit in 0..count.min(BITMAP_RADIX) {
                if value & (1u32 << bit) != 0 {
                    dest.free_known_allocated(first + bit, 1);
                }
            }
        }
        return;
    }
    if value == 0 {
        return;
    }
    if value == radix {
        dest.free_known_allocated(first, count.min(radix));
        return;
    }
    let child_radix = radix / META_RADIX;
    let next = skip / META_RADIX as usize;
    for i in (1..=skip).step_by(next) {
        if count == 0 || data[index + i].big_hint == -1 {
            break;
        }
        let amount = count.min(child_radix);
        copy_free(data, index + i, first, child_radix, next - 1, dest, amount);
        count -= amount;
        first += child_radix;
    }
}

fn node_state(node: Metadata, radix: u32) -> NodeState {
    if node.big_hint == -1 {
        NodeState::Terminator
    } else if radix == BITMAP_RADIX {
        NodeState::Bitmap(node.value)
    } else if node.value == 0 {
        NodeState::AllAllocated
    } else if node.value == radix {
        NodeState::AllFree
    } else {
        NodeState::Branch {
            available: node.value,
        }
    }
}
fn walk(
    data: &[Metadata],
    index: usize,
    first: u32,
    radix: u32,
    skip: usize,
    depth: u32,
    visit: &mut impl FnMut(NodeView),
) {
    let state = node_state(data[index], radix);
    visit(NodeView {
        metadata_index: index,
        first_block: first,
        radix,
        depth,
        big_hint: data[index].big_hint,
        state,
    });
    if !matches!(state, NodeState::Branch { .. }) {
        return;
    }
    let child_radix = radix / META_RADIX;
    let next = skip / META_RADIX as usize;
    for (child, i) in (1..=skip).step_by(next).enumerate() {
        walk(
            data,
            index + i,
            first + child as u32 * child_radix,
            child_radix,
            next - 1,
            depth + 1,
            visit,
        );
        if data[index + i].big_hint == -1 {
            break;
        }
    }
}
fn format_tree(
    data: &[Metadata],
    index: usize,
    first: u32,
    radix: u32,
    skip: usize,
    indent: usize,
    writer: &mut impl fmt::Write,
) -> fmt::Result {
    let node = data[index];
    write!(writer, "{:indent$}({first:04x},{radix})", "")?;
    match node_state(node, radix) {
        NodeState::Bitmap(bits) => writeln!(writer, ": bitmap {bits:08x} big={}", node.big_hint),
        NodeState::AllAllocated => writer.write_str(" ALL ALLOCATED\n"),
        NodeState::AllFree => writer.write_str(" ALL FREE\n"),
        NodeState::Terminator => writer.write_str(": Terminator\n"),
        NodeState::Branch { available } => {
            writeln!(
                writer,
                ": subtree ({available}/{radix}) big={} {{",
                node.big_hint
            )?;
            let child_radix = radix / META_RADIX;
            let next = skip / META_RADIX as usize;
            for (child, i) in (1..=skip).step_by(next).enumerate() {
                format_tree(
                    data,
                    index + i,
                    first + child as u32 * child_radix,
                    child_radix,
                    next - 1,
                    indent + 4,
                    writer,
                )?;
                if data[index + i].big_hint == -1 {
                    break;
                }
            }
            writeln!(writer, "{:indent$}}}", "")
        }
    }
}
