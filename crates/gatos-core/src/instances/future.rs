use std::{marker::PhantomData, pin::Pin};

use crate::{
    applicative::Applicative, apply::Apply, functor::Functor, hkt::HKT, invariant::Invariant,
    invariant_monoidal::InvariantMonoidal, semigroupal::Semigroupal,
};

pub type LocalBoxFuture<'a, A> = Pin<Box<dyn Future<Output = A> + 'a>>;

/// For futures and closures that don't need to be [`Send`].
// For the time being, only futures that don't need to be shared between
// threads are supported. In order to support futures that are Send, I will
// probably have to implement "Send friendly" type classes alongside the original
// ones. The other solution would be to add the Send trait bounds to the existing
// type classes, which is not ideal.
#[derive(Default)]
pub struct LocalFutureK<'a>(PhantomData<&'a ()>);

impl<'a> LocalFutureK<'a> {
    pub fn boxed<A, Fut>(future: Fut) -> LocalBoxFuture<'a, A>
    where
        Fut: Future<Output = A> + 'a,
    {
        Box::pin(future)
    }
}

impl<'a> HKT for LocalFutureK<'a> {
    type Of<A> = LocalBoxFuture<'a, A>;
}

// A future is not really Invariant, as it can transform A into B, but not B back into A for a pending future.
// As such, we will treat it Covariant and ignore `g`.

impl<'a> Invariant<'a> for LocalFutureK<'a> {
    fn imap<A, B, F, G>(fa: Self::Of<A>, f: F, _g: G) -> Self::Of<B>
    where
        A: 'a,
        F: Fn(A) -> B + 'a,
        G: Fn(B) -> A + 'a,
    {
        Box::pin(async move { f(fa.await) })
    }
}

impl<'a> Functor<'a> for LocalFutureK<'a> {
    fn map<A, B, F>(fa: Self::Of<A>, mut f: F) -> Self::Of<B>
    where
        A: 'a,
        B: 'a,
        F: FnMut(A) -> B + 'a,
    {
        Box::pin(async move { f(fa.await) })
    }
}

impl<'a> Semigroupal<'a> for LocalFutureK<'a> {
    fn product<A, B>(fa: Self::Of<A>, fb: Self::Of<B>) -> Self::Of<(A, B)>
    where
        A: 'a,
        B: 'a,
    {
        Box::pin(async move { futures::join!(fa, fb) })
    }
}

impl<'a> InvariantMonoidal<'a> for LocalFutureK<'a> {
    fn unit() -> Self::Of<()> {
        Box::pin(async move {})
    }
}

impl<'a> Apply<'a> for LocalFutureK<'a> {
    fn ap<A, B, F>(ff: Self::Of<F>, fa: Self::Of<A>) -> Self::Of<B>
    where
        A: 'a,
        F: FnOnce(A) -> B + 'a,
    {
        Box::pin(async move {
            let (f, a) = futures::join!(ff, fa);
            f(a)
        })
    }
}

impl<'a> Applicative<'a> for LocalFutureK<'a> {
    fn pure<A>(a: A) -> Self::Of<A>
    where
        A: 'a,
    {
        Box::pin(async move { a })
    }
}
