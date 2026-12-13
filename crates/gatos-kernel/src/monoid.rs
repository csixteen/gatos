use std::num::NonZeroUsize;

use crate::semigroup::Semigroup;

/// A monoid extends a [`Semigroup`] with `empty`, which is the identity element for the associative
/// operator in the semigroup.
pub trait Monoid: Semigroup {
    fn empty() -> Self;

    fn combine_n(self, n: NonZeroUsize) -> Self
    where
        Self: Clone,
    {
        Self::repeated_combine_n(self, n)
    }

    fn combine_all(xs: impl Iterator<Item = Self>) -> Self {
        xs.fold(Self::empty(), Self::combine)
    }

    fn combine_all_option(xs: impl Iterator<Item = Self>) -> Option<Self> {
        // The implementation in Scala Cats checks whether the `IterableOnce` is empty. I can just
        // use `Iterator::reduce`, which does the same.
        xs.reduce(Self::combine)
    }
}
