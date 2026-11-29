# Learn Rust: Expert to Mastery

A two-milestone Rust course for an experienced programmer. The first milestone builds core-language fluency in 30 sessions. The second adds advanced type-system work, rendering, async systems, unsafe boundaries, and desktop architecture.

**Your profile:**

- CS degree; strong in **Java, Python, TypeScript**
- New to Rust
- **45 minutes per day**
- Learns best by typing code, predicting behavior, and reading compiler errors
- Linux

---

## The two milestones

| Milestone | Time | Outcome |
|-----------|------|---------|
| [Expert](MILESTONES.md#milestone-1--expert) | 30 sessions × 45 min | Read and write idiomatic core Rust; build a tested CLI |
| [Mastery](MILESTONES.md#milestone-2--mastery) | 8–10 weeks × 45–60 min | Advanced type system, graphics rendering, async, unsafe, Tauri |

The full rationale, exit criteria, and module map live in **[MILESTONES.md](MILESTONES.md)**.

### What "Expert" means here

Expert means expert in the core language, not in every crate and domain. By the end of the 30 sessions you should be able to read a core crate, write ownership-aware code, model data with structs and enums, handle errors as values, use iterators and traits, write tests, and build a small CLI without fighting the borrow checker.

Thirty sessions at 45 minutes is about 22 hours. That is enough for core fluency. It is not enough for graphics rendering, unsafe/FFI, advanced async, or desktop application architecture. Those are Mastery work, and the course says so instead of pretending otherwise.

### Where graphics rendering goes

Graphics rendering is in **Mastery Modules 2 and 3**. It needs ownership of pixel buffers, lifetimes, traits, fallible image decoding, frame-budget discipline, and a GUI event loop. Coldfront is the reference project:

- Raster core: `~/Projects/github/drmaas/coldfront/crates/coldfront-core/src/radar.rs`
- Relief renderer: `~/Projects/github/drmaas/coldfront/crates/coldfront-core/src/relief.rs`
- Canvas and app: `~/Projects/github/drmaas/coldfront/apps/cosmic-coldfront/src/view.rs`, `app.rs`, `mapload.rs`

Coldfront uses CPU raster composition plus the iced canvas inside libcosmic. Raw wgpu is an optional stretch after the CPU path.

---

## Getting started

1. Follow **[SETUP.md](SETUP.md)** for the base toolchain. Mastery setup is separate and can wait.
2. Read **[HOW-YOU-LEARN.md](HOW-YOU-LEARN.md)**. It explains the retrieval, spacing, and deliberate-practice rules the schedule uses.
3. Open **[progress.md](progress.md)**. Fill it in at the end of every session.
4. Start **[expert/module-01-foundations.md](expert/module-01-foundations.md)**.

---

## The daily rhythm

Every Expert session uses the same 45-minute shape:

| Time | Activity | Why |
|------|----------|-----|
| 0–5 min | **Recall** yesterday's idea from memory | Retrieval practice beats re-reading |
| 5–15 min | **Theory**, mapped to Java/Python/TS | Build on what you know |
| 15–40 min | **Practice**: write, predict, break, fix | Deliberate practice with the compiler as coach |
| 40–45 min | **Reflect** in `progress.md` | Feynman technique; schedules the next review |

Every fifth session is an integration exercise and a short quiz. On those sessions, split the 25-minute practice block: about 10 minutes for integration and 15 minutes for the quiz. Every module ends with a checkpoint, not a new concept.

---

## Expert at a glance

| Module | Sessions | Theme |
|--------|----------|-------|
| [1. Foundations](expert/module-01-foundations.md) | 1–5 | Cargo, syntax, control flow, strings, structs, enums, pattern matching |
| [2. Ownership and errors](expert/module-02-ownership-errors.md) | 6–10 | Moves, borrowing, lifetimes, `Result`, custom errors |
| [3. Collections and iterators](expert/module-03-collections-iterators.md) | 11–15 | `Vec`, `HashMap`, iterator chains, closures, generics |
| [4. Traits and architecture](expert/module-04-traits-architecture.md) | 16–20 | Traits, trait objects, modules, crates, tests, docs |
| [5. Memory and concurrency](expert/module-05-memory-concurrency.md) | 21–25 | Smart pointers, lifetimes in practice, threads, channels, async basics |
| [6. Expert project](expert/module-06-project.md) | 26–30 | Design, build, test, and document the ClipNote CLI |

The Expert project is the ClipNote core library plus a command-line interface. It reuses the tested logic in `examples/src/capstone.rs` and drops the Tauri layer.

---

## Mastery at a glance

| Module | Theme |
|--------|-------|
| [1. Advanced Rust and API design](mastery/m01-advanced-rust.md) | Lifetimes, variance, GATs, macros, error architecture, semver |
| [2. Graphics I: raster](mastery/m02-graphics-raster.md) | RGBA, alpha, `image`, compositing, scaling, tile math, caching |
| [3. Graphics II: interactive and 3D](mastery/m03-graphics-interactive.md) | iced/libcosmic, canvas, input, redraw budgets, heightfields |
| [4. Async and concurrency](mastery/m04-async-concurrency.md) | Futures, `Pin`, streams, tokio, cancellation, tracing |
| [5. Systems](mastery/m05-systems.md) | Unsafe contracts, FFI, memory layout, profiling |
| [6. Desktop and Tauri](mastery/m06-desktop-tauri.md) | Commands, state, IPC, plugins, capabilities, packaging |
| [7. Mastery project](mastery/m07-project.md) | Radar renderer, Coldfront contribution, or ClipNote Tauri |

---

## Rules that will save you weeks

1. **Turn on `clippy --pedantic` from day one.** It is a free expert review. Fix what it flags instead of arguing with it.
2. **Type code by hand.** No autocomplete, no AI, no copy-paste while learning. If you cannot type it, you have not internalized it.
3. **Read the error messages.** Rust's compiler often spells out the fix. Read the whole message before changing code.
4. **Write tiny programs.** One `main.rs` per concept. Throw most of them away.
5. **Do not reach for async before Module 5.** Ownership comes first. Async adds a second set of rules on top.
6. **Use `String`, `.clone()`, and `.unwrap()` generously at first.** Refactor later. Refactoring is where Rust starts to feel good.
7. **When stuck, walk away.** A ten-minute break often solves a borrow-checker problem. Frustration means a missing model, not a personal failure.
8. **Do not learn a new domain and a new language at the same time.** Expert uses small programs you already understand. Mastery adds the domain work.

---

## Resources

- **The Rust Book** (free): https://doc.rust-lang.org/book/
- **Rustlings** (free): `cargo install rustlings`
- **Rust by Example** (free): https://doc.rust-lang.org/rust-by-example/
- **100 Exercises to Learn Rust** (free/paid): https://rust-exercises.com
- **Rust for Rustaceans** (paid): the intermediate-to-advanced book for after Expert
- **Effective Rust** (free): https://effective-rust.com
- **Google's Comprehensive Rust** (free): https://google.github.io/comprehensive-rust/
- **Crust of Rust** (free videos): https://www.youtube.com/playlist?list=PLqbS7AVVErFiWDOAVrPt7FYpwPJlebFPv
- **Tauri docs**: https://v2.tauri.app
- **iced docs**: https://docs.rs/iced
- **libcosmic**: https://github.com/pop-os/libcosmic
- **Coldfront**: `~/Projects/github/drmaas/coldfront`

---

## How to use this repo

```text
learn-rust/
├── README.md                 ← you are here
├── MILESTONES.md             ← the two milestones, exit criteria, graphics rationale
├── SETUP.md                  ← base setup, then Mastery setup
├── HOW-YOU-LEARN.md          ← the research and how the schedule applies it
├── progress.md               ← daily log, checklists, spaced repetition
├── expert/
│   ├── module-01-foundations.md ... module-06-project.md
│   └── project.md            ← the Expert CLI spec
├── mastery/
│   ├── m01-advanced-rust.md ... m07-project.md
│   └── projects/             ← Coldfront graphics and ClipNote Tauri specs
├── quizzes/
│   ├── expert/               ← one quiz per Expert module
│   └── mastery/              ← one quiz per Mastery module
├── examples/                 ← tested Rust examples for the core lessons
├── graphics-examples/        ← tested raster and compositing examples
├── anki/                     ← spaced-repetition deck
└── archive/12-week/          ← the old 12-week, 30-minute course
```

Work through Expert in order. The modules build on each other. If a session feels too easy, add a harder variation to the exercise; if it feels too hard, repeat the previous session before moving on. Slow is steady, steady is fast.

---

## Verified examples

Every core code example lives as real, compilable Rust in `examples/`, with `#[test]`s that assert the documented behavior. The graphics examples live in `graphics-examples/` and use the same rule.

```bash
cd examples
cargo test
cargo clippy --all-targets

cd ../graphics-examples
cargo test
cargo clippy --all-targets
```

See [`examples/README.md`](examples/README.md) for the module mapping and the rules for deliberately broken examples. See [`graphics-examples/README.md`](graphics-examples/README.md) for the raster pipeline exercises.

The old 12-week course is preserved in [`archive/12-week/`](archive/12-week/). It is useful for extra exercises and explanations, but its 30-minute schedule is no longer the plan.
