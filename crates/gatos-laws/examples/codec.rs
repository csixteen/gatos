use std::{marker::PhantomData, str::FromStr, sync::Arc};

use gatos_core::{hkt::HKT, invariant::Invariant};

// Trying to emulate the implementation of Invariant on types that are actually invariant,
// i.e., consume and produce `A`. This is the case for codecs, bidirectional parsers,
// endomorphisms (A -> A), etc.
#[derive(Clone)]
pub struct Codec<'a, A> {
    encode: Arc<dyn Fn(A) -> String + 'a>,
    #[allow(clippy::type_complexity)]
    decode: Arc<dyn Fn(&str) -> Option<A> + 'a>,
}

impl<'a, A> Codec<'a, A>
where
    A: ToString + FromStr + Copy + PartialEq,
{
    pub fn new() -> Codec<'a, A> {
        Codec {
            encode: Arc::new(|n: A| n.to_string()),
            decode: Arc::new(|s| s.parse::<A>().ok()),
        }
    }

    pub fn eq(left: &Codec<'a, A>, right: &Codec<'a, A>, values: &[A], inputs: &[String]) -> bool {
        values
            .iter()
            .all(|v| (left.encode)(*v) == (right.encode)(*v))
            && inputs.iter().all(|i| (left.decode)(i) == (right.decode)(i))
    }
}

impl<'a, A> Default for Codec<'a, A>
where
    A: ToString + FromStr + Copy + PartialEq,
{
    fn default() -> Self {
        Self::new()
    }
}

pub struct CodecK<'a>(PhantomData<&'a ()>);

impl<'a> HKT for CodecK<'a> {
    type Of<A> = Codec<'a, A>;
}

impl<'a> Invariant<'a> for CodecK<'a> {
    fn imap<A, B, F, G>(fa: Self::Of<A>, f: F, g: G) -> Self::Of<B>
    where
        A: 'a,
        F: Fn(A) -> B + 'a,
        G: Fn(B) -> A + 'a,
    {
        let encode = fa.encode;
        let decode = fa.decode;

        Codec {
            encode: Arc::new(move |b| encode(g(b))),
            decode: Arc::new(move |s| decode(s).map(&f)),
        }
    }
}

fn main() {
    assert_eq!(1, 2);
}

#[cfg(test)]
mod laws {
    use gatos_laws::invariant::InvariantLaws;
    use proptest::{prelude::*, proptest};

    use super::*;

    struct CodecInvariantLaws;

    impl<'a> InvariantLaws<'a, CodecK<'a>> for CodecInvariantLaws {}

    macro_rules! identity_laws {
        ( $( $test_name:ident => $strategy:expr ),+ $(,)* ) => {
            proptest! {
                $(
                    #[test]
                    fn $test_name((values, inputs) in $strategy) {
                        let a = Codec::<i32>::new();
                        CodecInvariantLaws::identity(a, |left, right| {
                            Codec::eq(left, right, &values, &inputs)
                        });
                    }
                )+
            }
        };
    }

    identity_laws!(
        codec_i32_identity => (
            prop::collection::vec(-10_000i32..10_000, 0..30),
            prop::collection::vec(any::<String>(), 0..30)
        )
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simple_codec_test() {
        // * decoding (`&str -> Option<A>`) is Covariant, i.e., it produces an `A`. In other words,
        // to get a `bool` out of a `String`, we first decode `i32` and then convert to `bool` using
        // `f`.
        // * encoding (`A -> String`) is Contravariant, i.e., it consumes `A`. In other words, in
        //   order to encode a `bool` into a `String`, we cannot pass the `bool` directly into
        //   `int_codec.encode` (it expects an `i32`). First, we need to convert `bool` into `i32`
        //   using `g`.
        let int_codec = Codec::<i32>::new();
        let bool_codec: Codec<'_, bool> =
            CodecK::imap(int_codec, |n| n != 0, |b| if b { 1 } else { 0 });

        assert_eq!((bool_codec.encode)(true), "1");
        assert_eq!((bool_codec.decode)("1"), Some(true));
        assert_eq!((bool_codec.decode)("5"), Some(true));
        assert_eq!((bool_codec.decode)("invalid"), None);
    }
}
