# Architecture

- **Status:** Draft

How the system works **today**: its parts, the boundaries between them and
the data that passes between them. Keep it current as the code grows.

## Today

The repository holds the workflow (from sally_workflow), the design docs,
the `tex/` build with its templates, and the application (steps 1 and 2
of [app-mvp.md](proposals/app-mvp.md)): a window in which the camera flies
over a ray-marched height-field terrain (rock, grass, dark valley floors,
snow), steered by the mouse, with sun lighting, fog and the settings
panel. The forest, soft shadows, the sky and `--bench` are step 3's; the
frame budget is not met yet (app-mvp.md, Step notes, step 2).

### The application (`crates/dreamfly`)

A Cargo workspace (`Cargo.toml`, `members = ["crates/*"]`) with one binary
crate, `dreamfly`; its invariants are in
[crates/dreamfly/AGENTS.md](../crates/dreamfly/AGENTS.md). Dependencies
are pinned exactly and `Cargo.lock` is committed: wgpu 30, winit 0.30 and
egui 0.38 (with egui-wgpu and egui-winit), the versions egui requires
(app-mvp.md, Step notes).

| File | Role |
|---|---|
| `src/main.rs` | Arguments: none (open the window), `--screenshot [PATH] [--pose X,Z,HEADING]` |
| `src/app.rs` | winit event loop; one frame per redraw; the cursor's horizontal position as the steering input (ignored while egui wants the pointer); frame time as the mean interval between presents over the last second; the camera step clamped to 0.1 s |
| `src/gpu.rs` | Instance, adapter, device; the window surface (`Fifo`), its resize |
| `src/scene.rs` | `SceneUniforms`, the scene pass into an offscreen target, the blit pass |
| `src/camera.rs` | The flight model: forward at the slider's speed, yaw rate eased towards the mouse's, roll into the turn, a fixed pitch down; height from `terrain::h` along the next 2 s of the path plus a clearance |
| `src/terrain.rs` | The CPU port of `terrain.wgsl`: the height `h` from the first 9 octaves (the camera's), the bound on the octaves it leaves out, the full fbm with its gradient (tests) |
| `src/ui.rs` | The egui panel: "Camera speed" slider (0–80 m/s, default 40), frame-time line |
| `src/screenshot.rs` | `--screenshot`: renders a pose offscreen at 1280×720, writes a PNG |
| `shaders/terrain.wgsl` | The height field: value noise (PCG hash, quintic blend) and its derivatives, slope-damped fbm (`terrain_height` for the march, `terrain_fbm` with the exact gradient for shading) |
| `shaders/scene.wgsl` | One ray per pixel: the march (steps proportional to the height above the terrain, octaves falling with distance, secant refinement), materials, sun/sky/bounce lighting, height fog, ACES tone map; a placeholder sky |
| `shaders/blit.wgsl` | Bilinear upscale of the offscreen target to the output |

**A frame**, in one command encoder: (1) the **scene pass** draws a
full-screen triangle into an offscreen `Rgba8UnormSrgb` texture of
`RENDER_SCALE` × the window's size (1.0 for now; step 3 chooses it); the
fragment shader builds a ray per pixel from `SceneUniforms` (camera
position and basis, field of view, time, sun direction) and shades it;
(2) the **blit pass** samples that texture onto the window's surface;
(3) the **egui pass** draws the panel over it. Then the frame is
presented, paced by vsync.

**Color.** The scene shader writes linear color and the sRGB offscreen
target encodes it; the blit samples it back as linear and writes through
an sRGB view of the surface. The surface itself is configured with the
plain (non-sRGB) format, which egui draws in, as egui-wgpu asks.

**The boundary between Rust and WGSL** is one uniform buffer,
`SceneUniforms`, written once a frame; its Rust layout (96 bytes, each
`vec3` padded to 16) is checked by a test against the WGSL struct, and
both shaders are parsed and validated by naga in `cargo test`. The scene
shader is `terrain.wgsl` followed by `scene.wgsl` (`SCENE_WGSL` in
`scene.rs`; WGSL has no includes).

**The terrain on both sides.** The height field lives twice:
`terrain.wgsl` for the shader and `terrain.rs`, its operation-for-operation
port, for the camera's height. A test runs the WGSL in a compute pass at
1,000 points out to 50 km and compares (tolerance `1e-3 m + 2e-6·r`, from
Metal's fast math and `f32` coordinates far out); another checks that
their shared constants agree. The camera uses 9 of the shader's 11
octaves and adds the bound on the other two (4.4 m) to its clearance; the
clearance test flies 10 min at 80 m/s with a scripted mouse.

**`--screenshot`** needs no window: it opens a device without a surface,
runs the scene and blit passes into a 1280×720 texture at a pose (the
start pose, or `--pose X,Z,HEADING`: meters and degrees, at the height the
flight model aims for there), and writes `build/shots/screenshot.png` (or
the given path). The panel is not drawn.

**Sources in the code.** Each function that implements a published
technique carries a `// Source: <url>` comment (`// Source: <key> <url>`
once its source is in `dreamfly.bib`); `tools/check_sources.py` checks
their form and that every key is in the bibliography.

**Checks.** `python3 tools/workflow/ci.py` runs the `rust` job
(`workflow.json`) when `Cargo.*`, `crates/` or the source checker change:
`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
`cargo test`, the checker's tests and the checker. `cargo test` assumes a
GPU, Metal on the owner's Mac (owner, 2026-12-13; app-mvp.md, Decisions):
the CPU-reference test runs a compute pass and fails without one. Opening the window needs the owner's Mac
and a display; it is not part of `ci.py`.

## The deliverables

- **The application** (Rust + wgpu, native for now): real-time flight through procedural
  landscapes, drawn mostly by fragment shaders that evaluate implicit
  geometry per pixel rather than by rasterizing meshes.
- **The report** (`tex/`): under 8 pages, citations not counted, on how
  the application was built and on its sources, set as a SIGGRAPH paper
  (`acmart`, `sigconf`). Its shards live in
  `tex/shards/` and the document in `tex/docs/`.
