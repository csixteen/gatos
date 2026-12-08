use crate::{apply::Apply, hkt::HKT, invariant_monoidal::InvariantMonoidal};

pub trait Applicative<'a>: HKT + Apply<'a> + InvariantMonoidal<'a> {
    /// `pure` lifts any value into the Applicative Functor.
    fn pure<A>(a: A) -> Self::Of<A>
    where
        A: 'a;

    fn unit() -> Self::Of<()> {
        Self::pure(())
    }

    /// Returns `f` if `cond` is `false`, otherwise unit (`()`) lifted.
    fn unless_a<A, F>(cond: bool, f: F) -> Self::Of<()>
    where
        Self: Sized,
        A: 'a,
        F: Fn() -> Self::Of<A>,
    {
        if cond {
            <Self as Applicative>::unit()
        } else {
            Self::void(f())
        }
    }

    /// Returns `f` if `cond` is `true`, otherwise unit (`()`) lifted.
    fn when_a<A, F>(cond: bool, f: F) -> Self::Of<()>
    where
        Self: Sized,
        A: 'a,
        F: Fn() -> Self::Of<A>,
    {
        if cond {
            Self::void(f())
        } else {
            <Self as Applicative>::unit()
        }
    }
}
