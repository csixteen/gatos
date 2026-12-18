use std::collections::VecDeque;

use gatos::{
    _do,
    core::{
        Traverse as _,
        witnesses::{ResultK, VecK},
    },
};

/// The `count` in `combinations_*(count, items)`.
pub const PICK: usize = 4;
/// The `items` in `combinations_*(count, items)`
pub const ITEMS: [usize; 16] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];
/// Number of inputs in each traversal benchmark.
pub const TRAVERSE_LEN: u32 = 4096;

/// Generates combinations of `count` distinct objects chosem from the N elements of a slice. For
/// the sake of simplicity, I'm forcing the elements of `items` to be `Copy`. The idea is to use
/// this function (and the other similar ones) to see the allocation overhead introduced by `gatos`.
///
/// ```
/// use gatos_bench::combinations_gatos;
///
/// assert_eq!(
///     combinations_gatos(2, &[10, 20, 30]),
///     vec![vec![10, 20], vec![10, 30], vec![20, 30]]
/// );
/// ```
pub fn combinations_gatos<T: Copy>(count: usize, items: &[T]) -> Vec<Vec<T>> {
    if count == 0 {
        return vec![vec![]];
    }

    if items.len() < count {
        return vec![];
    }

    _do! {
        VecK;
        index <- (0..=items.len() - count).collect::<Vec<_>>();
        tail <- combinations_gatos(count - 1, &items[index + 1..]);
        return ::std::iter::once(items[index]).chain(tail).collect();
    }
}

/// The Rust "native" version of `combinations`.
///
/// ```
/// use gatos_bench::combinations_native;
///
/// assert_eq!(
///     combinations_native(2, &[10, 20, 30]),
///     vec![vec![10, 20], vec![10, 30], vec![20, 30]],
/// );
/// assert!(combinations_native(3, &[10, 20]).is_empty());
/// ```
pub fn combinations_native<T: Copy>(count: usize, items: &[T]) -> Vec<Vec<T>> {
    fn recurse<T: Copy>(count: usize, items: &[T], path: &mut Vec<T>, output: &mut Vec<Vec<T>>) {
        if count == 0 {
            output.push(path.clone());
            return;
        }

        if items.len() < count {
            return;
        }

        for index in 0..=items.len() - count {
            path.push(items[index]);
            recurse(count - 1, &items[index + 1..], path, output);
            path.pop();
        }
    }

    let mut output = Vec::new();
    recurse(count, items, &mut Vec::with_capacity(count), &mut output);
    output
}

/// Another Rust "native" version of `combinations`, probably less efficient than the first one.
/// I am using `VecDeque` instead of `Vec` because I'm using `push_front`. If I had to use `insert`
/// on the head on `Vec` it would be `O(n)` operation.
///
/// ```
/// use gatos_bench::combinations2_native;
///
/// assert_eq!(
///     Vec::from(combinations2_native(2, &[10, 20, 30])),
///     vec![vec![10, 20], vec![10, 30], vec![20, 30]],
/// );
/// assert!(combinations2_native(3, &[10, 20]).is_empty());
/// ```
pub fn combinations2_native<T: Copy>(count: usize, items: &[T]) -> VecDeque<VecDeque<T>> {
    if count == 0 {
        return VecDeque::from([VecDeque::new()]);
    }

    if items.len() < count {
        return VecDeque::new();
    }

    match items {
        [head, tail @ ..] => {
            let mut with_head: VecDeque<VecDeque<_>> = combinations2_native(count - 1, tail)
                .into_iter()
                .map(|mut v| {
                    v.push_front(*head);
                    v
                })
                .collect();
            let mut without_head = combinations2_native(count, tail);
            with_head.append(&mut without_head);

            with_head
        }
        _ => VecDeque::new(),
    }
}

/// Builds the traversal input. With `fail_first` set, the first value is zero
/// so that [`checked_double`] fails immediately.
///
/// ```
/// use gatos_bench::{TRAVERSE_LEN, traverse_input};
///
/// let valid = traverse_input(false);
/// assert_eq!(valid.len(), TRAVERSE_LEN as usize);
/// assert_eq!(&valid[..3], &[1, 2, 3]);
/// assert_eq!(&traverse_input(true)[..3], &[0, 2, 3]);
/// ```
pub fn traverse_input(fail_first: bool) -> Vec<u32> {
    let mut values: Vec<_> = (1..=TRAVERSE_LEN).collect();
    if fail_first {
        values[0] = 0;
    }
    values
}

/// Doubles a positive value and returns an error for zero or overflow.
///
/// ```
/// use gatos_bench::checked_double;
///
/// assert_eq!(checked_double(21), Ok(42));
/// assert_eq!(checked_double(0), Err("zero"));
/// assert_eq!(checked_double(u32::MAX), Err("overflow"));
/// ```
pub fn checked_double(value: u32) -> Result<u32, &'static str> {
    if value == 0 {
        Err("zero")
    } else {
        value.checked_mul(2).ok_or("overflow")
    }
}

/// Applies a fallible callback with `VecK::traverse` and `ResultK`.
/// Success returns the transformed values in input order. On the reviewed
/// revision, the callback still runs for later inputs after the first error.
///
/// ```
/// use gatos_bench::{checked_double, traverse_gatos};
///
/// assert_eq!(traverse_gatos(vec![1, 3], checked_double), Ok(vec![2, 6]));
/// assert_eq!(traverse_gatos(vec![1, 0, 3], checked_double), Err("zero"));
/// ```
pub fn traverse_gatos(
    values: Vec<u32>,
    f: impl Fn(u32) -> Result<u32, &'static str>,
) -> Result<Vec<u32>, &'static str> {
    VecK::traverse::<_, _, _, ResultK<&str>>(values, f)
}

/// Applies a fallible callback with the standard library's `Result` collection.
/// The callback stops running at the first error.
///
/// ```
/// use gatos_bench::{checked_double, traverse_native};
///
/// assert_eq!(traverse_native(vec![1, 3], checked_double), Ok(vec![2, 6]));
/// assert_eq!(traverse_native(vec![1, 0, 3], checked_double), Err("zero"));
/// ```
pub fn traverse_native(
    values: Vec<u32>,
    f: impl Fn(u32) -> Result<u32, &'static str>,
) -> Result<Vec<u32>, &'static str> {
    values.into_iter().map(f).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn to_vec_nested<T: Copy>(source: VecDeque<VecDeque<T>>) -> Vec<Vec<T>> {
        source.into_iter().fold(Vec::new(), |mut acc, a| {
            acc.push(a.into());
            acc
        })
    }

    #[test]
    fn same_combinations_result() {
        assert_eq!(
            combinations_gatos(PICK, &ITEMS),
            combinations_native(PICK, &ITEMS),
        );
        assert_eq!(
            combinations_gatos(PICK, &ITEMS),
            to_vec_nested(combinations2_native(PICK, &ITEMS)),
        );
    }

    #[test]
    fn same_traverse_result() {
        for fail_first in [true, false] {
            let input = traverse_input(fail_first);
            assert_eq!(
                traverse_gatos(input.clone(), checked_double),
                traverse_native(input, checked_double),
            );
        }
    }
}
