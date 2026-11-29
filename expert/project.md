# Expert Project — ClipNote Core and CLI

**Sessions 26–30.** A local notes manager with a tested core library and a command-line interface.

This is the Expert milestone project. It proves you can model data, handle errors, use iterators, write tests, and document a public API without leaning on a framework.

The Tauri version of ClipNote is a separate Mastery project. Do not add Tauri here.

---

## What you build

```text
clipnote/
├── Cargo.toml
├── README.md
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

The core crate has no CLI dependency. It can be tested with plain `cargo test`. The CLI is a thin adapter.

---

## Core data model

```rust
pub struct Note {
    pub id: u64,
    pub title: String,
    pub body: String,
    pub created_at: std::time::SystemTime,
}
```

`Note::new(title, body)` validates:

- Title is non-empty and at most 120 characters.
- Body is at most 10,000 characters.
- Returns `Result<Note, ClipError>`.

Validation lives in the constructor. A `Note` that exists is valid.

---

## Storage

`Store` is file-backed:

- `Store::new(dir: PathBuf) -> Result<Store, ClipError>` creates the directory when missing.
- `save(&self, note: &Note) -> Result<(), ClipError>` writes `{id}.json`.
- `load_all(&self) -> Result<Vec<Note>, ClipError>` reads every note and sorts by `created_at`.
- `get(&self, id: u64) -> Result<Option<Note>, ClipError>`.
- `delete(&self, id: u64) -> Result<(), ClipError>`.

Use `serde` with `#[derive(Serialize, Deserialize)]`. Handle every I/O and JSON error with `?` into `ClipError`.

IDs should be unique. A simple approach is a timestamp in milliseconds, or a `next_id` file. Document the choice.

---

## Search and stats

```rust
pub fn search<'a>(notes: &'a [Note], query: &str) -> Vec<&'a Note>;
pub fn word_frequency(notes: &[Note]) -> Vec<(String, u32)>;
```

- Search is a case-insensitive substring match on title and body.
- Word frequency counts words across all bodies, ignores punctuation, lowercases, and sorts descending by count.
- Use iterators and `HashMap::entry`.

---

## Error type

```rust
pub enum ClipError {
    Io(std::io::Error),
    InvalidNote(String),
    Json(serde_json::Error),
    NotFound(u64),
}
```

Use `thiserror` and write messages a user can understand. The CLI maps each variant to a readable line on stderr.

---

## CLI

```text
clipnote add "title" "body"
clipnote list
clipnote get <id>
clipnote delete <id>
clipnote search <query>
clipnote stats
```

Requirements:

- Missing arguments produce a usage message and a nonzero exit code.
- A missing note prints a friendly message, not a panic.
- `list` prints one line per note: id, title, created time.
- `search` prints matching titles and a short body excerpt.
- `stats` prints the top ten words.

`main` returns `ExitCode`. Keep it thin.

---

## Tests

At minimum:

- Validation rejects an empty title and an oversized body.
- Validation accepts a valid note.
- Store round trip: save, load, get, delete.
- Store returns `None` for a missing note.
- Search is case-insensitive and matches body text.
- Word frequency ignores punctuation and sorts correctly.
- CLI command functions handle a missing argument and a missing note.

Use `tempfile` for filesystem tests. Do not write into the repository.

---

## Definition of done

- `cargo fmt --check` clean.
- `cargo clippy --workspace --all-targets -- -W clippy::pedantic` clean.
- `cargo test --workspace` green.
- `cargo doc --no-deps` builds without warnings.
- Core crate has no CLI dependency.
- README explains build, run, storage, and one example session.
- Expert retrospective in `progress.md` is complete.

---

## Stretch goals

- Add tags to notes and filter by tag.
- Add a `--json` output mode for scripts.
- Add an import command for a plain-text file.
- Add a benchmark for word frequency on a large corpus.
- Add a small PNG export of note statistics using the `image` crate. This is a preview of the graphics track, not a requirement.

---

## Reference

The tested core logic lives in `examples/src/capstone.rs`. Read it, then write your own version. Do not copy it wholesale. The point is to make the design decisions yourself.
