use crate::{apply::Apply, instances::option::OptionK, invariant::Invariant};

pub trait OptionInvariantExt<T> {
    fn imap<B, F, G>(self, f: F, g: G) -> Option<B>
    where
        F: Fn(T) -> B,
        G: Fn(B) -> T;
}

impl<T> OptionInvariantExt<T> for Option<T> {
    fn imap<B, F, G>(self, f: F, g: G) -> Option<B>
    where
        F: Fn(T) -> B,
        G: Fn(B) -> T,
    {
        OptionK::imap(self, f, g)
    }
}

pub trait OptionApplyExt<T> {
    fn ap<B, F>(self, ff: Option<F>) -> Option<B>
    where
        F: Fn(T) -> B;
}

impl<T> OptionApplyExt<T> for Option<T> {
    fn ap<B, F>(self, ff: Option<F>) -> Option<B>
    where
        F: Fn(T) -> B,
    {
        OptionK::ap(ff, self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn option_apply() {
        let fa = Some(2);
        let ff = Some(|x: i32| x + 1);
        assert_eq!(Some(3), fa.ap(ff))
    }
}
