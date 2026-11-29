# Expert Module 1 Quiz — Foundations

Answer closed-book, in writing. Then check the answers and mark every miss.

## Questions

1. What are the four facets of learning a programming language?
2. What does `cargo run` do, and how does it differ from `cargo build`?
3. What is the difference between shadowing and mutation?
4. What type does `let x = 5;` infer? What about `let x = 5.0;`?
5. Why does Rust not have a ternary operator?
6. What does `5 / 2` evaluate to? What about `5.0 / 2.0`?
7. `String` vs `&str`: which owns its data, and where does a string literal live?
8. What does `s.len()` count on a `String`? How do you count characters?
9. Predict the output:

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

10. Write an enum `Status` with `Todo`, `Doing`, and `Done`, and a function that returns a `&'static str` for each variant. Use `match`.

11. Does this compile? Why or why not?

```rust
let s = String::from("hello");
let first = s[0];
```

12. What does `Option<T>` represent, and what are its two variants?

## Answers and explanations

1. Syntax and semantics, paradigm, artifact ecosystem (build/run/packages), and tooling. Confusing them causes you to debug code when the problem is the toolchain.
2. `cargo run` compiles and runs. `cargo build` compiles only. `cargo run` is the fast feedback loop during exercises.
3. Shadowing creates a new binding with the same name and hides the old one. Mutation changes the existing value and requires `let mut`. Shadowing can change the type; mutation cannot.
4. `i32` and `f64`. These are the defaults when no other constraint forces a type.
5. `if` is an expression and produces a value, so a separate ternary operator would duplicate the same idea.
6. `2` and `2.5`. Integer division truncates toward zero; float division keeps the fraction.
7. `String` owns a heap buffer. `&str` borrows a sequence of UTF-8 bytes. A literal like `"hello"` is a `&'static str` baked into the binary.
8. `s.len()` counts bytes. `s.chars().count()` counts Unicode scalar values. They differ for non-ASCII text.
9. `inner: 12` then `outer: 6`. The inner block shadows `x` with `6 * 2`; the outer binding remains `6`.
10. Example:

```rust
enum Status {
    Todo,
    Doing,
    Done,
}

fn label(status: &Status) -> &'static str {
    match status {
        Status::Todo => "todo",
        Status::Doing => "doing",
        Status::Done => "done",
    }
}
```

11. No. `String` cannot be indexed by an integer because UTF-8 characters have variable width. Use `s.chars().next()` or a byte slice with an explicit range, and handle the character-boundary error.
12. `Option<T>` represents a value that may be absent. Its variants are `Some(T)` and `None`.
