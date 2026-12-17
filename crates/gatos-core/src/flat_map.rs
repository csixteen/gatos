use std::convert::identity;

use gatos_prim::either::Either;

use crate::{apply::Apply, hkt::HKT};

pub trait FlatMap<'a>: HKT + Apply<'a> {
    fn flat_map<A, B, F>(fa: Self::Of<A>, f: F) -> Self::Of<B>
    where
        F: FnMut(A) -> Self::Of<B>;

    /// "flatten" a nested `F` of `F` structure into a single-layer `F` structure.
    fn flatten<A>(ffa: Self::Of<Self::Of<A>>) -> Self::Of<A> {
        Self::flat_map(ffa, identity)
    }

    fn map2<A, B, Z, F>(fa: Self::Of<A>, fb: Self::Of<B>, mut f: F) -> Self::Of<Z>
    where
        Self: Sized,
        A: Clone + 'a,
        B: Clone + 'a,
        Z: 'a,
        F: FnMut(A, B) -> Z + 'a,
        Self::Of<B>: Clone,
    {
        let pair = <Self as Apply>::product(fa, fb);
        Self::map(pair, move |(a, b)| f(a, b))
    }

    fn product_r<A, B>(fa: Self::Of<A>, fb: Self::Of<B>) -> Self::Of<B>
    where
        Self::Of<B>: Clone,
    {
        Self::flat_map(fa, |_| fb.clone())
    }

    fn product_l<A, B>(fa: Self::Of<A>, fb: Self::Of<B>) -> Self::Of<A>
    where
        Self: Sized,
        A: Clone + 'a,
        B: Clone + 'a,
        Self::Of<B>: Clone,
    {
        <Self as FlatMap>::map2(fa, fb, |a, _| a)
    }

    fn mproduct<A, B, F>(fa: Self::Of<A>, f: F) -> Self::Of<(A, B)>
    where
        A: Clone + 'a,
        B: 'a,
        F: Fn(A) -> Self::Of<B>,
    {
        Self::flat_map(fa, |a| Self::map(f(a.clone()), move |x| (a.clone(), x)))
    }

    /// `if` lifted into monad.
    fn if_m<B, F, E>(fa: Self::Of<bool>, if_true: F, if_false: E) -> Self::Of<B>
    where
        F: Fn() -> Self::Of<B>,
        E: Fn() -> Self::Of<B>,
    {
        Self::flat_map(fa, |a| if a { if_true() } else { if_false() })
    }

    fn tail_rec_m<A, B, F>(a: A, f: F) -> Self::Of<B>
    where
        F: FnMut(A) -> Self::Of<Either<A, B>>;
}
