# Mastery Module 5 — Systems: Unsafe, FFI, Memory, Performance

**Five sessions.** Goal: use `unsafe` and FFI only where they buy something, and measure performance instead of guessing.

This module is not a license to write unsafe code everywhere. Most Rust programs, including Coldfront's renderer, need none. The skill is knowing where the boundary belongs and how to document it.

---

## Session 1 — Unsafe contracts and raw pointers

**Recall (5 min):** What does `Pin` guarantee? What is the difference between `Send` and `Sync`?

**Theory (10 min):**

`unsafe` unlocks five powers:

1. Dereference a raw pointer.
2. Call an unsafe function or method.
3. Access or modify a mutable static.
4. Implement an unsafe trait.
5. Access fields of a `union`.

It does not turn off the borrow checker. It shifts the proof obligation to you.

A safety contract states the caller's obligations. A `// SAFETY:` comment explains why the current call satisfies them. If you cannot write that comment, the code is not ready.

Raw pointers do not have lifetimes or aliasing guarantees. `*const T` and `*mut T` can be null, dangling, or aliased. Convert to references only when you can prove validity.

**Practice (25 min):**

1. Write a function that takes a raw pointer and a length, checks for null, and creates a slice.
2. Write the `// SAFETY:` comment for every precondition.
3. Write a safe wrapper that enforces the preconditions.
4. Add a test for a null pointer and a zero length.
5. Read one `unsafe` block in the standard library. Identify the contract and the proof.

**Read:** `std::slice::from_raw_parts` documentation. Then find one `unsafe` block in `libcosmic` or a dependency and read its comment. If it has no comment, that is a warning sign.

**Reflect (5 min):** Which precondition is easiest to forget when calling `from_raw_parts`? How does your wrapper prevent it?

---

## Session 2 — `MaybeUninit`, layout, and aliasing

**Recall (5 min):** What are the five powers of `unsafe`? What belongs in a `// SAFETY:` comment?

**Theory (10 min):**

- `MaybeUninit<T>` represents a value that may not be initialized. You must not read it before writing.
- `std::mem::size_of`, `align_of`, and `offset_of` describe layout.
- `#[repr(C)]` gives a stable field order for FFI.
- `#[repr(transparent)]` gives a newtype the same layout as its field.
- Mutable aliasing is undefined behavior even if the code "works" in a test.
- `UnsafeCell<T>` is the only legal way to get interior mutability from a shared reference.

**Practice (25 min):**

1. Write a fixed-size buffer with `MaybeUninit<u8>` and initialize it element by element.
2. Use `assume_init` only after every element is written.
3. Write a `#[repr(C)]` struct and check its size and alignment.
4. Write a `#[repr(transparent)]` newtype around `u32` and verify the size.
5. Read the `UnsafeCell` documentation and explain why `RefCell` needs it.

**Reflect (5 min):** Why is "it works in release mode" not evidence that unsafe code is correct?

---

## Session 3 — FFI: calling C and being called from C

**Recall (5 min):** What does `#[repr(C)]` guarantee? What is `MaybeUninit` for?

**Theory (10 min):**

FFI crosses a boundary where Rust's guarantees stop.

- `extern "C"` declares a foreign function.
- `#[unsafe(no_mangle)]` exports a Rust function with a stable symbol name. Rust 2024 requires the unsafe attribute form because duplicate exported symbols can violate safety assumptions.
- C strings are null-terminated. `CStr` and `CString` handle the conversion.
- Ownership must be explicit. Who frees the returned pointer?
- `bindgen` generates bindings from a C header. Read the generated code; do not trust it blindly.
- A safe wrapper turns raw pointers, errno, and null returns into `Result` and owned values.

**Practice (25 min):**

1. Call `libc::getpid` or `libc::strlen` through FFI.
2. Write a safe wrapper with a documented contract.
3. Export a Rust function with `#[unsafe(no_mangle)] pub extern "C"`.
4. Call it from a tiny C program or a second Rust binary using `extern "C"`.
5. Handle a null return and an error code.
6. Write a test for the safe wrapper.

**Read:** The `libc` crate docs for one function. Then read a small `bindgen` output if you have a C header available. Note the raw types and the missing lifetimes.

**Reflect (5 min):** Where does ownership transfer across the FFI boundary? Who is responsible for freeing the value?

---

## Session 4 — Profiling and performance

**Recall (5 min):** What does `#[unsafe(no_mangle)]` do? Who owns a pointer returned from C?

**Theory (10 min):**

Measure before optimizing. The bottleneck is rarely where you guess.

- `cargo bench` with `criterion` gives stable measurements.
- `cargo flamegraph` shows where time is spent.
- `perf` gives hardware counters on Linux.
- Allocation counts often matter more than instruction counts in renderers.
- `Vec::with_capacity`, reusing buffers, and avoiding per-frame allocation can beat micro-optimizations.
- `black_box` prevents the optimizer from removing benchmark work.

**Practice (25 min):**

1. Benchmark your raster compositor at 416×220 and 1280×720.
2. Profile it with `cargo flamegraph`.
3. Find the top three costs. Write them down before changing code.
4. Reduce one allocation per frame by reusing a buffer.
5. Re-run the benchmark. Report the change.
6. Try one change that makes the code faster but harder to read. Decide whether it is worth it.

**Read:** `radar.rs` — `scale_raster`, `compose_viewport_layers`, and `blit_tiles`. Look for allocations, clones, and repeated conversions.

**Reflect (5 min):** Which optimization had the best ratio of speedup to complexity? Which one would you reject in review?

---

## Session 5 — Reading systems code and writing the safety case

**Recall (5 min):** What does `criterion` measure? Why use `black_box`?

**Theory (10 min):**

A safety case is a short written argument:

- What is the invariant?
- Who establishes it?
- Who preserves it?
- What happens if it is violated?
- How is it tested?

For FFI, add ownership, lifetime, and error-code rules. For unsafe code, add aliasing and initialization rules.

**Practice (25 min):**

1. Pick one unsafe block in a dependency or the standard library.
2. Write its safety case in your own words.
3. Write a safe wrapper for a small C function with tests.
4. Add a benchmark for the wrapper's overhead.
5. Add a `#![deny(unsafe_op_in_unsafe_fn)]` lint to a scratch crate and fix the warnings.

**Checkpoint:** Take [Quiz M5](../quizzes/mastery/m05.md) closed-book. Add a safety-case note to `progress.md` for the code you read.

**Reflect (5 min):** What would make you reject an unsafe block in code review, even if the tests pass?
