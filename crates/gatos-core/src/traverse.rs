use std::convert::identity;

use crate::{
    applicative::Applicative, flat_map::FlatMap, foldable::Foldable, functor::Functor, hkt::HKT,
    unordered_foldable::UnorderedFoldable,
};

pub trait Traverse<'a>: HKT + Functor<'a> + Foldable + UnorderedFoldable {
    /// Given a function that returns a `G` effect, thread this effect through the
    /// running of this function on every value in `F`, returning an `F<B>` in `G`
    /// context.
    fn traverse<A, B, F, G>(fa: Self::Of<A>, f: F) -> G::Of<Self::Of<B>>
    where
        B: Clone + 'a,
        F: Fn(A) -> G::Of<B>,
        G: Applicative<'a>;

    /// Given a function which returns a `G` effect, thread this effect through the
    /// running of this function on every value in `F`, returning an `F<A>` in `G`
    /// context, ignoring the values returned by provided function.
    fn traverse_tap<A, B, F, G>(fa: Self::Of<A>, f: F) -> G::Of<Self::Of<A>>
    where
        Self: Sized,
        A: Clone + 'a,
        B: 'a,
        F: Fn(A) -> G::Of<B>,
        G: Applicative<'a>,
    {
        Self::traverse::<_, _, _, G>(fa, |a| {
            let original = a.clone();
            G::map(f(a), move |_| original.clone())
        })
    }

    /// A traverse followed by flattening the inner result.
    fn flat_traverse<A, B, F, G>(fa: Self::Of<A>, f: F) -> G::Of<Self::Of<B>>
    where
        Self: FlatMap<'a> + 'a,
        <Self as HKT>::Of<B>: Clone + 'a,
        <Self as HKT>::Of<Self::Of<B>>: 'a,
        B: 'a,
        F: Fn(A) -> G::Of<Self::Of<B>>,
        G: Applicative<'a>,
    {
        G::map(Self::traverse::<_, Self::Of<B>, _, G>(fa, f), Self::flatten)
    }

    /// Thread all the `G` effects through the `F` structure to invert the structure from
    /// `F<G<A>>` to `G<F<A>>`.
    fn sequence<A, G>(fga: Self::Of<G::Of<A>>) -> G::Of<Self::Of<A>>
    where
        A: Clone + 'a,
        G: Applicative<'a>,
    {
        Self::traverse::<G::Of<A>, A, _, G>(fga, identity)
    }
}
