//! Allocation-free kernel sorting and search, preserving XNU's algorithms.
//!
//! The sort is the pinned Bentley/McIlroy implementation, including its exact
//! median choices, equal-key partition swaps and insertion-sort fast paths. It
//! is **not stable**. Like the original, it recurses on the left partition and
//! iterates on the right; no worst-case stack or time bound is promised.
//!
//! Default builds contain no unsafe code, allocator, C implementation or OS
//! dependency. The optional `ffi` module supplies the original C entry points.
#![no_std]
#![cfg_attr(not(feature = "c-abi"), forbid(unsafe_code))]
#![deny(unsafe_op_in_unsafe_fn)]

use core::cmp::Ordering;

#[cfg(feature = "c-abi")]
pub mod ffi;

/// Invalid dimensions for a slice of fixed-width records.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RecordsError {
    /// Byte-record APIs require a positive record size, including for empty data.
    ZeroRecordSize,
    /// The entire byte slice must consist of complete records.
    PartialRecord,
}

fn record_count(len: usize, width: usize) -> Result<usize, RecordsError> {
    if width == 0 {
        Err(RecordsError::ZeroRecordSize)
    } else if !len.is_multiple_of(width) {
        Err(RecordsError::PartialRecord)
    } else {
        Ok(len / width)
    }
}

/// Sort values in place using XNU's comparator-call and partition order.
///
/// The comparator must define a total preorder for a sorted result. An
/// inconsistent comparator cannot cause invalid memory access in this safe API,
/// but its result is unspecified. On comparator panic, values remain a valid
/// permutation of the input. Elements may have destructors or be zero sized.
/// Equal elements need not retain their original order.
pub fn sort_by<T, F>(values: &mut [T], compare: F)
where
    F: FnMut(&T, &T) -> Ordering,
{
    let n = values.len();
    let mut records = Typed { values, compare };
    sort_range(&mut records, 0, n);
}

/// Sort `Ord` values in place with the same algorithm as [`sort_by`].
pub fn sort<T: Ord>(values: &mut [T]) {
    sort_by(values, T::cmp);
}

/// Sort an entire byte slice as equal-width records, without alignment demands.
///
/// Each comparator argument is exactly `record_size` bytes. Invalid dimensions
/// are rejected before any write or comparator invocation. Record bytes are
/// preserved; only their order changes. Like [`sort_by`], this is not stable.
pub fn sort_records_by<F>(
    records: &mut [u8],
    record_size: usize,
    compare: F,
) -> Result<(), RecordsError>
where
    F: FnMut(&[u8], &[u8]) -> Ordering,
{
    let n = record_count(records.len(), record_size)?;
    let mut records = Bytes {
        values: records,
        width: record_size,
        compare,
    };
    sort_range(&mut records, 0, n);
    Ok(())
}

/// Search sorted elements and return the exact index chosen by XNU `bsearch`.
///
/// `compare(key, element)` is **key-versus-element**, like C `bsearch`, not the
/// element-versus-key closure convention of Rust's slice `binary_search_by`.
/// It returns `Less` when the key precedes the element. The returned index for
/// duplicate keys is the first equal midpoint encountered, not a lower bound.
/// No sortedness check is performed; unsorted input has an unspecified result.
pub fn bsearch_by<K: ?Sized, T, F>(key: &K, values: &[T], mut compare: F) -> Option<usize>
where
    F: FnMut(&K, &T) -> Ordering,
{
    search_indices(values.len(), |index| compare(key, &values[index]))
}

/// Search `Ord` values using the pinned midpoint selection rules.
pub fn bsearch<T: Ord>(key: &T, values: &[T]) -> Option<usize> {
    bsearch_by(key, values, T::cmp)
}

/// Search fixed-width byte records; returns an element index, not a byte offset.
///
/// Comparator orientation and duplicate selection are as in [`bsearch_by`].
/// Invalid dimensions are rejected before invoking the comparator.
pub fn bsearch_records_by<F>(
    key: &[u8],
    records: &[u8],
    record_size: usize,
    mut compare: F,
) -> Result<Option<usize>, RecordsError>
where
    F: FnMut(&[u8], &[u8]) -> Ordering,
{
    let n = record_count(records.len(), record_size)?;
    Ok(search_indices(n, |index| {
        let offset = index * record_size;
        compare(key, &records[offset..offset + record_size])
    }))
}

pub(crate) fn search_indices<F>(mut remaining: usize, mut compare: F) -> Option<usize>
where
    F: FnMut(usize) -> Ordering,
{
    let mut base = 0;
    while remaining != 0 {
        let middle = base + (remaining >> 1);
        match compare(middle) {
            Ordering::Equal => return Some(middle),
            Ordering::Greater => {
                base = middle + 1;
                remaining -= 1;
            }
            Ordering::Less => {}
        }
        remaining >>= 1;
    }
    None
}

pub(crate) trait Records {
    fn compare(&mut self, a: usize, b: usize) -> Ordering;
    fn swap(&mut self, a: usize, b: usize);
}

struct Typed<'a, T, F> {
    values: &'a mut [T],
    compare: F,
}

impl<T, F: FnMut(&T, &T) -> Ordering> Records for Typed<'_, T, F> {
    fn compare(&mut self, a: usize, b: usize) -> Ordering {
        (self.compare)(&self.values[a], &self.values[b])
    }
    fn swap(&mut self, a: usize, b: usize) {
        self.values.swap(a, b);
    }
}

struct Bytes<'a, F> {
    values: &'a mut [u8],
    width: usize,
    compare: F,
}

impl<F: FnMut(&[u8], &[u8]) -> Ordering> Records for Bytes<'_, F> {
    fn compare(&mut self, a: usize, b: usize) -> Ordering {
        let a = a * self.width;
        let b = b * self.width;
        (self.compare)(
            &self.values[a..a + self.width],
            &self.values[b..b + self.width],
        )
    }
    fn swap(&mut self, a: usize, b: usize) {
        if a != b {
            let a = a * self.width;
            let b = b * self.width;
            for byte in 0..self.width {
                self.values.swap(a + byte, b + byte);
            }
        }
    }
}

// All indices are element indices, not byte offsets. This avoids the original
// signed-long pointer differences without changing comparisons or swaps.
fn median3<R: Records>(records: &mut R, a: usize, b: usize, c: usize) -> usize {
    if records.compare(a, b) == Ordering::Less {
        if records.compare(b, c) == Ordering::Less {
            b
        } else if records.compare(a, c) == Ordering::Less {
            c
        } else {
            a
        }
    } else if records.compare(b, c) == Ordering::Greater {
        b
    } else if records.compare(a, c) == Ordering::Less {
        a
    } else {
        c
    }
}

fn insertion<R: Records>(records: &mut R, base: usize, n: usize) {
    for pm in 1..n {
        let mut pl = pm;
        while pl > 0 && records.compare(base + pl - 1, base + pl) == Ordering::Greater {
            records.swap(base + pl, base + pl - 1);
            pl -= 1;
        }
    }
}

fn vector_swap<R: Records>(records: &mut R, a: usize, b: usize, n: usize) {
    for index in 0..n {
        records.swap(a + index, b + index);
    }
}

pub(crate) fn sort_range<R: Records>(records: &mut R, mut base: usize, mut n: usize) {
    loop {
        if n < 7 {
            insertion(records, base, n);
            return;
        }
        let mut pm = base + n / 2;
        if n > 7 {
            let mut pl = base;
            let mut pn = base + n - 1;
            if n > 40 {
                let d = n / 8;
                pl = median3(records, pl, pl + d, pl + 2 * d);
                pm = median3(records, pm - d, pm, pm + d);
                pn = median3(records, pn - 2 * d, pn - d, pn);
            }
            pm = median3(records, pl, pm, pn);
        }
        records.swap(base, pm);
        let (mut pa, mut pb, mut pc, mut pd) = (1, 1, n - 1, n - 1);
        let mut swapped = false;
        loop {
            while pb <= pc {
                let order = records.compare(base + pb, base);
                if order == Ordering::Greater {
                    break;
                }
                if order == Ordering::Equal {
                    swapped = true;
                    records.swap(base + pa, base + pb);
                    pa += 1;
                }
                pb += 1;
            }
            while pb <= pc {
                let order = records.compare(base + pc, base);
                if order == Ordering::Less {
                    break;
                }
                if order == Ordering::Equal {
                    swapped = true;
                    records.swap(base + pc, base + pd);
                    pd -= 1;
                }
                pc -= 1;
            }
            if pb > pc {
                break;
            }
            records.swap(base + pb, base + pc);
            swapped = true;
            pb += 1;
            pc -= 1;
        }
        if !swapped {
            insertion(records, base, n);
            return;
        }
        let r = core::cmp::min(pa, pb - pa);
        vector_swap(records, base, base + pb - r, r);
        let r = core::cmp::min(pd - pc, n - pd - 1);
        vector_swap(records, base + pb, base + n - r, r);
        let left = pb - pa;
        if left > 1 {
            sort_range(records, base, left);
        }
        let right = pd - pc;
        if right <= 1 {
            return;
        }
        base += n - right;
        n = right;
    }
}
