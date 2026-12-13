use std::{fmt::Debug, num::NonZeroUsize};

use gatos_kernel::semigroup::Semigroup;

pub trait SemigroupLaws<S>
where
    S: Semigroup + Clone + PartialEq + Debug,
{
    fn associativity(a: S, b: S, c: S) {
        let left = a.clone().combine(b.clone()).combine(c.clone());
        let right = a.combine(b.combine(c));

        assert_eq!(left, right);
    }

    fn repeat_1(a: S) {
        let res = S::combine_n(
            a.clone(),
            NonZeroUsize::try_from(1).expect("valid non-zero usize"),
        );
        assert_eq!(a, res);
    }

    fn repeat_2(a: S) {
        let res1 = S::combine_n(
            a.clone(),
            NonZeroUsize::try_from(2).expect("valid non-zero usize"),
        );
        let res2 = S::combine(a.clone(), a.clone());
        assert_eq!(res1, res2);
    }
}

// THOUGHT: maybe?
// #[derive(SemigroupLaws(String))]
// struct StringSemigroupLaws;
//
// or
//
// #[derive(SemigroupLaws)]
// struct StringSemigroupLaws(String);
//
// #[derive(SemigroupLaws)]
// #[law(T in [i8, i16, i32])]
// struct OptionSemigroupLaws<T>(Option<T>);
//
// #[derive(SemigroupLaws)]
// #[law(
//     T in [i8, i16, i32],
//     E = (),
// )]
// struct ResultSemigroupLaws<T, E>(Result<T, E>);

#[cfg(test)]
mod tests {
    use std::{collections::HashSet, hash::Hash};

    use paste::paste;
    use proptest::{
        collection::{hash_set, vec},
        prelude::*,
        proptest,
    };

    use super::*;

    struct StringSemigroupLaws;
    struct OptionSemigroupLaws;
    struct ResultSemigroupLaws;
    struct VecSemigroupLaws;
    struct HashSetSemigroupLaws;

    impl SemigroupLaws<String> for StringSemigroupLaws {}
    impl<T> SemigroupLaws<Option<T>> for OptionSemigroupLaws where
        T: Semigroup + Debug + Clone + PartialEq
    {
    }
    impl<T, E> SemigroupLaws<Result<T, E>> for ResultSemigroupLaws
    where
        T: Semigroup + Debug + Clone + PartialEq,
        E: Clone + Debug + PartialEq,
    {
    }
    impl<T> SemigroupLaws<Vec<T>> for VecSemigroupLaws where T: Debug + Clone + PartialEq {}
    impl<T> SemigroupLaws<HashSet<T>> for HashSetSemigroupLaws where T: Debug + Clone + Eq + Hash {}

    macro_rules! number_semigroup_laws {
        ( $( $t:ident ),+ $(,)* ) => {
            $(
                paste! {
                    #[allow(non_camel_case_types)]
                    struct [<$t SemigroupLaws>];
                    impl SemigroupLaws<$t> for [<$t SemigroupLaws>] {}
                }
            )+

            paste! {
                proptest! {
                    $(
                        #[test]
                        fn [<$t _associativity>](a in any::<$t>(), b in any::<$t>(), c in any::<$t>()) {
                            [<$t SemigroupLaws>]::associativity(a, b, c);
                        }
                    )+
                }
            }
        };
    }

    // NOTE: f32 and f64 with ordinary addition are not Semigroups, because addition is not
    // associative after rounding.
    number_semigroup_laws!(
        i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize,
    );

    proptest! {
        #[test]
        fn string_associativity(a in ".*", b in ".*", c in ".*") {
            StringSemigroupLaws::associativity(a.clone(), b, c);
            StringSemigroupLaws::repeat_1(a.clone());
            StringSemigroupLaws::repeat_2(a);
        }

        #[test]
        fn option_i32_associativity(
            a in any::<Option<i32>>(),
            b in any::<Option<i32>>(),
            c in any::<Option<i32>>(),
        ) {
            OptionSemigroupLaws::associativity(a, b, c);
            OptionSemigroupLaws::repeat_1(a);
            OptionSemigroupLaws::repeat_2(a);
        }

        #[test]
        fn result_i32_associativity(
            a in any::<Result<i32, ()>>(),
            b in any::<Result<i32, ()>>(),
            c in any::<Result<i32, ()>>(),
        ) {
            ResultSemigroupLaws::associativity(a, b, c);
            ResultSemigroupLaws::repeat_1(a);
            ResultSemigroupLaws::repeat_2(a);
        }

        #[test]
        fn vec_i32_associativity(
            xs in vec(any::<i32>(), 0..100),
            ys in vec(any::<i32>(), 0..100),
            ws in vec(any::<i32>(), 0..100),
        ) {
            VecSemigroupLaws::associativity(xs.clone(), ys, ws);
            VecSemigroupLaws::repeat_1(xs.clone());
            VecSemigroupLaws::repeat_2(xs);
        }

        #[test]
        fn set_i32_associativity(
            xs in hash_set(any::<i32>(), 0..100),
            ys in hash_set(any::<i32>(), 0..100),
            ws in hash_set(any::<i32>(), 0..100),
        ) {
            HashSetSemigroupLaws::associativity(xs, ys, ws);
        }
    }
}
