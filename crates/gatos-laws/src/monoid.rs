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
