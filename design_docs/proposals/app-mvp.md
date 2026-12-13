# The MVP application: a fly-through of a procedural landscape

- **Status:** Accepted (2026-12-13, owner)
- **Author(s):** Russell Bentley (owner); first draft by Claude
- **Created:** 2026-12-12
- **Last updated:** 2026-12-13
- **Related:** [mvp-roadmap.md](mvp-roadmap.md) (item 3.2, then 4.2);
  [architecture.md](../architecture.md); the reference shaders'
  notes, [prompts/example_1/NOTES.md](../../prompts/example_1/NOTES.md)
  and [prompts/example_2/NOTES.md](../../prompts/example_2/NOTES.md);
  original request: [prompts/mvp.md](../../prompts/mvp.md)

## Decisions

| Date | Decision | Where it applies |
|---|---|---|
| 2026-12-12 | Rust + wgpu, native only for now; Cargo keeps `target/`; testing is local only (`ci.py`). | Whole proposal |
| 2026-12-12 | Implicit geometry and fragment-shader techniques, not meshes. | Design |
| 2026-12-12 | One step sets up the application with wgpu and egui. | Step 1 |
| 2026-12-12 | The look leans towards example 1 (`tcS3WD`): snow-capped peaks, dark German forest in the valleys. Rivers maybe. | Design, "Scene shader" |
| 2026-12-12 | At least 30 fps, stable; complexity is cut to meet it. | Goals |
| 2026-12-12 | The camera flies forward; the mouse steers it left or right; we choose its height. | Design, "Camera" |
| 2026-12-12 | An egui settings panel; in the MVP, one setting: camera speed. | Design, "Settings panel" |
| 2026-12-12 | Code comments link to the sources the paper cites. | Design, "Sources in the code" |
| 2026-12-13 | "Yes I accept the app-mvp proposal." (owner, in chat). | Whole proposal |
| 2026-12-13 | "Yes lets add that feature note to the app-mvp proposal." (owner, in chat): `--bench` can run with features toggled, so frame time by feature can be measured for the report's figure ([procedural-landscape-writing.md](procedural-landscape-writing.md), `procedural-landscape:fig:frametime`). A change after acceptance (Changes). | Validation, "Frame rate"; step 3 |
| 2026-12-13 | "You recommendations looked good" (owner, 2026-12-13, answering three choices put with recommendations at step 1's review): the camera speed slider is capped at 80 m/s, default 40 m/s, so the clearance test's 10 min at top speed is 48 km, inside the 50 km precision bound. A change after acceptance (Changes). | Design, "Settings panel"; Performance; Validation, "Camera clearance" |
| 2026-12-13 | "You recommendations looked good" (owner, 2026-12-13, answering three choices put with recommendations at step 1's review): the benchmark's "1280×720" is the rendered (shaded) resolution; `render_scale` reduces the window's physical size to it (a 1280×720 logical window on a Retina display is 2560×1440 physical). Implementing the scale stays with step 3. A change after acceptance (Changes). | Goals, "Frame rate"; Validation, "Frame rate"; step 3 |
| 2026-12-13 | "You recommendations looked good" (owner, 2026-12-13, answering three choices put with recommendations at step 1's review): the sRGB offscreen format does the gamma encoding; the tone map stays in the scene shader. A change after acceptance (Changes). | Design, "Scene shader" ("Color"), "Frame" |

## Summary

A native Rust + wgpu application that flies a camera forward through an
endless procedural landscape (snow-capped peaks, dark conifer forest in
the valleys) drawn by a fragment shader that ray-marches implicit
geometry, steered by the mouse, at a stable 30 fps or better, with an egui
panel holding a speed slider. Every technique in the code names its
source, so the report (`procedural-landscape`) and the code cite the same
works.

## Context and motivation

Nothing is built yet (`architecture.md`). The owner named two Shadertoy
shaders as reference implementations; the owner read their pages and
saved their notes, code and a frame under `prompts/example_1/` and
`prompts/example_2/` (Shadertoy refuses scripts):

- **Example 1**, "Cloudy Sunrise on Alps Lake" by lerrain (2025,
  CC-BY-NC-SA-4.0): a seashore and islands below snowy mountains, with
  clouds, sea and a moving sun. Its header credits examples by iq and
  nimitz's method for clouds. The look to lean towards.
- **Example 2**, "Rainforest" by iq (Inigo Quilez, 2016, all rights
  reserved): terrain with trees made of ellipsoids and noise, analytic
  normals for terrain and clouds, and "basic reprojection" to smooth the
  render; its header points to iquilezles.org's "fbm" and "morenoise"
  articles and a making-of video.

**Licensing.** Neither shader's code may be copied into dreamfly:
example 1's license is non-commercial share-alike, and example 2 forbids
hosting, redistribution or modification. iquilezles.org's article index
states that its code snippets are MIT while its shader art requires a
license (read 2026-12-12). So dreamfly implements techniques from the
articles and papers that describe them, in its own code, and reads the
shaders only to learn which techniques they use (Invariants).

**Constraints.** Target: the owner's Mac (Apple Silicon, Metal through
wgpu); other backends are not tested. Frame budget 33.3 ms. WGSL has no
`f64` and no recursion. `f32` world coordinates lose detail far from the
origin, and the camera flies forever (Performance). Dependencies: `wgpu`,
`winit`, `egui` with `egui-wgpu` and `egui-winit`, and small crates
(`bytemuck`, `glam`, `pollster`, a logger); versions picked in step 1.

## Goals

- **Frame rate:** over a scripted 60 s flight rendered at 1280×720
  shaded pixels (the window's physical size reduced by `render_scale`;
  owner, 2026-12-13), at least 99% of frame intervals are under 33.3 ms on the owner's Mac,
  measured by `dreamfly --bench 60` (Validation).
- **The scene:** a camera flying forward over procedural mountains with
  snow on high peaks and the slopes that can hold it, dark conifer forest
  in the valleys, distance fog and a sky with a sun; the owner judges it
  against the reference frames from `dreamfly --screenshot`.
- **Steering:** the mouse left or right of the window's center turns the
  camera that way, smoothly; the camera never passes through the terrain
  on a 10 min flight at top speed (a test, Validation).
- **Settings:** an egui panel whose camera speed slider changes the speed
  at once.
- **Sources:** every function that implements a published technique
  names its source with a link, and by its `dreamfly.bib` key once it has
  one; `tools/check_sources.py` finds every key named in `dreamfly.bib`.

## Non-goals

- Water (rivers, lakes, sea), clouds, weather, a day–night cycle, audio
  (later proposals; water is an open question).
- Meshes, except the full-screen triangle each pass draws.
- A web build; backends other than Metal.
- Settings beyond camera speed; free flight or keyboard control.
- Image-difference tests against stored images (GPUs differ; the owner
  judges screenshots).
- Flights beyond 50 km from the origin (Performance).

## Design

### Layout

```
Cargo.toml                      workspace; members = ["crates/*"]
crates/dreamfly/
  AGENTS.md                     the crate's invariants (below)
  Cargo.toml                    binary `dreamfly`
  src/main.rs                   arguments (--bench, --screenshot), start-up
  src/app.rs                    winit event loop, input, frame timing
  src/gpu.rs                    instance, surface, device, resize
  src/scene.rs                  scene pipeline, uniforms, offscreen target
  src/camera.rs                 flight model, steering, height
  src/terrain.rs                CPU height function (the shader's low octaves)
  src/ui.rs                     egui panel
  src/bench.rs                  scripted flight, frame-time statistics
  shaders/scene.wgsl            the ray marcher: terrain, trees, sky, fog
  shaders/blit.wgsl             upscale to the window
tools/check_sources.py          every source key in code is in dreamfly.bib
```

`--bench` and `--screenshot` write to `build/` (CSV, PNG).

### Frame

Each frame, in one command encoder:

1. **Scene pass.** A full-screen triangle into an offscreen color
   texture of `render_scale` × the window size (`render_scale` a constant
   in the MVP, chosen in step 3 to meet the frame budget). The fragment
   shader casts one ray per pixel and shades it.
2. **Blit pass.** Samples the offscreen texture (bilinear) onto the
   surface texture (sRGB).
3. **egui pass.** Draws the panel over it.

Present mode `Fifo` (vsync). One uniform buffer, written once a frame:

```rust
#[repr(C)] #[derive(Pod, Zeroable, Clone, Copy)]
struct SceneUniforms {
    resolution: [f32; 2], time: f32, fov_y: f32,
    cam_pos: [f32; 3], _p0: f32,          // world space, meters
    cam_right: [f32; 3], _p1: f32,
    cam_up: [f32; 3], _p2: f32,
    cam_fwd: [f32; 3], _p3: f32,
    sun_dir: [f32; 3], _p4: f32,
}
```

### Scene shader

Units are meters; `y` is up. Each technique below names the article it
comes from; the papers behind them are found by the reference work
(roadmap, steps 1–4).

- **Terrain:** a height field `y = h(x, z)` of fractal Brownian motion
  (fbm) of value noise, whose analytic derivatives damp later octaves on
  steep slopes for an eroded look (Quilez, "Value noise derivatives",
  "FBM"). Rays march the height field with steps proportional to their
  height above it, refined at the crossing (Quilez, "Raymarching
  terrains"). Fewer octaves far from the camera.
- **Materials:** rock on steep slopes, grass and forest floor low, snow
  above a noisy altitude line where the normal is near vertical.
- **Forest:** conifers as distance functions (elongated ellipsoids or
  cones, with noise), placed by domain repetition with a random offset
  per cell (Quilez, "Domain Repetition"), in an altitude band in the
  valleys, marched only while the ray is in the canopy layer, blended
  into the ground with a smooth minimum (Quilez, "Smooth minimum for
  SDFs").
- **Lighting:** sun, sky and bounce terms (Quilez, "Outdoors lighting"),
  soft shadows by a short shadow march (Quilez, "Soft Shadows"), normals
  from the noise derivatives on the terrain and by finite differences on
  trees (Quilez, "Numerical normals for SDFs").
- **Atmosphere:** a sky gradient with a sun disc, and fog that thickens
  with distance and takes the sun's color towards it (Quilez, "Better
  fog"); fog hides the view-distance cut-off.
- **Color:** tone map in the scene shader, which writes linear color;
  the offscreen target's sRGB format does the gamma encoding (owner,
  2026-12-13; Changes).

Step 3 decides what survives the frame budget and records cuts in Step
notes.

### Camera

The camera flies forward on the `xz` plane at speed `s` (the slider)
with heading `θ`. Each frame, with `dt` the frame time and `m ∈ [-1, 1]`
the mouse's horizontal position relative to the window's center (0 when
the mouse leaves the window):

```
target_yaw_rate = k_turn * m          // left of center turns left
yaw_rate       += (target_yaw_rate - yaw_rate) * (1 - exp(-dt / τ_turn))
θ              += yaw_rate * dt
pos.xz         += s * dt * (sin θ, cos θ)
roll            = k_roll * yaw_rate   // bank into the turn
```

**Height** (ours to choose, as the owner allowed): the target is the
highest of a few samples of the CPU height function `terrain::h` along the
path ahead (about 2 s of flight) plus a clearance; the camera follows it
with exponential smoothing, rising faster than it sinks, pitched slightly
down. `terrain::h` matches the shader's terrain on the octaves that matter
at that clearance; the finer octaves are bounded by a constant added to
the clearance.

### Settings panel

An egui window with a slider "Camera speed" (m/s; 0–80, default 40; owner,
2026-12-13) and a read-only line with the mean frame time over the
last second (not a setting; it shows the 30 fps goal).

### Sources in the code

Every Rust or WGSL function that implements a published technique has a
comment naming its source with a link:

```wgsl
// Source: https://iquilezles.org/articles/morenoise/
// Source: <key> https://doi.org/<doi>
```

The second form names the source's `dreamfly.bib` key once it has one;
web sources get keys only after the `bibtool` work of the roadmap (steps
2–3), and code written before then names links alone. The report cites
the same keys. `tools/check_sources.py` (step 1) fails when a key on a
`Source:` line is not in `dreamfly.bib`; it does not fetch links.

### Invariants

The crate's `AGENTS.md` repeats these.

- No mesh geometry: the scene is drawn by fragment shaders over
  full-screen triangles.
- No code is copied from the reference shaders or from any shader whose
  license we do not hold; techniques come from their articles and papers.
- Every function that implements a published technique names its source.
- `terrain::h` and the shader's terrain agree on the octaves the camera
  height uses (a test, Validation).
- The camera never goes below the terrain.
- Benchmark CSVs and screenshots go to `build/`; Cargo's output to
  `target/`.

## Alternatives considered

| Option | Pros | Cons | Why not chosen |
|---|---|---|---|
| Triangle-mesh terrain from a tessellated height map | Fast, standard | Against the brief (implicit geometry) | Out of brief |
| A compute shader instead of a fragment pass | Freer scheduling, tiling | More code for the MVP | Later, if the budget needs it |
| Full resolution, no `render_scale` | Sharpest | Frame budget at risk | `render_scale` keeps the budget visible and tunable |
| Temporal reprojection, as example 2 does | Spreads cost over frames, smooths noise | History buffers, motion vectors, ghosting while flying | A lever for step 3 if `render_scale` is not enough |
| Camera height from a GPU readback | One terrain function | A GPU→CPU round trip a frame | The CPU low-octave height is cheap and testable |

## Performance and scaling considerations

Cost per pixel: (march steps to the terrain + steps in the canopy layer +
shadow steps) × the cost of one evaluation (octaves of noise). Levers, in
the order step 3 tries them: `render_scale`; caps on march steps and view
distance, with fog hiding them; fewer octaves with distance; trees marched
only in the canopy band; fewer shadow steps or shadows from low octaves;
then temporal reprojection (Alternatives).

Frame time is measured on the CPU as the interval between presents
(vsync: 16.7 ms or 33.3 ms on a 60 Hz display); step 3 adds GPU timestamp
queries per pass where the adapter supports them. CPU work per frame is
small (camera, uniforms, egui).

**Precision.** In meters, an `f32` coordinate at 50 km has a spacing of
about 4 mm, below what a pixel shows at the clearance. Farther flights are
a non-goal; rebasing the origin is later work.

## Validation

- `python3 tools/workflow/ci.py`, with a project job `rust` (step 1, for
  `Cargo.toml`, `Cargo.lock`, `crates/` and `tools/check_sources.py`):
  `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
  `cargo test`, `python3 tools/check_sources.py`.
- **CPU reference of the shader terrain** (step 2): a test evaluates the
  WGSL height function in a compute pass at 1,000 points and compares it
  with `terrain::h`; tolerance 1e-3 m on the shared octaves.
- **Camera clearance** (step 2): a test flies the camera model (no GPU)
  10 min at top speed with a scripted mouse and checks that it stays
  above `terrain::h` plus the fine-octave bound at every step.
- **Frame rate** (step 3): `cargo run --release -- --bench 60` flies a
  scripted path with the scene rendered at 1280×720 pixels
  (`render_scale` × the window's physical size; owner, 2026-12-13), writes `build/bench/frametimes.csv`, prints
  the 50th and 99th percentiles and passes when the 99th is under
  33.3 ms. It needs the owner's Mac and a display; not part of `ci.py`.
  **Note** (owner, 2026-12-13; Changes): `--bench` can also run with
  features toggled, so the report's
  frame-time-by-feature figure can be measured; how the toggles work is
  step 3's to choose.
- **The look:** `cargo run --release -- --screenshot build/shots/<name>.png`
  renders fixed poses; the owner compares them with the reference frames.

## Implementation steps

One PR each, run by `/implement-proposal` once this is Accepted.

- [x] **1. Skeleton.** (PR #7) Workspace and crate, winit window, wgpu device and
  surface, the three passes with a placeholder scene shader (a sky
  gradient), the egui panel with the speed slider and frame-time line,
  `--screenshot`, `tools/check_sources.py`, the crate's `AGENTS.md`, the
  `rust` CI job, `architecture.md` updated. *Check:* `ci.py`; `cargo run
  --release` opens the window. *Owner reads:* a screenshot; runs it once.
- [ ] **2. Terrain and flight.** Height-field terrain with fbm and
  derivatives, materials with snow, sun lighting and fog; the flight
  model, steering and height; the CPU-reference and clearance tests.
  *Check:* `ci.py`. *Owner reads:* screenshots from three poses; flies it.
- [ ] **3. Forest, lighting and the frame budget.** Trees, soft shadows,
  outdoor lighting, sky; `--bench`, able to run with features toggled
  (Validation, "Frame rate"); cut or tune until the frame-rate goal
  holds, recording cuts in Step notes. *Check:* `ci.py`; `--bench 60` on
  the owner's Mac (owner runs it). *Owner reads:* screenshots against the
  references; the benchmark's percentiles and CSV.

## Outcome

<!-- Filled in by the last step: each goal against what was measured. -->

## Step notes

- **Step 1 / skeleton** (2026-12-13, PR #7).
  - **Versions** (pinned `=x.y.z`, `Cargo.lock` committed; Rust 1.100.1,
    edition 2024): `wgpu` 30.0.2, `winit` 0.30.13, `egui`, `egui-wgpu`,
    `egui-winit` 0.38.0, `bytemuck` 1.25.2, `pollster` 1.0.3, `log`
    0.4.35, `env_logger` 0.11.13, `png` 0.18.1. egui decides wgpu and
    winit: egui-wgpu 0.38 needs wgpu 30 (wgpu 31 is out) and egui-winit
    0.38 needs winit 0.30 (0.31 is in beta). egui 0.38 draws no text
    unless its `default_fonts` feature is on. `glam` is not used yet
    (three vectors in `camera.rs` do not need it); step 2 may add it.
    `png` is added for `--screenshot`, beyond Context's list of small
    crates (Changes).
  - **Speed slider:** 0–80 m/s, default 40 m/s (`ui.rs`; owner,
    2026-12-13, Decisions); a test checks that 10 min at top speed stays
    inside the 50 km precision bound. The camera flies straight ahead at
    that speed; nothing on screen shows it until the terrain of step 2.
    The camera's step is the frame interval clamped to 0.1 s, so a stall
    (a window drag, App Nap) cannot move it one huge step (a test).
  - **`RENDER_SCALE`** is 1.0 for now (`scene.rs`); step 3 chooses it.
  - **Color:** the offscreen target is `Rgba8UnormSrgb`: the scene shader
    writes linear color, the target's sRGB encoding does the "gamma"
    of Design, "Color" (the tone map is still the scene shader's, from
    step 2; accepted by the owner, 2026-12-13), and the blit filters in
    linear space. The surface is
    configured with the plain format plus an sRGB view: the blit writes
    through the sRGB view, egui draws through the plain one, because
    egui-wgpu blends in gamma space and warns on an sRGB framebuffer.
  - **`--screenshot [PATH]`** is headless (no window, no surface): the
    scene and blit passes at the camera's start pose into a 1280×720
    texture, without the panel; default path
    `build/shots/screenshot.png`. It lives in `src/screenshot.rs`, a file
    the Layout did not list (Changes).
  - **The frame-time line** is the mean interval between presents over
    the last second, measured on the CPU right after each present
    (Performance). A Suboptimal surface is reconfigured before the next
    texture is acquired, not while the acquired one is held (wgpu refuses
    that on some backends).
  - **Sources:** the only technique so far is the full-screen triangle
    (both shaders), credited to Bilodeau's GDC 2014 talk "Vertex Shader
    Tricks" by link; the attribution is to be checked when the reference
    list is built (roadmap item 4.1). The link points at the GDC Vault
    page of the session collection ("Advanced Visual Effects with
    DirectX 11"), not at the talk: 4.1 should confirm that the slides
    hold the technique and link them directly. The sky gradient is a placeholder,
    not a published technique.
  - **Checks:** `ci.py`'s `rust` job also runs `check_sources.py`'s own
    unit tests (`tools/test_check_sources.py`). `cargo test` parses and
    validates both shaders with naga and checks `SceneUniforms`' layout,
    with no GPU.
  - **The window** was opened on the owner's Mac from the step session
    (`cargo run --release`, a 1280×720 window on screen, no warnings in
    its log); the session could not capture its pixels (no screen
    recording permission), so the panel was not seen; the owner's run is
    the check.
  - **For step 2** (no code yet): `--screenshot` needs pose arguments,
    since step 2's owner check is screenshots from three poses; pin the
    steering sign with a test (with `fwd = (sin θ, 0, cos θ)`, increasing
    yaw turns left, so for "left of center turns left" either `m` is
    positive left of center or the sign of `k_turn * m` is flipped, and a
    test says which); mouse
    steering ignores the pointer while egui wants it
    (`egui::Context::wants_pointer_input`).
  - Logged: `sally_workflow-issues.md` issue 21 (a proposal merged at
    Proposed); recorded the owner's acceptance of
    [procedural-landscape-writing.md](procedural-landscape-writing.md).

## Open questions

- [ ] **Water:** example 1 is a lake shore; the owner mentioned rivers.
  Neither is in the MVP as drafted. A later proposal, and which first?
- [ ] **The owner's machine:** which Mac and GPU, and the display's
  refresh rate; the frame-rate goal is measured there.
- [ ] **License** of dreamfly's own code.

## Changes

<!-- Dated one-line records of changes after acceptance. -->

- 2026-12-13 (owner): `--bench` can run with features toggled, for the
  report's frame-time figure (Validation, "Frame rate"; step 3).
- 2026-12-13 (owner, step 1's review): camera speed 0–80 m/s, default 40,
  so 10 min at top speed stays inside the 50 km bound (Settings panel).
- 2026-12-13 (owner, step 1's review): the benchmark's 1280×720 is the
  rendered resolution, after `render_scale` (Goals, Validation).
- 2026-12-13 (owner, step 1's review): the sRGB offscreen format does the
  gamma encoding; the tone map stays in the scene shader (Design,
  "Color").
- 2026-12-13 (step 1, PR #7): beyond the Layout and Context, the code adds
  `src/screenshot.rs` (`--screenshot`) and the `png` crate; frame time is
  measured between presents, as Performance says (Step notes).
