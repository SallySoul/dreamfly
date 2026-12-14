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
panel, and `--bench`, which times a scripted flight (step 3a). The forest,
soft shadows and the sky are step 3b's. The terrain alone is under the
14 ms headroom target step 3b needs, headless on the owner's M1 Max
(scene pass p99 9.9 ms), with the texture lattice of
[cheaper-lattice.md](proposals/cheaper-lattice.md) and the cone
pre-pass of [march-start-bounds.md](proposals/march-start-bounds.md)
(app-mvp.md, Step notes, step 3a).

### The application (`crates/dreamfly`)

A Cargo workspace (`Cargo.toml`, `members = ["crates/*"]`) with one binary
crate, `dreamfly`; its invariants are in
[crates/dreamfly/AGENTS.md](../crates/dreamfly/AGENTS.md). Dependencies
are pinned exactly and `Cargo.lock` is committed: wgpu 30, winit 0.30 and
egui 0.38 (with egui-wgpu and egui-winit), the versions egui requires
(app-mvp.md, Step notes).

| File | Role |
|---|---|
| `src/main.rs` | Arguments: none (open the window), `--screenshot [PATH] [--pose X,Z,HEADING]`, `--bench SECONDS [--headless] [--no-vsync] [--disable LIST] [--csv PATH]` |
| `src/app.rs` | winit event loop; one frame per redraw; the cursor's horizontal position as the steering input (ignored while egui wants the pointer); frame time as the mean interval between presents over the last second; the camera step clamped to 0.1 s |
| `src/gpu.rs` | Instance, adapter, device (with `TIMESTAMP_QUERY` when the adapter has it); the window surface (`Fifo`; `AutoNoVsync` for `--bench --no-vsync`), its resize |
| `src/scene.rs` | `SceneUniforms`, the cone pre-pass (`ConePass`) and its texture, the scene pass into an offscreen target, the blit pass, their GPU timestamps; the render scale; the feature toggles (`Features`); the march test |
| `src/bench.rs` | `--bench`: the scripted flight, frame intervals and GPU times per frame, percentiles, the CSV; the headless loop and the timestamp readback |
| `src/camera.rs` | The flight model: forward at the slider's speed, yaw rate eased towards the mouse's, roll into the turn, a fixed pitch down; height from `terrain::h` along the next 2 s of the path plus a clearance |
| `src/terrain.rs` | The CPU port of `terrain.wgsl`: the height `h` from the first 9 octaves (the camera's), the bound on the octaves it leaves out, the full fbm with its gradient (tests); the lattice (a PCG hash of the cell wrapped to 256), the lattice texture made from it and its bind group |
| `src/ui.rs` | The egui panel: "Camera speed" slider (0–80 m/s, default 40), frame-time line |
| `src/screenshot.rs` | `--screenshot`: renders a pose offscreen at 1280×720, writes a PNG |
| `shaders/terrain.wgsl` | The height field: value noise (lattice values from the lattice texture, a cell's four in one gather; quintic blend) and its derivatives, slope-damped fbm (`terrain_height` for the march, `terrain_fbm` with the exact gradient for shading) |
| `shaders/scene.wgsl` | The cone pre-pass (`fs_cone`: one cone-marched ray per 4×4 pixels, its start distance); one ray per pixel: the march (from its block's start distance, again from the camera if that start is below the terrain; over-relaxed steps proportional to the height above the terrain, checked; octaves falling with distance; secant refinement at a crossing, extrapolation at a near hit), materials, sun/sky/bounce lighting, height fog, ACES tone map; a placeholder sky; the `FEATURE_*` toggles |
| `shaders/blit.wgsl` | Bilinear upscale of the offscreen target to the output |

**A frame**, in one command encoder: (0) the **cone pre-pass** draws a
full-screen triangle into an `R32Float` texture of a quarter of the
offscreen target's size in each axis (320×180 at 1280×720), one texel per
4×4 block of pixels: a ray through the block's center is marched with
steps small enough that the safe ball around each point holds every
pixel ray of the block (a cone), and it writes the distance it reached,
before which no ray of the block meets the terrain, on the march's slope
bound ([march-start-bounds.md](proposals/march-start-bounds.md));
(1) the **scene pass** draws a
full-screen triangle into an offscreen `Rgba8UnormSrgb` texture of
`render_scale` × the window's size, where `render_scale` is
`1 / scale_factor`: one shaded pixel per logical pixel, so a 1280×720
window is shaded at 1280×720 on a Retina display too (the benchmark's
resolution; owner, 2026-12-13); the
fragment shader builds a ray per pixel from `SceneUniforms` (camera
position and basis, field of view, time, sun direction), marches it from
its block's start distance and shades it;
(2) the **blit pass** samples that texture onto the window's surface;
(3) the **egui pass** draws the panel over it. Then the frame is
presented, paced by vsync.

**Color.** The scene shader writes linear color and the sRGB offscreen
target encodes it; the blit samples it back as linear and writes through
an sRGB view of the surface. The surface itself is configured with the
plain (non-sRGB) format, which egui draws in, as egui-wgpu asks.

**The boundary between Rust and WGSL** is two bind groups. Group 0 is
one uniform buffer, `SceneUniforms`, written once a frame; its Rust
layout (96 bytes, each `vec3` padded to 16) is checked by a test against
the WGSL struct. In the scene pass group 0 also holds, at binding 1, the
cone pre-pass's texture (read with `textureLoad`); the cone pass's own
group 0 holds the uniforms only, since it renders to that texture. Group 1 is **the lattice texture**: 256×256 `R32Float`
random values in `[-1, 1)`, made once on the CPU by `terrain::lattice`
and uploaded when the passes are made (`ScenePasses::new` takes the
queue), with a repeat, nearest sampler (non-filtering: `R32Float` is not
filterable without a device feature); `terrain_height` and
`terrain_fbm` read it, so every pipeline that evaluates the terrain
binds it, the GPU tests' compute pipelines included
(`terrain::lattice_layout`, `lattice_bind_group`). Both shaders are
parsed and validated by naga in `cargo test`. The scene
shader is `terrain.wgsl` followed by `scene.wgsl` (`SCENE_WGSL` in
`scene.rs`; WGSL has no includes).

**The terrain on both sides.** The height field lives twice:
`terrain.wgsl` for the shader and `terrain.rs`, its operation-for-operation
port, for the camera's height. Both read the same lattice: the CPU
hashes a cell wrapped to 256 (`pcg(pcg(y & 255) + (x & 255))`) and the
shader gathers the texture filled with those values, so the lattice
values agree bit for bit and the lattice repeats every 256 cells in each
octave; the octaves are rotated (by a rational rotation) and offset, so
the sum repeats only over about 3 × 10⁶ km, though fine detail recurs on
1–20 km scales (cheaper-lattice.md, "Periodicity"). A test runs the WGSL in a compute pass at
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

**`--bench SECONDS`** flies the camera from the start pose along a
scripted path (80 m/s, a slow weave; `bench.rs`) for `SECONDS` after a
1 s warm-up, and records every frame: on the CPU clock, the **frame
interval** in the window (present to present, vsync on unless
`--no-vsync`) or, with `--headless` (offscreen, no window), a **cost per
frame** (encode, submit, wait for the GPU; no pipelining, a cost proxy)
and,
where the adapter has `TIMESTAMP_QUERY`, the **GPU time** of the scene
pass (from the cone pre-pass's start: the terrain's whole cost) and from its start to the blit pass's end (render-pass timestamp
writes, read back through a ring of buffers without stalling). It prints
percentiles and writes `build/bench/frametimes.csv`. In the window it
also records the display's refresh rate and prints PASS when at least
99% of the intervals take at most the refreshes that fit in 33.3 ms (two
at 60 Hz, four at 120 Hz; owner, 2026-12-13); headless prints no pass or
fail. In the window the
flight runs in real time and the window is fixed at 1280×720 logical;
headless it runs in simulated time, 1/30 s a frame, so two builds render
the same frames (the mode for comparing them). `--disable` compiles
features out of the scene shader (`terrain`, `shading`, `fog`, `cone`:
WGSL `override` constants, `FEATURE_*`; `cone` also skips the pre-pass,
so every ray is marched from the camera) to measure each one's cost. The panel
is drawn as in the app; the mouse does not steer.

**Sources in the code.** Each function that implements a published
technique carries a `// Source: <url>` comment (`// Source: <key> <url>`
once its source is in `dreamfly.bib`); `tools/check_sources.py` checks
their form and that every key is in the bibliography.

**Checks.** `python3 tools/workflow/ci.py` runs the `rust` job
(`workflow.json`) when `Cargo.*`, `crates/` or the source checker change:
`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
`cargo test`, the checker's tests and the checker. `cargo test` assumes a
GPU, Metal on the owner's Mac (owner, 2026-12-13; app-mvp.md, Decisions):
the CPU-reference test runs a compute pass and fails without one. So
does the march test (`the_march_matches_a_fine_reference_march`), which
marches every fourth pixel's ray at the three screenshot poses (start
`0,0,0`, ridge `0,-2000,136`, peaks `3500,-5750,131`) in a
compute pass, with the scene shader's `march` and with a reference march
of tiny steps, with and without the cone pre-pass (rendered by the real
pass), and pins how often the march tunnels through thin ridges and that
no ray's start distance is past its surface; it also prints the march's
steps and octave evaluations per ray, the pre-pass's share included. Opening the window needs the owner's Mac
and a display; it is not part of `ci.py`.

## The deliverables

- **The application** (Rust + wgpu, native for now): real-time flight through procedural
  landscapes, drawn mostly by fragment shaders that evaluate implicit
  geometry per pixel rather than by rasterizing meshes.
- **The report** (`tex/`): under 8 pages, citations not counted, on how
  the application was built and on its sources, set as a SIGGRAPH paper
  (`acmart`, `sigconf`). Its shards live in
  `tex/shards/` and the document in `tex/docs/`.

### Writing

One topic, `procedural-landscape`
([procedural-landscape-writing.md](proposals/procedural-landscape-writing.md)):
a design write-up of how the fly-through is built and where each
technique comes from. Today it has its annotated reference list,
`tex/shards/procedural-landscape/references.tex` (stage 1), whose entries
are in `tex/bib/dreamfly.bib`; the long form, short form and the report
document `tex/docs/report/` come later.
