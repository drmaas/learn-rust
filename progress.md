# Progress Tracker

This file is your daily log and spaced-repetition tracker. Fill it in at the end of every session. The writing is the point: it forces retrieval and schedules the next review.

---

## Expert: 30-session checklist

Check off each session after the reflection is written.

### Module 1 — Foundations

- [ ] Session 1 — Cargo, first program, compiler errors
- [ ] Session 2 — Variables, mutability, shadowing, primitives
- [ ] Session 3 — Control flow, expressions, functions
- [ ] Session 4 — Strings, slices, UTF-8
- [ ] Session 5 — Structs, enums, pattern matching; integration

### Module 2 — Ownership and errors

- [ ] Session 6 — Ownership, moves, `Copy`, `Clone`
- [ ] Session 7 — Borrowing, `&` and `&mut`, NLL
- [ ] Session 8 — Lifetimes, slices, `'static`
- [ ] Session 9 — `Result`, `Option`, `?`, custom errors
- [ ] Session 10 — File-processing CLI; integration

### Module 3 — Collections and iterators

- [ ] Session 11 — `Vec`, `HashMap`, `entry`
- [ ] Session 12 — Iterators, adapters, consumers
- [ ] Session 13 — Closures and captures
- [ ] Session 14 — Generics and trait bounds
- [ ] Session 15 — Data pipeline; integration

### Module 4 — Traits and architecture

- [ ] Session 16 — Traits, default methods, associated types
- [ ] Session 17 — Trait objects, `dyn`, object safety
- [ ] Session 18 — Modules, crates, workspaces
- [ ] Session 19 — Tests, docs, `clippy --pedantic`
- [ ] Session 20 — Library crate and CLI; integration

### Module 5 — Memory and concurrency

- [ ] Session 21 — `Box`, `Rc`, `RefCell`, `Arc`, `Mutex`
- [ ] Session 22 — Lifetimes in practice, `Cow`, self-reference
- [ ] Session 23 — Threads, channels, `Send`/`Sync`
- [ ] Session 24 — Async/await and tokio basics
- [ ] Session 25 — Concurrent word counter; integration

### Module 6 — Expert project

- [ ] Session 26 — Design and module layout
- [ ] Session 27 — Core model, store, search
- [ ] Session 28 — CLI, errors, tests
- [ ] Session 29 — Docs, README, pedantic clippy
- [ ] Session 30 — Final quiz, review, retrospective

---

## Mastery checklist

- [ ] Module 1 — Advanced Rust and API design
- [ ] Module 2 — Graphics I: raster and image pipeline
- [ ] Module 3 — Graphics II: interactive rendering and 3D
- [ ] Module 4 — Async and concurrency in depth
- [ ] Module 5 — Systems: unsafe, FFI, performance
- [ ] Module 6 — Desktop and Tauri
- [ ] Module 7 — Mastery project
- [ ] Mastery retrospective

---

## Daily log

Copy this block for each session. Keep each section to three sentences or fewer.

```text
### Expert Session __ / Mastery Module __, Session __ (date: ____)

**Recall (5 min):** [answer from memory before reading]

**What I built / did:** [1–2 sentences]

**What confused me / errors I hit:** [be specific]

**Concept in my own words (Feynman):** [explain it to a smart friend]

**Review schedule:** [ ] +1 day   [ ] +3 days   [ ] +7 days   [ ] +14 days
```

---

## Spaced repetition

Review a concept at these intervals by re-explaining it from memory or rewriting a small example.

| Interval | Action |
|----------|--------|
| +1 day | Re-explain the concept without looking |
| +3 days | Re-explain; write a five-line example from memory |
| +7 days | Re-explain; solve a small exercise that uses it |
| +14 days | Re-explain; teach it in writing or to another person |

**Concepts to track:**

- [ ] Ownership: one owner, drop on scope exit (E2)
- [ ] Moves vs copies (E2)
- [ ] Borrowing: many `&` or one `&mut` (E2)
- [ ] Slices `&str` / `&[T]` (E2)
- [ ] `Result<T,E>` and `?` (E2)
- [ ] `match` exhaustiveness (E1)
- [ ] Iterator combinators: `map`, `filter`, `fold` (E3)
- [ ] Trait objects `dyn` vs generics (E4)
- [ ] `Fn`/`FnMut`/`FnOnce` closures (E3)
- [ ] `Arc<Mutex<T>>` (E5)
- [ ] `async`/`await` and tokio (E5)
- [ ] Raster buffers and alpha blending (M2)
- [ ] Tile coordinates and camera transforms (M2)
- [ ] Canvas `Program` and redraw budgets (M3)
- [ ] Orthographic projection and lighting (M3)
- [ ] Futures, `Pin`, and cancellation (M4)
- [ ] Unsafe contracts and FFI boundaries (M5)
- [ ] Tauri commands, state, and capabilities (M6)

---

## Concept map: my languages → Rust

Fill this in as you learn. Writing the mapping forces transfer.

| Concept | Java | Python | TypeScript | Rust |
|---------|------|--------|------------|------|
| Immutable binding | `final int x` | — | `const x` | `let x` |
| Mutable binding | `int x` | `x` | `let x` | `let mut x` |
| Optional value | `Optional<T>` | `None` | `T \| undefined` | `Option<T>` |
| Fallible operation | exceptions | exceptions | thrown error | `Result<T,E>` |
| Interface | `interface` | ABC | `interface` | `trait` |
| Class without inheritance | `class` | dataclass | `type` | `struct` |
| String | `String` | `str` | `string` | `String` / `&str` |
| List comprehension | streams | `[x for x in ...]` | `.map().filter()` | iterator combinators |
| Switch | `switch` | `match` | `switch` | `match` |
| Image buffer | `BufferedImage` | Pillow image | `ImageData` | `Vec<u8>` + `Raster` |
| 2D canvas | `Graphics2D` | — | Canvas 2D | `canvas::Frame` |
| GPU pipeline | — | — | WebGL | wgpu |

Add rows as you learn.

---

## Error log

Every time a borrow-checker error takes more than five minutes, copy it here with the fix. After Module 2 you will see patterns. After Module 5 you will see how far you have come.

```text
### Error: [copy the shortest decisive line]
**Where:** [file/line]
**What I thought was wrong:**
**What was actually wrong:**
**Fix:**
**Date:**
```

---

## Module checkpoint template

Use this at the end of every Expert module and every Mastery module.

```text
### Module __ Checkpoint (date: ____)

**Recall questions (answer from memory, no looking):**
1.
2.
3.

**Exercise I redid from scratch:** [name]
**Did it go faster than the first time?** [yes/no — if no, review again in three days]

**One thing I now understand that I did not at the start of the module:**

**One thing I still cannot explain simply:**
```

---

## Expert retrospective (Session 30)

- [ ] I can read a core Rust crate and trace a feature end to end
- [ ] I can write ownership-aware code without constant cloning
- [ ] I can model data with structs, enums, and pattern matching
- [ ] I can handle errors with `Result`, `?`, and custom error types
- [ ] I can use iterators, closures, traits, and generics
- [ ] I can write unit, integration, and doc tests
- [ ] I can build a tested CLI with `clippy --pedantic` clean
- [ ] I can use threads, channels, `Arc<Mutex<T>>`, and basic tokio

If any box is unchecked, repeat the relevant module before starting Mastery.

---

## Mastery retrospective

- [ ] I can design a public Rust API with clear ownership and error boundaries
- [ ] I can read and modify a real renderer without guessing at the coordinate math
- [ ] I can write a raster compositor with tests and benchmarks
- [ ] I can build an interactive canvas view with pan, zoom, and a frame budget
- [ ] I can explain the difference between CPU rasterization and a GPU pipeline
- [ ] I can write async code with cancellation, timeouts, and backpressure
- [ ] I can use `unsafe` and FFI with documented safety contracts
- [ ] I can profile a Rust program and find the real bottleneck
- [ ] I can build and package a Tauri app with a plugin
- [ ] I have a tested, documented Mastery project
