# Mastery Module 4 — Async and Concurrency in Depth

**Five sessions.** Goal: understand what a future is, how a runtime polls it, and how to cancel, bound, and observe concurrent work.

Expert introduced `async`/`await` and tokio. This module looks under the hood and adds the production concerns: cancellation, backpressure, blocking boundaries, and tracing.

Reference:

```text
~/Projects/github/drmaas/coldfront/crates/coldfront-core/src/client.rs
~/Projects/github/drmaas/coldfront/apps/cosmic-coldfront/src/mapload.rs
```

---

## Session 1 — Futures, `poll`, `Pin`

**Recall (5 min):** What does an `async fn` return? When does a future start running?

**Theory (10 min):**

A future is a state machine with a `poll` method:

```rust
fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output>;
```

- `Poll::Pending` means "not ready; wake me later."
- `Poll::Ready(value)` means the future is done.
- The executor passes a `Waker`. The future calls `wake` when progress is possible.
- `Pin` guarantees that a future which borrows its own fields is not moved in memory after polling starts.
- `async` blocks and `async fn` compile to futures. Nothing runs until the runtime polls them.

Most application code never implements `Future` by hand. You still need the model to understand cancellation and `select!`.

**Practice (25 min):**

1. Write a future by hand that returns `Ready` after a counter reaches a threshold.
2. Write a `countdown` future that returns `Pending` and wakes itself.
3. Run it with `futures::executor::block_on`.
4. Write an `async fn` that awaits a sleep and returns a value.
5. Explain why `Pin` is needed for a future that holds a reference to its own field.

**Read:** `client.rs` — the async HTTP calls and the error mapping. Note where `.await` appears and where blocking work would be a problem.

**Reflect (5 min):** What would happen if a future never called `wake` after returning `Pending`?

---

## Session 2 — Streams, `select!`, cancellation

**Recall (5 min):** What does `Poll::Pending` mean? Why does `Pin` exist?

**Theory (10 min):**

A `Stream` is an asynchronous iterator: `poll_next` returns `Poll<Option<Item>>`.

- `tokio_stream` adapters map, filter, and buffer streams.
- `tokio::select!` waits on several branches and cancels the losers.
- Dropping a future cancels it. Cleanup must happen in `Drop` or in an explicit shutdown path.
- A timeout is a race between work and a timer. The work future is dropped on timeout.
- Cancellation safety matters: if a future is dropped mid-operation, can you retry without corrupting state?

**Practice (25 min):**

1. Build a stream from a channel with `tokio_stream::wrappers::ReceiverStream`.
2. Apply `map` and `take`.
3. Use `select!` to race a stream item against a timer.
4. Wrap a slow operation in `tokio::time::timeout`.
5. Write a cancellation-safe function that reads a value and updates state only after the read completes.
6. Write a test that cancels a task and asserts the state is unchanged.

**Read:** `mapload.rs` — how a stale fetch task is handled when the generation no longer matches. Note that completed tiles are still absorbed into the cache.

**Reflect (5 min):** Which operation in your code would be unsafe to cancel halfway through? How do you make it safe?

---

## Session 3 — Channels, backpressure, `spawn_blocking`

**Recall (5 min):** What does `select!` do to the losing branches? What is cancellation safety?

**Theory (10 min):**

Concurrency needs a bound. Unbounded queues turn a slow consumer into a memory leak.

- `mpsc::channel(capacity)` applies backpressure: `send().await` waits when full.
- `broadcast` sends every value to every subscriber.
- `watch` keeps only the latest value.
- `oneshot` sends exactly one value.
- `spawn_blocking` moves CPU or blocking I/O off the async runtime.
- Holding a `MutexGuard` across `.await` can deadlock or block the runtime. Keep the guard scope small.

**Practice (25 min):**

1. Build a producer that sends 1,000 items into a bounded channel.
2. Add a slow consumer that sleeps between items.
3. Measure queue length and total time.
4. Replace the bounded channel with an unbounded one and observe memory growth.
5. Move a CPU-heavy hash calculation into `spawn_blocking`.
6. Add a test that a full channel applies backpressure.

**Read:** `mapload.rs` — the tile fetch tasks and the cache absorption path. Consider where a bounded queue would help if the user pans faster than tiles arrive.

**Reflect (5 min):** Where does your program need backpressure, and where is dropping old work better than queueing it?

---

## Session 4 — `Send`, `Sync`, shared state, and locks

**Recall (5 min):** What is the difference between a bounded and an unbounded channel? When do you use `spawn_blocking`?

**Theory (10 min):**

- `Send` means a value can move to another thread.
- `Sync` means `&T` can be shared across threads.
- `Arc<T>` is `Send + Sync` when `T` is `Send + Sync`.
- `Mutex<T>` is `Sync` when `T` is `Send`.
- `RwLock<T>` allows many readers or one writer.
- Lock ordering prevents deadlocks. Document it when you hold more than one lock.
- Prefer message passing when the ownership story is simpler.

Async does not remove these rules. A task can move between threads, so its future must be `Send` unless you use a local runtime.

**Practice (25 min):**

1. Build a shared counter with `Arc<Mutex<u64>>` and 100 tasks.
2. Replace it with an actor: one task owns the counter and receives messages.
3. Compare contention and code complexity.
4. Add a `RwLock<HashMap>` cache and measure read/write behavior.
5. Write a test that fails when a lock is held across an `.await`, then fix it.

**Read:** `app.rs` — state held by the application model and the async tasks that update it. Note which state is owned by the UI thread and which is shared.

**Reflect (5 min):** Which shared state in your project would be simpler as a message to an owner task?

---

## Session 5 — Tracing, testing, and a resilient fetch loop

**Recall (5 min):** What do `Send` and `Sync` mean for a future? Why is holding a lock across `.await` dangerous?

**Theory (10 min):**

Production async code needs observability and failure handling.

- `tracing` records spans and events. `tracing-subscriber` formats them.
- A span follows a request across tasks.
- Timeouts, retries, and circuit breakers belong at the boundary.
- Tests should cover cancellation, timeout, and partial failure.
- `tokio::test` runs an async test. Use `#[tokio::test(flavor = "multi_thread")]` when thread behavior matters.

**Practice (25 min):**

Build a resilient tile fetch loop:

1. A bounded queue of tile requests.
2. A worker pool with a concurrency limit.
3. A timeout per request.
4. A retry with backoff for transient errors.
5. A cache insert only after a successful decode.
6. Tracing spans for request, decode, and cache insert.
7. Tests for success, timeout, retry, and cancellation.

**Read:** `client.rs` and `mapload.rs` end to end. Write down the ownership of the request, the response, the cache entry, and the UI update.

**Checkpoint:** Take [Quiz M4](../quizzes/mastery/m04.md) closed-book. Write a one-page concurrency design note in `progress.md`: queues, bounds, cancellation, locks, and observability.

**Reflect (5 min):** What failure mode would your fetch loop hide without tracing?
