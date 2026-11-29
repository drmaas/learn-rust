# Mastery Module 3 — Graphics II: Interactive Rendering and 3D

**Five sessions.** Goal: put a raster pipeline inside a real event-driven GUI, then render a heightfield.

References:

```text
~/Projects/github/drmaas/coldfront/apps/cosmic-coldfront/src/view.rs
~/Projects/github/drmaas/coldfront/apps/cosmic-coldfront/src/app.rs
~/Projects/github/drmaas/coldfront/apps/cosmic-coldfront/src/mapload.rs
~/Projects/github/drmaas/coldfront/crates/coldfront-core/src/relief.rs
```

Coldfront uses libcosmic, which wraps iced. The concepts transfer to iced directly: an application model, messages, an update function, a view function, and subscriptions.

---

## Session 1 — Application model, messages, view

**Recall (5 min):** What does a `MapViewport` contain? Why crop before resizing?

**Theory (10 min):**

An iced application is a state machine:

- `Application::update(&mut self, message) -> Task<Message>` changes state and returns work.
- `Application::view(&self) -> Element<Message>` describes the UI for the current state.
- `Subscription` listens to external events such as keyboard, mouse, or timers.
- `Task` represents async work. Returning `Task::none()` means no work.

The UI is rebuilt from state. Widgets are descriptions, not retained objects. This is immediate-mode-ish: you describe the tree every frame, and the runtime diffs it.

libcosmic adds COSMIC-specific widgets, theme integration, and applet support. The core loop is the same.

**Practice (25 min):**

Build a small iced app:

1. State: a zoom level, a pan offset, and a frame counter.
2. Messages: `ZoomIn`, `ZoomOut`, `Pan(f32, f32)`, `Tick`.
3. `update` clamps zoom and updates pan.
4. `view` shows the state and three buttons.
5. A subscription sends `Tick` every second.

Run it, click the buttons, and watch the state change. Then read `app.rs` and map its `Message` variants to the same pattern.

**Read:** `apps/cosmic-coldfront/src/app.rs` — `AppModel`, `Message`, `update`, `subscription`, `view`. Do not try to understand every applet detail. Find the state machine.

**Reflect (5 min):** Which parts of the Coldfront app are state, and which are derived during `view`?

---

## Session 2 — Canvas, geometry, images, gradients

**Recall (5 min):** What does `update` return? Why is the view rebuilt from state?

**Theory (10 min):**

The iced canvas widget draws immediate-mode geometry:

- `canvas::Program::draw` receives bounds and returns `Vec<Geometry>`.
- `Frame` records paths, fills, strokes, images, and text.
- `Path` builds lines, circles, and rounded rectangles.
- `Fill` and `Stroke` control color, width, and gradient.
- `canvas::Image` draws an image handle with a filter method.
- `frame.with_save` applies a transform to a group of drawing commands.

Coldfront's `RadarStage` draws a settled radar bitmap with a pan/zoom transform. `HourlyChart` draws a polyline and points. `RangeBar` draws a rounded track and a gradient bar.

**Practice (25 min):**

Build a canvas that draws:

1. A filled background.
2. A polyline chart from a `Vec<Point>`.
3. A circle at each data point.
4. A rounded rectangle with a linear gradient.
5. A small image loaded from a generated RGBA buffer.

Then add a transform that translates and scales the whole drawing. Verify that the image and the chart move together.

**Read:** `view.rs` — `RadarStage`, `HourlyChart`, `RangeBar`. Note how each `draw` creates a `Frame`, applies transforms, and returns one geometry.

**Reflect (5 min):** Why does `RadarStage` use `with_save` instead of transforming each draw call?

---

## Session 3 — Input, gestures, redraw budget

**Recall (5 min):** What is the difference between `Fill` and `Stroke`? What does `frame.with_save` do?

**Theory (10 min):**

Interactive rendering is a scheduling problem. A drag can produce hundreds of events per second. You cannot recompose a full-resolution tile stack on every event.

Coldfront's approach:

- Track a continuous gesture camera.
- Recompose at most once per 16 ms during the gesture.
- Compose below the display pixel ratio while moving, then scale the bitmap.
- On settle, fetch missing tiles and compose once at full resolution.
- Keep the last settled bitmap and draw it with an affine transform until the new one is ready.

The result feels responsive without blanking the map.

**Practice (25 min):**

Add pan and zoom to your canvas:

1. Handle mouse drag: update `pan_x` and `pan_y`.
2. Handle scroll: zoom toward the cursor.
3. Keep a `SnapshotTransform { scale, tx, ty }`.
4. Draw the last settled image with that transform.
5. Throttle recomposition to one per 16 ms.
6. Log composition time for a 416×220 and a 1280×720 view.

Then read `view.rs::RadarStage::draw` and `radar.rs::snapshot_transform`. Compare their transform math with yours.

**Read:** `app.rs` — mouse events, scroll handling, `expand_radar`, `collapse_radar`, `apply_radar_size_change`. `mapload.rs` — the comment about the 16 ms cache paint and the settle path.

**Reflect (5 min):** What is the user-visible difference between recomposing every event and recomposing every 16 ms?

---

## Session 4 — Heightfields, orthographic projection, lighting

**Recall (5 min):** Why keep a settled bitmap during a gesture? What does the 16 ms budget protect?

**Theory (10 min):**

A heightfield turns a 2D scalar field into a 3D surface. Coldfront samples radar echoes into a grid of columns:

- `EchoSample` stores `u`, `v`, height, and color.
- `EchoField` stores a dense height and color grid.
- `ReliefCamera` stores yaw, pitch, and distance.
- `render_relief` projects the grid with an orthographic camera, sorts or depth-tests cells, shades with a light direction, and paints the result into a `Raster`.

The renderer is still CPU rasterization. There is no GPU mesh. That makes the math visible and testable.

**Practice (25 min):**

1. Build a heightfield from a simple function, such as a Gaussian bump.
2. Project each cell with an orthographic transform: rotate by yaw, tilt by pitch, scale by distance.
3. Sort cells back-to-front or use a depth buffer.
4. Shade each cell with a dot product against a light direction.
5. Render to a `Raster` and save a PNG for inspection.
6. Add a test that an empty field returns the ground image unchanged.

**Read:** `relief.rs` — `EchoSample`, `EchoField`, `ReliefCamera`, `sample_echoes`, `render_relief`, `sample_ground`. Focus on the projection and the triangle discard rules.

**Reflect (5 min):** Why does an orthographic projection make the renderer easier to test than a perspective projection?

---

## Session 5 — Mini viewer and optional GPU path

**Recall (5 min):** What does `EchoField` store? Why sort cells before painting?

**Theory (10 min):**

A viewer combines the raster core and the canvas:

- Load or generate a raster.
- Draw it in a canvas.
- Pan and zoom with a transform.
- Switch between flat and relief.
- Show a frame-time readout.

The optional GPU path is a separate lesson. wgpu gives you an adapter, device, queue, shader modules, buffers, textures, and a render pass. Start with a textured quad. Then instance many tiles. Then move the heightfield to a vertex shader. Do not start with a full engine.

**Practice (25 min):**

Build the mini viewer:

1. A `Viewer` app with `Raster`, `Viewport`, and `Mode` state.
2. Flat mode draws the raster.
3. Relief mode calls your heightfield renderer.
4. Pan and zoom work in both modes.
5. A status line shows composition time and cache hit rate.
6. Save one screenshot and one benchmark result.

Optional GPU extension:

1. Draw a triangle with wgpu.
2. Draw a textured quad.
3. Draw 100 instanced quads with a tile atlas.
4. Compare frame time with the CPU path.

**Checkpoint:** Take [Quiz M3](../quizzes/mastery/m03.md) closed-book. Write a design note in `progress.md`: app state, transform pipeline, frame budget, relief projection, and one thing you would change.

**Reflect (5 min):** Which part of the viewer would you move to the GPU first, and why?

---

## Reference map

| Concept | Coldfront location |
|---------|--------------------|
| Application state | `app.rs` — `AppModel`, `Message`, `update` |
| Canvas image | `view.rs` — `RadarStage` |
| Chart geometry | `view.rs` — `HourlyChart` |
| Gradient fill | `view.rs` — `RangeBar` |
| Pan/zoom transform | `radar.rs` — `SnapshotTransform`, `zoom_toward` |
| Cache orchestration | `mapload.rs` — `TileCache`, `LoadedFrame` |
| Heightfield | `relief.rs` — `EchoSample`, `EchoField` |
| Orthographic render | `relief.rs` — `render_relief` |
| Design constraints | `docs/architecture.md` — radar section |

The project in Module 7 turns this into a complete, tested renderer.
