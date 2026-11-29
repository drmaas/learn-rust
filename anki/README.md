# Rust Course — Anki Deck

A flashcard deck built from the course's spaced-repetition concepts and quiz bank: **137 atomic cards** across the Expert and Mastery tracks. Each card is tagged with the module it belongs to.

Cards follow good Anki practice: one fact per card, question on the front, concise answer on the back, with code styled in monospace.

---

## How to get the deck into Anki

### Option A — import the ready-made `.apkg` (easiest)

If `rust_course.apkg` exists in this folder:

1. Open Anki.
2. **File → Import** → select `rust_course.apkg`.
3. It lands in a deck named **"Rust Course (Expert + Mastery)"** with all tags.

If the `.apkg` isn't there yet, generate it (see "Regenerating" below) or use Option B.

### Option B — import `cards.tsv` directly (no tools needed)

`cards.tsv` is a plain tab-separated file Anki imports natively:

1. Open Anki.
2. **File → Import** → select `cards.tsv`.
3. In the import dialog, set: **Type** = `Basic`, **Deck** = your Rust deck, **Fields separated by** = Tab.
4. Import. (The third column — the module tag — appears as a third field; you can map it to a "Tags" field if you add one to the note type, or just ignore it.)

---

## Tags

| Tag | Track |
|-----|-------|
| `expert-m01` … `expert-m05` | Expert modules 1–5 |
| `mastery-m01` … `mastery-m06` | Mastery modules 1–6 |

There are no cards for the project modules (`expert-m06`, `mastery-m07`); those are assessed by the project rubric, not by recall.

Older `weekNN` tags are gone. If you have an existing deck from the 12-week course, search `tag:week01` and retag those cards, or import the new package into a fresh deck.

---

## The spaced-repetition workflow

- **When:** after each module's quiz, review that module's tagged cards (search `tag:expert-m02` in Anki's browser).
- **How:** do the cards normally — Anki's scheduler *is* spaced repetition, so it handles the +1/+3/+7/+14-day intervals for you.
- **Missed quiz questions:** if you miss a card, open the corresponding quiz in [`quizzes/expert/`](../quizzes/expert/) or [`quizzes/mastery/`](../quizzes/mastery/) for the deeper explanation.

---

## Regenerating the deck

If you edit `cards.tsv` (add your own cards, tweak wording) and want a fresh `.apkg`:

```bash
cd learn-rust/anki
python3 -m venv .venv
.venv/bin/pip install genanki
.venv/bin/python build_deck.py
```

The script reads `cards.tsv` and writes `rust_course.apkg`. The model and deck IDs are fixed, so re-importing updates the existing deck instead of creating a duplicate.

---

## File layout

```
anki/
├── README.md          ← you are here
├── cards.tsv          ← the source of truth (front, back, module tag) — editable
├── build_deck.py      ← genanki script that packs cards.tsv into the .apkg
└── rust_course.apkg   ← the ready-to-import deck (generated)
```

**Adding your own cards:** append lines to `cards.tsv` in the same `front\tback\ttag` format, then regenerate. Cards are one per line; keep each front/back on a single line (no tabs or newlines inside a field). Use an `expert-mNN` or `mastery-mNN` tag.
