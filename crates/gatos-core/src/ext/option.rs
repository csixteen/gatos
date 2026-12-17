use gatos_kernel::commutative_monoid::CommutativeMonoid;

use crate::{
    applicative::Applicative, apply::Apply, invariant::Invariant,
    unordered_foldable::UnorderedFoldable, witnesses::option::OptionK,
};

pub trait OptionInvariantExt<T> {
    fn imap<B, F, G>(self, f: F, g: G) -> Option<B>
    where
        F: Fn(T) -> B,
        G: Fn(B) -> T;
}

impl<T> OptionInvariantExt<T> for Option<T> {
    fn imap<B, F, G>(self, f: F, g: G) -> Option<B>
    where
        F: Fn(T) -> B,
        G: Fn(B) -> T,
    {
        OptionK::imap(self, f, g)
    }
}

pub trait OptionApplyExt<T> {
    fn ap<B, F>(self, ff: Option<F>) -> Option<B>
    where
        F: Fn(T) -> B;
}

impl<T: Clone> OptionApplyExt<T> for Option<T> {
    fn ap<B, F>(self, ff: Option<F>) -> Option<B>
    where
        F: Fn(T) -> B,
    {
        OptionK::ap(ff, self)
    }
}

pub trait OptionApplicativeExt<T> {
    fn pure(t: T) -> Option<T>;
}

impl<T> OptionApplicativeExt<T> for Option<T> {
    fn pure(t: T) -> Option<T> {
        OptionK::pure(t)
    }
}

pub trait OptionUnorderedFoldableExt<T> {
    fn unordered_fold_map<B, F>(self, f: F) -> B
    where
        B: CommutativeMonoid,
        F: Fn(T) -> B;
}

impl<T> OptionUnorderedFoldableExt<T> for Option<T> {
    fn unordered_fold_map<B, F>(self, f: F) -> B
    where
        B: CommutativeMonoid,
        F: Fn(T) -> B,
    {
        OptionK::unordered_fold_map(self, f)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn option_apply() {
        let fa = Option::<i32>::pure(2);
        let ff = Some(|x: i32| x + 1);
        assert_eq!(Some(3), fa.ap(ff))
    }
}
