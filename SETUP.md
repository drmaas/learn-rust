# Setup

Setup has two parts. Do the base setup before Expert. Do the Mastery setup only when you reach Mastery.

---

# Part 1 — Base setup (before Expert)

About 30–60 minutes. One time.

## 1. Install the Rust toolchain

`rustup` installs and updates `rustc`, `cargo`, and the standard tools.

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
```

Verify:

```bash
rustc --version
cargo --version
```

Add the formatter and linter:

```bash
rustup component add rustfmt clippy
```

What each tool does:

- `rustc` compiles.
- `cargo run` compiles and runs.
- `cargo fmt` formats.
- `cargo clippy` lints.
- `cargo test` runs unit, integration, and doc tests.
- `cargo doc` builds documentation.

## 2. Editor

VS Code with the **rust-analyzer** extension is the smoothest path on Linux. Error Lens and Even Better TOML are useful additions.

rust-analyzer is for navigation, hover docs, and inline errors. While learning, type code manually. Do not use autocomplete to write exercises.

## 3. First project

```bash
cargo new hello
cd hello
cargo run
cargo fmt
cargo clippy
cargo test
```

If all five commands work, the base toolchain is ready.

## 4. Optional tools

- `cargo-edit` for `cargo add` on older toolchains. Modern Cargo includes `cargo add`.
- `cargo-watch` for automatic rebuilds: `cargo install cargo-watch`.
- Rust Playground: https://play.rust-lang.org for throwaway snippets.

## 5. Start Expert

Read [HOW-YOU-LEARN.md](HOW-YOU-LEARN.md), open [progress.md](progress.md), and start [expert/module-01-foundations.md](expert/module-01-foundations.md).

---

# Part 2 — Mastery setup

Install this when you finish Expert. It is not needed for the 30-day track.

## 1. Rust version

Mastery uses current stable Rust. Coldfront's `rust-toolchain.toml` selects a version, and current libcosmic rejects compilers older than 1.93. Update before building Coldfront or libcosmic:

```bash
rustup update stable
rustc --version
```

## 2. Tauri Linux dependencies

Tauri uses the system webview. On Debian or Ubuntu:

```bash
sudo apt update
sudo apt install libwebkit2gtk-4.1-dev \
  build-essential \
  curl \
  wget \
  file \
  libxdo-dev \
  libssl-dev \
  libayatana-appindicator3-dev \
  librsvg2-dev
```

On other distributions, follow the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/).

## 3. COSMIC and libcosmic dependencies

Coldfront's applet links libcosmic and needs the system libraries from its CI job. On Debian or Ubuntu, that set includes Wayland, libxkbcommon, OpenSSL, fontconfig, FreeType, expat, Vulkan, libinput, gbm, udev, dbus, EGL, and GL. Install the development packages for your distribution. On Arch, the `base-devel` group plus the Wayland and graphics packages is usually enough.

Also install `just`, which Coldfront uses as its command runner:

```bash
cargo install just
```

Read `~/Projects/github/drmaas/coldfront/CONTRIBUTING.md` before building. The short version:

```bash
cd ~/Projects/github/drmaas/coldfront
just applet build-release
just applet run
```

Run those as your normal user, inside a Wayland session. Do not run Cargo through `sudo`.

## 4. Graphics tools

The graphics modules use the `image` crate and a benchmark harness. Add these when you start Module 2:

```bash
cargo install cargo-flamegraph
cargo install cargo-criterion
```

The `graphics-examples/` crate already declares `image` and `criterion`. If you build your own project, add them with:

```bash
cargo add image
cargo add --dev criterion
```

For the optional GPU extension, add `wgpu` and a shader toolchain. Keep it out of the core path until the CPU raster pipeline is working.

## 5. Reference checkout

The graphics modules refer to Coldfront at:

```text
~/Projects/github/drmaas/coldfront
```

Read it in place. Do not copy its code into the course repository. Coldfront is GPL-3.0; if you reuse code in your own project, keep the license or rewrite the implementation.

Useful files:

- `crates/coldfront-core/src/radar.rs` — raster, tiles, camera, compositing
- `crates/coldfront-core/src/relief.rs` — heightfield and orthographic renderer
- `apps/cosmic-coldfront/src/view.rs` — canvas programs and charts
- `apps/cosmic-coldfront/src/app.rs` — application state, messages, subscriptions
- `apps/cosmic-coldfront/src/mapload.rs` — tile cache and composition orchestration
- `docs/architecture.md` — design constraints and radar section

## Common problems

| Symptom | Fix |
|---------|-----|
| `cargo: command not found` | Run `source "$HOME/.cargo/env"` or restart the shell |
| `rustup` not recognized | Add `~/.cargo/bin` to `PATH` |
| `clippy` not found | `rustup component add clippy` |
| `error: linker 'cc' not found` | Install build tools: `sudo apt install build-essential` |
| libcosmic fails on an old compiler | `rustup update stable`; check `rustc --version` |
| Applet cannot open a window | Run inside a Wayland session, not over plain SSH |
| `sudo` cannot find Cargo | Build as your user; use `sudo` only for install/copy steps |
| Slow first build | Normal. Dependencies compile once. |

---

Base setup done? Read [HOW-YOU-LEARN.md](HOW-YOU-LEARN.md), then start [expert/module-01-foundations.md](expert/module-01-foundations.md).
