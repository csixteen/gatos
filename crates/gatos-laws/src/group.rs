use std::fmt::Debug;

use gatos_kernel::group::Group;

pub trait GroupLaws<S>
where
    S: Group + Clone + Debug + PartialEq,
{
    fn inverse(a: S) {
        // Left inverse: `empty == combine(inverse(a), a)`
        let left_inv = a.clone().inverse().combine(a.clone());

        // Right inverse: `empty == combine(a, inverse(a))`
        let right_inv = a.clone().combine(a.inverse());

        assert_eq!(S::empty(), left_inv);
        assert_eq!(S::empty(), right_inv);
    }
}

#[cfg(test)]
mod tests {
    use paste::paste;
    use proptest::{prelude::*, proptest};

    use super::*;

    macro_rules! number_group_laws {
        ( $( $t:ident ),+ $(,)* ) => {
            $(
                paste! {
                    #[allow(non_camel_case_types)]
                    struct [<$t GroupLaws>];
                    impl GroupLaws<$t> for [<$t GroupLaws>] {}
                }
            )+

            paste! {
                proptest! {
                    $(
                        #[test]
                        fn [<$t _inverse>](a in any::<$t>()) {
                            [<$t GroupLaws>]::inverse(a,);
                        }
                    )+
                }
            }
        };
    }

    number_group_laws!(i8, i16, i32, i64, i128, isize);
}
