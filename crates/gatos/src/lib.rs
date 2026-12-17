pub mod core {
    pub use gatos_core::{
        alternative::Alternative,
        applicative::Applicative,
        applicative_error::ApplicativeError,
        apply::Apply,
        bifoldable::Bifoldable,
        bifunctor::Bifunctor,
        flat_map::FlatMap,
        foldable::Foldable,
        functor::Functor,
        hkt::{HKT, HKT2},
        invariant::Invariant,
        invariant_monoidal::InvariantMonoidal,
        invariant_semigroupal::InvariantSemigroupal,
        monad::Monad,
        monoid_k::MonoidK,
        non_empty_alternative::NonEmptyAlternative,
        semigroup_k::SemigroupK,
        semigroupal::Semigroupal,
        traverse::Traverse,
        unordered_foldable::UnorderedFoldable,
    };

    pub mod ext {
        pub use gatos_core::ext::*;
    }

    pub mod witnesses {
        pub use gatos_core::witnesses::{
            future::{LocalBoxFuture, LocalFutureK},
            invariant_semigroupal,
            map::HashMapK,
            option::OptionK,
            result::{ResultK, ResultK2},
            set::HashSetK,
            vec::VecK,
        };
    }
}

pub mod kernel {
    pub use gatos_kernel::{
        band::Band, commutative_monoid::CommutativeMonoid,
        commutative_semigroup::CommutativeSemigroup, group::Group, intercalate::Intercalate,
        monoid::Monoid, reverse::Reverse, semigroup::Semigroup,
    };

    pub mod instances {
        pub use gatos_kernel::instances::{
            commutative_semigroup, intercalate, map, numbers, option, result, reverse, set, string,
            tuple, vec,
        };
    }
}

pub mod laws {
    pub use gatos_laws::{
        group::GroupLaws, invariant::InvariantLaws, monoid::MonoidLaws, semigroup::SemigroupLaws,
        semigroup_k::SemigroupKLaws,
    };
}

/// Sequences dependent computations using something similar to Haskell's `do` notation.
///
/// Start the block with a marker type such as [`OptionK`], [`ResultK<E>`], or [`VecK`],
/// followed by a semicolon. The marker identifies the "type constructor" used by the block.
/// For example, [`ResultK<E>`] represents the constructor that maps `A` to [`Result<A, E>`]
/// (`E` is fixed.
///
/// ## Haskell's `do` notation
///
/// The following is an attempt at drawing a parallel with Haskell (`rest` refers to the
/// remainder of the block)
///
/// | `_do!` form | Name | Haskell equivalent |
/// | --- | --- | --- |
/// | `binding <- action;` | Monadic bind | `action >>= \binding -> do { rest }` |
/// | `_ <- action;` | Bind with a wildcard | `action >>= \_ -> do { rest }` |
/// | `action;` | Sequencing | `action >>= do { rest }` |
/// | `let pattern = value;` | Local binding | `let pattern = value in do { rest }` |
/// | `return value;` | Lift a pure value | `pure value` (typically `return value`) |
/// | `action` | Final action | `do { action }` reduces to `action`. |
///
/// Both bind forms and sequencing use [`FlatMap::flat_map`]. The continuation receives a value
/// in the named bind and discards it in the other two forms.
///
/// ## Examples
///
/// ### Validate and parse a `Result`
///
/// ```
/// use gatos::{_do, core::witnesses::ResultK};
///
/// fn parse_port(line: &str) -> Result<u16, &'static str> {
///     _do! {
///         ResultK<&'static str>;
///         (key, value) <- line.split_once('=').ok_or("expected key=value");
///         _ <- (key.trim() == "port").then_some(()).ok_or("expected port key");
///         let value = value.trim();
///         port <- value.parse::<u16>().map_err(|_| "invalid port");
///         (port != 0).then_some(()).ok_or("port must be non zero");
///         return port;
///     }
/// }
///
/// assert_eq!(parse_port("port = 8080"), Ok(8080));
/// assert_eq!(parse_port("host = 8080"), Err("expected port key"));
/// assert_eq!(parse_port("port = 0"), Err("port must be non zero"));
/// ```
///
/// ### End with an existing `Option`
///
/// ```
/// use gatos::{_do, core::witnesses::OptionK};
///
/// fn first_word_len(line: Option<&str>) -> Option<usize> {
///     _do! {
///         OptionK;
///         text <- line;
///         let mut words = text.split_whitespace();
///         words.next().map(str::len)
///     }
/// }
///
/// assert_eq!(first_word_len(Some("hello world")), Some(5));
/// assert_eq!(first_word_len(Some("   ")), None);
/// assert_eq!(first_word_len(None), None);
/// ```
///
/// ### Branch over a `Vec`
///
/// ```
/// use gatos::{_do, core::witnesses::VecK};
///
/// let sums = _do! {
///     VecK;
///     x <- vec![1, 2];
///     y <- vec![10, 20];
///     return x + y;
/// };
///
/// assert_eq!(sums, vec![11, 21, 12, 22]);
/// ```
///
/// [`OptionK`]: crate::witnesses::option::OptionK
/// [`ResultK<E>`]: crate::witnesses::result::ResultK
/// [`VecK`]: crate::witnesses::vec::VecK
/// [`FlatMap::flat_map`]: crate::flat_map::FlatMap::flat_map
#[doc(inline)]
pub use gatos_core::_do;
