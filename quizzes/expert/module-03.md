# Expert Module 3 Quiz — Collections, Iterators, Closures, Generics

Answer closed-book, in writing.

## Questions

1. What is the difference between `v[i]` and `v.get(i)`?
2. What does `HashMap::entry` do, and why is it useful?
3. Name three lazy iterator adapters and three consumers.
4. What is the difference between `iter`, `iter_mut`, and `into_iter`?
5. What are `Fn`, `FnMut`, and `FnOnce`? When does a closure implement each?
6. What does `move` do to a closure's captures?
7. Write a function `even_squares() -> Vec<i32>` that squares the even numbers from 1 through 10 using iterator adapters.
8. What does monomorphization mean for generic code?
9. Why does `largest<T: PartialOrd>(list: &[T]) -> &T` need the `PartialOrd` bound?
10. Write a generic `Pair<T, U>` with a `swap` method that returns `Pair<U, T>`.
11. Does this compile? Why or why not?

```rust
fn main() {
    let v = vec![String::from("a")];
    let first = v.iter().next().unwrap();
    let owned = v.into_iter().next().unwrap();
    println!("{first} {owned}");
}
```

12. When is a `for` loop clearer than an iterator chain?

## Answers and explanations

1. `v[i]` panics if the index is out of bounds. `v.get(i)` returns `Option<&T>` and lets the caller handle absence.
2. `entry` looks up a key once and returns an `Entry` that can insert a default or update the value. It avoids a second lookup and the race between checking and inserting.
3. Adapters: `map`, `filter`, `take`, `skip`, `chain`, `zip`, `enumerate`. Consumers: `collect`, `sum`, `count`, `fold`, `any`, `find`, `for_each`.
4. `iter()` yields `&T`, `iter_mut()` yields `&mut T`, and `into_iter()` yields `T` and consumes the collection.
5. `Fn` borrows captures immutably and can run many times. `FnMut` borrows mutably and can run many times. `FnOnce` consumes captures and can run once. A closure implements the least restrictive trait its captures allow.
6. `move` takes ownership of the captured values, so the closure can outlive the surrounding scope. It does not make the closure `FnOnce` by itself; that depends on what the closure does with the captures.
7. Example:

```rust
fn even_squares() -> Vec<i32> {
    (1..=10).filter(|n| n % 2 == 0).map(|n| n * n).collect()
}
```

8. The compiler generates a specialized version of the generic code for each concrete type. That removes runtime dispatch but can increase binary size.
9. `PartialOrd` provides the comparison operators. Without the bound, the compiler cannot know that `>` is valid for `T`.
10. Example:

```rust
struct Pair<T, U> {
    first: T,
    second: U,
}

impl<T, U> Pair<T, U> {
    fn swap(self) -> Pair<U, T> {
        Pair {
            first: self.second,
            second: self.first,
        }
    }
}
```

11. No. `v.iter()` borrows `v`, and `v.into_iter()` moves `v` while the borrow is still alive because `first` is used later. Drop `first` before the move, or clone the first value.
12. When the loop has multiple exits, side effects, or several mutable updates, a chain becomes harder to read. Idiomatic means clear, not clever.
