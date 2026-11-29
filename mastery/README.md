# Mastery Track

Mastery is project-driven. It covers the topics the Expert track deliberately leaves out: advanced type-system work, graphics rendering, async systems, unsafe boundaries, and desktop application architecture.

Finish [Expert](../expert/README.md) first, or pass its final quiz cleanly. The graphics modules assume you can read ownership, lifetimes, traits, and error handling without stopping to look them up.

## Time

About 8–10 weeks at 45–60 minutes per session. The project pace is yours. The modules are five sessions each; the project is open-ended but has a fixed rubric.

## Modules

| Module | Focus | Reference |
|--------|-------|-----------|
| [1. Advanced Rust and API design](m01-advanced-rust.md) | Lifetimes, variance, GATs, macros, error architecture, semver | `coldfront-core` public API |
| [2. Graphics I: raster](m02-graphics-raster.md) | RGBA, alpha, `image`, compositing, scaling, tile math, caching | `crates/coldfront-core/src/radar.rs` |
| [3. Graphics II: interactive and 3D](m03-graphics-interactive.md) | iced/libcosmic, canvas, input, redraw budgets, heightfields | `apps/cosmic-coldfront/src/view.rs`, `app.rs`, `relief.rs` |
| [4. Async and concurrency](m04-async-concurrency.md) | Futures, `Pin`, streams, tokio, cancellation, tracing | `mapload.rs`, `client.rs` |
| [5. Systems](m05-systems.md) | Unsafe contracts, FFI, memory layout, profiling | std and libcosmic internals |
| [6. Desktop and Tauri](m06-desktop-tauri.md) | Commands, state, IPC, plugins, capabilities, packaging | ClipNote Tauri |
| [7. Mastery project](m07-project.md) | Radar renderer, Coldfront contribution, or ClipNote Tauri | all of the above |

## Graphics path

If graphics is your priority, take this order:

1. Advanced Rust and API design.
2. Graphics I: raster.
3. Graphics II: interactive and 3D.
4. Async and concurrency.
5. Systems.
6. Desktop and Tauri.
7. Project.

You can start Graphics I immediately after Advanced Rust. The first graphics module uses local buffers and checked-in images, so async fetching is not required. Async becomes useful when you add tile downloads to the project.

## Reference project

Coldfront lives at:

```text
~/Projects/github/drmaas/coldfront
```

Read it in place. Do not modify it unless the user asks. Coldfront is GPL-3.0; if you copy code into your own project, keep the license or rewrite the implementation.

The graphics modules point to exact files and functions. Read the function, write down its inputs, outputs, and invariants, then reimplement a smaller version in `graphics-examples/` or your own crate.

## Projects

Two project specs are available:

- [Coldfront graphics project](projects/coldfront-graphics.md) — recommended for the graphics path.
- [ClipNote Tauri project](projects/clipnote-tauri.md) — the desktop application path.

You can also propose an open-source contribution to Coldfront or libcosmic. Use the rubric in [m07-project.md](m07-project.md).

## What Mastery is not

It is not a tour of every crate. It is a set of hard problems that force you to make design decisions: where ownership lives, where errors cross a boundary, how a frame budget is spent, and which abstraction earns its keep.

If a module feels like API memorization, stop and build the smaller version yourself. The code is the point.
