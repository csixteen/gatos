use std::fmt::Debug;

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
}

#[cfg(test)]
mod tests {
    use paste::paste;
    use proptest::prelude::*;
    use proptest::proptest;

    use super::*;

    struct StringSemigroupLaws;
    struct OptionSemigroupLaws;

    impl SemigroupLaws<String> for StringSemigroupLaws {}
    impl<T> SemigroupLaws<Option<T>> for OptionSemigroupLaws where
        T: Semigroup + Debug + Clone + PartialEq
    {
    }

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
            StringSemigroupLaws::associativity(a, b, c);
        }

        #[test]
        fn option_i32_associativity(
            a in any::<Option<i32>>(),
            b in any::<Option<i32>>(),
            c in any::<Option<i32>>(),
        ) {
            OptionSemigroupLaws::associativity(a, b, c);
        }
    }
}
