use crate::{hkt::HKT, invariant::Invariant};

pub trait Functor<'a>: HKT + Invariant<'a> {
    fn map<A, B, F>(fa: Self::Of<A>, f: F) -> Self::Of<B>
    where
        A: 'a,
        B: 'a,
        F: FnMut(A) -> B + 'a;

    fn imap<A, B, F, G>(fa: Self::Of<A>, f: F, _g: G) -> Self::Of<B>
    where
        Self: Sized,
        A: 'a,
        B: 'a,
        F: FnMut(A) -> B + 'a,
    {
        Self::map(fa, f)
    }

    /// Alias for [`Functor::map()`]
    fn fmap<A, B, F>(fa: Self::Of<A>, f: F) -> Self::Of<B>
    where
        Self: Sized,
        A: 'a,
        B: 'a,
        F: FnMut(A) -> B + 'a,
    {
        Self::map(fa, f)
    }

    /// Lift a function `f` to operator on Functors.
    fn lift<A, B, F>(f: F) -> impl FnOnce(Self::Of<A>) -> Self::Of<B>
    where
        Self: Sized,
        A: 'a,
        B: 'a,
        F: Fn(A) -> B + 'a,
    {
        move |fa| Self::fmap(fa, f)
    }

    /// Replaces the `A` value in `F[A]` with the supplied value.
    fn r#as<A, B>(fa: Self::Of<A>, b: B) -> Self::Of<B>
    where
        A: 'a,
        B: Clone + 'a,
        Self: Sized,
    {
        Self::map(fa, move |_| b.clone())
    }

    fn void<A>(fa: Self::Of<A>) -> Self::Of<()>
    where
        Self: Sized,
        A: 'a,
    {
        Self::r#as(fa, ())
    }
}
