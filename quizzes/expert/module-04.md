# Expert Module 4 Quiz — Traits, Modules, Tests, Docs

Answer closed-book, in writing.

## Questions

1. What is a trait, and how is it different from inheritance?
2. What is a default method on a trait?
3. What is an associated type? Give an example.
4. What makes a trait object-safe?
5. When do you choose `dyn Trait` over a generic parameter?
6. What is the difference between a module and a crate?
7. What does `pub` change? What is private by default?
8. Name the three test layers in Rust and where each lives.
9. What is a doc test, and why is it useful?
10. What does `cargo clippy -- -W clippy::pedantic` do? When is an `#[allow]` justified?
11. Write a `Plugin` trait with `name` and `run`, and a `Vec<Box<dyn Plugin>>` registry.
12. Why should a library crate avoid `String` errors in its public API?

## Answers and explanations

1. A trait describes shared behavior that a type can implement. It has no inheritance hierarchy and no shared state. Types opt in with `impl Trait for Type`.
2. A method with a body in the trait definition. Implementors get it for free unless they override it.
3. An associated type is a type chosen by the implementation of a trait, such as `Iterator::Item`. It keeps the trait generic without adding a type parameter to every use.
4. The trait must not require `Self: Sized` for its object-safe methods, must not have generic methods, and must not use `Self` in return positions that need a concrete type.
5. Use `dyn` for heterogeneous collections, runtime plugin selection, or a public API that should not expose the concrete type. Use generics when the type is known and you want monomorphized performance.
6. A module groups items inside a crate and controls visibility. A crate is a compilation unit: a library or a binary.
7. `pub` exposes an item outside its module. Items are private to their module by default.
8. Unit tests inside `#[cfg(test)] mod tests`, integration tests in `tests/`, and doc tests in `///` examples.
9. A doc test compiles and runs the example in a documentation comment. It keeps the docs honest and catches API drift.
10. It enables the pedantic lint group. An `#[allow]` is justified when the lint conflicts with a documented API requirement; add a comment explaining why.
11. Example:

```rust
trait Plugin {
    fn name(&self) -> &str;
    fn run(&self, input: &str) -> String;
}

let plugins: Vec<Box<dyn Plugin>> = vec![
    Box::new(Uppercase),
    Box::new(Reverser),
];
```

12. A `String` error erases structure. Callers cannot match on the cause, and the library cannot add variants without breaking assumptions. A typed error enum is part of the API contract.
