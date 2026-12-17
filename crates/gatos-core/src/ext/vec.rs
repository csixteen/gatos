use gatos_kernel::commutative_monoid::CommutativeMonoid;

use crate::{
    applicative::Applicative, apply::Apply, invariant::Invariant, semigroupal::Semigroupal,
    traverse::Traverse, unordered_foldable::UnorderedFoldable, witnesses::vec::VecK,
};

pub trait VecInvariantExt<T> {
    fn imap<B, F, G>(self, f: F, g: G) -> Vec<B>
    where
        F: Fn(T) -> B,
        G: Fn(B) -> T;
}

impl<T> VecInvariantExt<T> for Vec<T> {
    fn imap<B, F, G>(self, f: F, g: G) -> Vec<B>
    where
        F: Fn(T) -> B,
        G: Fn(B) -> T,
    {
        VecK::imap(self, f, g)
    }
}

pub trait VecSemigroupalExt<T> {
    fn product<B: Clone>(self, fb: Vec<B>) -> Vec<(T, B)>;
}

impl<T: Clone> VecSemigroupalExt<T> for Vec<T> {
    fn product<B: Clone>(self, fb: Vec<B>) -> Vec<(T, B)> {
        <VecK as Semigroupal>::product(self, fb)
    }
}

pub trait VecApplyExt<T> {
    fn ap<B, F>(self, ff: Vec<F>) -> Vec<B>
    where
        F: FnMut(T) -> B;
}

impl<T: Clone> VecApplyExt<T> for Vec<T> {
    fn ap<B, F>(self, ff: Vec<F>) -> Vec<B>
    where
        F: FnMut(T) -> B,
    {
        VecK::ap(ff, self)
    }
}

pub trait VecApplicativeExt<T> {
    fn pure(t: T) -> Vec<T>;
}

impl<T> VecApplicativeExt<T> for Vec<T> {
    fn pure(t: T) -> Vec<T> {
        vec![t]
    }
}

pub trait VecUnorderedFoldableExt<T> {
    fn unordered_fold_map<A, B, F>(self, f: F) -> B
    where
        B: CommutativeMonoid,
        F: Fn(T) -> B;
}

impl<T> VecUnorderedFoldableExt<T> for Vec<T> {
    fn unordered_fold_map<A, B, F>(self, f: F) -> B
    where
        B: CommutativeMonoid,
        F: Fn(T) -> B,
    {
        VecK::unordered_fold_map(self, f)
    }
}

pub trait VecTraverseExt<T> {
    fn traverse<'a, B, F, G>(self, f: F) -> G::Of<Vec<B>>
    where
        B: Clone + 'a,
        F: Fn(T) -> G::Of<B>,
        G: Applicative<'a>;
}

impl<T> VecTraverseExt<T> for Vec<T> {
    fn traverse<'a, B, F, G>(self, f: F) -> G::Of<Vec<B>>
    where
        B: Clone + 'a,
        F: Fn(T) -> G::Of<B>,
        G: Applicative<'a>,
    {
        VecK::traverse::<T, B, F, G>(self, f)
    }
}
