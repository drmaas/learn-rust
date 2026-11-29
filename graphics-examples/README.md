# Graphics Examples

Tested raster and tile compositing examples for Mastery Modules 2 and 3.

```bash
cd graphics-examples
cargo test
cargo clippy --all-targets
cargo bench
```

The crate is intentionally small. It covers the parts of a CPU renderer that are easy to get wrong:

- `Raster` invariants: width, height, and RGBA8 buffer length.
- Straight-alpha blending.
- Cropping and nearest/triangle scaling.
- Tile-window coordinates and compositing with missing tiles.
- A `criterion` benchmark for a 2×2 tile composition.

## Module mapping

| Module | Use |
|--------|-----|
| [Graphics I: raster](../mastery/m02-graphics-raster.md) | Sessions 1–5 use `Raster`, `compose_tiles`, and the benchmark |
| [Graphics II: interactive](../mastery/m03-graphics-interactive.md) | Use the composed raster as the image in a canvas viewer |

## Reference

Coldfront's implementation is larger and handles pan/zoom, caching, denoising, and relief rendering. Read it at:

```text
~/Projects/github/drmaas/coldfront/crates/coldfront-core/src/radar.rs
```

Coldfront is GPL-3.0. This crate is a teaching implementation, not a copy.

## Adding an example

1. Add the implementation to `src/`.
2. Add a test that asserts the documented behavior.
3. Run `cargo fmt --check`, `cargo clippy --all-targets`, and `cargo test`.
4. If the example is a benchmark, add it to `benches/` and run `cargo bench`.
