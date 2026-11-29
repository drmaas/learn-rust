# Verified Course Examples

Every core code example from the Expert track, implemented as real, compilable Rust with `#[test]`s that assert the documented behavior.

```bash
cd examples
cargo test
cargo clippy --all-targets
```

The graphics examples live in [`../graphics-examples/`](../graphics-examples/). They follow the same rule: every documented behavior has a test.

**Quality bar:** default `clippy` is clean, and `clippy::pedantic` is enforced on the `capstone` module. The week modules preserve some teaching-oriented snippets, so pedantic is not enforced across the whole crate. The capstone is the production-style boundary: complete API documentation, `#[must_use]` annotations, and no pedantic warnings.

---

## How it maps to the course

The module names keep the original week numbers so the archived lessons and the new Expert modules can both point at them.

| Module | Course material |
|--------|-----------------|
| `learn` | HOW-YOU-LEARN.md ownership and lifetime examples |
| `w1` | Expert Module 1 — Foundations |
| `w2` | Expert Module 2 — Ownership and borrowing |
| `w3` | Expert Module 1 — Structs, enums, pattern matching |
| `w4` | Expert Module 2 — Errors and file processing |
| `w5` | Expert Module 3 — Collections, iterators, generics |
| `w6` | Expert Modules 3–4 — Traits, trait objects, closures, plugins |
| `w7` | Expert Module 4 — Crates, tests, docs, serialization |
| `w8` | Expert Module 5 — Smart pointers, lifetimes, memory |
| `w9` | Expert Module 5 — Threads, channels, async |
| `w10` | Mastery Module 5 — Unsafe and FFI |
| `w11` | Mastery Module 6 — Tauri command logic |
| `w12` | Mastery projects — capstone scaffolding notes |
| `capstone` | Expert project core and ClipNote Tauri core |
| `tests/plugin_registry.rs` | Trait-object plugin system used from outside the crate |
| `tests/capstone_store.rs` | ClipNote store used from outside the crate |

The archived 12-week lessons remain in [`../archive/12-week/`](../archive/12-week/) for extra explanations and exercises.

## How the example types are handled

- **Working examples** become functions with `#[test]`s that assert the documented output.
- **"Predict the output" examples** use the expected output as the assertion.
- **"Does this compile?" examples** are comments with the expected compiler error. The corrected version is tested.
- **Runtime panics** use `#[should_panic]` when the panic is the lesson, such as the `RefCell` double-borrow.
- **Tauri command examples** implement the command logic as plain functions and test it. The `#[tauri::command]` attribute needs the full Tauri crate and system webview libraries, so it is not a dependency here.
- **Examples that crash the process** are documented exercises, not tests.

## Dependencies

`tokio`, `futures`, `serde`/`serde_json`, `thiserror`, and `libc`, plus `tempfile` for filesystem tests.

## Adding a new example

1. Add the function to the relevant module, or create a new module if the topic is new.
2. Add a `#[test]` that asserts the documented behavior.
3. Run `cargo test` and `cargo clippy --all-targets`.
4. If you add to `src/capstone.rs`, keep the module pedantic-clean.
5. Update this mapping table and the lesson that uses the example.
