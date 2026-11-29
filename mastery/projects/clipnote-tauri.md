# Mastery Project — ClipNote Tauri

**The desktop application path.** Build a working Tauri app with a pure Rust core, a command layer, and a stats plugin.

This is the original capstone, moved to Mastery where desktop architecture belongs. Start from the Expert project's core library. If you skipped that project, build the core first.

---

## What you build

```text
clipnote/
├── Cargo.toml
├── apps/
│   └── clipnote-app/
│       ├── src/
│       │   ├── main.rs
│       │   ├── commands.rs
│       │   └── state.rs
│       └── ui/
│           ├── index.html
│           └── app.js
└── crates/
    ├── clipnote-core/
    │   └── src/
    │       ├── lib.rs
    │       ├── note.rs
    │       ├── store.rs
    │       ├── search.rs
    │       └── error.rs
    └── tauri-plugin-clipnote-stats/
        └── src/lib.rs
```

The core has no Tauri dependency. The app layer wires it to the frontend. The plugin owns the stats command and its permission.

---

## Milestone 0 — Scaffold and design

1. Install Tauri Linux dependencies. See [SETUP.md](../../SETUP.md).
2. Scaffold with `sh <(curl https://create.tauri.app/sh)`. Choose vanilla HTML/JS.
3. Confirm `cargo tauri dev` opens the default window.
4. Put the app in `apps/clipnote-app/` and the core in `crates/clipnote-core/`.
5. Write the design note in `progress.md`: module layout, command list, error model, storage layout, capability plan.

Definition of done: default app runs; workspace compiles; design note exists.

---

## Milestone 1 — Core library

Use the Expert project's core. If you are starting fresh:

- `Note` with validation.
- `Store` with file-backed JSON persistence.
- `search` and `word_frequency`.
- `ClipError` with `thiserror`.
- Unit tests, integration tests, and `clippy --pedantic` clean.

Definition of done: `cargo test -p clipnote-core` green; no Tauri imports in the core.

---

## Milestone 2 — Commands, state, IPC

In `apps/clipnote-app`:

```rust
pub struct AppState {
    pub store: std::sync::Mutex<clipnote_core::store::Store>,
}
```

Commands:

- `create_note(state, title, body) -> Result<u64, CommandError>` — sync.
- `list_notes(state) -> Result<Vec<Note>, CommandError>` — sync.
- `get_note(state, id) -> Result<Note, CommandError>` — sync.
- `delete_note(state, id) -> Result<(), CommandError>` — sync.
- `search_notes(state, query) -> Result<Vec<Note>, CommandError>` — async.
- `note_stats(state) -> Result<Vec<(String, u32)>, CommandError>` — async.

Map `ClipError` to a `CommandError { code, message }`. The frontend shows the message, never a panic or a raw Rust error.

Frontend:

- Title input, body textarea, create button.
- List, get, delete, search, stats.
- Loading states and disabled buttons.
- A status area for errors.

Definition of done: all operations work in the running app, and every error path shows a readable message.

---

## Milestone 3 — Plugin and capability

1. Create `crates/tauri-plugin-clipnote-stats`.
2. Move the stats command into the plugin.
3. Add a `setup` hook that logs initialization.
4. Register the plugin with `.plugin(...)`.
5. Add a capability entry for the stats command.
6. Remove the in-app stats command.
7. Verify the app still shows stats through the plugin.
8. Comment out the plugin and confirm the build or call fails.

Definition of done: the plugin boundary is real, and the capability is minimal.

---

## Milestone 4 — Polish and review

1. `cargo clippy --workspace --all-targets -- -W clippy::pedantic` clean.
2. `#![warn(missing_docs)]` clean on the core.
3. `cargo doc --no-deps` builds.
4. README covers build, run, data location, plugin permissions, and one example session.
5. Manual test pass: create, list, get, delete, search, stats, and every failure path.
6. Build the release package with `cargo tauri build` and test the packaged binary.
7. Fill in the Mastery retrospective in `progress.md`.

Definition of done: the rubric below is fully checked.

---

## Rubric

**Core Rust**

- [ ] `Note` validation returns `Result`, not panics.
- [ ] Custom `ClipError` with `thiserror`; `?` used throughout.
- [ ] Ownership and borrowing are explicit; no unnecessary clones in hot paths.
- [ ] Iterators used for search and frequency.
- [ ] Async command(s) present and correct.
- [ ] No `unsafe`.

**Architecture**

- [ ] Core has no Tauri dependency and is fully unit-tested.
- [ ] Plugin is a separate crate registered with `.plugin(...)`.
- [ ] Capability grants only the plugin command.
- [ ] Workspace layout is clean.

**Quality**

- [ ] `cargo test --workspace` green.
- [ ] `cargo clippy --workspace --all-targets -- -W clippy::pedantic` clean.
- [ ] Docs build with no warnings.
- [ ] README present.
- [ ] Frontend shows errors gracefully.
- [ ] Packaged app runs.

**Stretch**

- [ ] Tray icon or keyboard shortcut.
- [ ] Async import from a file with `tokio::fs`.
- [ ] A documented `unsafe`/FFI feature with a safety contract.
- [ ] Publish the plugin to crates.io or prepare it for publication.

---

## After the project

Use the Mastery review in [m07-project.md](../m07-project.md). Then consider a real contribution to Tauri, a plugin you use, or Coldfront.
