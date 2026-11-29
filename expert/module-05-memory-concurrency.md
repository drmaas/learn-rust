# Module 5 — Memory, Lifetimes in Practice, Concurrency

**Sessions 21–25.** Goal: understand where values live, when shared ownership is appropriate, and how to move work across threads without data races.

This module is the bridge to Mastery. Do not rush the smart-pointer material; it is the foundation for async, GUI state, and renderer caches.

---

## Session 21 — `Box`, `Rc`, `RefCell`, `Arc`, `Mutex`

**Recall (5 min):** What does `dyn Trait` erase? When is a trait object the right choice?

**Theory (10 min):**

- `Box<T>` puts a value on the heap and owns it. Use it for recursive types and trait objects.
- `Rc<T>` is shared ownership on one thread. `Rc::clone` increments the count.
- `RefCell<T>` moves borrow checking to runtime. It panics if you break the rules.
- `Arc<T>` is shared ownership across threads. It uses atomic reference counting.
- `Mutex<T>` guards mutable access across threads. `lock()` returns a guard.
- `Arc<Mutex<T>>` is the common shared-state pattern.

`Rc<RefCell<T>>` is common in single-threaded graph structures. It is not thread-safe. Use `Arc<Mutex<T>>` when threads are involved.

**Practice (25 min):**

Implement a linked list with `Box`. Then build a small graph with `Rc<RefCell<Node>>` and add edges in both directions. Print the strong count before and after a clone.

Build an `Arc<Mutex<u32>>` counter, spawn four threads, increment it 100 times each, and join them. Confirm the total. Then try to mutate through an `Rc` across threads and read the compiler error.

Tested examples: `examples/src/w8.rs::List`, `list_length`, `rc_strong_count`, `Node`, `add_edge`; `examples/src/w9.rs::arc_mutex_counter`.

**Reflect (5 min):** Why is `Rc<RefCell<T>>` not `Send`? What would go wrong if it were?

---

## Session 22 — Lifetimes in practice, `Cow`, self-reference

**Recall (5 min):** What is the difference between `Rc` and `Arc`? When do you need `RefCell`?

**Theory (10 min):**

Most application code needs fewer lifetime annotations than beginners expect. The hard cases are:

- A struct that borrows from another struct.
- A function that returns a reference derived from multiple inputs.
- A value that may borrow or own its data.

`Cow<'a, str>` means "borrowed or owned." It avoids allocation when the borrowed form is enough and allocates only when you need to modify.

Self-referential structs are hard in safe Rust. A struct cannot store a reference to its own field because moving the struct would invalidate the reference. Use an index, an arena, or a crate designed for the problem instead of fighting it.

**Practice (25 min):**

Write a struct `Slice<'a>` that holds a `&'a str` and a start/end index. Add a method that returns the slice. Then write a function that accepts `Cow<'_, str>` and only allocates when it must uppercase the input.

Try to build a self-referential struct with a `String` and a `&str` pointing into it. Read the compiler error. Replace it with an index-based design.

Tested examples: `examples/src/w8.rs::Slice`, `option_ref_is_free`, `size_of_option_u8`, `MyBox`.

**Reflect (5 min):** Why is `Cow` useful at API boundaries? When does it make an API harder to understand?

---

## Session 23 — Threads, channels, `Send` and `Sync`

**Recall (5 min):** What does `Cow` solve? Why are self-referential structs hard in safe Rust?

**Theory (10 min):**

- `std::thread::spawn` starts a thread. `join` waits for it.
- `move` closures take ownership of captured values, which is usually required for threads.
- `mpsc::channel` sends values from producers to a consumer.
- `Send` means a type can move to another thread.
- `Sync` means a type can be shared by reference across threads.
- `Arc<Mutex<T>>` provides shared mutable state. Channels often produce simpler designs.

Scoped threads (`std::thread::scope`) let threads borrow local data safely. Use them when the threads finish before the scope ends.

**Practice (25 min):**

Write a program that spawns four threads, each computing a partial sum, and combines the results with a channel. Then rewrite it with `Arc<Mutex<u64>>`. Compare the code.

Build a producer-consumer queue with two producers and one consumer. Use `move` closures and a channel. Then use `std::thread::scope` to borrow a slice of input data without cloning it.

Tested examples: `examples/src/w9.rs::thread_spawn_join`, `thread_move_value`, `channel_multi_producer`, `arc_mutex_counter`, `producer_consumer_workers`, `shared_state_vec`.

**Reflect (5 min):** When is a channel clearer than a mutex? When is shared state simpler?

---

## Session 24 — Async/await and tokio basics

**Recall (5 min):** What do `Send` and `Sync` mean? Why does a thread closure usually need `move`?

**Theory (10 min):**

Async Rust is cooperative. A future is a state machine that returns `Poll::Pending` or `Poll::Ready`. An executor polls it. Tokio is the common runtime.

- `async fn` returns a future. Nothing runs until it is awaited or spawned.
- `#[tokio::main]` sets up a runtime.
- `tokio::spawn` runs a future as a task.
- `tokio::join!` waits for several futures.
- `tokio::time::sleep` yields instead of blocking the thread.
- Blocking work belongs in `spawn_blocking`, not on the async runtime.
- Dropping an operation future stops that operation. Cancellation-safe code leaves recoverable state when a future stops between two `.await` points. One important exception: dropping Tokio's `JoinHandle` detaches its spawned task; call `abort` when you intend to cancel that task.

Do not use async for CPU-bound work. Do not hold a `MutexGuard` across an `.await` unless you have thought carefully about it.

**Practice (25 min):**

Write an async function that sleeps and returns a number. Run two with `tokio::join!`. Spawn three tasks and collect their handles. Add a timeout with `tokio::time::timeout`, then identify what state remains valid when the timed future is dropped.

Then write a blocking file read and move it into `spawn_blocking`. Compare the async version using `tokio::fs`.

Tested examples: `examples/src/w9.rs::block_on_add`, `block_on_chain`, `parallel_word_count_threads`.

**Reflect (5 min):** What does a future do before it is polled? Why is blocking inside an async task a problem?

---

## Session 25 — Concurrent word counter; integration

**Recall (5 min):** What is the difference between `tokio::spawn` and `std::thread::spawn`? When do you need `spawn_blocking`?

**Theory (10 min):**

Concurrency design starts with ownership. Decide who owns the input, who owns the output, and how work is divided before choosing threads or async.

For a word counter:

- Split input into chunks.
- Count each chunk independently.
- Merge the maps.
- Keep errors at the boundary.

Threads are fine for CPU-bound counting. Async is fine for I/O-bound reading. Mixing both is possible, but keep the boundary explicit.

**Practice and checkpoint (25 min):**

Spend about 10 minutes building the smallest working vertical slice of this concurrent word counter, then spend 15 minutes on [Quiz 5](../quizzes/expert/module-05.md). Mark unfinished variants and unanswered questions for spaced review.

1. Read several files.
2. Count words per file in parallel threads.
3. Merge the counts into one `HashMap`.
4. Return a sorted `Vec<(String, u32)>`.
5. Handle missing files without panicking.

Then write an async version that reads files with `tokio::fs` and processes the CPU-bound counting in `spawn_blocking`. Compare code size and runtime.

Tested reference: `examples/src/w9.rs::parallel_word_count_threads`.

**Optional follow-up for a later recall block:**

1. Explain `Rc<RefCell<T>>` vs `Arc<Mutex<T>>` from memory.
2. Rewrite the core channel loop with scoped threads.

**Reflect (5 min):** Which concurrency model felt easier to reason about: channels, shared state, or async? Why? Fill in the Module 5 checkpoint in `progress.md`.
