# Mastery Module 7 — Mastery Project

**Open-ended, rubric-based.** Pick one project and take it to a tested, documented, measured result.

The project is where Mastery stops being a reading list. You choose the constraints, make the design decisions, and defend them in writing.

---

## Choose one

### Option A — Radar renderer (recommended for the graphics path)

Build a small renderer from scratch, using Coldfront as a reference.

Two crates:

```text
radar-renderer/
├── crates/
│   └── radar-core/
│       ├── src/raster.rs
│       ├── src/camera.rs
│       ├── src/cache.rs
│       ├── src/compositor.rs
│       └── src/relief.rs
└── apps/
    └── radar-viewer/
        └── src/main.rs
```

`radar-core` owns:

- `Raster`, `Camera`, `Viewport`, `TileCache`, `Compositor`.
- Alpha model and coordinate spaces, documented.
- Compositing, scaling, cropping, and a simple heightfield renderer.
- Tests for pixel indexing, blending, crop edges, tile coverage, and empty fields.
- A `criterion` benchmark for a 416×220 and a 1280×720 frame.

`radar-viewer` owns:

- An iced or libcosmic app with flat and relief modes.
- Pan and zoom.
- A frame-time readout.
- A cache hit/miss readout.
- A screenshot in the README.

### Option B — Coldfront contribution

Pick a real issue in Coldfront. Good candidates:

- A renderer performance improvement with a benchmark.
- A cache metric or eviction improvement.
- A new radar layer or display mode.
- A test for a rendering edge case.
- A documentation improvement with a runnable example.

Requirements:

- Read `CONTRIBUTING.md` and `docs/architecture.md`.
- Write a short design note before coding.
- Keep the change focused.
- Run `just test` and `just check`.
- Open a pull request with a clear description.
- Respond to review feedback.

### Option C — ClipNote Tauri

Build the desktop app from [ClipNote Tauri](projects/clipnote-tauri.md). Use the Expert project's core library and add the Tauri layer and stats plugin.

Choose this if desktop architecture interests you more than rendering.

---

## Requirements for every option

### 1. Design note

One page in `progress.md`:

- Problem and constraints.
- Data model and ownership.
- Coordinate spaces or state boundaries.
- Error model.
- Test plan.
- Performance target.

### 2. Tests

- Unit tests for pure logic.
- Integration tests for the public API or command layer.
- Error-path tests, not only happy paths.
- Deterministic graphics tests: generated buffers or checked-in fixtures, no network.

### 3. Measurement

- A benchmark or a frame-time measurement.
- Before/after numbers for any optimization.
- A short explanation of what the number means.

### 4. Documentation

- README with build and run instructions.
- Public API docs with at least one runnable example.
- A short design note that explains the tradeoffs.

### 5. Review

Run the full verification set:

```bash
cargo fmt --check
cargo clippy --workspace --all-targets -- -W clippy::pedantic
cargo test --workspace
cargo doc --no-deps
```

For Tauri:

```bash
cargo tauri build
```

For Coldfront:

```bash
just test
just check
```

---

## Rubric

**Correctness**

- [ ] The public API has documented invariants.
- [ ] Error paths return typed errors, not panics.
- [ ] Tests cover normal, boundary, and failure cases.
- [ ] Graphics tests are deterministic.

**Ownership and architecture**

- [ ] The core has no UI or framework dependency.
- [ ] State ownership is explicit.
- [ ] Borrowing is used instead of unnecessary clones in hot paths.
- [ ] Unsafe code, if any, has a safety contract and a test.

**Performance**

- [ ] There is a benchmark or frame-time measurement.
- [ ] The hot path avoids per-frame allocation where practical.
- [ ] The README reports a number, not a claim.

**Documentation**

- [ ] README explains the project and how to run it.
- [ ] Public items have docs.
- [ ] A design note explains the tradeoffs.
- [ ] The graphics project documents its coordinate spaces and alpha model.

**Process**

- [ ] The design note was written before implementation.
- [ ] The change is focused; no unrelated refactors.
- [ ] Review feedback is addressed.
- [ ] The Mastery retrospective in `progress.md` is complete.

---

## Presentation

Write a short post or README section that answers:

1. What problem did you solve?
2. What did you measure?
3. What was the hardest design decision?
4. What would you do differently?
5. What did you learn about Rust that you could not have learned from a book?

This is the artifact that proves Mastery. It is also the thing you can show to a maintainer or an employer.

---

## After Mastery

Keep going with one of these:

- Read *Rust for Rustaceans* one chapter at a time.
- Read *Effective Rust* one item per day.
- Contribute a second change to Coldfront or libcosmic.
- Build a small tool you actually use.
- Teach a concept to someone else. Teaching exposes the gaps that reading hides.

The course ends here. The practice does not.
