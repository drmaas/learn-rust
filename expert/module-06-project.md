# Module 6 — Expert Project: ClipNote Core and CLI

**Sessions 26–30.** Goal: apply the whole Expert track to one tested, documented Rust project.

The full spec is in [project.md](project.md). Read it before Session 26. The tested core logic already exists in `examples/src/capstone.rs`; use it as a reference, not as a copy-paste target.

---

## Session 26 — Design and module layout

**Recall (5 min):** What are the three ownership rules? What does `?` do? Why is `dyn Trait` useful in a plugin registry?

**Theory (10 min):**

Design the project before writing code. A small design note saves hours of refactoring.

Decide:

- The public operations: create, list, get, delete, search, stats.
- The data model: `Note`, `NoteId`, validation rules.
- The error model: I/O, invalid input, missing note, serialization.
- The storage format: one JSON file per note, or one file for all notes.
- The CLI surface: commands, arguments, output, exit codes.
- The test plan: unit, integration, and error paths.

Keep the core free of CLI concerns. The CLI parses arguments and formats output; the core owns behavior.

**Practice (25 min):**

Write the design note in `progress.md`:

1. Module layout.
2. Public API signatures.
3. Error enum variants.
4. Storage layout.
5. CLI commands.
6. Test list.

Then scaffold the workspace:

```text
clipnote/
├── Cargo.toml
├── crates/
│   └── clipnote-core/
│       ├── Cargo.toml
│       └── src/
│           ├── lib.rs
│           ├── note.rs
│           ├── store.rs
│           ├── search.rs
│           └── error.rs
└── apps/
    └── clipnote-cli/
        ├── Cargo.toml
        └── src/main.rs
```

Run `cargo check --workspace`.

**Reflect (5 min):** Which design decision is most likely to change after the first implementation? Write it down.

---

## Session 27 — Core model, store, search

**Recall (5 min):** What belongs in the core crate, and what belongs in the CLI crate?

**Theory (10 min):**

The core is a library. It should compile and test without the CLI. Use `thiserror` for a typed error enum. Use `serde` for JSON. Use `tempfile` in tests so the filesystem tests are isolated.

Validation belongs in the constructor, not in every caller. A `Note` that exists should already be valid.

**Practice (25 min):**

Implement:

- `Note::new(title, body) -> Result<Note, ClipError>` with title length and body length checks.
- `Store::new(dir)` that creates the directory.
- `save`, `load_all`, `get`, `delete`.
- `search(notes, query)` with case-insensitive matching.
- `word_frequency(notes)` with `HashMap` and `entry`.

Write unit tests for validation, a save/load/delete round trip, search, and word frequency. Use `tempfile::tempdir()`.

Run `cargo test -p clipnote-core`.

Tested reference: `examples/src/capstone.rs`.

**Reflect (5 min):** Which error variant was hardest to design? Does the caller get enough information to act?

---

## Session 28 — CLI, errors, tests

**Recall (5 min):** Why should validation live in `Note::new` instead of the CLI?

**Theory (10 min):**

A CLI is an adapter. Parse arguments, call the core, print results, map errors to messages, and return an exit code.

Keep `main` small:

```rust
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}
```

Use `std::env::args` or `clap`. For Expert, `std::env::args` is enough. Add `clap` only if argument parsing starts to obscure the logic.

**Practice (25 min):**

Implement commands:

```text
clipnote add "title" "body"
clipnote list
clipnote get <id>
clipnote delete <id>
clipnote search <query>
clipnote stats
```

Add integration tests that run the core through the CLI's command functions, not through a shell. Test missing arguments, a missing note, an empty title, and a search with no matches.

Run `cargo test --workspace`.

**Reflect (5 min):** Which error message would confuse a user? Rewrite it.

---

## Session 29 — Docs, README, pedantic clippy

**Recall (5 min):** What is the difference between a unit test and an integration test in this project?

**Theory (10 min):**

Public APIs need docs. Add `//!` to `lib.rs`, `///` to public items, and one runnable doc example. Add `#![warn(missing_docs)]`.

Run pedantic clippy and fix the warnings. If a lint is wrong for the API, add a narrow `#[allow]` with a comment explaining why.

A README should cover what the project is, how to build, how to run, the storage format, and one example session.

**Practice (25 min):**

- Add crate-level and item-level docs.
- Add a doc test that creates a note and searches for it.
- Run `cargo doc --open` and read the public API as a user.
- Run `cargo clippy --workspace --all-targets -- -W clippy::pedantic`.
- Write the README.
- Add a `.gitignore` for `target/` and local note data.

**Reflect (5 min):** What did the docs reveal about the API that tests did not?

---

## Session 30 — Final quiz, review, retrospective

**Recall (5 min):** Without looking, list the six Expert modules and one key idea from each.

**Theory (10 min):**

Review is not re-reading. Review is retrieval, explanation, and one more small implementation.

Use the final quiz to find weak spots. Then read one real Rust file from a crate you use, such as `std::fs::read_to_string` or a small function in `serde`. Trace the types and error path.

**Practice and checkpoint (25 min):**

1. Spend 15 minutes on [Quiz 6](../quizzes/expert/module-06.md). Mark unanswered questions for spaced review.
2. Use the remaining 10 minutes for verification. Start the automated checks together:

```bash
cargo fmt --check
cargo clippy --workspace --all-targets -- -W clippy::pedantic
cargo test --workspace
cargo doc --no-deps
```

3. While they run, do a manual pass: add, list, get, delete, search, stats, and one representative failure. Record any unfinished checks for immediate follow-up.
4. Fill in the Expert retrospective during the reflection block.
5. If any exit criterion is unchecked, schedule the relevant module again.

**Reflect (5 min):** What can you now read in Rust that looked impossible in Session 1? What still looks impossible?

**Next:** [Mastery](../mastery/README.md). Start with Advanced Rust and API design, then go straight to Graphics I if rendering is your priority.
