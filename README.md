# gatos

`gatos` (Portuguese for cats) is a toy library that provides functional programming abstractions and is heavily based on [Scala Cats](https://typelevel.org/cats/).

This is highly experimental, a little playground to learn more about Category Theory, GATs and abusing Rust. It's also work in progress, so use at your own peril. Better yet, you shouldn't be
using this at all, unless you don't have anything better to do. Right now the APIs and signatures are clunky and the code is inefficient. Check `gatos-bench` for a small tast of how bad it
is. Good (?) news is that I will be improving this, whenever I have the time or patience. Yes, yes, I know that there are other libraries out there that probably do a better job. Yes, yes, I know that
LLMs this and that.

## Progress

| Type Class | Implemented | Laws tested |
|------------|-------------|-------------|
| CommutativeMonoid | :white_check_mark: | :x: |
| CommutativeSemigroup | :white_check_mark: | :x: |
| Group | :white_check_mark: | :white_check_mark: |
| Invariant | :white_check_mark: | :white_check_mark: |
| InvariantSemigroupal | :white_check_mark: | :x: |
| Monoid | :white_check_mark: | :white_check_mark: |
| Semigroup | :white_check_mark: | :white_check_mark: |
| SemigroupK | :white_check_mark: | :white_check_mark: |
| Semigroupal | :white_check_mark: | :x: |
