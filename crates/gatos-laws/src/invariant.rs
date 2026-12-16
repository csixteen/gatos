use std::convert::identity;

use gatos_core::invariant::Invariant;

pub trait InvariantLaws<'a, S>
where
    S: Invariant<'a>,
{
    fn identity<A: 'a, EQ>(fa: S::Of<A>, eq: EQ)
    where
        S::Of<A>: Clone,
        EQ: Fn(&S::Of<A>, &S::Of<A>) -> bool,
    {
        let mapped = S::imap(fa.clone(), identity, identity);
        assert!(eq(&mapped, &fa));
    }
}

#[cfg(test)]
mod tests {
    use std::{collections::HashMap, hash::Hash};

    use gatos_core::instances::{map::HashMapK, option::OptionK, result::ResultK, vec::VecK};
    use proptest::{
        collection::{hash_map, vec},
        prelude::*,
        proptest,
    };

    use super::*;

    struct HashMapInvariantLaws;
    struct OptionInvariantLaws;
    struct ResultInvariantLaws;
    struct VecInvariantLaws;

    impl<'a, K> InvariantLaws<'a, HashMapK<K>> for HashMapInvariantLaws where K: Eq + Hash {}
    impl<'a> InvariantLaws<'a, OptionK> for OptionInvariantLaws {}
    impl<'a, T> InvariantLaws<'a, ResultK<T>> for ResultInvariantLaws {}
    impl<'a> InvariantLaws<'a, VecK> for VecInvariantLaws {}

    proptest! {
        #[test]
        fn hashmap_identity(a in hash_map(any::<i32>(), ".*", 0..10)) {
            HashMapInvariantLaws::identity(a, HashMap::<i32, String>::eq);
        }

        #[test]
        fn option_i32_identity(a in any::<Option<i32>>()) {
            OptionInvariantLaws::identity(a, Option::<i32>::eq);
        }

        #[test]
        fn result_i32_identity(a in any::<Result<i32, ()>>()) {
            ResultInvariantLaws::identity(a, Result::<i32, ()>::eq);
        }

        #[test]
        fn vec_i32_identity(a in vec(any::<i32>(), 0..10)) {
            VecInvariantLaws::identity(a, Vec::<i32>::eq);
        }
    }
}
