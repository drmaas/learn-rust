# Expert Module 6 Quiz — Project and Integration

Answer closed-book, in writing. This quiz checks whether you can make design decisions, not whether you memorized a project.

## Questions

1. Why should the ClipNote core crate have no CLI dependency?
2. Where should note validation live, and why?
3. What belongs in `ClipError`, and how should the CLI map it?
4. Why is a file-per-note store easier to test than a single global file?
5. How do you make a filesystem test deterministic and isolated?
6. Why should `main` return `ExitCode` instead of calling `process::exit` in several places?
7. What does `#![warn(missing_docs)]` catch?
8. What is the difference between `cargo test` and `cargo test --doc`?
9. What does `clippy --pedantic` add over the default lints?
10. A search returns no matches. Is that an error? Why or why not?
11. Write the signature and a short body for `Store::get` that returns `Result<Option<Note>, ClipError>`.
12. You need to add tags to notes. What changes in the model, store, search, and CLI? Keep the answer to one sentence per layer.

## Answers and explanations

1. The core should be usable and testable without a terminal, a webview, or argument parsing. The CLI is an adapter; the core is the behavior.
2. Validation belongs in `Note::new`, so every constructed note is valid. Scattering validation across commands lets invalid states leak in.
3. `ClipError` should cover I/O, invalid notes, JSON, and not-found cases. The CLI maps each variant to a user-facing message and a nonzero exit code. It should not expose raw backtraces.
4. A file-per-note store has small, independent units. A test can write one file, read it back, and delete it without reasoning about a shared global state.
5. Use `tempfile::tempdir()` and pass the path into `Store::new`. Each test gets a fresh directory that is removed on drop.
6. A single `main` that returns `ExitCode` keeps error handling in one place and makes the success/failure contract explicit. Multiple `process::exit` calls bypass destructors and are hard to test.
7. It warns when a public item lacks a documentation comment. It does not check whether the docs are good, only whether they exist.
8. `cargo test` runs unit, integration, and doc tests. `cargo test --doc` runs only doc tests. Use the narrower command when iterating on documentation examples.
9. Pedantic enables a larger set of style and correctness lints, including some that are noisy for teaching code. Treat it as a strict review, and allow only with a documented reason.
10. No. An empty result is a valid outcome, not a failure. The UI should show "no matches" and keep the exit code at success.
11. Example:

```rust
pub fn get(&self, id: u64) -> Result<Option<Note>, ClipError> {
    let path = self.path_for(id);
    match std::fs::read_to_string(path) {
        Ok(json) => Ok(Some(serde_json::from_str(&json)?)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(ClipError::Io(error)),
    }
}
```

12. Model: add `tags: Vec<String>` and validate them. Store: serialize the new field with a default for old notes. Search: match tags as well as title and body. CLI: add `--tag` filters and print tags in `list`.
