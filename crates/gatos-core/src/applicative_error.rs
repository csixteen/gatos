use crate::{applicative::Applicative, flat_map::FlatMap};

/// An [`Applicative`] that also allows you to raise and/or handle an error value.
/// This type class allows one to abstract over error-handling applicatives.
pub trait ApplicativeError<'a, E>: Applicative<'a> {
    /// Lift an error into the `F` context.
    fn raise_error<A>(e: E) -> Self::Of<A>;

    /// Raises the error when `cond` is `true`, otherwise unit (`()`).
    fn raise_when<A>(cond: bool, e: E) -> Self::Of<()>
    where
        Self: Sized,
        A: 'a,
        E: Clone,
    {
        Self::when_a(cond, || Self::raise_error::<A>(e.clone()))
    }

    /// Raises the error when `cond` is `false`, otherwise unit (`()`).
    fn raise_unless<A>(cond: bool, e: E) -> Self::Of<()>
    where
        Self: Sized,
        A: 'a,
        E: Clone,
    {
        Self::unless_a(cond, || Self::raise_error::<A>(e.clone()))
    }

    /// Handle any error, potentially recovering from it, by mapping it to an `F<A>` value.
    fn handle_error_with<A, F>(fa: Self::Of<A>, f: F) -> Self::Of<A>
    where
        F: Fn(E) -> Self::Of<A>;

    fn handle_error<A, F>(fa: Self::Of<A>, f: F) -> Self::Of<A>
    where
        F: Fn(E) -> A,
        A: FlatMap<'a> + 'a,
    {
        Self::handle_error_with(fa, |e| Self::pure(f(e)))
    }
}
