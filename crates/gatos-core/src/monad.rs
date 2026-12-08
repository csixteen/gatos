use gatos_prim::either::Either::{Left, Right};

use crate::{
    alternative::Alternative, applicative::Applicative, flat_map::FlatMap, functor::Functor,
    hkt::HKT,
};

/// Monad allows composition of dependent effectful functions.
pub trait Monad<'a>: HKT + Applicative<'a> + FlatMap<'a> {
    fn map<A, B, F>(fa: Self::Of<A>, f: F) -> Self::Of<B>
    where
        Self: Sized,
        B: 'a,
        F: Fn(A) -> B,
    {
        Self::flat_map(fa, |a| Self::pure(f(a)))
    }

    /// Executes an action repeatedly as long as the given `bool` expression returns `true`.
    /// Collects the results into an arbitrary [`Alternative`] value, such as a `Vec`.
    fn while_m<A, F, G, P>(p: P, body: F) -> Self::Of<G::Of<A>>
    where
        A: 'a,
        F: Fn() -> Self::Of<A> + Clone + 'a,
        G: Alternative<'a>,
        Self::Of<A>: Clone,
        G::Of<A>: Clone + 'a,
        P: Fn() -> Self::Of<bool>,
    {
        Self::tail_rec_m(G::empty(), move |xs: G::Of<A>| {
            let xs_then = xs.clone();
            let xs_else = xs;
            let b = body.clone();

            Self::if_m(
                p(),
                move || {
                    let xs = xs_then.clone();
                    let b = b.clone();
                    <Self as Functor>::map(b(), move |bv| Left(G::append_k(xs.clone(), bv)))
                },
                move || Self::pure(Right(xs_else.clone())),
            )
        })
    }

    /// Executes an action repeatedly as long as the given `bool` expression returns `true`.
    /// Discards results.
    fn while_m_<A, F>(p: Self::Of<bool>, body: F) -> Self::Of<()>
    where
        Self: Sized,
        Self::Of<bool>: Clone,
        A: 'a,
        F: Fn() -> Self::Of<A>,
    {
        Self::tail_rec_m((), |_| {
            Self::if_m(
                p.clone(),
                || Self::r#as(body(), Left(())),
                || Self::pure(Right(())),
            )
        })
    }

    /// Executes an action repeatedly until `cond` returns `true`.
    /// Collects results into an arbitrary [`Alternative`], such as `Vec`.
    // NOTE: ugh, this looks ugly..
    fn until_m<A, G, P>(f: Self::Of<A>, cond: P) -> Self::Of<G::Of<A>>
    where
        Self::Of<A>: Clone + 'a,
        A: Clone + 'a,
        G: Alternative<'a>,
        G::Of<A>: Clone + 'a,
        P: Fn() -> Self::Of<bool> + Clone + 'a,
    {
        Self::flat_map(f.clone(), move |x| {
            let f = f.clone();
            let cond = cond.clone();

            <Self as Functor>::map(
                Self::while_m::<_, _, G, _>(
                    move || <Self as Functor>::map(cond(), |x| !x),
                    move || f.clone(),
                ),
                move |xs| G::prepend_k(x.clone(), xs),
            )
        })
    }
}
