# Module 1 — Foundations

**Sessions 1–5.** Goal: get Cargo and the compiler loop working, then build enough syntax to model small data.

This module is mostly familiar ground. The new parts are immutability by default, expression-oriented code, two string types, and enums that carry data.

---

## Session 1 — Cargo, first program, compiler errors

**Recall (5 min):** Write three things you expect to be different from Java/Python/TypeScript, and three you expect to be the same. Keep the list for Session 5.

**Theory (10 min):**

Cargo is Rust's build system and package manager. It plays the role of Maven or Gradle in Java and npm in TypeScript.

- `cargo new NAME` creates `Cargo.toml` and `src/main.rs`.
- `cargo run` compiles and runs.
- `cargo build` compiles only.
- `cargo test` compiles and runs unit, integration, and doc tests.
- `cargo fmt` formats.
- `cargo clippy` lints.
- `Cargo.toml` holds dependencies. `cargo add serde` adds one.

The four facets of a language are syntax and semantics, paradigm, ecosystem, and tooling. Cargo is ecosystem. `fmt`, `clippy`, and rust-analyzer are tooling. Ownership is semantics. Expression-oriented code is paradigm.

**Practice (25 min):**

```bash
cargo new hello
cd hello
```

Change the message in `src/main.rs`, then run:

```bash
cargo run
cargo fmt
cargo clippy
cargo test
```

Break it on purpose: delete a semicolon and run `cargo run`. Read the whole error. Then remove a closing brace and read that error. Rust's diagnostics often name the fix.

**Reflect (5 min):** In `progress.md`, write which facet each command belongs to: syntax, paradigm, ecosystem, or tooling.

**Reference:** `examples/src/w1.rs` for the tested syntax examples used this week.

---

## Session 2 — Variables, mutability, shadowing, primitives

**Recall (5 min):** What does `cargo run` do? What files does `cargo new` create? Answer before looking.

**Theory (10 min):**

- `let` bindings are immutable by default. `let mut` makes them mutable. Rust makes you state intent.
- Shadowing is not mutation. `let x = 5; let x = x + 1;` creates a new binding that hides the old one.
- Primitives: `i8..i128`, `u8..u128`, `f32`, `f64`, `bool`, `char`.
- `char` is a Unicode scalar value and occupies four bytes.
- Integer literals infer `i32`; float literals infer `f64`. Annotate when the type matters: `let x: u64 = 5;`.
- Integer division truncates. `5 / 2` is `2`; `5.0 / 2.0` is `2.5`.

**Practice (25 min):**

Predict this output before running it:

```rust
fn main() {
    let x = 5;
    let x = x + 1;
    {
        let x = x * 2;
        println!("inner: {x}");
    }
    println!("outer: {x}");
}
```

Then write a Fahrenheit-to-Celsius converter with explicit types. Try `let f: f64 = 98.6;`. Compare integer and float division. Run `cargo clippy -- -W clippy::pedantic` and fix what it flags.

The tested version of the shadowing example is `examples/src/w1.rs::shadowing_example`. The converter is `fahrenheit_to_celsius`.

**Reflect (5 min):** Explain the difference between shadowing and mutation. Why is shadowing useful when transforming a value through several types?

---

## Session 3 — Control flow, expressions, functions

**Recall (5 min):** What type does `let x = 5;` infer? What is the difference between shadowing and mutation?

**Theory (10 min):**

Blocks are expressions. The last expression in a block is its value, so `if` can produce a value:

```rust
let grade = if score >= 90 { "A" } else { "B" };
```

There is no ternary operator because `if` already does the job.

- `loop`, `while`, and `for x in 0..10` cover iteration. Ranges are iterators.
- `break` and `continue` work as expected. `loop` can return a value with `break value;`.
- A function returns its last expression. `return` is for early exits.
- An `enum` lists variants that can carry different data. `Option<T>` is `Some(T)` or `None`.
- `match` handles enum variants and must cover every case. `if let` and `let ... else` handle one interesting variant.

**Practice (25 min):**

Port FizzBuzz twice. First with an `if` expression that assigns a `String`. Then with `match` on `(n % 3, n % 5)`:

```rust
fn fizzbuzz(n: u32) -> String {
    match (n % 3, n % 5) {
        (0, 0) => "FizzBuzz".to_string(),
        (0, _) => "Fizz".to_string(),
        (_, 0) => "Buzz".to_string(),
        _ => n.to_string(),
    }
}
```

Predict `fizzbuzz(15)` and `fizzbuzz(7)` before running. Then run `cargo clippy -- -W clippy::pedantic`.

Then match one `Option<u32>` with `match`, `if let`, and `let ... else`.

Tested references: `examples/src/w1.rs::fizzbuzz` and `examples/src/w3.rs::optional_described_three_ways`.

**Reflect (5 min):** Why does Rust use expressions instead of a ternary? How does that relate to exhaustive `match`?

---

## Session 4 — Strings, structs, and methods

**Recall (5 min):** Write a one-line `if` expression that assigns a value. What does "blocks are expressions" mean?

**Theory (10 min):**

Rust has two string types:

- `String` is owned, growable, and heap-allocated.
- `&str` is a borrowed view into a string, often into a `String` or the binary.

A string literal such as `"hello"` has type `&'static str`. It lives in the binary, not on the heap. Convert with `"hello".to_string()` or `String::from("hello")`.

- `format!("{} {}", a, b)` builds a new `String`.
- `+` on `String` takes a `&str` on the right.
- `s.len()` counts bytes. `s.chars().count()` counts Unicode scalar values.
- You cannot index a `String` with `s[0]`. The compiler explains why: UTF-8 characters have variable width.
- A `struct` groups fields that exist together. Methods live in an `impl` block; `&self` borrows and `&mut self` mutates.

**Practice (25 min):**

Define `Greeting { name: String }` with a `message(&self) -> String` method. Print the message's byte length and character count, and slice its first three characters. Try `s[0]` and read the error. Then try `&s[0..3]` on a string that contains a multi-byte character and read that error too.

Tested helpers: `examples/src/w1.rs::greet`, `byte_len`, `char_count`, and `string_plus_str`.

**Reflect (5 min):** Why is `"hello"` not already a `String`? Where does the literal live, and who owns it?

---

## Session 5 — Data-modeling integration

**Recall (5 min):** `String` vs `&str`: which owns its data? Which is a view? What does `s.len()` count?

**Theory (10 min):**

Choose a struct when all fields exist together. Choose an enum when a value is one of several variants. Put invariant-preserving behavior in methods, and use exhaustive `match` when every variant matters. This session combines the control-flow, string, struct, and enum tools from Sessions 3–4.

**Practice and checkpoint (25 min):**

Spend about 10 minutes building the smallest complete version of this model, then spend 15 minutes on [Quiz 1](../quizzes/expert/module-01.md). Mark unanswered questions for spaced review.

Build a small `Task` model:

```rust
enum Status {
    Todo,
    Doing,
    Done,
}

struct Task {
    title: String,
    status: Status,
    minutes: u32,
}

impl Task {
    fn is_finished(&self) -> bool {
        matches!(self.status, Status::Done)
    }
}
```

Then add a `describe(status: &Status) -> &'static str` function that uses `match`. Add a `Task::new` that rejects empty titles with `Option` or `Result`. Write three tests.

As an optional extension outside the 45-minute session, port one small program you already know: a score classifier, a tip calculator, or a unit converter. Use a struct for the input and an enum for the result. Run `cargo clippy -- -W clippy::pedantic`.

The tested models are in `examples/src/w3.rs`: `Book`, `Message`, `UserId`, `Ticket`.

**Optional follow-up for a later recall block:**

1. Redo one FizzBuzz case from memory.
2. Check your "3 differences / 3 similarities" list from Session 1.

**Reflect (5 min):** Which concept still feels like translation from Java/Python/TypeScript, and which one feels genuinely new? Fill in the Module 1 checkpoint in `progress.md`.
