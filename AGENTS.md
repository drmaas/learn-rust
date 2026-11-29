# AGENTS.md

## Project purpose

`learn-rust/` is a two-milestone Rust course for an experienced programmer who is new to Rust.

- **Expert** is a 30-session, 45-minute core-language track in `expert/`.
- **Mastery** is a project-driven advanced track in `mastery/`.
- The old 12-week, 30-minute course is archived in `archive/12-week/`.
- Learning-method research lives in `HOW-YOU-LEARN.md`.
- Setup instructions live in `SETUP.md`.
- Progress and spaced-repetition tracking live in `progress.md`.
- Quizzes live in `quizzes/expert/` and `quizzes/mastery/`.
- Compilable Rust examples live in `examples/` and `graphics-examples/`.
- The ClipNote Tauri capstone and the Coldfront graphics project live in `mastery/projects/`.
- The Anki deck source and generated package live in `anki/`.

## Repository conventions

- Prefer editing existing files over adding new files unless a new module, lesson, test, or resource is clearly needed.
- Keep the learner-facing tone practical, encouraging, concise, and explicit about the mental model behind Rust syntax.
- Use the learner's Java, Python, and TypeScript knowledge as a bridge, and call out where each analogy breaks.
- Explain both syntax and ownership/resource-management consequences.
- Use standard Rust terminology and current idioms.
- Keep Expert sessions small enough to finish in 45 minutes. Mastery sessions may run 45–60 minutes.
- Do not silently remove exercises, quizzes, answer explanations, or learning-science guidance when revising lessons.
- Use relative Markdown links that work from the file containing the link.
- Do not modify the Coldfront checkout at `~/Projects/github/drmaas/coldfront` unless the user asks. It is a read-only reference for the graphics modules.
- Coldfront is GPL-3.0. Do not copy its code into this repository without preserving the license and attribution.

## Verified Rust examples

The core examples live in `examples/`. Graphics examples live in `graphics-examples/`.

When adding or changing a Rust example:

1. Put the implementation in the appropriate module.
2. Add or update a `#[test]` that asserts the documented behavior.
3. Add an integration test when the public API or external-consumer behavior matters.
4. Keep deliberately invalid examples documented as comments with their expected compiler error; test the corrected version instead.
5. Use `#[should_panic(expected = "...")]` for intentional runtime panics.
6. Do not execute examples that intentionally crash the process.
7. Keep `examples/src/capstone.rs` clean under module-scoped `clippy::pedantic`; do not disable pedantic lints there without a specific, documented reason.
8. Keep `graphics-examples` tests deterministic. Use generated buffers or checked-in small fixtures, not network access.
9. Tauri command examples may test command logic as plain Rust functions. Do not add the full Tauri dependency to the examples crate unless system requirements and build impact are intentional.
10. Do not add `wgpu` to the default build. The GPU path is an optional Mastery exercise.

## Required verification

Run these commands from `examples/` after core Rust changes:

```bash
cargo fmt --check
cargo clippy --all-targets
cargo test
```

`cargo clippy --all-targets` must produce no warnings. The capstone module additionally enforces `clippy::pedantic`.

Run these commands from `graphics-examples/` after graphics changes:

```bash
cargo fmt --check
cargo clippy --all-targets
cargo test
```

For documentation-only changes, check links and code fences manually. If a code block is intended to be executable, ensure its corresponding tested implementation remains synchronized.

## Expert track

- Keep the 30-session structure: six modules, five sessions each.
- Every session uses the 5/10/25/5 rhythm: recall, theory, practice, reflection.
- Every fifth session is an integration exercise and a short quiz.
- The Expert project is a pure-Rust ClipNote core plus CLI. Do not add Tauri to Expert.
- Keep the exit criteria in `MILESTONES.md` synchronized with the modules and quizzes.

## Mastery track

- Keep graphics rendering in Mastery Modules 2 and 3. It depends on core ownership, traits, errors, and performance discipline.
- The raster module uses `crates/coldfront-core/src/radar.rs` as its main reference.
- The interactive module uses `apps/cosmic-coldfront/src/view.rs`, `app.rs`, and `crates/coldfront-core/src/relief.rs`.
- Keep the CPU raster path first. Treat wgpu as an optional extension.
- Mastery projects must include tests, a benchmark or measured frame budget, documentation, and a written design note.

## Lessons, quizzes, and spaced repetition

When changing a lesson:

- Update the corresponding quiz in `quizzes/expert/` or `quizzes/mastery/` if the concept, expected output, or terminology changes.
- Keep answer keys explanatory rather than merely providing a final answer.
- Preserve retrieval practice: questions should be answerable closed-book and include recall, prediction, compilation reasoning, and code writing.
- Update `progress.md` only when the learning workflow or tracked concepts change.
- Keep the Expert rhythm compatible with 45 minutes per session.
- Keep the Mastery rhythm compatible with 45–60 minutes per session.

When adding a new core concept, consider adding:

- A lesson explanation and hands-on exercise.
- A module quiz question and answer.
- A spaced-repetition card in `anki/cards.tsv`.
- A tested example in `examples/` or `graphics-examples/`.

## Anki deck

`anki/cards.tsv` is the editable source of truth. Keep each card on one line with exactly three tab-separated fields:

```text
front<TAB>back<TAB>tag
```

Tags use `expert-mNN` or `mastery-mNN`. The old `weekNN` tags are preserved for archived cards.

After changing cards, regenerate the package with the project-local virtual environment:

```bash
cd anki
.venv/bin/python build_deck.py
```

The generated `anki/rust_course.apkg` should contain the same card count as `cards.tsv`. Keep Rust syntax such as `Option<T>` escaped correctly in the generated deck; `build_deck.py` handles HTML escaping and code styling.

## Archive

`archive/12-week/` preserves the old course. Do not edit archived lessons to match new terminology unless the user asks. Add a short note in `archive/README.md` when the archive gains new material.

## What not to do

- Do not use AI-generated code as a substitute for understanding in learner-facing exercises.
- Do not introduce a new dependency when the standard library or an existing dependency is sufficient.
- Do not change toolchains, install global packages, deploy, push, commit, or reset repository history unless explicitly requested.
- Do not replace a tested course example with an untested Markdown-only snippet.
- Do not move graphics into Expert. The dependency order is wrong.
