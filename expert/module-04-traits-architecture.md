# Module 4 — Traits, Modules, Testing, Docs

**Sessions 16–20.** Goal: move from single-file exercises to code that other people can use, test, and read.

---

## Session 16 — Traits and default methods

**Recall (5 min):** What does a trait bound do? What is monomorphization?

**Theory (10 min):**

A trait describes shared behavior. It is closer to a Java interface or a TypeScript interface than to inheritance.

```rust
trait Area {
    fn area(&self) -> f64;

    fn describe(&self) -> String {
        format!("area = {:.2}", self.area())
    }
}
```

- Implement a trait with `impl Trait for Type`.
- Default methods reduce duplication.
- Associated types (`type Output;`) let a trait name a type chosen by the implementor.
- Blanket implementations apply a trait to every type that meets a bound.
- Traits can require other traits: `trait Shape: Area + Debug`.

**Practice (25 min):**

Define `Area` with `area` and a default `describe`. Implement it for `Circle` and `Square`. Write a generic `print_area<T: Area>(shape: &T)`. Add a `Perimeter` trait and a blanket helper that prints both.

Add an associated type to a `Converter` trait, then implement it for Celsius-to-Fahrenheit and kilometers-to-miles.

Tested examples: `examples/src/w6.rs::Area`, `Circle`, `Square`, `print_area`, `Perimeter`.

**Reflect (5 min):** Why is a default method useful? When does a default method hide a required behavior?

---

## Session 17 — Trait objects, `dyn`, object safety

**Recall (5 min):** What is an associated type? How does a blanket implementation work?

**Theory (10 min):**

Generics choose the concrete type at compile time. Trait objects choose it at runtime.

- `Box<dyn Area>` owns a value whose concrete type is erased.
- `&dyn Area` borrows one.
- A trait is object-safe when its methods do not use `Self` in ways that require a concrete type, and it has no generic methods.
- Use `dyn` when you need a heterogeneous collection or a plugin registry. Use generics when the type is known and performance matters.

**Practice (25 min):**

Build a plugin registry:

```rust
trait Plugin {
    fn name(&self) -> &str;
    fn run(&self, input: &str) -> String;
}
```

Implement `Uppercase`, `Reverser`, and `WordCount`. Store them as `Vec<Box<dyn Plugin>>`, run all of them, and print the results. Then try adding a generic method to `Plugin` and read the object-safety error.

Tested reference: `examples/src/w6.rs::Plugin`, `Uppercase`, `Reverser`, `WordCount`, `Registry`.

**Reflect (5 min):** When is `dyn Trait` the right choice, and when does it cost you more than a generic?

---

## Session 18 — Modules, crates, workspaces

**Recall (5 min):** What makes a trait object-safe? Why does `Box<dyn Trait>` need a heap allocation?

**Theory (10 min):**

- A module groups code and controls visibility. Items are private by default. `pub` exposes them.
- `mod` declares a module; `use` brings names into scope.
- A crate is a compilation unit: a library (`lib.rs`) or a binary (`main.rs`).
- A workspace groups several crates under one `Cargo.toml`.
- Dependencies belong in the crate that uses them, not the workspace root.
- Feature flags let callers opt into optional dependencies or behavior.

**Practice (25 min):**

Split your log analyzer into modules: `model`, `parse`, `stats`, and `error`. Make only the public API visible. Add a small binary crate that uses the library crate through its public API.

Then create a workspace with `crates/analyzer-core` and `apps/analyzer-cli`. Run `cargo test --workspace` and `cargo clippy --workspace --all-targets`.

**Reflect (5 min):** Why does a library crate make testing easier than putting everything in `main.rs`?

---

## Session 19 — Tests, docs, and pedantic clippy

**Recall (5 min):** What is the difference between a module and a crate? What does `pub` change?

**Theory (10 min):**

Rust has three test layers:

- Unit tests in `#[cfg(test)] mod tests` inside the module.
- Integration tests in `tests/`, which use the public API only.
- Doc tests in `///` examples, which compile and run.

Use `tempfile` for filesystem tests. Assert behavior, not implementation details. Test the error paths, not only the happy path.

Documentation comments (`///`) describe public items. `//!` documents the crate or module. `#![warn(missing_docs)]` makes gaps visible. `cargo doc --open` shows the result.

`cargo clippy -- -W clippy::pedantic` is strict. Fix the warnings or add a narrow, documented `#[allow]`.

**Practice (25 min):**

Add unit tests for validation, parsing, and aggregation. Add an integration test that uses the public API. Add a doc example to one public function. Run:

```bash
cargo test
cargo test --doc
cargo clippy --all-targets -- -W clippy::pedantic
cargo doc --open
```

Fix every warning. If a pedantic lint is wrong for your API, write down why before allowing it.

**Reflect (5 min):** Which test caught a bug you did not expect? Which public function still lacks a doc example?

---

## Session 20 — Library crate and CLI; integration

**Recall (5 min):** Name the three test layers. What does `#![warn(missing_docs)]` do?

**Theory (10 min):**

A good library has a small public surface, explicit errors, and docs that show usage. A good CLI has a thin `main`, friendly error messages, and a nonzero exit code on failure.

Keep the core independent of the CLI. The CLI parses arguments, calls the core, and formats output. That separation makes the core testable and reusable.

**Practice and checkpoint (25 min):**

Spend about 10 minutes building the smallest working vertical slice of this library plus CLI, then spend 15 minutes on [Quiz 4](../quizzes/expert/module-04.md). Mark unfinished items and unanswered questions for spaced review.

- `Config` struct with validation.
- `Error` enum with `thiserror`.
- One public function with a doc example.
- Unit tests, one integration test, and one doc test.
- CLI with `--help`, a required input, and readable errors.

Run the full verification set:

```bash
cargo fmt --check
cargo clippy --all-targets -- -W clippy::pedantic
cargo test --workspace
cargo doc --no-deps
```

Tested reference: `examples/src/w7.rs::Config`, `serialize_config`, `deserialize_config`, `convert_temperature`.

**Optional follow-up for a later recall block:**

1. Add one missing error-path test to your library.
2. Explain the difference between `dyn Trait` and a generic parameter to a friend.

**Reflect (5 min):** What part of your public API would you change if another person had to use it tomorrow? Fill in the Module 4 checkpoint in `progress.md`.
