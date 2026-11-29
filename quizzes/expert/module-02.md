# Expert Module 2 Quiz — Ownership and Errors

Answer closed-book, in writing.

## Questions

1. State the three ownership rules.
2. What happens when you pass a `String` to a function by value?
3. `Copy` vs `Clone` vs move: explain each.
4. State the two borrowing rules.
5. What does non-lexical lifetimes (NLL) change?
6. Why does `first_word(s: &str) -> &str` need no explicit lifetime, while `longest(x: &str, y: &str) -> &str` does?
7. What does `'static` mean? When is it a warning sign?
8. What does `?` do in a function returning `Result`?
9. When should you use `panic!` instead of returning `Result`?
10. Write a `ConfigError` enum with variants for a missing field, an invalid number, and an unknown key. Add a `Display` implementation or a `thiserror` derive.
11. Does this compile? Why or why not?

```rust
fn main() {
    let mut s = String::from("hello");
    let a = &s;
    let b = &mut s;
    println!("{a} {b}");
}
```

12. What is the difference between `Option<T>` and `Result<T, E>`?

## Answers and explanations

1. Each value has one owner. There is only one owner at a time. When the owner goes out of scope, the value is dropped.
2. Ownership moves to the function. The caller cannot use the original binding afterward unless the function returns it or the caller passes a reference or clone.
3. `Copy` is an implicit bitwise copy for simple types such as integers and `bool`. `Clone` is an explicit duplication, often of heap data. A move transfers ownership for non-`Copy` types and leaves the old binding unusable.
4. You can have many shared references (`&T`) or one mutable reference (`&mut T`), never both at the same time. References must always be valid.
5. A borrow ends at its last use, not at the end of the enclosing block. That allows a mutable borrow after a shared borrow is no longer used.
6. `first_word` returns a reference derived from its single input, so elision ties the output to that input. `longest` has two input references, so the compiler cannot know which one the output follows without an explicit `'a`.
7. `'static` means the reference is valid for the entire program. It is a warning sign when used to silence a borrow error, because it usually means the design is holding data longer than it should.
8. `?` returns early with the error if the value is `Err`, converting the error with `From` when needed. On `Ok`, it unwraps the value and continues.
9. Use `panic!` for bugs and states the program cannot recover from: a broken invariant, an impossible match arm, or a failed internal assumption. Expected input errors should be `Result`.
10. Example:

```rust
#[derive(Debug, thiserror::Error)]
enum ConfigError {
    #[error("missing field: {0}")]
    MissingField(String),
    #[error("invalid number for {field}: {value}")]
    InvalidNumber { field: String, value: String },
    #[error("unknown key: {0}")]
    UnknownKey(String),
}
```

11. No. `a` is a shared borrow and `b` is a mutable borrow of the same value. Both are used in the `println!`, so the borrows overlap. The fix is to end `a`'s use before creating `b`, or remove one of the borrows.
12. `Option<T>` represents absence and has no error detail. `Result<T, E>` represents success or failure and carries an error value the caller can inspect.
