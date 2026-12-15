use crate::{group::Group, monoid::Monoid, semigroup::Semigroup};

// NOTE: fixed-width signed integers form a valid `Group` if they are also a
// `Semigroup` that uses `wrapping_add` as `combine()`. In that case, the `inverse()`
// must be `wrapping_neg`.

macro_rules! semigroup_impl {
    ($($type:ty),*) => {$(
        impl Semigroup for $type {
            fn combine(self, right: $type) -> $type {
                self.wrapping_add(right.into())
            }
        }
    )*};
}

semigroup_impl!(
    i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize
);

macro_rules! monoid_impl {
    ($($type:ty),*) => {$(
        impl Monoid for $type {
            fn empty() -> Self {
                <$type>::default()
            }
        }
    )*};
}

monoid_impl!(
    i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize
);

macro_rules! group_impl {
    ($($type:ty),*) => {$(
        impl Group for $type {
            fn inverse(self) -> Self {
                self.wrapping_neg()
            }
        }
    )*};
}

group_impl!(i8, i16, i32, i64, i128, isize);
