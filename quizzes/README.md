# Quiz Bank

A reusable question bank for the Expert and Mastery tracks. The questions are built on retrieval practice: answer closed-book, then check the explanation and mark every miss.

Each quiz has two sections:

1. **Questions** — answer these in writing before scrolling.
2. **Answers and explanations** — check after you have answered. The explanation matters more than the letter of the answer.

---

## How to use it

**Expert:** take one quiz at the end of each module, after Session 5, 10, 15, 20, 25, and 30. Timebox it to about 15 minutes inside that session's 25-minute practice block. Mark unanswered questions for the next spaced review rather than extending the session.

**Mastery:** take one quiz at the end of each module. The quizzes are shorter; the project review carries more weight.

**Rules:**

1. **No peeking.** Write your answer before reading the key. A wrong retrieval is still useful.
2. **Predict before running.** For code questions, write your guess before compiling.
3. **Mark your misses.** Add `Missed: Q3, Q7` at the top of the quiz file.
4. **Revisit on the spacing schedule.** +1 day, +3 days, +7 days, +14 days.

When you miss a question, ask which module covered it and what your mental model got wrong. The quiz is a diagnostic, not a score.

---

## Expert quizzes

| Quiz | Module | Questions |
|------|--------|-----------|
| [Module 1](expert/module-01.md) | Foundations | 12 |
| [Module 2](expert/module-02.md) | Ownership and errors | 12 |
| [Module 3](expert/module-03.md) | Collections, iterators, closures, generics | 12 |
| [Module 4](expert/module-04.md) | Traits, modules, tests, docs | 12 |
| [Module 5](expert/module-05.md) | Memory and concurrency | 12 |
| [Module 6](expert/module-06.md) | Project and integration | 12 |

## Mastery quizzes

| Quiz | Module | Questions |
|------|--------|-----------|
| [M1](mastery/m01.md) | Advanced Rust and API design | 10 |
| [M2](mastery/m02.md) | Graphics I: raster | 10 |
| [M3](mastery/m03.md) | Graphics II: interactive and 3D | 10 |
| [M4](mastery/m04.md) | Async and concurrency | 10 |
| [M5](mastery/m05.md) | Systems | 10 |
| [M6](mastery/m06.md) | Desktop and Tauri | 10 |

**Total: 132 questions.**

---

## Question types

- **Concept recall** — state the ownership rules, the borrowing rules, the cache key.
- **Predict the output** — what prints, does it compile, why not.
- **Design** — which error type, which ownership model, which layer.
- **Write code** — a function, a test, a small struct.
- **Read real code** — find the invariant in a Coldfront function.

---

## Spacing schedule for missed questions

| Interval | Action |
|----------|--------|
| +1 day | Re-answer from memory |
| +3 days | Re-answer; retype code answers |
| +7 days | Re-answer; reread the module section if still wrong |
| +14 days | Re-answer; explain the concept to someone else |

The old 12-week quiz bank is preserved in [`archive/12-week/quizzes/`](../archive/12-week/quizzes/).
