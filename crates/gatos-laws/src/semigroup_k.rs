use std::fmt::Debug;

use gatos_core::semigroup_k::SemigroupK;

pub trait SemigroupKLaws<S>
where
    S: SemigroupK,
{
    fn associativity<A>(a: S::Of<A>, b: S::Of<A>, c: S::Of<A>)
    where
        S::Of<A>: Clone + Debug + PartialEq,
    {
        let left_assoc = S::combine_k(S::combine_k(a.clone(), b.clone()), c.clone());
        let right_assoc = S::combine_k(a, S::combine_k(b, c));

        assert_eq!(left_assoc, right_assoc);
    }
}

#[cfg(test)]
mod tests {
    use gatos_core::instances::{option::OptionK, result::ResultK, vec::VecK};
    use proptest::{collection::vec, prelude::*, proptest};

    use super::*;

    struct OptionSemigroupKLaws;
    struct ResultSemigroupKLaws;
    struct VecSemigroupKLaws;

    impl SemigroupKLaws<OptionK> for OptionSemigroupKLaws {}
    impl<T> SemigroupKLaws<ResultK<T>> for ResultSemigroupKLaws {}
    impl SemigroupKLaws<VecK> for VecSemigroupKLaws {}

    proptest! {
        #[test]
        fn option_i32_associativity(
            a in any::<Option<i32>>(),
            b in any::<Option<i32>>(),
            c in any::<Option<i32>>(),
        ) {
            OptionSemigroupKLaws::associativity(a, b, c);
        }

        #[test]
        fn result_i32_associativity(
            a in any::<Result<i32, ()>>(),
            b in any::<Result<i32, ()>>(),
            c in any::<Result<i32, ()>>(),
        ) {
            ResultSemigroupKLaws::associativity(a, b, c);
        }

        #[test]
        fn vec_i32_associativity(
            a in vec(any::<i32>(), 0..100),
            b in vec(any::<i32>(), 0..100),
            c in vec(any::<i32>(), 0..100),
        ) {
            VecSemigroupKLaws::associativity(a, b, c);
        }
    }
}
