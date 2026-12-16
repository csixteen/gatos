#[macro_export]
macro_rules! _do {
    ( $family:ty; return $value:expr; ) => {
        <$family as $crate::applicative::Applicative<'_>>::pure($value)
    };

    ( $family:ty; let $pattern:pat = $value:expr; $($rest:tt)+ ) => {{
        let $pattern = $value;
        $crate::_do!($family; $($rest)+)
    }};

    ( $family:ty; $binding:tt <- $effect:expr; $($rest:tt)+ ) => {
        <$family as $crate::flat_map::FlatMap<'_>>::flat_map($effect, |$binding| {
            $crate::_do!($family; $($rest)+)
        })
    };

    ( $family:ty; $effect:expr; $($rest:tt)+ ) => {
        $crate::_do!($family; _ <- $effect; $($rest)+)
    };

    ( $family:ty; $effect:expr ) => {
        $effect
    }
}
