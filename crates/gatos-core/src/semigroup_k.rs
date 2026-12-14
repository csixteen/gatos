use std::num::NonZeroUsize;

use crate::hkt::HKT;

/// Similar to [`Semigroup`], with the difference that it operates on kinds,
/// i.e., on type constructors. It only operates on type constructors with one parameter
/// (the equivalent of Scala's `F[_]`). Because of that, we can find [`Semigroup`] implementation
/// for concret types, such as `i32`, but can only find [`SemigroupK`] implementation for
/// type constructors, such as `Option<T>`.
///
/// [`Semigroup`]: crate::kernel::semigroup::Semigroup
pub trait SemigroupK: HKT {
    /// Combines two `F[_]`.
    fn combine_k<A>(a: Self::Of<A>, b: Self::Of<A>) -> Self::Of<A>;

    fn combine_n_k<A>(a: Self::Of<A>, n: NonZeroUsize) -> Self::Of<A>
    where
        Self: Sized,
        Self::Of<A>: Clone,
    {
        Self::repeated_combine_n_k(a, n)
    }

    fn repeated_combine_n_k<A>(a: Self::Of<A>, n: NonZeroUsize) -> Self::Of<A>
    where
        Self: Sized,
        Self::Of<A>: Clone,
    {
        if usize::from(n) == 1_usize {
            a
        } else {
            _repeated::<A, Self>(a.clone(), usize::from(n).saturating_sub(1), a)
        }
    }

    fn combine_all_option_k<A>(xs: impl Iterator<Item = Self::Of<A>>) -> Option<Self::Of<A>> {
        xs.reduce(Self::combine_k)
    }
}

#[inline]
fn _repeated<A, T>(a: T::Of<A>, n: usize, acc: T::Of<A>) -> T::Of<A>
where
    T::Of<A>: Clone,
    T: SemigroupK + HKT,
{
    if n == 1 {
        T::combine_k(a, acc)
    } else {
        let x = if (n & 1) == 1 {
            T::combine_k(a.clone(), acc)
        } else {
            acc
        };
        _repeated::<A, T>(T::combine_k(a.clone(), a), n >> 1, x)
    }
}
