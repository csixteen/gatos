use crate::hkt::HKT;

/// "Type class" for functors that define `imap`, which transforms an `F[A]` into an `F[B]`,
/// given two transformations, one from `A` to `B` and another from `B` to `A`.
pub trait Invariant<'a>: HKT {
    /// Transforms `F<A>` into `F<B>` using an isomorphism, i.e., `f: A -> B and g: B -> A`
    fn imap<A, B, F, G>(fa: Self::Of<A>, f: F, g: G) -> Self::Of<B>
    where
        A: 'a,
        F: Fn(A) -> B + 'a,
        G: Fn(B) -> A + 'a;
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestContainerK;

    impl HKT for TestContainerK {
        type Of<A> = TestContainer<A>;
    }

    struct TestContainer<T>(T);

    impl<'a> Invariant<'a> for TestContainerK {
        fn imap<A, B, F, G>(fa: Self::Of<A>, f: F, _g: G) -> Self::Of<B>
        where
            F: Fn(A) -> B,
            G: Fn(B) -> A,
        {
            TestContainer(f(fa.0))
        }
    }

    #[test]
    fn test_container_invariant() {
        let original = TestContainer(5_i32);
        let transformed = TestContainerK::imap(
            original,
            |x| x.to_string(),
            |y| y.parse::<i32>().unwrap_or_default(),
        );
        assert_eq!(transformed.0, "5");
    }
}
