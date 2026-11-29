# Mastery Module 1 — Advanced Rust and API Design

**Five sessions.** Goal: make the type system and error model do more work so the runtime and the caller do less.

This module is the gate to graphics. A renderer is mostly a public API over buffers, coordinate types, and fallible operations. If those types are vague, the renderer becomes a pile of casts and `unwrap`s.

---

## Session 1 — Lifetimes, variance, and higher-ranked bounds

**Recall (5 min):** When does a struct need a lifetime parameter? What does `'static` mean?

**Theory (10 min):**

Lifetimes describe relationships, not durations. The compiler uses them to prove that a reference cannot outlive its data.

- **Variance** describes when a lifetime can be shortened. `&'long T` can be used as `&'short T`. `&mut T` is invariant in `T`.
- **Higher-ranked trait bounds** express "for any lifetime": `for<'a> Fn(&'a str)`.
- **`T: 'static` bounds** mean `T` contains no non-`'static` borrows. A type can still contain a borrow such as `&'static str`; the bound does not mean a particular value lives forever.
- **Trait object lifetimes** default in ways that surprise people. `Box<dyn Trait>` usually means `Box<dyn Trait + 'static>`.

Most application code should avoid explicit lifetimes. When you need them, name the relationship in a comment.

**Practice (25 min):**

1. Write a function that takes two references and returns the longer one. Add the lifetime annotation.
2. Write a struct that borrows a `&str` and a method that returns a sub-slice.
3. Write a function that accepts `for<'a> Fn(&'a str) -> usize`. Call it with a closure and a function pointer.
4. Try to store a borrowed value in a `Box<dyn Trait>` without a lifetime and read the error.

**Read:** `crates/coldfront-core/src/radar.rs` — `Raster` owns its pixels; `MapViewport` is `Copy`; `compose_viewport` borrows slices of optional tile buffers. Note where ownership is deliberate.

**Reflect (5 min):** Which lifetime annotations in your code express a real relationship, and which only silence the compiler?

---

## Session 2 — Generics, associated types, GATs

**Recall (5 min):** What is variance? What does `for<'a>` mean?

**Theory (10 min):**

- Generic parameters make a type or function work over many types.
- Associated types name a type chosen by the implementation: `Iterator::Item`.
- Generic associated types (GATs) allow an associated type to borrow from `self`: `type View<'a> where Self: 'a;`.
- Trait objects erase the concrete type. Generics monomorphize it.
- `impl Trait` in return position hides a concrete type but keeps it static.

GATs are useful for lending iterators, zero-copy views, and renderer abstractions that return a borrowed frame.

**Practice (25 min):**

1. Define a `FrameSource` trait with `type Frame<'a>` where the frame borrows from the source.
2. Implement it for a buffer that returns `&[u8]`.
3. Write a generic function that consumes any `FrameSource` and computes a checksum.
4. Try `Box<dyn FrameSource>` and read E0038: a trait with this GAT is not dyn-compatible. Then define an object-safe adapter such as `trait OwnedFrameSource { fn frame(&self) -> Vec<u8>; }` and compare its allocation and collection trade-offs with the generic version.

**Read:** `crates/coldfront-core/src/radar.rs` — `Raster`, `MapViewport`, and the `Option<Vec<u8>>` tile slices. Consider how you would model a borrowed tile view without copying.

**Reflect (5 min):** Where does an associated type make an API clearer than a generic parameter?

---

## Session 3 — Macros: declarative and derive

**Recall (5 min):** What is the difference between an associated type and a generic parameter? When is a GAT useful?

**Theory (10 min):**

Macros generate code at compile time. They are powerful and easy to abuse.

- `macro_rules!` matches syntax and expands it. Use it for small repetitive patterns, not for a second language.
- Derive macros implement traits from a struct or enum definition. `#[derive(Debug, Clone, Serialize)]` is the common case.
- Procedural macros run at compile time and can inspect tokens. They belong in a separate crate.
- A macro should make the call site clearer. If it hides control flow or error handling, write a function instead.

**Practice (25 min):**

1. Write a `macro_rules!` macro that builds a `HashMap` from key-value pairs.
2. Write a macro that asserts two values are within a tolerance.
3. Read the expansion with `cargo expand` if it is installed. Otherwise use `rustc -Zunpretty=expanded` on nightly, or inspect the generated docs.
4. Add `#[derive(Debug, Clone, PartialEq)]` to a struct and observe what becomes available.

Do not write a procedural macro in this session. Read one instead: the `thiserror` derive or a small derive crate.

**Reflect (5 min):** Which repeated pattern in your own code would a macro make clearer? Which one should stay a function?

---

## Session 4 — Error architecture and API boundaries

**Recall (5 min):** When should you write a macro instead of a function? What does a derive macro generate?

**Theory (10 min):**

Libraries and applications need different error strategies.

- A library exposes a typed error enum so callers can match on causes.
- An application can use `anyhow` or a top-level error type with context.
- `thiserror` derives `Display` and `Error` for library errors.
- `anyhow::Context` adds human-readable context without inventing a variant for every layer.
- Do not expose `std::io::Error` directly if the caller cannot act on it. Wrap it.
- Do not use `String` errors in a public library API. They erase structure.

A good error boundary answers: what failed, where, and what can the caller do next?

**Practice (25 min):**

1. Design a `RenderError` enum for a raster crate: invalid dimensions, buffer length mismatch, unsupported format, I/O.
2. Implement `Display` and `Error` with `thiserror`.
3. Add `From` conversions for the underlying errors.
4. Write a CLI layer that maps each variant to a user-facing message and exit code.
5. Add context with `anyhow` in the CLI only, not in the library.

**Read:** `crates/coldfront-core/src/error.rs` and the `Result` signatures in `radar.rs`. Note which errors are typed and which are converted at the boundary.

**Reflect (5 min):** Which error variant would a caller actually match on? Which one only exists to preserve a source error?

---

## Session 5 — API design, semver, features, docs

**Recall (5 min):** When should a library return a typed error instead of `anyhow::Error`? What does `?` do with `From`?

**Theory (10 min):**

An API is a contract. Design it for the caller, not for the implementation.

- Make invalid states unrepresentable with newtypes and enums.
- Take the least powerful type you need: `&str` over `&String`, `&[T]` over `&Vec<T>`.
- Return owned data when the caller needs to keep it; return borrows when the caller only reads.
- Use `#[must_use]` on values whose ignore is a bug.
- Semver: adding a variant to a public enum is breaking unless the enum is `#[non_exhaustive]`.
- Feature flags should be additive. A default feature set should build the common case.
- Documentation is part of the API. A doc example is a test.

**Practice (25 min):**

1. Review your Expert project's public API against the rules above. Change one signature to take `&str` instead of `&String`, or `&[T]` instead of `&Vec<T>`.
2. Add `#[non_exhaustive]` to a public error enum and explain the tradeoff.
3. Add a feature flag for an optional dependency. Verify `cargo check --no-default-features` and `cargo check --all-features`.
4. Run `cargo doc --no-deps` and read the crate as a new user.
5. Read the public surface of `coldfront-core/src/lib.rs`. List the types a renderer consumer needs and the ones that are internal.

**Checkpoint:** Take [Quiz M1](../quizzes/mastery/m01.md) closed-book. Write a one-page API review of `coldfront-core` in `progress.md`: what is clear, what leaks implementation detail, what you would change.

**Reflect (5 min):** Which API decision in Coldfront would you copy, and which would you avoid?
