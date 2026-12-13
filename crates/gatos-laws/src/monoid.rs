use std::fmt::Debug;

use gatos_kernel::monoid::Monoid;

pub trait MonoidLaws<S>
where
    S: Monoid + Clone + Debug + PartialEq,
{
    fn identity(a: S) {
        let left = a.clone().combine(S::empty());
        let right = S::empty().combine(a.clone());

        assert_eq!(left, right);
        assert_eq!(left, a);
    }
}

#[cfg(test)]
mod tests {
    use std::{collections::HashSet, hash::Hash};

    use proptest::{
        collection::{hash_set, vec},
        prelude::*,
        proptest,
    };

    use super::*;

    struct StringMonoidLaws;
    struct OptionMonoidLaws;
    struct ResultMonoidLaws;
    struct VecMonoidLaws;
    struct HashSetMonoidLaws;

    impl MonoidLaws<String> for StringMonoidLaws {}
    impl<T> MonoidLaws<Option<T>> for OptionMonoidLaws where T: Monoid + Clone + Debug + PartialEq {}
    impl<T, E> MonoidLaws<Result<T, E>> for ResultMonoidLaws
    where
        T: Monoid + Clone + Debug + PartialEq,
        E: Clone + Debug + PartialEq,
    {
    }
    impl<T> MonoidLaws<Vec<T>> for VecMonoidLaws where T: Monoid + Clone + Debug + PartialEq {}
    impl<T> MonoidLaws<HashSet<T>> for HashSetMonoidLaws where T: Monoid + Clone + Debug + Eq + Hash {}

    proptest! {
        #[test]
        fn string_identity(a in ".*") {
            StringMonoidLaws::identity(a);
        }

        #[test]
        fn option_i32_identity(a in any::<Option<i32>>()) {
            OptionMonoidLaws::identity(a);
        }

        #[test]
        fn result_i32_identity(a in any::<Result<i32, ()>>()) {
            ResultMonoidLaws::identity(a);
        }

        #[test]
        fn vec_i32_identity(a in vec(any::<i32>(), 0..100)) {
            VecMonoidLaws::identity(a);
        }

        #[test]
        fn hashset_i32_identity(a in hash_set(any::<i32>(), 0..100)) {
            HashSetMonoidLaws::identity(a);
        }
    }
}
