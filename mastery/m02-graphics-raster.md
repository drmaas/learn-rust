# Mastery Module 2 — Graphics I: Raster and Image Pipeline

**Five sessions.** Goal: build a correct CPU raster pipeline before touching a GPU or a GUI.

This module uses Coldfront's pure Rust core as the reference:

```text
~/Projects/github/drmaas/coldfront/crates/coldfront-core/src/radar.rs
```

Read the file in place. The exercises ask you to reimplement a smaller version in `graphics-examples/` or your own crate. Do not copy the GPL-3.0 code into a project with a different license.

---

## Session 1 — Raster model, color, alpha

**Recall (5 min):** What does `&[u8]` borrow? Why does a public API prefer `&[T]` over `&Vec<T>`?

**Theory (10 min):**

A raster is a width, a height, and a pixel buffer. For RGBA8, each pixel is four bytes: red, green, blue, alpha.

The invariants matter:

- `width * height * 4 == pixels.len()`.
- Row-major order: pixel `(x, y)` starts at `(y * width + x) * 4`.
- Alpha is usually straight (not premultiplied) in image files. Compositing needs a decision.
- Straight-alpha source-over first computes `out_a = src_a + dst_a * (1 - src_a)`, then `out_rgb = (src_rgb * src_a + dst_rgb * dst_a * (1 - src_a)) / out_a` when `out_a != 0`.
- Premultiplied source-over uses `out_rgb = src_rgb + dst_rgb * (1 - src_a)` and the same output-alpha equation.

Mixing the two models produces dark or bright halos. Pick one and document it.

**Practice (25 min):**

In `graphics-examples/`:

1. Define `Raster { width, height, pixels }`.
2. Add `new`, `from_rgba`, `pixel`, `set_pixel`, and `index`.
3. Validate buffer length in a fallible constructor.
4. Implement `blend_over` for one pixel and for a full buffer.
5. Write tests for a 2×2 image, a transparent source, an opaque source, and a half-alpha source.

**Read:** `radar.rs` — `Raster`, `RgbaImage::from_raw`, and the clear color used by the compositor. Note how the code converts between `Raster` and `RgbaImage`.

**Reflect (5 min):** Which alpha model does your code use? Where would a mismatch show up visually?

---

## Session 2 — Scaling, filtering, cropping, compositing

**Recall (5 min):** What is the row-major index of pixel `(x, y)`? What is the difference between straight and premultiplied alpha?

**Theory (10 min):**

Resizing is a sampling problem. Nearest-neighbor preserves hard edges and is correct for integer upscales. Triangle or bilinear filtering smooths non-integer scales. Lanczos is sharper but slower.

Compositing is a stack of layers:

1. Clear to a background color or transparent.
2. Draw the basemap tiles.
3. Draw the radar tiles with alpha.
4. Draw the pin or overlay.
5. Crop to the viewport.
6. Resize to the display size.

Each step has a coordinate space. Write the space in a comment or a type. Most rendering bugs are coordinate bugs.

**Practice (25 min):**

1. Implement `crop(source, x, y, width, height) -> Raster`.
2. Implement `scale_nearest` and `scale_triangle` using the `image` crate.
3. Implement `compose_layers(background, layers) -> Raster`.
4. Test a 2× nearest upscale: each pixel becomes a 2×2 block.
5. Test a crop at the edge and a crop larger than the source.
6. Compare nearest and triangle output on a small checkerboard.

**Read:** `radar.rs` — `scale_raster`, `compose_viewport_layers`, `blit_tiles`, `compose_viewport`. Note the integer-scale special case and the crop-then-resize order.

**Reflect (5 min):** Why does `scale_raster` choose nearest for integer scales? What artifact does triangle filtering introduce at 2×?

---

## Session 3 — Tiles, Web Mercator, camera, viewport

**Recall (5 min):** When do you choose nearest over triangle filtering? Why crop before resize?

**Theory (10 min):**

A web map is a pyramid. At zoom `z`, the world is `2^z × 2^z` tiles, each 256×256 pixels. A latitude/longitude becomes a Mercator unit coordinate, then a tile coordinate, then a pixel coordinate.

The camera has:

- center latitude and longitude,
- integer zoom,
- pan in screen pixels,
- view width and height.

The viewport answers:

- which tile range covers the view,
- where to crop inside the tile grid,
- where the pin lands in view pixels.

Coldfront separates `MapCamera` (requested view), `MapViewport` (tile grid and crop), and `GestureCamera` (continuous zoom during a gesture). That separation keeps the math testable.

**Practice (25 min):**

1. Implement `pin_mercator(lat, lon) -> (f64, f64)`.
2. Implement `world_to_tile(lat, lon, zoom) -> (f64, f64)`.
3. Implement `map_viewport(camera) -> Viewport` with origin, span, crop, and pin.
4. Test the equator and prime meridian at zoom 0 and zoom 5.
5. Test a viewport that crosses a tile boundary.
6. Test a pan that moves the pin by exactly 10 pixels.

**Read:** `radar.rs` — `pin_mercator`, `world`, `map_viewport`, `tile_camera`, `snapshot_transform`, `zoom_toward`. Write down the coordinate space of every field in `MapViewport`.

**Reflect (5 min):** Which coordinate space is most likely to be confused with another? How would a newtype prevent it?

---

## Session 4 — Caching, eviction, and frame cost

**Recall (5 min):** What does `MapViewport.crop_x` mean? What is the difference between tile coordinates and view pixels?

**Theory (10 min):**

A tile cache trades memory for latency. The core questions:

- What is the key? Layer, zoom, x, y.
- What is the value? Decoded pixels, encoded bytes, or a GPU texture.
- What is the eviction policy? LRU by insertion order is simple and usually enough.
- What happens on a miss? Leave a background color, fetch, or upscale a lower zoom.
- What happens during a gesture? Recompose at most once per frame; settle at full resolution after the gesture.

Coldfront's `TileCache` stores optional bytes, tracks insertion order for denoised radar tiles and basemap tiles, and absorbs completed work from stale fetches. That last detail prevents a pan from throwing away tiles that already arrived.

**Practice (25 min):**

1. Implement `TileCache<K, V>` with `get`, `insert`, and LRU eviction.
2. Add a hit/miss counter.
3. Simulate a 200-tile pan across a 64-entry cache. Report hit rate.
4. Benchmark `compose_layers` for 416×220 and 1280×720 outputs with `criterion`.
5. Profile one composition with `cargo flamegraph` if available.

**Read:** `apps/cosmic-coldfront/src/mapload.rs` — `TileCache`, `TileKey`, `TileLayer`, `absorb`, `touch_denoise`, `touch_basemap`. For the 16 ms coalesced paint and settle behavior, read `apps/cosmic-coldfront/src/app.rs` around `GESTURE_FRAME`, `paint_gesture`, and `schedule_settle`.

**Reflect (5 min):** Which cache decision would you change for a mobile device with less memory? What would break first?

---

## Session 5 — Build the mini compositor

**Recall (5 min):** What is the cache key for a tile? What happens on a cache miss during a gesture?

**Theory (10 min):**

The mini compositor is the module project. It should be a library with a small public API, tests, and one benchmark. It does not need a GUI. The point is to make the raster pipeline correct and measurable.

Suggested API:

```rust
pub struct Raster { /* width, height, pixels */ }
pub struct Camera { /* lat, lon, zoom, pan, view */ }
pub struct Viewport { /* tile grid, crop, pin */ }

pub fn viewport(camera: Camera) -> Viewport;
pub fn compose(viewport: &Viewport, tiles: &[Option<Vec<u8>>]) -> Result<Raster, RasterError>;
```

**Practice (25 min):**

1. Put the raster, camera, viewport, cache, and compositor in one crate with modules.
2. Write an integration test that composes a 2×2 tile grid into a 512×512 image.
3. Write a test for a missing tile: the background shows through.
4. Add a benchmark for 10 compositions at 416×220.
5. Write a short README with the coordinate spaces and the alpha model.
6. Compare your implementation with `radar.rs`. List three differences and why they exist.

**Checkpoint:** Take [Quiz M2](../quizzes/mastery/m02.md) closed-book. Write a one-page design note in `progress.md`: data model, coordinate spaces, cache policy, benchmark result.

**Reflect (5 min):** What would you need to change to render at 60 frames per second during a pan? What can wait until the gesture settles?

---

## Reference map

| Concept | Coldfront location |
|---------|--------------------|
| Raster buffer | `radar.rs` — `Raster` |
| Scale and filter | `radar.rs` — `scale_raster` |
| Tile grid and crop | `radar.rs` — `map_viewport`, `MapViewport` |
| Compositing | `radar.rs` — `compose_viewport_layers`, `compose_viewport` |
| Camera transform | `radar.rs` — `snapshot_transform`, `zoom_toward` |
| Cache and eviction | `mapload.rs` — `TileCache` |
| Relief sampling | `relief.rs` — `sample_echoes`, `EchoField` |
| Relief rendering | `relief.rs` — `render_relief` |

The next module uses the same raster output inside an interactive canvas.
