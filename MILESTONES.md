# Milestones

This course has two milestones. The first builds core Rust fluency. The second adds the advanced topics and domain work that turn fluency into judgment.

The split is deliberate. Thirty days at 45 minutes gives you about 22 hours of focused practice. That is enough to become productive in core Rust: ownership, data modeling, errors, iterators, traits, tests, and a small project. It is not enough to master async internals, unsafe code, rendering pipelines, and desktop application architecture. Those belong in Mastery.

---

## Milestone 1 — Expert

**Time:** 30 sessions, about 45 minutes each. Aim for 30 consecutive days, but move a session when life gets in the way. The sequence matters more than the calendar.

**Goal:** Write idiomatic core Rust without fighting the compiler, and prove it with a tested command-line project.

**Format:** six modules, five sessions each. The fifth session of every module is an integration exercise and a short quiz. Every session uses the same rhythm:

| Time | Activity |
|------|----------|
| 0–5 min | Recall the previous session from memory |
| 5–15 min | Read the theory and map it to Java, Python, or TypeScript |
| 15–40 min | Write code, predict behavior, break it, fix it |
| 40–45 min | Reflect in `progress.md` |

**Modules:**

| Module | Sessions | Focus |
|--------|----------|-------|
| [Foundations](expert/module-01-foundations.md) | 1–5 | Cargo, syntax, control flow, strings, structs, enums, pattern matching |
| [Ownership and errors](expert/module-02-ownership-errors.md) | 6–10 | Moves, borrowing, lifetimes, `Result`, custom errors |
| [Collections and iterators](expert/module-03-collections-iterators.md) | 11–15 | `Vec`, `HashMap`, iterator chains, closures, generics |
| [Traits and architecture](expert/module-04-traits-architecture.md) | 16–20 | Traits, trait objects, modules, crates, tests, docs |
| [Memory and concurrency](expert/module-05-memory-concurrency.md) | 21–25 | Smart pointers, lifetimes in practice, threads, channels, async basics |
| [Expert project](expert/module-06-project.md) | 26–30 | Design, build, test, and document a pure-Rust CLI |

**Expert project:** the ClipNote core library plus a command-line interface. The core handles notes, validation, file storage, search, and word frequency. The CLI exposes it. No Tauri, no webview, no graphics.

**Exit criteria:**

- You can read a core Rust crate and trace a feature through it.
- You can explain ownership, borrowing, lifetimes, traits, iterators, and error handling in your own words.
- You can build a small library and CLI with tests, docs, and a clean `cargo clippy -- -W clippy::pedantic`.
- You can use threads, channels, `Arc<Mutex<T>>`, and a basic tokio runtime without guessing.

**Not covered in Expert:** declarative and derive macros, advanced async internals, unsafe code, FFI, performance profiling, graphics rendering, Tauri, and open-source contribution. Those are Mastery topics.

---

## Milestone 2 — Mastery

**Time:** about 8–10 weeks at 45–60 minutes per session. Mastery is project-driven, so the pace depends on the project you choose.

**Goal:** Learn the parts of Rust that require design judgment: advanced type-system work, rendering, async systems, unsafe boundaries, and desktop application architecture.

**Modules:**

| Module | Focus |
|--------|-------|
| [Advanced Rust and API design](mastery/m01-advanced-rust.md) | Lifetimes, variance, GATs, macros, error architecture, semver, feature flags |
| [Graphics I: raster and image pipeline](mastery/m02-graphics-raster.md) | RGBA, alpha, `image`, compositing, scaling, tile math, caching, benchmarks |
| [Graphics II: interactive rendering and 3D](mastery/m03-graphics-interactive.md) | iced/libcosmic, canvas, input, redraw budgets, heightfields, projection, lighting |
| [Async and concurrency in depth](mastery/m04-async-concurrency.md) | Futures, `Pin`, streams, tokio, cancellation, backpressure, tracing |
| [Systems: unsafe, FFI, and performance](mastery/m05-systems.md) | Unsafe contracts, raw pointers, FFI, memory layout, profiling |
| [Desktop and Tauri](mastery/m06-desktop-tauri.md) | Tauri v2, commands, state, IPC, plugins, capabilities, packaging |
| [Mastery project](mastery/m07-project.md) | A graphics project, a Tauri application, or an open-source contribution |

### Where graphics rendering belongs

Graphics rendering is a Mastery topic. It sits in Modules 2 and 3, after Advanced Rust.

The reason is dependency order. A renderer owns large pixel buffers, borrows slices of them, decodes images with fallible APIs, composes layers under a frame budget, and often fetches tiles asynchronously. It also sits inside an event-driven GUI. You need ownership, lifetimes, traits, error handling, and some performance discipline before any of that feels natural.

The two graphics modules split the problem the same way Coldfront does:

1. **Raster core.** A pure Rust crate that owns an RGBA buffer, resizes and crops it, composites tiles, and maps a camera to a viewport. Study `crates/coldfront-core/src/radar.rs`.
2. **Interactive renderer.** A GUI crate that draws the raster, handles pan and zoom, schedules redraws, and renders a 3D relief surface. Study `apps/cosmic-coldfront/src/view.rs`, `app.rs`, and `crates/coldfront-core/src/relief.rs`.

Coldfront uses CPU raster composition plus the iced canvas inside libcosmic. It does not use raw wgpu. If you want GPU work, add it after Module 3 as a stretch project: a textured quad, then instanced tiles, then a compute pass. Learn the CPU path first. It teaches the coordinate math and color rules that a GPU path still needs.

**Shortest path to graphics:** Advanced Rust → Graphics I → Graphics II. You can take Async and Systems afterward.

**Mastery project options:**

1. **Recommended:** build a small radar renderer from scratch. One crate for the raster core, one for the viewer. Use Coldfront as a reference, not as a copy.
2. Contribute to Coldfront. Pick a rendering, caching, or performance issue, write a short design note, implement it, and open a pull request.
3. Build the ClipNote Tauri app with a plugin. This is the original capstone, now placed where desktop architecture belongs.

Coldfront is GPL-3.0. Reading it for concepts is fine. If you copy code into your own project, keep the GPL-3.0 license or rewrite the implementation from scratch.

---

## Which milestone should I start?

Start with Expert unless you already write Rust comfortably. The Expert exit criteria are the prerequisite for Mastery. If you can already build a tested CLI with ownership, traits, iterators, and error handling, take the Expert quiz for Module 6. If you pass it cleanly, move to Mastery.

The old 12-week, 30-minute course is preserved under [`archive/12-week/`](archive/12-week/). It is source material and a reference, not the current schedule.
