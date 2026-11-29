# Module 2 — Ownership and Errors

**Sessions 6–10.** Goal: understand the rule that makes Rust different, then use it to handle failure without exceptions.

This is the module where Java, Python, and TypeScript habits become actively misleading. Slow down. The compiler is not being pedantic; it is showing you where a value lives and who is allowed to touch it.

---

## Session 6 — Ownership, moves, `Copy`, `Clone`

**Recall (5 min):** What is the difference between `String` and `&str`? What does `s.len()` count?

**Theory (10 min):**

Ownership has three rules:

1. Each value has exactly one owner.
2. There is only one owner at a time.
3. When the owner goes out of scope, the value is dropped.

Passing a `String` to a function moves ownership. The caller cannot use the value afterward. Returning it moves ownership back.

`Copy` types are copied implicitly: integers, floats, `bool`, `char`, and tuples of `Copy` types. `Clone` is explicit: `s.clone()` duplicates heap data. Most types are moved by default.

`Drop` runs when the owner goes out of scope. You can implement `Drop` to observe it.

**Practice (25 min):**

Write a function that takes a `String`, returns it, and prints it. Call it and then try to use the original variable. Read the error. Fix it three ways: return the value, pass a reference, or clone.

Then write a struct with a `Drop` implementation and observe when it runs in nested blocks. Try moving a `String` into a tuple and then using the tuple.

Tested examples: `examples/src/w2.rs::my_func`, `move_then_clone`, `copy_semantics`, `tuple_with_string_moves`, `ownership_diagram`.

**Reflect (5 min):** Why is moving the default instead of copying? What does that buy Rust?

---

## Session 7 — Borrowing, `&` and `&mut`, NLL

**Recall (5 min):** State the three ownership rules. What happens when you pass a `String` to a function?

**Theory (10 min):**

Borrowing lets you use a value without taking ownership.

- `&T` is a shared reference. You can have many at once.
- `&mut T` is an exclusive reference. You can have one at a time.
- You cannot have a shared and a mutable reference to the same value at the same time.
- References must always be valid. They cannot outlive the value they point to.

Non-lexical lifetimes (NLL) mean a borrow ends at its last use, not at the end of the block. This lets you take a mutable borrow after a shared borrow is no longer used.

**Practice (25 min):**

Write a function `shout(s: &mut String)` that appends an exclamation mark. Call it twice. Then write a function that takes `&String` and one that takes `&str`; call both with a `String` and with a literal. Read the compiler's suggestion when the types do not match.

Create a shared borrow, then a mutable borrow, then use the shared borrow again. Read the error. Move the last use of the shared borrow earlier and watch the error disappear.

Tested examples: `examples/src/w2.rs::shout`, `nll_example`, `print_len`.

**Reflect (5 min):** In Java or Python, what would happen in the same situation? Why can Rust reject it at compile time?

---

## Session 8 — Lifetimes, slices, `'static`

**Recall (5 min):** State the two borrowing rules. What does NLL change?

**Theory (10 min):**

A lifetime is a name for how long a reference is valid. Most lifetimes are elided, so you do not write them. You need them when a function returns a reference derived from one of its inputs, or when a struct stores a reference.

```rust
fn first_word(s: &str) -> &str {
    s.split_whitespace().next().unwrap_or("")
}
```

The returned reference is tied to `s`. The compiler infers that. For two input references, you must say which one the output follows:

```rust
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() >= y.len() { x } else { y }
}
```

`'static` means the reference is valid for the whole program. String literals are `&'static str`. Do not reach for `'static` to silence an error; it usually means the design is wrong.

**Practice (25 min):**

Implement `first_word` and `longest`. Then write a struct that holds a `&str` and give it a lifetime parameter. Try removing the lifetime and read the error.

Slice a `String` with `&s[..]` and a `Vec<T>` with `&v[..]`. Write a function that takes `&[i32]` and returns the sum. Call it with a `Vec`, an array, and a slice.

Tested examples: `examples/src/w2.rs::first_word`, `longest`.

**Reflect (5 min):** Why can a function returning a reference need a lifetime annotation while one returning an owned `String` does not?

---

## Session 9 — `Result`, `Option`, `?`, custom errors

**Recall (5 min):** What does `'static` mean? When do you need a lifetime annotation on a struct?

**Theory (10 min):**

Rust has no exceptions. Failure is a value.

- `Option<T>` represents absence.
- `Result<T, E>` represents success or failure.
- `?` propagates an error, converting it with `From` when needed.
- `panic!` is for bugs and unrecoverable states, not expected input errors.
- `thiserror` derives `Error` implementations for library errors.
- `anyhow` is useful at application boundaries where you only need context, not a typed error.

A good error type tells the caller what happened and what they can do about it. A `String` error is easy but loses structure.

**Practice (25 min):**

Write `parse_num(s: &str) -> Result<i32, ParseIntError>`, then `add_parsed` that uses `?` twice. Write a `ConfigError` enum with variants for missing fields, invalid numbers, and unknown keys. Parse a small `key=value` config with `?`.

Then rewrite an `Option` match with `map`, `and_then`, and `unwrap_or`. Compare readability.

Tested examples: `examples/src/w4.rs::parse_num`, `add_parsed`, `ConfigError`, `parse_config`, `parse_option_match`, `parse_option_combinators`.

**Reflect (5 min):** When is `unwrap` acceptable? When does it hide a real error path?

---

## Session 10 — File-processing CLI; integration

**Recall (5 min):** What does `?` do? What is the difference between `panic!` and returning `Result`?

**Theory (10 min):**

A small CLI combines everything from this module: ownership of arguments, borrowed string slices, `Result` for I/O, a custom error enum, and `?` at every fallible step.

Keep `main` thin. Put logic in functions that return `Result`. Map errors to friendly messages at the boundary. Print to stderr for failures and exit with a nonzero status.

**Practice and checkpoint (25 min):**

Spend about 10 minutes building the smallest working vertical slice of this word-count CLI, then spend 15 minutes on [Quiz 2](../quizzes/expert/module-02.md). Mark unfinished CLI items and unanswered questions for spaced review.

1. Read a path from `std::env::args`.
2. Read the file with `std::fs::read_to_string`.
3. Count lines, words, and characters.
4. Return a `CliError` for missing arguments, I/O failures, and empty input.
5. Print a readable summary.
6. Write unit tests for `count_text` and an integration test using a temporary file.

Tested reference: `examples/src/w4.rs::CliError`, `WordCount`, `count_text`, `word_count_from_file`.

**Optional follow-up for a later recall block:**

1. Redo one case from the Session 7 borrowing exercise from memory.
2. Explain why `first_word` needs no explicit lifetime but `longest` does.

**Reflect (5 min):** Which borrow-checker error took the longest? Write the shortest decisive line and the fix in your error log. Fill in the Module 2 checkpoint in `progress.md`.
