use std::num::NonZeroUsize;

use crate::{intercalate::Intercalate, reverse::Reverse};

/// A semigroup is a set with an associative operator that combines two elements from the set.
pub trait Semigroup: Sized {
    fn combine(self, right: Self) -> Self;

    fn combine_n(self, n: NonZeroUsize) -> Self
    where
        Self: Clone,
    {
        Self::repeated_combine_n(self, n)
    }

    fn combine_all_option(xs: impl Iterator<Item = Self>) -> Option<Self> {
        xs.reduce(Self::combine)
    }

    /// Between each pair of elements insert middle.
    // In Scala Cats, the method signature is as follows:
    // `def intercalate(middle: A): Semigroup[A]`
    //
    // In my case, a type `T` can only have one canonical implementation of `Semigroup`
    // (`impl Semigroup for T`), which means that returning a modified `Semigroup` requires
    // wrapping `T` in a newtype struct, for example. I decided to return `Intercalate`, which
    // implements `Semigroup` (Rust uses similar patterns, such as `Rev`).
    fn intercalate(self, middle: Self) -> Intercalate<Self> {
        Intercalate::new(self, middle)
    }

    fn repeated_combine_n(self, n: NonZeroUsize) -> Self
    where
        Self: Clone,
    {
        #[inline]
        fn _repeat<A>(a: A, k: usize, acc: A) -> A
        where
            A: Semigroup + Clone,
        {
            if k == 1 {
                A::combine(a, acc)
            } else {
                let x = if (k & 1) == 1 {
                    A::combine(a.clone(), acc)
                } else {
                    acc
                };

                _repeat(A::combine(a.clone(), a), k >> 1, x)
            }
        }

        if usize::from(n) == 1 {
            self
        } else {
            _repeat(self.clone(), usize::from(n).saturating_sub(1), self)
        }
    }

    fn reverse(self) -> Reverse<Self> {
        Reverse::new(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_intercalate() {
        // One of the reasons why `Semigroup[A].intercalate` exists in Cats is so we can pass the
        // modified `Semigroup` to `combineAll` or `foldMap`. Using `Intercalate<T>` that pattern
        // works "out of the box".
        let words = vec!["a".to_string(), "b".to_string(), "c".to_string()];
        let combined = Semigroup::combine_all_option(
            words
                .into_iter()
                .map(|x| Intercalate::new(x, ", ".to_string())),
        )
        .map(Intercalate::into_inner);

        assert_eq!(combined, Some("a, b, c".to_string()));
    }
}
