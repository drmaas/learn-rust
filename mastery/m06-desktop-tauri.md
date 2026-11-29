# Mastery Module 6 — Desktop and Tauri

**Five sessions.** Goal: build a desktop application with a pure Rust core, a Tauri command layer, and a plugin.

The project spec is [ClipNote Tauri](projects/clipnote-tauri.md). You can also apply this module to a small Tauri front end for the radar renderer.

---

## Session 1 — Tauri architecture

**Recall (5 min):** What is the difference between a library error and an application error? Why keep the core free of framework types?

**Theory (10 min):**

A Tauri app has three layers:

1. **Core library.** Pure Rust. No Tauri imports. Testable with `cargo test`.
2. **Application layer.** Tauri builder, state, commands, IPC, windows, and plugins.
3. **Frontend.** HTML/CSS/JS or a framework. Normally imports `invoke` from `@tauri-apps/api/core` and calls commands through it.

The core owns behavior. The application layer owns wiring. The frontend owns presentation. When these blur, testing becomes hard and errors leak across the IPC boundary.

Tauri v2 uses capabilities and permissions. A command is not callable from the frontend unless a capability allows it.

The global `window.__TAURI__.core.invoke` form is only available when `app.withGlobalTauri` is enabled in `tauri.conf.json`. Prefer the package import unless the project intentionally enables that global API.

**Practice (25 min):**

1. Read the Tauri v2 "Architecture" and "Calling Rust from the Frontend" pages.
2. Scaffold a vanilla HTML/JS app with `cargo tauri dev`.
3. Add one command that returns a greeting.
4. Call it from the frontend.
5. Add a second command that returns a `Result` and show the error in the UI.
6. Draw the three layers on paper and label which crate owns each file.

**Reflect (5 min):** Which layer would you change to swap the frontend framework? Which layer would stay untouched?

---

## Session 2 — Commands, state, and error mapping

**Recall (5 min):** What are the three layers of a Tauri app? Where does validation belong?

**Theory (10 min):**

- `#[tauri::command]` exposes a Rust function to the frontend.
- `State<T>` injects managed state. Use `Mutex` or `RwLock` around mutable core state.
- Async commands run on the async runtime. Do not block the main thread.
- Return `Result<T, E>` where `E: Serialize`. Map core errors to a small frontend-facing error type.
- The frontend should never see a panic, a raw `io::Error`, or a Rust backtrace.

**Practice (25 min):**

1. Add `AppState { store: Mutex<Store> }` to the app.
2. Implement commands for create, list, get, delete, search, and stats.
3. Make search and stats async with a short `tokio::time::sleep` to exercise the async path.
4. Map `ClipError` to a `CommandError { code, message }`.
5. Show errors in the frontend in a status area.
6. Test the command logic as plain functions, without booting a webview.

**Reflect (5 min):** Which error variant needs a different UI treatment: validation, not found, or I/O? Why?

---

## Session 3 — Plugins and capabilities

**Recall (5 min):** What does `State<T>` inject? Why should the frontend not see raw Rust errors?

**Theory (10 min):**

A Tauri plugin is a separate crate that can add commands, state, setup hooks, and permissions.

- `tauri::plugin::Builder` defines the plugin.
- `invoke_handler` registers plugin commands.
- A capability file grants the frontend permission to call them.
- Removing the plugin crate should break the build or the call, which proves the boundary is real.

Plugins are for reusable behavior, not for avoiding a module. Extract a plugin when the behavior has its own API, permissions, or distribution story.

**Practice (25 min):**

1. Create `crates/tauri-plugin-clipnote-stats`.
2. Move the stats command into the plugin.
3. Add a `setup` hook that logs initialization.
4. Register the plugin with `.plugin(...)`.
5. Add a capability entry for the stats command.
6. Remove the in-app stats command.
7. Verify the app still shows stats through the plugin.
8. Comment out the plugin and confirm the call fails.

**Reflect (5 min):** What made the stats feature a good plugin candidate? What would have made it a bad one?

---

## Session 4 — Frontend, packaging, and failure paths

**Recall (5 min):** What does a capability file do? Why does removing the plugin prove the boundary?

**Theory (10 min):**

A desktop app has to survive real user behavior: empty input, double clicks, missing files, a closed window, a slow disk.

- Disable buttons while a command is in flight.
- Show validation errors next to the input, not only in a toast.
- Keep the frontend state minimal; the Rust core is the source of truth.
- Package with `cargo tauri build`. Test the packaged binary, not only `cargo tauri dev`.
- Check the app on a clean user account or a fresh config directory.

**Practice (25 min):**

1. Add loading and disabled states to every command button.
2. Test: empty title, oversized body, delete twice, search with no matches, missing data directory.
3. Add a "reload" action that re-reads notes from disk.
4. Build the release package.
5. Run the packaged app and repeat the failure tests.
6. Write the README: build, run, data location, plugin permissions.

**Reflect (5 min):** Which failure looked fine in development but felt wrong in the packaged app?

---

## Session 5 — Review and rubric

**Recall (5 min):** What are the three layers? What does a capability grant?

**Theory (10 min):**

A desktop app review checks architecture, error handling, permissions, and packaging. The Rust code can be perfect and the app still fail because a capability is missing or the data directory is wrong.

**Practice (25 min):**

Run the full rubric in [ClipNote Tauri](projects/clipnote-tauri.md):

```bash
cargo fmt --check
cargo clippy --workspace --all-targets -- -W clippy::pedantic
cargo test --workspace
cargo tauri build
```

Then do a manual pass:

- Create, list, get, delete, search, stats.
- Every error path.
- Restart the app and confirm data persists.
- Remove the plugin and confirm the build or call fails.
- Read the capability file and explain every permission.

**Checkpoint:** Take [Quiz M6](../quizzes/mastery/m06.md) closed-book. Write a short architecture review in `progress.md`: layers, state ownership, error boundary, plugin boundary, packaging risks.

**Reflect (5 min):** Which part of the app would you rewrite if you had to support a second frontend?

---

## Next

Continue to [the Mastery project](m07-project.md). You can use the Tauri app as the project, or switch to the graphics project if rendering is the priority.
