# How You Learn — the research, applied

This course is built on findings from cognitive science about how people learn skills, especially programming languages. The schedule has changed from the old 12-week, 30-minute version, but the learning principles are the same.

---

## 1. The testing effect (retrieval practice)

**The research:** Re-reading and re-watching material creates an illusion of competence. It feels like learning but produces weak, fragile memory. Actively retrieving information builds durable memory and transfer. This is one of the most reliable findings in cognitive science (Brown, Roediger & McDaniel, *Make It Stick*).

**How the course applies it:**

- Every session starts with a five-minute recall task. Write the answer before opening the lesson.
- Every fifth session is an integration exercise and a short quiz.
- Exercises ask you to write code and check it, not read code and nod.
- `progress.md` asks you to explain the day's idea in your own words. If you cannot explain it simply, you do not know it yet.

Retrieval feels harder than re-reading. That struggle is the point. It is a desirable difficulty. If a session feels easy, you are probably not learning much.

---

## 2. The spacing effect

**The research:** Spreading practice over time beats cramming, even when total time is equal. Memory decays, and reconstructing an idea after decay strengthens it (Yuan et al., 2022).

**How the course applies it:**

- One main concept per Expert session.
- Each module opens by recalling the previous module.
- `progress.md` tracks a 1/3/7/14-day review schedule.
- The fifth session of each module redoes an exercise from an earlier day.
- Mastery modules revisit Expert concepts inside larger projects instead of repeating them as isolated drills.

Thirty sessions at 45 minutes is not a cram. It is a deliberate distribution. Do not compress two sessions into one long evening.

---

## 3. Interleaving

**The research:** Mixing related skills in one practice block beats blocking them, even though it feels harder. Interleaving improves discrimination between similar problems and transfer to new ones.

**How the course applies it:**

- Module integration sessions mix the new concept with earlier ones.
- Mastery projects force you to use ownership, traits, errors, tests, and performance in the same codebase.
- Graphics modules alternate between math, image handling, and UI code instead of spending a week on one narrow API.

---

## 4. Deliberate practice

**The research:** Improvement comes from practicing just beyond your current ability, with a specific goal and immediate feedback (Ericsson & Pool, *Peak*).

**How the course applies it:**

- Expert exercises are slightly uncomfortable but finishable in 25 minutes.
- The compiler is your coach. Rust's errors are detailed and often include the fix.
- `clippy --pedantic` gives expert-level feedback from day one.
- Mastery uses projects with explicit acceptance criteria: tests, benchmarks, docs, and a review rubric.
- If an exercise is trivial, the module tells you how to make it harder.

---

## 5. The generation effect

**The research:** Producing an answer before seeing the correct one improves learning, even when your first answer is wrong.

**How the course applies it:**

- Many exercises are prediction tasks: what does this print, does it compile, why not?
- You write code by hand before compiling.
- You break working code on purpose and explain the error.
- Mastery asks you to predict frame cost, cache behavior, or borrow-checker failures before measuring.

---

## 6. Transfer: building on what you already know

**The research:** New learning attaches to prior knowledge. Mapping new concepts onto familiar ones accelerates learning, as long as you notice where the analogy breaks (corrode.dev's *Flattening Rust's Learning Curve*).

**How the course applies it:** Every core concept gets a map from Java, Python, or TypeScript.

| Rust | Java | Python | TypeScript |
|------|------|--------|------------|
| `struct` | class (data only, no inheritance) | dataclass | interface/type |
| `enum` | sealed class / enum | — | discriminated union |
| `trait` | interface | protocol/ABC | interface |
| `Option<T>` | `Optional<T>` | `None` | `T \| undefined` |
| `Result<T,E>` | exceptions (but it is a value) | exceptions | thrown errors |
| `match` | `switch` (more powerful) | `match` | `switch` |
| `let` (immutable) | `final` | — | `const` |
| `&str` / `String` | `String` | `str` | `string` |
| iterator combinators | streams | list comprehensions | array methods |

**Where you must unlearn:**

- Values move. Passing a `String` to a function transfers ownership.
- Mutability is explicit with `mut`.
- Errors are values, not exceptions.
- There is no inheritance. Traits, generics, and composition replace it.
- References cannot outlive their data. Lifetimes make that visible.

The Expert track spends all of Module 2 on this shift. That is deliberate.

---

## 7. The four facets of a language

**The research:** Learning a language means learning four things: syntax and semantics, the paradigm, the artifact ecosystem (build, run, packages), and tooling. Confusing them causes frustration. You debug your code when the real problem is the toolchain.

**How the course applies it:** Each Expert module tags concepts with the facet they belong to. Module 1 introduces all four: Cargo is ecosystem, `fmt`/`clippy`/rust-analyzer are tooling, ownership is semantics, expression-oriented code is paradigm. When something breaks, ask which facet failed.

---

## 8. Focused and diffuse thinking

**The research:** Intense focus explores a narrow solution space. Relaxed thinking connects ideas across your experience. Getting unstuck often requires stopping (Oakley, *A Mind for Numbers*).

**How the course applies it:**

- Set a ten-minute timer on a stubborn error. If it is still stuck, write it in `progress.md` and stop.
- Walk away from borrow-checker problems. A shower or a short walk works.
- Do not spend the whole 45 minutes smashing one compiler error. The next session will be more productive.

---

## 9. Feedback and reading real code

**The research:** Expert performance depends on a large library of recognized patterns. That library comes from reading high-quality code, not only from writing your own.

**How the course applies it:**

- Expert has a short reading assignment in most sessions: a standard-library function, a crate API, or a small source file.
- Mastery reads Coldfront end to end: raster math, relief rendering, canvas programs, tile caching, and app state.
- You will not understand everything on the first read. That is expected. Pattern recognition compounds.

---

## 10. Muscle memory and effortful writing

**The research:** Fluency requires typing the language without stumbling. It is a physical skill, not only a conceptual one. Code completion can block that stage.

**How the course applies it:**

- Type every exercise by hand.
- Predict output before running.
- Read the syntax errors you create. They build intuition for Rust's diagnostics.
- Mastery keeps the same rule for project code. Use rust-analyzer for navigation, not for writing the first draft.

---

## 11. Sleep, exercise, and the body

**The research:** Memory consolidation happens during sleep. Exercise improves learning and retention.

**How the course applies it:** 45 minutes is sustainable because it is small enough to repeat. Protect your sleep. The best study habit is going to bed on time after a practice session.

---

## 12. Project-based learning for Mastery

**The research:** Novices benefit from worked examples and isolated drills. More advanced learners benefit from projects with real constraints, ambiguous decisions, and feedback from execution.

**How the course applies it:**

- Expert uses small, focused exercises. The goal is fluency.
- Mastery uses projects. The goal is judgment.
- Graphics work is split into a pure raster core and an interactive renderer. Each layer can be tested on its own.
- The Mastery project has a rubric: correctness, tests, performance, documentation, and a written design note.

This is also why graphics sits in Mastery. A renderer is a project-shaped problem. It needs the core language to be automatic before the domain constraints become the interesting part.

---

## What the research says not to do

- Do not re-read the Book cover to cover without writing code. That is the illusion of competence.
- Do not watch tutorials passively.
- Do not use AI or autocomplete to write exercises. You cannot explain code you did not write.
- Do not learn a new domain and a new language at the same time. Expert uses programs you already understand.
- Do not cram. Thirty 45-minute sessions beat a few long weekends.
- Do not skip the recall step because it feels slow. It is the part that makes the rest stick.

---

## The mindset shift that matters most

From corrode.dev's *Flattening Rust's Learning Curve*:

> Let your guard down. Treat the borrow checker as a co-author, not an adversary.

Junior developers with no habits from other languages often learn Rust faster than senior engineers who think they already know how programming works. When you fight the compiler, it usually exposes a design flaw. The wall is the lesson.

You will hit walls in Expert Module 2 (ownership) and Module 5 (lifetimes and shared state). Everyone does. Keep going.
