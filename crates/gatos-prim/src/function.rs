pub fn tupled<A, B, C, F>(f: F) -> impl Fn((A, B)) -> C
where
    F: Fn(A, B) -> C,
{
    move |(a, b)| f(a, b)
}

/// compose1(g, f), or `g . f`, means "f, then g"
pub fn compose1<A, B, C, F, G>(g: G, f: F) -> impl Fn(A) -> C
where
    F: Fn(A) -> B,
    G: Fn(B) -> C,
{
    move |a| g(f(a))
}

/// `compose1` variant that accepts and returns `FnMut` closures instead.
pub fn compose1_mut<A, B, C, F, G>(mut g: G, mut f: F) -> impl FnMut(A) -> C
where
    F: FnMut(A) -> B,
    G: FnMut(B) -> C,
{
    move |a| g(f(a))
}

pub fn compose1_once<A, B, C, F, G>(g: G, f: F) -> impl FnOnce(A) -> C
where
    F: FnOnce(A) -> B,
    G: FnOnce(B) -> C,
{
    move |a| g(f(a))
}

/// and_then1(f, g) means "f, then g"
pub fn and_then1<A, B, C, F, G>(f: F, g: G) -> impl Fn(A) -> C
where
    F: Fn(A) -> B,
    G: Fn(B) -> C,
{
    move |a| g(f(a))
}

pub fn and_then1_mut<A, B, C, F, G>(mut f: F, mut g: G) -> impl FnMut(A) -> C
where
    F: FnMut(A) -> B,
    G: FnMut(B) -> C,
{
    move |a| g(f(a))
}

pub fn and_then1_once<A, B, C, F, G>(f: F, g: G) -> impl FnOnce(A) -> C
where
    F: FnOnce(A) -> B,
    G: FnOnce(B) -> C,
{
    move |a| g(f(a))
}

// These extension traits are just a silly exercise, and the free functions `compose1` and
// `and_then1` should be preferred. The extension trait has several drawbacks:
// * Each composition allocates a box, and calling the result uses dynamic dispatch, which is less
//   efficient than returning the concrete closure type.
// * The blanket implementation may be too broad, as it will apply to every `Fn` type. Adding other
//   `Compose1` implementation for overlapping function signatures may be difficult if not impossible
//   (coherence rules).
pub mod ext {
    pub trait TupledFunction2<A, B, C>
    where
        Self: Fn(A, B) -> C + Sized,
    {
        fn tupled(self) -> impl Fn((A, B)) -> C {
            super::tupled(self)
        }
    }

    impl<A, B, C, F> TupledFunction2<A, B, C> for F where F: Fn(A, B) -> C {}

    pub trait Compose1<'a, A, B, C, F> {
        type Output;

        fn compose(self, f: F) -> Self::Output;
    }

    impl<'a, A, B, C, F, G> Compose1<'a, A, B, C, F> for G
    where
        F: Fn(A) -> B + 'a,
        G: Fn(B) -> C + 'a,
        A: 'a,
        B: 'a,
        C: 'a,
    {
        type Output = Box<dyn Fn(A) -> C + 'a>;

        fn compose(self, f: F) -> Self::Output {
            Box::new(super::compose1(self, f))
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::function::and_then1_mut;

    use super::ext::*;

    #[test]
    fn test_compose1_non_static() {
        let factor = 3;
        let mul = |n: i32| n * factor;
        let to_string = |n: i32| n.to_string();
        let composed = to_string.compose(mul);

        assert_eq!(composed(14), "42");
    }

    #[test]
    fn test_and_then1_stateful() {
        let mut count = 0;

        let mut increment_and_print = and_then1_mut(
            move |n: i32| {
                count += 1;
                n + count
            },
            |n| format!("value: {n}"),
        );

        assert_eq!(increment_and_print(10), "value: 11");
        assert_eq!(increment_and_print(10), "value: 12");
    }
}
