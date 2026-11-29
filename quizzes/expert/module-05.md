# Expert Module 5 Quiz — Memory and Concurrency

Answer closed-book, in writing.

## Questions

1. What is the difference between `Box<T>`, `Rc<T>`, and `Arc<T>`?
2. What does `RefCell<T>` do, and when does it panic?
3. Why is `Rc<RefCell<T>>` not safe to send across threads?
4. What does `Cow<'a, str>` represent, and when is it useful?
5. Why are self-referential structs hard in safe Rust?
6. What do `Send` and `Sync` mean?
7. When is a channel clearer than `Arc<Mutex<T>>`?
8. What does `tokio::spawn` do? How is it different from `std::thread::spawn`?
9. Why is blocking work inside an async task a problem? What is the fix?
10. What happens to a future when it is dropped?
11. Write a function that spawns four threads and sums their results using a channel.
12. Does this compile? Why or why not?

```rust
use std::rc::Rc;
use std::thread;

fn main() {
    let value = Rc::new(5);
    let handle = thread::spawn(move || *value);
    handle.join().unwrap();
}
```

## Answers and explanations

1. `Box<T>` is unique ownership on the heap. `Rc<T>` is shared ownership on one thread with a non-atomic count. `Arc<T>` is shared ownership across threads with an atomic count.
2. `RefCell<T>` moves borrow checking to runtime and allows interior mutability. It panics if you borrow mutably while a shared borrow is active, or borrow shared while a mutable borrow is active.
3. `Rc` uses a non-atomic reference count, so concurrent clones could corrupt the count. `RefCell` also has no thread synchronization. Neither implements `Send` or `Sync` for cross-thread sharing.
4. `Cow` is clone-on-write: it holds either a borrowed value or an owned value. It avoids allocation when the borrowed form is enough and allocates only when mutation is needed.
5. A struct that holds a reference to its own field becomes invalid when the struct moves, because the reference still points to the old address. Safe Rust cannot guarantee the address stays stable.
6. `Send` means a value can move to another thread. `Sync` means a shared reference to the value can be used from another thread.
7. A channel is clearer when one owner should process messages in order and the sender does not need to read shared state. A mutex is simpler when many tasks need direct access to one value.
8. `tokio::spawn` schedules a future on the tokio runtime and returns a `JoinHandle`. `std::thread::spawn` starts an OS thread. Async tasks are cooperative and may share a small number of OS threads.
9. Blocking prevents the runtime from polling other tasks on that thread. Move the work to `spawn_blocking` or a dedicated thread pool.
10. Dropping an operation future stops that operation. Any cleanup must happen in `Drop` or an explicit shutdown path, and cancellation safety depends on whether partial work can be retried. Dropping a Tokio `JoinHandle` is different: it detaches the spawned task, which keeps running unless it is aborted or the runtime shuts down.
11. Example:

```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();
    for i in 0..4 {
        let tx = tx.clone();
        thread::spawn(move || {
            tx.send(i * 10).unwrap();
        });
    }
    drop(tx);
    let total: i32 = rx.iter().sum();
    println!("{total}");
}
```

12. No. `Rc<i32>` is not `Send`, so it cannot move into a thread. Use `Arc<i32>` for shared ownership across threads.
