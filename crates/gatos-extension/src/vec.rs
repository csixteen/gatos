use gatos_core::{applicative::Applicative, instances::vec::VecK, traverse::Traverse};

// NOTE: this is just a little experiment to try and improve the ergonomics of the library.
// Without these extension traits, lots of turbo fishing and verbosity is needed to use the type classes.
// Instead, I can try and pass a "witness" (the effect constructor), for example `LocalFutureK`, so that
// Rust can infer `G` from the argument. See the tests module for an example.
pub trait VecTraverseWith<A> {
    fn traverse_with<'a, G, B, F>(self, _effect: G, f: F) -> G::Of<Vec<B>>
    where
        B: 'a,
        G: Applicative<'a>,
        F: Fn(A) -> G::Of<B>;
}

impl<A> VecTraverseWith<A> for Vec<A> {
    fn traverse_with<'a, G, B, F>(self, _effect: G, f: F) -> G::Of<Vec<B>>
    where
        B: 'a,
        G: Applicative<'a>,
        F: Fn(A) -> G::Of<B>,
    {
        <VecK as Traverse<'a>>::traverse::<A, B, F, G>(self, f)
    }
}

#[cfg(test)]
mod tests {
    use gatos_core::instances::future::LocalFutureK;

    use crate::vec::VecTraverseWith;

    #[tokio::test]
    async fn test_vec_traverse_with() {
        assert_eq!(
            vec![2, 4, 6],
            // LocalFutureK is the "witness".
            vec![1, 2, 3]
                .traverse_with(LocalFutureK::default(), |n| LocalFutureK::boxed(
                    async move { n * 2 }
                ))
                .await
        )
    }
}
