# Module 3 — Collections, Iterators, Closures, Generics

**Sessions 11–15.** Goal: process data the idiomatic Rust way. By the end you should reach for an iterator chain before a manual index loop.

---

## Session 11 — `Vec`, `HashMap`, `entry`

**Recall (5 min):** What does `?` do? When should a function return `Result` instead of panicking?

**Theory (10 min):**

- `Vec<T>` owns a contiguous, growable array. `push`, `pop`, `len`, indexing, and iteration are the core operations.
- Indexing with `v[i]` panics on an out-of-bounds index. `v.get(i)` returns `Option<&T>`.
- `HashMap<K, V>` stores key-value pairs. It needs a hashable key.
- The `entry` API inserts or updates in one lookup: `map.entry(key).or_insert(0)`.
- `HashSet<T>` stores unique values.
- Collections own their elements. Iterating by reference borrows; `into_iter` moves.

**Practice (25 min):**

Write `word_frequencies(text: &str) -> HashMap<String, u32>` using `split_whitespace`, `to_lowercase`, and `entry`. Then print the top five words by count. Sort a `Vec` of `(String, u32)` with `sort_by_key`.

Write a `Vec` of structs, filter it, and count matches. Try indexing past the end and then replace the index with `.get()`.

Tested examples: `examples/src/w5.rs::word_frequencies`, `borrow_then_use`, `double_in_place`.

**Reflect (5 min):** When do you want a `HashMap` instead of a sorted `Vec`? What does `entry` save?

---

## Session 12 — Iterators, adapters, consumers

**Recall (5 min):** How does `entry` avoid a double lookup? What does `v.get(i)` return?

**Theory (10 min):**

Iterators are lazy. Adapters such as `map`, `filter`, `take`, `skip`, `chain`, `zip`, and `enumerate` build a pipeline. Consumers such as `collect`, `sum`, `count`, `fold`, `any`, and `find` run it.

Three ways to iterate a collection:

- `iter()` yields `&T`.
- `iter_mut()` yields `&mut T`.
- `into_iter()` yields `T` and consumes the collection.

Iterator chains usually compile to code as fast as a manual loop. Choose them for clarity, not for a performance trick.

**Practice (25 min):**

Implement:

1. `even_squares() -> Vec<i32>` from `1..=10` using `filter` and `map`.
2. `stats(nums: &[f64]) -> (f64, f64, f64, usize)` for min, max, mean, and count.
3. A log parser that filters error lines and counts them.

Then rewrite one of your earlier `for` loops as an iterator chain. If the chain is harder to read, keep the loop. Idiomatic does not mean clever.

Tested examples: `examples/src/w5.rs::even_squares`, `stats`, `parse_log`, `count_errors`, `distinct_levels`, `most_common_word`.

**Reflect (5 min):** Which iterator operations are lazy, and which force evaluation? Why does that distinction matter?

---

## Session 13 — Closures and captures

**Recall (5 min):** What is the difference between `iter`, `iter_mut`, and `into_iter`? Name three consumers.

**Theory (10 min):**

A closure is a function with captured state. The compiler chooses one of three traits:

- `Fn` borrows captured values immutably and can be called many times.
- `FnMut` borrows mutably and can be called many times.
- `FnOnce` consumes captured values and can be called once.

`move` forces the closure to take ownership of its captures. This is common when sending work to a thread or an async task.

Closures are the glue for iterator chains, callbacks, and plugin-style APIs.

**Practice (25 min):**

Write `do_twice<F: Fn(i32) -> i32>(f: F, x: i32) -> i32`. Then write a closure that captures a counter and mutates it; make the function accept `FnMut`. Then write a closure that moves a `String` and can only run once.

Sort a `Vec` of structs by a closure key. Filter with a closure that captures a threshold. Try to use a moved value after the closure and read the error.

Tested examples: `examples/src/w6.rs::do_twice`, `closure_capture`, `move_closure_to_thread`.

**Reflect (5 min):** Why does a closure that moves a `String` implement `FnOnce` instead of `Fn`?

---

## Session 14 — Generics and trait bounds

**Recall (5 min):** What are `Fn`, `FnMut`, and `FnOnce`? When does `move` matter?

**Theory (10 min):**

Generics let one function or type work over many concrete types.

```rust
fn largest<T: PartialOrd>(list: &[T]) -> &T {
    let mut largest = &list[0];
    for item in list {
        if item > largest {
            largest = item;
        }
    }
    largest
}
```

- A trait bound says what operations the generic type supports.
- `impl Trait` in argument position is shorthand for a generic parameter.
- `where` clauses keep long bounds readable.
- Generic code is monomorphized: the compiler generates a version per concrete type. That is fast, but it can increase binary size.

**Practice (25 min):**

Implement `largest`, a generic `Pair<T, U>` with a `swap` method, and `format_slice<T: Debug>`. Then add a `where` clause to a function with two bounds.

Write a generic `Stack<T>` with `push`, `pop`, and `peek`. Add tests for `Stack<i32>` and `Stack<String>`.

Tested examples: `examples/src/w5.rs::largest`, `Pair`, `format_slice`.

**Reflect (5 min):** Why can `largest` compare `T` only when `T: PartialOrd`? What would happen without the bound?

---

## Session 15 — Data pipeline; integration

**Recall (5 min):** What does monomorphization mean? When would you choose `impl Trait` over a named generic?

**Theory (10 min):**

A data pipeline has four stages: parse, filter, transform, aggregate. Each stage is a small function or iterator chain. Errors from parsing should propagate with `Result`; valid records continue through the pipeline.

Keep the data model explicit. A struct with named fields is easier to test than a tuple.

**Practice and checkpoint (25 min):**

Spend about 10 minutes building the smallest working vertical slice of this log analyzer, then spend 15 minutes on [Quiz 3](../quizzes/expert/module-03.md). Mark unfinished pipeline items and unanswered questions for spaced review.

1. Read lines from a file or a string.
2. Parse each line into `LogEntry { level, message }`.
3. Count errors.
4. Collect distinct levels.
5. Find the most common word across error messages.
6. Sort the result and print it.

Use iterators for every stage. Add unit tests for the parser and each aggregation. Run `cargo clippy -- -W clippy::pedantic`.

Tested reference: `examples/src/w5.rs::LogEntry`, `parse_log`, `count_errors`, `distinct_levels`, `most_common_word`.

**Optional follow-up for a later recall block:**

1. Rewrite the core of the word-frequency function from memory.
2. Convert one `for` loop in your pipeline to an iterator chain. Which reads better?

**Reflect (5 min):** Where did the iterator chain make the code clearer, and where did it become show-off code? Fill in the Module 3 checkpoint in `progress.md`.
