# Expert Track

Thirty sessions. About 45 minutes each. The goal is core Rust fluency and one tested CLI project.

## How the track works

- Six modules, five sessions each.
- Every session follows the same 5/10/25/5 rhythm: recall, theory, practice, reflection.
- Session 5 of each module is an integration exercise plus a short quiz.
- The last module is the project. There is no new syntax to learn there; you apply what you already know.

## Schedule

| Module | Sessions | Theme | Quiz |
|--------|----------|-------|------|
| [1. Foundations](module-01-foundations.md) | 1–5 | Cargo, syntax, control flow, strings, structs, enums | [Quiz 1](../quizzes/expert/module-01.md) |
| [2. Ownership and errors](module-02-ownership-errors.md) | 6–10 | Moves, borrowing, lifetimes, `Result`, custom errors | [Quiz 2](../quizzes/expert/module-02.md) |
| [3. Collections and iterators](module-03-collections-iterators.md) | 11–15 | `Vec`, `HashMap`, iterator chains, closures, generics | [Quiz 3](../quizzes/expert/module-03.md) |
| [4. Traits and architecture](module-04-traits-architecture.md) | 16–20 | Traits, `dyn`, modules, crates, tests, docs | [Quiz 4](../quizzes/expert/module-04.md) |
| [5. Memory and concurrency](module-05-memory-concurrency.md) | 21–25 | Smart pointers, lifetimes, threads, channels, async basics | [Quiz 5](../quizzes/expert/module-05.md) |
| [6. Expert project](module-06-project.md) | 26–30 | Design, build, test, document the ClipNote CLI | [Quiz 6](../quizzes/expert/module-06.md) |

## What you need

- Rust toolchain, editor, `rustfmt`, `clippy`. See [SETUP.md](../SETUP.md).
- A scratch directory for tiny programs. Throw most of them away.
- `progress.md` open in another window.
- No AI or autocomplete while writing exercises.

## What you do not need

- Tauri
- A GUI toolkit
- Async runtimes beyond the tokio introduction in Module 5
- Any domain knowledge outside small command-line programs

## The project

The Expert project is the ClipNote core library plus a CLI. You will build a note model, validation, file-backed storage, search, and word frequency, then expose the operations through a command-line interface. The tested implementation in `examples/src/capstone.rs` is the reference for the core logic.

The Tauri version of ClipNote is a Mastery project. Expert stops at the library and CLI.

## When you finish

Take the Module 6 quiz. Fill in the Expert retrospective in `progress.md`. If any exit criterion is unchecked, repeat the module that covers it before starting [Mastery](../mastery/README.md).

The full exit criteria live in [MILESTONES.md](../MILESTONES.md#milestone-1--expert).
