use crate::hkt::HKT;

pub trait Semigroupal<'a>: HKT {
    fn product<A, B>(fa: Self::Of<A>, fb: Self::Of<B>) -> Self::Of<(A, B)>
    where
        A: Clone + 'a,
        B: Clone + 'a;
}
