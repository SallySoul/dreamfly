# The MVP application: a fly-through of a procedural landscape

- **Status:** Implemented (2026-12-13; accepted by the owner 2026-12-13; steps in PRs #7, #8, #10, #13, #12 and #15)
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
| 2026-12-13 | "I saw that the camera has padding on top of the CPU height map anyway, so I'm not concerned with the tolerance there." (owner, at step 2's review, asked about the test's `1e-3 m + 2e-6·r` against Validation's 1e-3 m): the CPU-reference tolerance stays as step 2 wrote it. A change after acceptance (Changes). | Validation, "CPU reference of the shader terrain" |
| 2026-12-13 | "This laptop has an M1 Max." (owner, at step 2's review): the target machine. Its display's refresh rate is still unknown (Open questions). | Context, "Constraints"; Goals, "Frame rate" |
| 2026-12-13 | "And yes cargo test can assume we have a GPU." (owner, asked whether `cargo test` may keep needing a GPU, with the recommendation to keep it failing loudly): the CPU-reference test runs on the GPU (Metal on the owner's Mac) and fails when there is none. | Validation; Open questions |
| 2026-12-13 | "Yes let's split it." (owner, asked to split step 3): step 3 becomes **3a** (`--bench`, then the march optimisations until the terrain alone is well under budget on the M1 Max) and **3b** (forest, soft shadows, sky, then tune back to the 30 fps goal), so the forest is added against a measured baseline with headroom. A change after acceptance (Changes). | Implementation steps; Performance; Validation, "Frame rate" |
| 2026-12-13 | "I'm okay breaking the no mesh rule at this point, I think we can have a course CPU mesh and stay in the spirit of using shadertoy style rendering." (owner, at step 3a's review): the no-mesh invariant is relaxed to allow a coarse CPU-generated mesh; rendering stays Shadertoy-style. A change after acceptance (Changes). | Design, "Invariants"; Non-goals |
| 2026-12-13 | "Otherwise your suggestions make sense to me!" (owner, at step 3a's review, asked: lattice then cone pre-pass, park reprojection; a 256² table and new poses; the cone resting on the march's slope assumption; a headroom target of p99 ≤ 14 ms; a windowed pass rule allowing two refreshes): the terrain alone at scene-pass p99 ≤ 14 ms in `--bench 60 --headless` on the M1 Max is 3a's "well under the budget"; the windowed `--bench 60` passes when at least 99% of present intervals take at most two refresh periods at 60 Hz (four at 120 Hz), and records the display's refresh rate; the levers are the cheaper lattice (PR #13), then the cone pre-pass (PR #12), with reprojection (PR #11; closed 2026-12-14, below) parked for 3b if needed; those proposals record their own decisions (table size, poses, the cone's slope assumption) when rebased. A change after acceptance (Changes). | Goals, "Frame rate"; Validation, "Frame rate"; step 3a; Step notes, step 3a |
| 2026-12-13 | "Yes, send fixes" (owner, 2026-12-13, accepting the coordinator's recommendations at step 3b's review of PR #15): the three departures from Design are accepted: one march for terrain and trees (not a second march through the canopy), no smooth minimum between trees and ground, analytic cone normals for the trees. | Design, "Scene shader" ("Forest"); Changes |
| 2026-12-13 | "Yes, send fixes" (owner, 2026-12-13, accepting the coordinator's recommendations at step 3b's review of PR #15): the terrain's shadows, which reached tens to hundreds of meters, are fixed in PR #15, within the frame-rate rule (if the budget would not allow it, stop and report the cost before cutting anything else). | Design, "Lighting"; step 3b; Step notes, step 3b |
| 2026-12-13 | "Yes, send fixes" (owner, 2026-12-13, accepting the coordinator's recommendations at step 3b's review of PR #15): the camera's clearance is taken above the canopy where trees may stand, and the clearance test asserts it. | Design, "Camera"; Validation, "Camera clearance" |
| 2026-12-13 | "Yes, send fixes" (owner, 2026-12-13, accepting the coordinator's recommendations at step 3b's review of PR #15): the far fade (`FAR_FADE`) stays for now. It erases distant ranges 12–24 km away (the far peaks main shows at the peaks pose are gone); revisiting the view distance is later work. | Design, "Scene shader"; Step notes, step 3b |
| 2026-12-13 | "Yes, send fixes" (owner, 2026-12-13, accepting the coordinator's recommendations at step 3b's review of PR #15): the trees' look is deferred to after the MVP: no noise on the crowns (Design asked for it; Changes), forest edges that are walls of full-height trees, rows visible from some angles, trees sinking into the ground 2.8–4 km out, and a possible swim of tree outlines with the terrain's level of detail; each is recorded as known (Step notes, step 3b). | Design, "Scene shader" ("Forest"); Step notes, step 3b |
| 2026-12-14 | "Let's close #11 for now, we can revisit later if needed." (owner): the reprojection proposal, PR #11, is closed unmerged; its branch `claude/reprojection-79a62f` is kept for a later revisit. No proposal file is added. | Alternatives; Step notes, step 3a; Changes |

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

**Constraints.** Target: the owner's Mac, an M1 Max (Apple Silicon,
Metal through wgpu; owner, 2026-12-13); other backends are not tested. Frame budget 33.3 ms. WGSL has no
`f64` and no recursion. `f32` world coordinates lose detail far from the
origin, and the camera flies forever (Performance). Dependencies: `wgpu`,
`winit`, `egui` with `egui-wgpu` and `egui-winit`, and small crates
(`bytemuck`, `glam`, `pollster`, a logger); versions picked in step 1.

## Goals

- **Frame rate:** over a scripted 60 s flight rendered at 1280×720
  shaded pixels (the window's physical size reduced by `render_scale`;
  owner, 2026-12-13), at least 99% of frame intervals take at most
  33.3 ms of display refreshes (two at 60 Hz, four at 120 Hz; owner,
  2026-12-13) on the owner's Mac, measured by `dreamfly --bench 60`
  (Validation).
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
- Meshes, except the full-screen triangle each pass draws and a coarse
  CPU-generated mesh that serves the ray march (owner, 2026-12-13;
  Invariants).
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

0. **Cone pre-pass** (PR #12; [march-start-bounds.md](march-start-bounds.md);
   Changes). A full-screen triangle into an `R32Float` texture of a
   quarter of the offscreen size in each axis: one cone-marched ray per
   4×4 block of pixels writes the distance before which no ray of the
   block meets the terrain (on the march's slope bound).
1. **Scene pass.** A full-screen triangle into an offscreen color
   texture of `render_scale` × the window size (`render_scale` a constant
   in the MVP, chosen in step 3 to meet the frame budget). The fragment
   shader casts one ray per pixel, marches it from its block's start
   distance and shades it.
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

That is bind group 0. Bind group 1 is the terrain's **lattice texture**
and its sampler (PR #13; [cheaper-lattice.md](cheaper-lattice.md);
Changes): a 256×256 `R32Float` texture of the value noise's lattice
values, made once on the CPU from the same hash the CPU's terrain uses
and uploaded when the passes are made, read with a repeat, non-filtering
sampler; every pipeline that evaluates the terrain binds it.

### Scene shader

Units are meters; `y` is up. Each technique below names the article it
comes from; the papers behind them are found by the reference work
(roadmap, steps 1–4).

- **Terrain:** a height field `y = h(x, z)` of fractal Brownian motion
  (fbm) of value noise, whose analytic derivatives damp later octaves on
  steep slopes for an eroded look (Quilez, "Value noise derivatives",
  "FBM"); its lattice values come from the lattice texture, a cell's four
  corners in one gather, periodic every 256 cells per octave (PR #13;
  [cheaper-lattice.md](cheaper-lattice.md); Changes). Rays march the height field with steps proportional to their
  height above it, refined at the crossing (Quilez, "Raymarching
  terrains"). Fewer octaves far from the camera.
- **Materials:** rock on steep slopes, grass and forest floor low, snow
  above a noisy altitude line where the normal is near vertical.
- **Forest:** conifers as distance functions (elongated ellipsoids or
  cones, with noise), placed by domain repetition with a random offset
  per cell (Quilez, "Domain Repetition"), in an altitude band in the
  valleys, marched only while the ray is in the canopy layer, blended
  into the ground with a smooth minimum (Quilez, "Smooth minimum for
  SDFs"). *As built (step 3b; Changes):* cones in the terrain's frame,
  a height field on the terrain, marched by the terrain's own march
  (and the cone pre-pass) wherever a tree could bound its step; no
  smooth minimum; analytic normals.
- **Lighting:** sun, sky and bounce terms (Quilez, "Outdoors lighting"),
  soft shadows by a short shadow march (Quilez, "Soft Shadows"), normals
  from the noise derivatives on the terrain and by finite differences on
  trees (Quilez, "Numerical normals for SDFs"; as built, the cones'
  exact normals: Changes).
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
2–3), and code written before then names links alone. *As built (after
roadmap item 4.1; Changes):* every source with an entry is named by its
key, and `check_sources.py` fails a link alone that is an entry's. The report cites
the same keys. `tools/check_sources.py` (step 1) fails when a key on a
`Source:` line is not in `dreamfly.bib`; it does not fetch links.

### Invariants

The crate's `AGENTS.md` repeats these.

- Shadertoy-style rendering: the scene is drawn by fragment shaders that
  ray-march implicit surfaces over full-screen triangles. A coarse
  CPU-generated mesh is allowed (owner, 2026-12-13), in the spirit of
  that rendering, e.g. to bound or start the march; it does not replace
  the implicit surfaces as what is drawn.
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
  with `terrain::h`; tolerance `1e-3 m + 2e-6·r` on the shared octaves,
  `r` the distance from the origin: 1 mm at the origin, 10 cm at 50 km
  (owner, 2026-12-13; Changes). A flat 1e-3 m holds only within about
  1 km: Metal compiles shaders with fast math (wgpu-hal 30.0.2 sets no
  math mode on `MTLCompileOptions`, and fast math is Metal's default),
  whose division and fused multiply-adds round differently from IEEE
  `f32` on the CPU; and the octaves' lattice coordinates grow with `r`
  (`f32` spacing at 50 km is 3.9 mm), so one rounding moves each octave's
  term by up to about `1.7e-7·r` m. The camera's clearance padding (30 m,
  plus the bound on the octaves it leaves out) covers it.
- **Camera clearance** (step 2): a test flies the camera model (no GPU)
  10 min at top speed with a scripted mouse and checks that it stays
  above `terrain::h` plus the fine-octave bound at every step.
- **Frame rate** (steps 3a and 3b): `cargo run --release -- --bench 60` flies a
  scripted path with the scene rendered at 1280×720 pixels
  (`render_scale` × the window's physical size; owner, 2026-12-13), writes `build/bench/frametimes.csv`, prints
  percentiles of the present intervals and of the GPU time, records the
  display's refresh rate, and passes when the run recorded the time asked
  for (a cut-short run fails; Changes, 2026-12-14) and at least 99% of the intervals
  take at most two refresh periods at 60 Hz (four at 120 Hz: the
  refreshes that fit in 33.3 ms; owner, 2026-12-13; Changes). It needs
  the owner's Mac and a display; not part of `ci.py`. With `--headless`
  it prints a cost per frame (encode, submit, wait; no pipelining) and
  no pass or fail; the terrain's headroom target is on its scene-pass
  GPU time: p99 ≤ 14 ms on the M1 Max (owner, 2026-12-13).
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
- [x] **2. Terrain and flight.** (PR #8) Height-field terrain with fbm and
  derivatives, materials with snow, sun lighting and fog; the flight
  model, steering and height; the CPU-reference and clearance tests.
  *Check:* `ci.py`. *Owner reads:* screenshots from three poses; flies it.
Step 3 is split in two (owner, 2026-12-13; Decisions), so the forest is
added against a measured baseline with headroom.

- [x] **3a. Benchmark and the march's budget.** (PR #10: `--bench`, the
  march test, over-relaxation and the hit threshold, p99 26.7 ms; PR #13:
  the texture lattice, p99 15.4 ms; PR #12: the cone pre-pass, p99
  9.9 ms, under the owner's 14 ms target) `--bench`, as
  Validation, "Frame rate" describes, able to run with features toggled;
  then the march optimisations (fewer octaves while marching, with a bound
  and refinement near the hit; cheaper hashing; and the other levers of
  Performance and step 2's Step notes) until the terrain alone is well
  under the budget on the owner's M1 Max (scene-pass p99 ≤ 14 ms in
  `--bench 60 --headless`; owner, 2026-12-13), each recorded in Step notes
  with frame times before and after. *Check:* `ci.py`; `--bench 60` on
  the owner's Mac (owner runs it). *Owner reads:* the benchmark's
  percentiles and CSV, before and after.
- [x] **3b. Forest, lighting and the frame budget.** (PR #15: one march
  for terrain and forest, windowed `--bench 60` 100% within two refreshes)
  Trees, soft shadows,
  outdoor lighting, sky with the sun; cut or tune until the frame-rate
  goal holds, recording cuts in Step notes. *Check:* `ci.py`;
  `--bench 60` on the owner's Mac (owner runs it). *Owner reads:*
  screenshots against the references; the benchmark's percentiles and
  CSV.

## Outcome

Measured at step 3b's end (2026-12-13, PR #15) on the owner's M1 Max
(the machine shared with other sessions; load average 4–20), each goal
against what was measured:

- **Frame rate: met on this machine.** `cargo run --release -- --bench
  60`, windowed, vsync, final build, 120 Hz display: 100.0% of present
  intervals within four refreshes (33.3 ms), PASS; intervals mean 11.77,
  p99 25.18, max 45.67 ms; scene-pass GPU mean 11.34, p99 20.46 ms
  (before the shadow fix, on a 60 Hz display: 100.0% within two
  refreshes). Scene-pass GPU time headless over the same flight: mean
  12.16, p99 23.36 ms. The owner's run at the gate decides
  (Validation).
- **The scene: built; the owner judges it.** Procedural mountains with
  snow on the high peaks and the slopes that hold it, a dark conifer
  forest in the valleys with clearings and a wandering forest line, soft
  shadows from terrain and trees (the terrain's reaching 10 km and more,
  checked against a 20 km reference march), sun, sky and bounce light, a
  sky with the sun's disc and glow, and height fog; the view's cut-off is
  hidden by the far fade (`FAR_FADE`), which also erases ranges 12–24 km
  out (owner, Decisions). The trees' look is deferred to after the MVP
  (`build/shots/3b/`; Step notes, step 3b, compares them with the
  references' notes). Not in it: water and clouds (Non-goals).
- **Steering: met.** The mouse turns the camera smoothly towards its
  side (`mouse_left_of_center_turns_left`); 10 min at top speed stays
  above the terrain and the canopy (lowest 26.7 m above `h` plus the
  fine bound plus the tallest tree where trees may stand; backstop never
  fired; `ten_minutes_at_top_speed_stay_above_the_terrain`).
- **Settings: met.** The panel's "Camera speed" slider (0–80 m/s,
  default 40) changes the speed at once; the mean frame time shows
  beside it (step 1).
- **Sources: met in form, open in substance.** Every function that
  implements a published technique has a `Source:` line with a link
  (`check_sources.py`: 0 problems); none names a `dreamfly.bib` key yet:
  the keys come with the reference list (roadmap 4.1), and the
  iquilezles.org articles are cited from knowledge, not re-read
  (the owner saves their PDFs).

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

- **Step 2 / terrain and flight** (2026-12-13, PR #8).
  - **Terrain** (`shaders/terrain.wgsl`, ported in `src/terrain.rs`):
    `h = 700 m + 1500 m · Σ 0.5^k n_k(p_k) / (1 + |d_k|²)`, with
    `p_k = 2^k R^k (x, z)/4000 m + (0.43, 0.29)`, `R` a 36.87° rotation
    (cos 0.8, sin 0.6), `n_k` value noise on octave `k`'s own lattice
    cells (an integer offset `k·(1619, 31337)`), and `d_k` the gradient of
    the undamped sum so far (Quilez, "fbm" and "Value noise derivatives").
    Up to 11 octaves near the camera (finest cells 3.9 m), fewer with
    distance (the finest stays two pixels wide, fading in by a fractional
    count). Hash: PCG, nested for 2-D (Jarzynski and Olano, JCGT 2020), on
    integers, so CPU and GPU see the same lattice values; quintic blend
    (Perlin 2002).
  - **Precision far from the origin.** A first draft shifted each octave
    by feeding the shift back (`p ← 2Rp + shift`), as fbm code often
    does: the octaves' coordinates then carry the offset
    `Σ_{j<k} (2R)^j · shift`, which doubles each octave. With that
    draft's shift (17.13, -31.71) it is about 27,500 lattice units at
    octave 10 (0-based), the coordinate of a point 107 km out at the
    final `SCALE` (54 km at the first draft's 0.0005), and the CPU and
    GPU disagreed by 4 mm only 1–2 km from the origin (2 cm at 17 km).
    (Fed back, even today's small shift would add about 395 units, a
    point 2 km out.) The shift is now
    added once and kept small, and the octaves are decorrelated by an
    exact integer cell offset; the coordinates are then `r·SCALE·2^k`,
    the point's own, and the error grows only with the distance `r`.
  - **Normals: the exact gradient.** Dropping the damping's own
    derivative (treating `1/(1+|d|²)` as constant) gave flat, speckled
    normals: the fine octaves' curvature makes that derivative as large
    as the rest. `terrain_fbm` keeps it, `∇damp_k = -2 damp_k² D_k d_k`
    with `D_k = Σ 2^i (R^i)ᵀ H_i R^i`, which needs the noise's Hessian
    (the quintic's second derivative). Shading evaluates 2 octaves more
    than the march (up to 13). A CPU test checks the gradient against
    finite differences (near the origin: far out, the rounding of the
    coordinates, not the gradient, dominates a 2 cm difference). The
    design's "normals from the noise derivatives" holds; the derivation
    of the damped gradient is ours (not found in the cited articles as
    far as we know; the articles were not re-read, see the hand-over).
  - **March** (Quilez, "Raymarching terrains"): step `0.35 ×` the height
    above the terrain. For a height field with slope at most `S`, a point
    `Δy` above it is at least `Δy/√(1+S²)` from it, so the step is safe up
    to `S = 2.68` (70°). Measured with all octaves (`slopes_are_as_documented`):
    median 0.63, 99th percentile 2.35, 99.9th 3.18, maximum 6.15: the
    slope damping does not bound the slope (no Lipschitz bound holds
    analytically), so the factor covers 99% of the terrain. A rare
    overshoot through a steeper spot is caught only when a sample lands
    below the surface, where the crossing test catches it and two secant
    steps refine back; a ridge thinner than one step (rising and falling
    within about `0.35·Δy` along the ray, at slopes of about 3 or more) is
    tunnelled through, so rare pinholes are possible. A hit is a
    height below `0.0005·t` (a third of a pixel); `NEAR` 0.5 m, `FAR`
    24 km, 300 steps; rays above the terrain's top (3,700 m, since
    `|Σ| ≤ 2`; corrected 2026-12-14: this note said 2,300 m, never
    right since `TERRAIN_AMPLITUDE` is 1500) skip to it or leave.
  - **Fine-octave bound:** the camera's `terrain::h` uses 9 octaves; octave
    `k` changes the height by at most `1500 · 0.5^k` (`|n| ≤ 1`, damping
    `≤ 1`) and never changes earlier octaves, so octaves 9 and 10 add at
    most 4.4 m, which the camera adds to its clearance.
  - **Materials, lighting, fog, tone map** (`scene.wgsl`): rock by
    default; grass on gentle slopes below about 1,100 m, darkening to a
    forest-floor color below about 800 m (until step 3's trees); snow above
    a line near 1,450 m that wanders ±200 m by low-frequency noise, lower
    on flat ground, absent on slopes above about 50°. These rules are
    ours. Sun, sky and bounce terms (Quilez, "Outdoors lighting"), no
    shadows yet; fog with exponential height falloff, integrated in
    closed form, colored towards the sun (Quilez, "Better fog"); Narkowicz's
    ACES fit as the tone map. The sun is fixed, 20° up, ahead-left of
    the start heading. The sky is still step 1's placeholder gradient,
    seen through the fog.
  - **Flight** (`camera.rs`; ours, as the owner allowed, from first-order
    smoothing and a look-ahead, no source to cite): yaw rate eases
    (τ 0.35 s) towards `-0.5 rad/s × steer`; roll `0.6 s × yaw rate` (17°
    at most); pitch 7° down. Height: the highest `terrain::h` of 12
    samples along the next 2 s of the arc the camera is on (at least
    60 m), plus 4.4 m (fine bound) plus 30 m; it rises with τ 0.6 s and
    sinks with τ 2.5 s. A backstop keeps it 3 m above `h` + the fine
    bound; the clearance test asserts that it never fires.
  - **Steering sign:** `steer` is -1 at the window's left edge, so the
    target yaw rate is `-0.5 × steer` (increasing heading turns left);
    pinned by `mouse_left_of_center_turns_left` (position and bank). The
    cursor is ignored while `egui_wants_pointer_input()` (the egui 0.38
    name) and reads 0 outside the window.
  - **Tests:** CPU reference against the shader in a compute pass, 1,000
    points on a spiral to 50 km: max `|Δh|` 1.5 cm, 16% of the tolerance
    (below). Clearance: 10 min at 80 m/s at 60 Hz with a pseudo-random
    mouse: lowest 25.1 m above `h` + fine bound, backstop 0 steps. Also:
    noise and fbm derivatives against finite differences, the fine bound
    against measurement, the shared WGSL/Rust constants, `--pose` parsing.
    `cargo test` now needs a GPU.
  - **Tolerance, not as Validation first stated.** Validation's
    1e-3 m does not hold beyond about 1 km: Metal compiles with fast math
    (wgpu does not turn it off), whose division and fused multiply-adds
    round differently from the CPU's IEEE `f32`, and one rounding of
    octave `k`'s coordinate (`r·SCALE·2^k`, spacing `2^-23` of it) moves
    its term by up to `1.7e-7·r` m whatever `k`. The test uses
    `1e-3 m + 2e-6·r`: 1 mm at the origin, 10 cm at 50 km, against a 30 m
    clearance. The CPU's own `f32` height is no more exact than that far
    out; rebasing the origin (Performance, later work) would tighten it.
    Accepted by the owner at the review (Decisions, 2026-12-13);
    Validation now says so.
  - **`--screenshot PATH --pose X,Z,HEADING`** (meters, degrees; the height
    is the flight model's target there). The owner's three poses:
    `start` (0,0,0: the start, a valley with peaks ahead), `ridge`
    (0,5000,0: over grass and rock towards a snow-capped range, the
    reference's view) and `peaks` (-5000,11000,0: among the snow).
  - **Frame time, for step 3** (no `--bench` yet; rough): in the window
    at its full 2560×1440 physical size (`RENDER_SCALE` 1.0) about
    140 ms; headless at 1280×720, the benchmark's resolution, 35–46 ms
    per frame over the three poses (ten renders each, setup included). So
    the step 2 scene alone is over the 33.3 ms budget at the benchmark's
    resolution before trees and shadows; a coarser level of detail (cells
    four pixels wide) saved only ~3 ms, so the cost is the march's steps.
    Step 3's levers (Performance) remain: step and distance caps with
    fog, the octave count in the march, then reprojection.
  - **For step 3: the reviewer's frame-time analysis** (an independent
    read of this PR): about 500–730 octave evaluations per pixel (mean
    50–68 march steps, 99th percentile about 190–220, 0.1–0.2% of pixels
    at the 300-step cap); shading is about 2% of the cost; the pass is
    compute-bound. Render scale is not a lever (the owner fixed the
    benchmark at 1280×720 shaded pixels). Levers: march on fewer octaves
    with a bound for the rest and refine near the hit; cheaper hashing
    (share `pcg(iy)` between a cell's corners, or a noise texture); larger
    steps far from the surface; a shorter `FAR` with denser fog;
    reprojection.
  - **For step 3: fog does not hide the `FAR` cut-off from high poses**,
    against Design, "Atmosphere" ("fog hides the view-distance
    cut-off"). With the height falloff, a horizontal ray's fog at `FAR`
    (24 km) is about 86% from y = 549 m (the start pose) but about 52%
    from y = 1,967 m (`peaks`).
  - **Sources not re-read:** iquilezles.org refuses scripts; the
    articles' URLs (`fbm`, `morenoise`, `terrainmarching`,
    `outdoorslighting`, `fog`) are as known, not fetched. Sources for the
    material rules and the flight model: ours, said so in the code.
  - Beyond the Layout, the code adds `shaders/terrain.wgsl` (the height
    field shared by the scene shader and the CPU-reference test)
    (Changes).

- **Step 3a / benchmark and the march's budget** (2026-12-13, PR #10).
  - **`--bench SECONDS`** (`src/bench.rs`): the camera flies from the
    start pose at 80 m/s (the top speed: 4.8 km in 60 s, inside the
    precision bound) steered by a slow weave, `0.3 cos(2π t / 24 s)`
    (heading ±33° about +z, towards the `ridge` pose's range), for
    `SECONDS` after a 1 s warm-up that is not recorded. Per frame it
    records two kinds of number, and the summary says which is which:
    the **frame interval** on the CPU clock (in the window, present to
    present, what the goal is about; with `--headless`, offscreen and
    without a display, GPU finish to finish) and the **GPU time** from
    render-pass timestamp writes (`TIMESTAMP_QUERY`, which the M1 Max
    has): the scene pass, and the scene pass's start to the blit pass's
    end. The blit pass alone is not reported: on Apple's tile-based GPUs
    its start is stamped when its vertex stage starts, during the scene
    pass, so its own span includes the scene. Timestamps come back
    through a ring of six readback buffers, without stalling the frame.
    It prints mean, p50, p90, p99 and max, the share of intervals under
    33.3 ms and PASS when the p99 is under it (the exit status is 0
    either way), and writes every frame to `build/bench/frametimes.csv`
    (`frame, time_s, interval_ms, gpu_scene_ms, gpu_frame_ms, cam_x,
    cam_y, cam_z, heading_deg`). In the window the flight runs in real
    time, the window is fixed at 1280×720 logical and the panel is drawn;
    headless it runs in **simulated time** (1/30 s a frame), so two builds
    render exactly the same frames: the mode used to compare them.
    `--no-vsync` presents with `AutoNoVsync`; `--csv` moves the CSV.
  - **Feature toggles:** `--disable terrain,shading,fog` compiles
    features out of the scene shader: they are WGSL `override` constants
    (`FEATURE_*`) set when the pipeline is made, so what is measured is
    the shader without the feature, not a skipped branch. Step 3b adds
    one per feature (trees, shadows, sky) for the report's figure.
  - **Render scale:** `1 / scale_factor` (`scene::render_scale`): one
    shaded pixel per logical pixel, so the 1280×720 window on the
    owner's Retina display shades 1280×720, as the owner fixed for the
    benchmark (Decisions). Not a constant, as Design, "Frame" has it
    (Changes); not a lever without a new owner decision.
  - **How the optimisations were measured.** The machine was shared
    with other sessions (load average about 18; LaTeX builds and a
    browser on the GPU), and successive runs drifted by up to 7%, more
    than some effects. So each candidate was compared with the build
    before it by **alternating** 10 s headless runs of the two (3 or 4
    rounds; the same frames each run) and taking the median of the
    paired ratios of their mean scene-pass GPU times; and by the **march
    test** (`the_march_matches_a_fine_reference_march`, new): every
    fourth pixel's ray at the three poses (57,600 rays each) marched in a
    compute pass by the scene shader's `march` and by a reference march
    of steps 0.05 × the height above the terrain (safe for slopes up to
    20; the steepest is about 6), on the same geometry. It counts
    octave evaluations per ray (a noise-free proxy for cost, though not
    the whole cost: branches and divergence count too), rays that
    **tunnel** (the reference hits, the march misses or stops more than
    1% + 1 m beyond) and rays that stop **short**.
  - **The optimisations, one at a time** (octave evaluations per ray and
    tunnelled rays at start / ridge / peaks; time as the paired ratio to
    the build before):

    | Change | Octaves per ray | Tunnelled | Time | Kept |
    |---|---|---|---|---|
    | Step 2's march (baseline) | 533 / 687 / 729 | 3 / 11 / 5 | | |
    | Share each row's `pcg(iy)` between a cell's corners (6 hashes, not 8; same values) | same | same | 1.013 (0.99–1.03) | No |
    | Envelope: march on 4–7 coarse octaves plus the bound on the rest, full detail within a margin of it | 520–531 / 643–663 / 693–719 | about the same | 1.017 on top of over-relaxation | No |
    | **Over-relaxation**, ω = 1.5, with the overlap check (Keinert et al. 2014) | 358 / 485 / 507 | 0 / 3 / 2 | **0.719** (0.70–0.73) | Yes |
    | Adaptive envelope: add octaves one at a time, stop when provably above the rest | 343 / 434 / 468 | 0 / 3 / 3 | 1.093 | No |
    | `FAR` 24 km → 12 km | 358 / 483 / 506 | same | 0.997 | No |
    | **Hit at 2/3 of a pixel** (`0.001 t`, was `0.0005 t`), extrapolated to the surface | 332 / 458 / 474 | 3 / 5 / 10 | **0.899** (0.89–0.90) | Yes |
    | Octave level of detail at 3-pixel cells (was 2) | | | 0.974 | No |
    | `MAX_STEPS` 300 → 200 | | 2 / 14 / 7 (with the two above) | 0.970 | No |
    | A single hash per corner, `pcg(31-bit mix of x, y)` (changes the terrain) | | | 0.909 | No: owner's call |

    - **Shared row hashes:** no measurable gain; Metal's compiler very
      likely shares the common `pcg(iy)` already. Reverted, so the
      lattice code is step 2's.
    - **The envelope** saves few octaves because most of them are spent
      within one bound of the surface: the camera flies about 35 m above
      the terrain, inside the band of any useful `K` (the rest's bound is
      92 m after 5 octaves, 22 m after 7), and the coarse field is nearly
      as steep as the full one (p99 slope 2.17 with 5 octaves, 2.35 with
      11: every octave adds the same slope), so its steps are no longer.
      The adaptive form saves 4–11% of the octaves but costs 9% more
      time: the early exit inside the octave loop diverges across a SIMD
      group.
    - **Over-relaxation** (kept): each step is `1.5 ×` the safe step
      (`STEP_FACTOR × height`); at the new point, if the safe balls
      around the step's two ends do not overlap, the step may have
      jumped over terrain, and the march goes back to the safe step from
      the last point, then relaxes again. On the same slope bound it is
      as safe as step 2's march; tunnelling fell (fewer steps, fewer
      chances at the steep 1%). Keinert et al. stop relaxing after the
      first failure; resuming did better here (1.4–1.6 all within 3% of
      each other; from 1.8 the checks fail so often that it is slower).
    - **The hit threshold** (kept): a third of a pixel cost about 10% of
      the frame. At first the looser threshold changed the shading
      measurably (a ray stops up to `0.001 t` above the surface, and
      shading samples the ground at the stopping point's `xz`, short of
      the true hit). The hit is now extrapolated linearly to the surface
      from the last two samples (at most one more step; ours), which
      needs no evaluation; what error is left is under a pixel's
      footprint. **Silhouettes grow** by about 0.4 px on average
      (rays that pass within the doubled threshold of a crest now hit
      it), measured at the independent review by comparing the topmost
      silhouette per column with step 2's renders.
    - **`FAR`** is not a lever: terrain hides nearly everything beyond
      8 km at the poses and on the flight. It stays 24 km, so **fog still
      does not hide the cut-off from high poses** (step 2's note); that
      is now a matter of the look, for step 3b's sky and fog.
    - Not tried, as not allowed without the owner: `render_scale`
      below 1280×720 shaded, reprojection.
    - **Not tried, for later** (from the independent review): a minimum
      step that grows with `t` where fog hides the error, as Quilez's
      terrain-marching article does; `shader-f16` (half precision) for
      the coarse octaves; max-height mipmaps (a quadtree of the
      terrain's maxima to skip empty space).
  - **Where the time goes now:** after the two kept changes, about 31–44
    steps per ray (mean; p99 118–134), 330–475 octave evaluations, and
    about half the steps are more than 12 pixels' height above the
    terrain: the approach, not the search near the surface. Rays are
    marched alone; only sharing work between neighbouring pixels or
    between frames would remove much more of it.
  - **60 s, headless, M1 Max, simulated time, all features** (scene pass
    GPU time; cost per frame on the CPU clock: encode, submit, wait for
    the GPU, with no pipelining, a cost proxy and not a frame interval;
    these runs predate the relabelling and printed it as an interval):

    | Build | Scene pass mean / p50 / p99 / max (ms) | Cost per frame p50 / p99 (ms) | Under 33.3 ms |
    |---|---|---|---|
    | Step 2's march (baseline) | 28.9 / 29.8 / 42.0 / 51.4 | 30.6 / 44.0 | 69.5% |
    | + over-relaxation | 21.5 / 21.5 / 31.6 / 39.0 | 22.7 / 33.2 | 99.1% |
    | + hit at 2/3 pixel (step 3a) | 19.0 / 19.2 / 26.7 / 31.1 | 20.1 / 28.2 | 100.0% |

    By feature (step 3a, headless, `--disable`): without shading the
    scene pass is 18.4 ms mean (shading is 0.6 ms, 3%), without fog
    19.0 ms (fog is free within the noise), without the terrain 0.10 ms:
    the march is about 96% of the frame. In the window (vsync on, this
    session's display at 60 Hz, the machine loaded as above): baseline
    intervals p50 33.2, p99 50.4 ms (63.7% under 33.3 ms, scene pass p99
    39.7 ms); step 3a p50 16.7, p99 39.0 ms (89.6% under, scene pass p99
    26.5 ms), FAIL under the old rule. **That FAIL was mostly a threshold
    on the vsync grid:** 81.5% of step 3a's intervals are one refresh (16.7 ms),
    9.3% are two refreshes (33.3–34.5 ms: a 30 fps frame plus timing
    jitter, which "under 33.3 ms" counts as a miss) and 1.7% three or
    more. The owner has since counted a two-refresh frame as meeting the
    goal (Decisions): under that rule this run meets 98.3%, still a
    FAIL, the rest plausibly the load of the shared machine; the owner's
    run on a quiet machine decides. With `--no-vsync` the
    intervals were worse (p99 44.6 ms) though the GPU time was not: the
    window server still paces presentation, and frames queue.

  - **Correctness.** `cargo test` passes: the CPU reference (the terrain
    functions are unchanged), the clearance test, the normals test
    (`fbm_gradient_matches_finite_differences`) and the new march test.
    **Thin ridges:** the march tunnels 3 / 5 / 10 rays of 57,600 at the
    three poses (0.005%, 0.009%, 0.017%), against step 2's 3 / 11 / 5
    (0.019% at worst); the test now fails above 0.03%. **Screenshots**
    before and after (`build/shots/before/`, `build/shots/after/`, the
    three poses) look the same; pixel differences are a mean of 1.4,
    2.4 and 4.0 levels of 255, scattered over the whole terrain (most
    where the detail is finest). That is the shading's own sub-pixel
    sparkle (the normals use octaves finer than a pixel, so a hit point
    that moves within a pixel changes its colour), not a change: against a
    near-exact render (hit at `0.00005 t`, 3,000 steps) step 2's image
    differs by 2.3, 3.7 and 6.6 levels and step 3a's by 2.6, 4.0 and
    6.1.
  - **Headroom: decided at p99 ≤ 14 ms** of scene-pass GPU time for the
    terrain alone in `--bench 60 --headless` on the M1 Max (owner,
    2026-12-13; Decisions), tighter than the 16.7 ms (half the budget)
    proposed here. The reasoning for the proposal: step 3b
    adds trees, marched only in the canopy band but with a distance
    function per cell and its neighbours at every step there, and a soft
    shadow march per pixel that hits (16–32 steps; on fewer octaves, but
    each a terrain evaluation), each plausibly 30–60% of the terrain's
    own cost on the pixels they touch; the sky and lighting are cheap
    (shading and fog cost 3% of the frame today). So 3b may
    double the terrain's cost, and 2 × 16.7 ms fits 33.3 ms, with the
    vsync quantization and the p99 frame taken up by the margin between
    16.7 ms and the measured mean. **Today the terrain is at p99
    26.7 ms**, under the 33.3 ms budget but not under the target, so
    step 3a stays open (Implementation steps).
  - **The levers left, each needing the owner** (step 3a stops here, as
    its brief says, rather than change the design): (1) **a coarse
    pre-pass**, marching cones at a quarter of the resolution to give
    each 4×4 block of rays a safe distance to start from (cone marching;
    about half of today's steps are above 12 pixels' height, where it
    would act): a new render pass, so a proposal; (2) **a cheaper
    lattice**, a single hash per corner (−9% measured) or a noise
    texture read with one gather per cell (likely more): it changes
    every mountain, and a texture changes the Rust–WGSL boundary;
    (3) **reprojection** (out of scope for 3a); (4) small ones that cost
    a little look or safety: cells 3 pixels wide (−2.6%, far detail
    softer), `MAX_STEPS` 200 (−3%, slightly more tunnelling); (5)
    `render_scale` below 1280×720.
  - **The plan for the levers** (owner, 2026-12-13; Decisions): first
    the cheaper lattice (PR #13: lattice values from a 256² texture, one
    gather per cell; it changes every mountain and needs new poses),
    then the cone pre-pass (PR #12); reprojection (PR #11) is parked for
    step 3b if it is needed. (PR #11 was closed on 2026-12-14, its
    branch `claude/reprojection-79a62f` kept; Decisions, Changes.) Each of those proposals records its own
    decisions when it is rebased onto this step. **The mesh:** the
    owner asked whether, with the no-mesh rule relaxed and its 31 ms
    rebuild moved to a worker thread, the bounding mesh of PR #12 is
    worth adopting. The coordinator answered the cone, which still
    removes more (0.66× today's scene pass against the mesh's 0.72×, in
    PR #12's interleaved runs). The owner may revisit it.
  - **The cheaper lattice** (PR #13; [cheaper-lattice.md](cheaper-lattice.md),
    Accepted): the lattice values come from a 256×256 `R32Float` texture,
    a cell's four corners in one `textureGather`, where they were eight
    nested PCG hashes per cell; the CPU hashes the cell wrapped to 256 and
    fills the texture with those values, so the CPU reference still
    matches bit for bit in the lattice. Hashing was about half the
    march's cost, not the quarter estimated above (13 of 24 ms, measured by
    computing it twice). 60 s headless, scene pass: **mean 10.39 ms, p99
    15.42 ms** (load average 18.2, then 15.0), against 19.11 / 26.67 ms in
    the same session (load average 15.0, then 10.3): under the budget,
    not yet under the 14 ms target, so 3a stays open for the cone. Every
    mountain moved (owner: the look may change), so the screenshot poses
    are new: start `0,0,0`, ridge `0,-2000,136`, peaks `3500,-5750,131`
    (the march test's too); the march tunnels 2 / 11 / 9 rays of 57,600
    there (0.019% at worst). The lattice is new bind group 1 at the
    Rust–WGSL boundary.
  - **The cone pre-pass** (PR #12; [march-start-bounds.md](march-start-bounds.md),
    Implemented): a pass at a quarter of the resolution marches one cone
    per 4×4 block of pixels and writes the distance each block's rays
    start from; the march restarts from the camera if a start is below
    the terrain (none was, at the three poses). On the texture lattice:
    octave evaluations per ray 413 / 388 / 360 → 203 / 182 / 118 at start
    / ridge / peaks (the pre-pass's included); tunnelling 3 / 9 / 7 rays
    of 57,600 (was 2 / 11 / 9), no ray started past its hit. Paired
    against main (`a8abfaf`), six alternating 6 s headless rounds:
    **0.682×** the scene pass (0.668–0.705). 60 s headless, scene pass:
    **mean 6.87 ms, p99 9.89 ms** (load average 29, then 23), against
    10.24 / 14.95 ms for main in the same session (load average 36, then
    29). **Under the 14 ms target**, so step 3a is done. Screenshots
    differ from main's only in single-pixel speckle on far detail. The
    owner's bounding-mesh question is answered there, measured; the
    mesh is not adopted (Decisions above; march-start-bounds.md,
    Decisions). Not measured: the windowed `--bench 60`, which needs
    the owner's display.
  - **Sources:** over-relaxation, Keinert et al., "Enhanced Sphere
    Tracing" (STAG 2014), `https://doi.org/10.2312/stag.20141233`: the
    DOI is Keinert et al.'s (bibtool fetched its DataCite record at trial
    G5, #9; `sally_workflow-issues.md` issue 25); it gets a
    `dreamfly.bib` key with the reference list. The
    hit extrapolation and the benchmark's script are ours.
  - Beyond the Layout: nothing new (`src/bench.rs` is listed); the march
    test lives in `src/scene.rs`.

- **Step 3b / forest, lighting and the frame budget** (2026-12-13, PR #15).
  - **Forest** (`scene.wgsl`, "The forest"): one conifer per 10 m cell,
    a cone (Quilez, "Distance functions") of 13–24 m with a base radius
    of 0.22 × its height, its foot offset up to 2 m from the cell's
    center, by domain repetition (Quilez, "Domain Repetition"):
    `forest_sdf` reads the 2×2 cells whose centers are nearest the
    point, and caps its distance at `tree_skip(y)`, the least distance
    to any other cell's tree (2.7 m at the ground, 7.8 m at the canopy's
    top: every tree lies inside the tallest cone standing on its foot).
    Each cell's offset, height, tint and threshold come from pcg2d of the
    cell (Jarzynski and Olano), **not the lattice table**, which would
    repeat every 2.56 km (cheaper-lattice.md, Step notes). Trees grow
    where the terrain is below a line near 820 m that wanders ±100 m by
    value noise (none above 920 m, `FOREST_TOP`), thinning over the
    300 m below it, with clearings in 250 m patches; a tree stands where
    that density is above its cell's threshold and grows in over the next
    0.4 (smaller trees at the edges). A tree's shape is measured in the
    terrain's frame (height above the terrain under the point), so the
    march needs no terrain evaluation per tree; trees shear a little on
    slopes. Beyond 2.8 km they sink into the ground, gone at 4 km
    (`TREE_FAR`), where a tree is 1–2 pixels; the valleys' dark forest
    floor stands in for them there (`albedo` uses the same density).
    These rules and numbers are ours.
  - **One march for terrain and forest.** The cones widen downwards into
    the ground, so the forest is a height field on the terrain. The
    march's safe ball (`scene_ball`) is the terrain's, `0.35 × dy`, or,
    in the canopy layer, the trees' distance times `TREE_STEP` 0.8
    (sphere tracing; Hart 1996) where that is less; trees are not looked
    at where `canopy_free` proves none within the terrain's ball (above
    944 m, `CANOPY_TOP`; more than 24 m above the terrain, by the
    march's own slope bound; or over terrain that must come down below
    `FOREST_TOP` first). The cone pre-pass marches the same balls, so in
    a forest a block's rays start near the treetops; its restart now
    also catches a first point inside a tree. Over-relaxation and its
    overlap check work on these balls unchanged.
  - **What was tried first, and cut: a second march through the canopy**
    after the terrain's, as Design has it ("marched only while the ray
    is in the canopy layer"), from where the ray may first meet the
    canopy (a proof, from the terrain march's and the cone pass's own
    samples, that the ray is clear of every tree up to there; sound: the
    march test found no entry past a tree). It cost **13.4 ms** a frame
    (first 5 s of the flight, headless: 22.8 ms against 9.4 ms without
    trees, shadows off both): the camera flies about 35 m above the
    terrain, only about 10 m above the canopy, so the proof stops near the
    camera and every ray marched about 25 canopy steps, each a full
    terrain evaluation. The single march costs **4.5 ms** there (13.6
    against 9.1, shading also off), and evaluates fewer octaves per ray
    than the terrain alone did, since rays stop on the treetops (152 /
    154 / 118 at start / ridge / peaks, pre-pass included, against 203 /
    182 / 118 on main; the layouts differ, so this is indicative).
  - **The size of a tree must not change fast with the point.** At first
    the density, clearings included, was read at the point being shaded,
    and a clearing's edge changed tree heights by meters per meter: the
    distance bound failed and 0.17% of rays passed through trees, whatever
    `TREE_STEP` (0.4 did not help). The clearing term is now taken at
    each tree's foot, extrapolated from one noise read with its gradient
    (one texture gather for the four trees, not four; the error is
    second order over 10 m of a 250 m pattern); the forest line's term,
    which changes slowly, at the point.
  - **Grazes and the march test.** The test's reference now marches the
    forest too (steps of 0.4 × the tree distance, to `TREE_SKIP`) and
    calls a tree hit within `0.5 × HIT_PER_METER × t`, about 0.31 of a
    pixel at 720 rows. The march calls one when its ball, `TREE_STEP`
    times the distance, is under `HIT_PER_METER × t`: within about 0.78
    of a pixel of the crown (the terrain's hit, 0.62; earlier versions of
    these notes said 2/3 for both). A ray that passes a crown between the
    two is a graze: the trees' silhouettes grow by up to 0.78 of a pixel,
    as the terrain's did in step 3a; it is not tunnelling. With the
    reference at the march's own threshold, over-relaxed steps seemed to
    pass 0.17% of rays through crowns; with plain sphere tracing near
    trees, 0.045% (and 11% more steps); at the tighter reference, none
    either way, so the march stays over-relaxed everywhere. **A tree hit
    counts as tunnelled** when the march stops more than 2.5 m (a quarter
    of the trees' spacing) beyond the reference's, or misses: the
    terrain's tolerance, 1% + 1 m, exceeds the 10 m spacing beyond about
    800 m and would not see a ray that went through one crown into the
    next (the review of PR #15). **Results** (with the pre-pass, the
    camera above the canopy; start / ridge / peaks, 57,600 rays each):
    trees hit 60.4% / 22.4% / 0%; rays passed into a tree **0 / 0 / 0**;
    grazes 4.2% / 3.3% / 0%; terrain tunnelled 4 / 2 / 7 rays, trees
    included (main: 3 / 9 / 7); no ray started past its surface; steps
    per ray mean 12.6 / 11.7 / 8.9.
  - **`TREE_STEP` 0.8 is empirical, not a bound.** A tree's distance is
    measured in the terrain's frame, whose vertical is stretched by
    `√(1 + S²)` on a slope `S`, which 0.8 covers only up to `S` = 0.75;
    the forest line and the far fade, which change a tree's size with the
    terrain's height and the distance, add roughly `0.45 S + 0.17` (the
    review of PR #15's estimate, not derived here), so no slope is
    covered by proof. What holds it is the march test: no ray into a tree
    at the three poses, counted as above.
  - **Normals of trees: analytic**, the cone's own (its side's normal,
    or the direction from its apex), not Design's finite differences
    (Quilez, "Numerical normals"): four `forest_sdf` evaluations cost
    more and say the same thing (Changes).
  - **Not done from Design: the smooth minimum** between trees and
    ground. The cones go into the ground, so a tree's foot is a crease
    under its lowest branches, seldom seen from the flight's height; a
    smooth minimum with the ground would make the march near the ground
    a tree march (Changes).
  - **Tree shading** (ours): dark needles, tinted per tree; light from a
    normal bent towards the sun (needles let light through); occlusion
    growing towards the ground (`mix(0.25, 1, rel²)`, `rel` the height up
    the crown), and whorls of branches, darker bands 1.8 m apart, faded
    out beyond about 450 m where a band is under two pixels. The forest
    floor gets the trees' occlusion (`1 − 0.6 × density`) and their
    shadow.
  - **Soft shadows** (Quilez, "Soft Shadows in Raymarched SDFs"): from
    each lit terrain or tree pixel, a march towards the sun of at most
    96 steps (`2 × 0.35 × dy`, at least 0.5 m + 5% of the distance, so
    the steps grow geometrically), to 12 km or
    above the terrain's top, with the penumbra `16 × dy / s` (about 3.6°
    wide); its octaves are the hit's near the origin and fewer farther
    out (the finest cell at least the distance `s`). See "Long shadows"
    below for how it got there. The trees' shadow is a
    second march of 8 steps against `forest_sdf` with the ground taken as
    flat along it (it leaves the canopy within about 70 m), so it needs no
    terrain evaluation; penumbra `4 × d / s`. **Shadow rays start above
    the terrain** (`shadow_origin`: lifted `0.003 t + 0.05 m`, more than
    a hit's error): the march test checks every terrain hit at the
    three poses (lowest 0.27 m above). **The cone pre-pass does not
    serve shadow rays:** its cones hold the camera's rays, not rays from
    surface points towards the sun.
  - **Sky and sun** (`sky`): the fog's color at the horizon deepening to
    a zenith blue, a glow around the sun (two lobes, powers 12 and 300
    of the cosine) and its disc, 0.89–1.15° across with a soft edge (corrected
    2026-12-14: earlier versions of this note said 0.6°, as `scene.wgsl`'s
    comment still does); the gradient and
    lobes are ours. **The far fade hides the `FAR` cut-off** (step 2's
    note), not the fog: beyond half of `FAR` (12 km, `FAR_FADE`) the
    terrain fades into exactly what a ray that misses shows (the sky
    fogged over `FAR`), fully at `FAR`, and the sky's horizon is the
    fog's color, so no edge remains at any height. The fog alone would
    not: over a level 24 km ray at the peaks pose's 2,346 m it is only
    43% (the review of PR #15). **The far fade erases distant ranges**
    12–24 km out: the far peaks main shows at the peaks pose are gone. It
    stays for now; revisiting the view distance is later work (owner,
    Decisions). Lighting: sun × shadow, sky and bounce × occlusion (Quilez,
    "Outdoors lighting").
  - **Cuts and tuning, with the measured savings** (headless, the first
    5 s of the flight, the forest valley, the most costly stretch; scene
    pass mean, ms; each against the build before):

    | Change | Before | After | Kept |
    |---|---|---|---|
    | All of 3b as first built (second canopy march, 40 shadow steps, 16 tree-shadow steps, finite-difference normals) | 9.1 (main) | 28.5 | |
    | `TREE_FAR` 4 km → 1.5 km | 28.4 | 27.9 | No (2%: rays near the horizon were not the cost) |
    | **One march for terrain and forest** (no second march) | 28.5 | 22.1 | Yes |
    | Shadow steps 40 → 24, octaves finest cell ≥ `s` (was `s/2`) | 22.1 | 20.1 | Yes |
    | **Analytic tree normals; one clearing read per evaluation** | 20.1 | 19.1 | Yes |
    | Over-relaxation kept near trees (against plain sphere tracing there) | 19.1 | 18.1 | Yes |
    | Tree-shadow steps 16 → 8 | 17.6 | 16.8 | Yes |
    | **Shadow steps 24 → 16**, steps `2 × 0.35 × dy` | 16.8 | 15.8 | Yes |

    Each shadow cut changed the screenshots little (mean pixel difference
    1.0 / 2.2 / 0.9 levels of 255 at start / ridge / peaks for the last
    two together), **but that compared short marches with each other**:
    all of them stopped far short of the shadows' reach, so none could
    show what the cuts lost (the review of PR #15; "Long shadows" below).
    Not cut: `TREE_FAR`, the trees' shadow, the sky and fog (free within
    the noise), `render_scale` and reprojection (owner decisions).
  - **Long shadows** (owner, Decisions: fixed within the frame rule). The
    16-step march above took steps of `max(0.7 dy, 0.5 + 0.02 s)` and
    called a ray lit when it ran out: on flat ground with the sun 20° up
    it reached 34 m from a pixel 50 m away, 136 m at 500 m, 268 m at
    1 km, far short of `SHADOW_FAR` (3 km) and of a peak's shadow, which
    reaches about 10 km. The review rendered it against a copy with 400
    steps to 20 km: at the ridge pose 60% of pixels were more than 30
    levels too bright (the meadow and the forest's edge lie in a hill's
    shadow), and 5–13% more than 10 levels at the others. **The test**
    `terrain_shadows_reach_as_far_as_a_long_march` now compares the
    shadow factor at every eighth pixel of the four poses (start, ridge,
    peaks, valley; sun-facing terrain only) with a fine march to 20 km
    (steps of 5% of `dy`, at least 0.2% of `s` + 5 cm) under the same
    penumbra rule and octaves, and fails if 2% of them are more than 0.1
    too bright. The old march failed it badly: 62–90% too bright at
    start and ridge. **Two changes:**
    - *Reach:* each step at least 5% of the distance so far
      (`SHADOW_GROWTH`), so the steps grow geometrically; at most 96
      steps, to 12 km (`SHADOW_FAR`) or above `TERRAIN_TOP`. Shadowed
      rays end early, at the occluder, so the cost grows less than the
      step count: octave evaluations per sun-facing pixel 326 / 224 /
      159 / 138 at start / ridge / peaks / valley.
    - *Penumbra:* `16 × dy / s`, about 3.6° wide, not `10 × 0.35 × dy /
      s`, which is about 16° wide: over a long march that darkens every
      pixel whose ray passes within `s / 3.5` of the terrain (at the
      valley pose, 45% of pixels against 4% behind terrain the ray hits).
      A Changes line; the width is ours (Quilez's rule, `k × d / s`, with
      the height above the terrain for `d`).
    **Tried, with the test (share of pixels too bright at start / ridge /
    peaks / valley; octaves per pixel) and headless paired runs (60 s,
    three rounds, scene-pass mean, against the 16-step march with the
    same camera):** 48 steps at 15% growth: 0.0 / 1.5 / 0.3 / 0.1%, but
    contour-like stripes on the lit slope of the ridge pose, where rays
    graze a ridge far out and a long step passes over it; 64 at 10%:
    0.4% at ridge, stripes fainter; 80 at 7%: 0.1%, faint; **96 at 5%:
    0.0 / 0.0 / 0.08 / 0.0%, mean difference ≤ 0.001, no stripes, kept**.
    96 at 5% cost 12.0–12.1 ms against the 16-step march's 10.4–10.5
    (**1.154×, +1.6 ms**; p99 20.3–21.1 against 16.5–17.0 ms); 48 at 15%
    cost 0.8 ms less, 80 at 7% 0.2 ms less. The frame-rate goal holds
    with it (below). **Reach now:** a shadow ray goes to 12 km or the
    terrain's top, and at the four poses no more than 0.08% of pixels
    differ from the 20 km march by more than 0.1. 76% of the ridge pose's
    sun-facing pixels are behind terrain their shadow ray hits, 58% at
    start, so both are now mostly in shadow (the screenshots).
  - **Each feature's cost**, measured before the long shadows and the
    camera's canopy clearance (the shadows now cost 1.154× more:
    "Long shadows"). Headless, paired: three
    alternating rounds of 10 s (the forest valley), all features against
    one off, median of the ratios of mean scene-pass GPU time: **trees
    1.44×** (16.4 against 11.3 ms: +5.0 ms), **shadows 1.29×** (+3.6 ms),
    **shading** (materials, lighting and shadows) 1.31×, **sky** 1.00×,
    **fog** 1.00×. Over the whole 60 s flight, headless (one run each;
    mean / p99 ms): all 10.68 / 17.58; without trees 8.63 / 13.14;
    without shadows 8.74 / 14.78; without the sky 10.65 / 17.53; main
    (terrain only, a46cafd) 6.93 / 9.92. Windowed, 60 s each, vsync, this
    session's 60 Hz display (scene-pass GPU mean / p99; share of
    intervals within two refreshes; one run each): all 13.11 / 18.36,
    100%; without trees 12.49 / 17.61, 100%; without shadows 12.59 /
    18.51, 100%; without the sky 13.32 / 17.81, 100%; main 11.82 /
    20.45, 100%. Windowed GPU times do not separate the features: with
    vsync the GPU idles between frames and its clock varies, so a run
    differs from the next by more than a feature costs (main's p99 is
    the highest); the headless paired ratios are the features' costs.
    Every windowed run, main included, kept 100% of intervals within two
    refreshes (CSVs: `build/bench/3b/`, not committed).
  - **The frame-rate goal holds,** final build (long shadows, canopy
    clearance): windowed `--bench 60`, all features, on a **120 Hz**
    display this time: 100.0% of 5,099 intervals within four refreshes
    (33.3 ms; PASS); intervals mean 11.77, p99 25.18, max 45.67 ms;
    scene-pass GPU mean 11.34, p99 20.46 ms. Headless over the same
    flight: mean 12.16, p99 23.36 ms (load average 5–11 from other
    sessions). Before the shadow fix, on a 60 Hz display: 100.0% of 3,586
    intervals within two refreshes; intervals p99 22.01 ms, GPU p99
    18.36 ms; and on the 120 Hz display (48-step shadows): 100.0%, p99
    18.20 ms. Which display the window opens on is the system's choice;
    both have passed. The forest valley at the start is the most costly
    stretch. The owner's run at the gate decides.
  - **Screenshots** (`build/shots/3b/`, `--screenshot build/shots/3b/<name>.png
    --pose …`): `start` (0,0,0: dense spruce forest in the valley below
    the peaks, the sun's glow upper left), `ridge` (0,-2000,136: a
    sunlit meadow at the forest's edge, forest on both sides of the
    valley, the snow-capped range beyond), `peaks` (3500,-5750,131: snow
    and rock with soft shadows, distant ranges fading into the sky),
    `valley` (1200,-900,200: forested slopes and a valley floor with
    clearings and meadows, a snow peak on the right), `sun` (0,0,36: the
    sun's disc and glow over the range, the forest against the light).
    With the long shadows, a mountain's shadow covers the left of the
    start pose's forest and the ridge pose's meadow and forest edge lie
    in a hill's shadow; the peaks pose shows shadows across the snow.
    Against the references' notes (`prompts/example_*/NOTES.md`;
    no reference code or frames were copied or committed): example 1
    ("Cloudy Sunrise on Alps Lake": snowy peaks over a lake, sunrise
    light, clouds) is matched in its peaks, snow and low sun; it has
    water and clouds, which are non-goals here. Example 2 ("Rainforest":
    trees of ellipsoids and noise, analytic normals, reprojection) is
    matched in kind: trees as distance functions in their own band, the
    terrain's analytic normals; our trees are cones, darker and
    narrower (conifers, as Decisions ask: "dark German forest in the
    valleys"); no reprojection. The clearings' noise was offset so the
    start pose shows forest, not a clearing (the composition, ours).
  - **Camera above the trees** (owner, Decisions): the camera keeps its
    clearance above `camera::ground`, `h` plus the fine bound plus the
    tallest tree (24 m) wherever the shader's terrain may be below
    `FOREST_TOP` (920 m), so trees may stand there; the forest line's
    thinning and wandering below it is not modeled. At first the
    clearance covered the terrain only, and the test's lowest point was
    25.1–26.7 m above it, 1–3 m over the canopy. Now the clearance test
    asserts the margin above the canopy: lowest 26.7 m above `ground`,
    27.1 m above the terrain alone, backstop never fired.
    `the_canopy_constants_match_the_shader` pins the two constants. The
    camera now flies 24 m higher over forest, so every pose's and the
    benchmark's flight changed.
  - **The trees' look: known, deferred to after the MVP** (owner,
    Decisions): no noise on the crowns (Design asked for it; Changes);
    forest edges are walls of full-height trees (a tree stands or not by
    its cell's threshold, and grows in over 0.4 of density, which at a
    sharp line is a few meters); rows are visible from some angles (one
    tree per 10 m cell, offset at most 2 m); trees sink into the ground
    2.8–4 km out (`tree_fade`), which can be seen at high poses; and tree
    outlines may swim as they follow the terrain's level of detail (a
    tree stands on the march's `h`, whose octaves change with distance).
  - **Sources not re-read** (iquilezles.org refuses scripts; cited from
    knowledge, unverified, the owner to save PDFs): "Distance functions"
    (`distfunctions`), "Domain Repetition" (`sdfrepetition`),
    "Raymarching SDFs" (`raymarchingdf`), "Soft Shadows in Raymarched
    SDFs" (`rmshadows`), and again "Outdoors lighting" and "Better fog".
    Hart's sphere tracing, `https://doi.org/10.1007/s003710050084`, is
    from knowledge too (not fetched). pcg2d: Jarzynski and Olano, JCGT
    2020 (as the CPU's hash). The forest's placement rules, the canopy
    bounds (`canopy_free`, `tree_skip`), the trees' shading and the sky's
    gradient are ours.
  - Beyond the Layout: nothing new; the forest layout test and the
    test helper `scene_compute` live in `src/scene.rs`.
- **After Implemented: sources by key, and `--bench`'s summary**
  (2026-12-14, PR #17; roadmap step 4's tick; Changes).
  - **`--bench` reported the time requested, and passed a cut-short
    run.** The owner's windowed `--bench 60` recorded 1,066 frames
    (the window closed early) and was labelled "60 s"; with every
    interval inside the budget it would have printed PASS. The summary
    now starts `<recorded> s recorded (<n> frames) of <requested> s
    requested`; recorded is the end of the last frame since the warm-up.
    A whole run records at least the time requested (it stops at the
    first frame that ends past it), so the threshold, `COMPLETE_SHARE`,
    is 99%, slack for the clock's rounding only (0.6 s of 60 s; at least
    one 1/30 s frame for short runs). Under it the summary warns "cut
    short", and the windowed verdict is `FAIL (cut short)`; headless
    still prints no PASS or FAIL. Tests: `a_cut_short_run_does_not_pass`
    (fails on the code before: it printed PASS),
    `a_whole_run_passes_and_reports_what_it_recorded`,
    `headless_says_cut_short_but_no_pass_or_fail`. A short headless run
    prints `5.03 s recorded (152 frames) of 5 s requested`.
  - **Sources by key.** 30 of the 34 `Source:` lines name a key; the 4
    without one are the JCGT hash paper (`terrain.rs`, `scene.wgsl`;
    waiting on `bibtool`, sally_workflow issue 30) and Bilodeau's talk
    (`blit.wgsl`, `scene.wgsl`; a video footnote, no entry: owner,
    procedural-landscape-writing.md, Decisions), each comment saying so.
    `check_sources.py` compares links loosely (`link_id`) with each
    entry's `url` and `doi`.
  - **Over-claims fixed, from the saved PDFs**
    (`prompts/web_pdfs/`, re-read 2026-12-14). `lod_octaves`: "Raymarching
    terrains" has only the step growing linearly with distance, so the
    comment says that; "fBM" adds one sentence (octaves make a shape easy
    to band-limit for level of detail); the octave rule is ours. The sky:
    "Outdoors lighting" describes the sky only as a fill light, so it is
    no longer cited there; "Better fog" colors the fog by a power of the
    cosine to the sun and says varying the exponent fakes a glow, so the
    glow cites it; the disc, the gradient and the lobes' constants are
    ours. Cone marching's note no longer says its content was not read
    (the reference list read the slides).
  - **Bilodeau.** The comments give the GDC Vault page's title, speaker
    and event as the video footnote will (read from the page,
    2026-12-14: "Advanced Visual Effects with DirectX 11: Vertex Shader
    Tricks - New Ways to Use the Vertex Shader to Improve Performance",
    Bill Bilodeau, AMD, GDC 2014; the page offers no slides).

## Open questions

- [ ] **Water:** example 1 is a lake shore; the owner mentioned rivers.
  Neither is in the MVP as drafted. A later proposal, and which first?
- [ ] **The owner's machine:** an M1 Max (owner, 2026-12-13; Decisions).
  Still open: the display's refresh rate; the frame-rate goal is measured
  there.
- [x] **`cargo test` needs a GPU** (since step 2): the CPU-reference test
  panics when no adapter is found, so `ci.py` fails on a machine without
  one. Answered: `cargo test` may assume a GPU (owner, 2026-12-13;
  Decisions).
- [ ] **License** of dreamfly's own code.
- [x] **Headroom for step 3b** (step 3a): "well under the budget" was
  not quantified. Answered: the terrain alone at scene-pass p99 ≤ 14 ms
  in `--bench 60 --headless` on the M1 Max (owner, 2026-12-13;
  Decisions).
- [x] **A frame of exactly two refreshes** (step 3a): with vsync at
  60 Hz a 30 fps frame's interval is 33.3 ms plus jitter, which "under
  33.3 ms" counted as a miss half the time. Answered: a frame meets the
  goal when it takes at most two refresh periods at 60 Hz (four at
  120 Hz), and the run records the display's refresh rate (owner,
  2026-12-13; Decisions). Step 3b's windowed runs opened on a 60 Hz
  display, and later on a 120 Hz one; which of them is the owner's
  built-in display is still not known.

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
- 2026-12-13 (step 2, PR #8): beyond the Layout, `shaders/terrain.wgsl`,
  the height field shared by the scene shader and the CPU-reference test
  (Step notes).
- 2026-12-13 (owner, step 2's review): the CPU-reference tolerance is
  `1e-3 m + 2e-6·r`, not a flat 1e-3 m (Validation).
- 2026-12-13 (step 2, PR #8): `cargo test` now needs a GPU (the
  CPU-reference test runs a compute pass), where step 1's tests needed
  none; whether to keep it so is an open question.
- 2026-12-13 (step 2, PR #8): the lighting already has the sky and bounce
  terms of "Outdoors lighting", not only the sun that step 2 names; step 3
  keeps soft shadows and tunes the rest (Step notes).
- 2026-12-13 (owner, step 2's review): `cargo test` may assume a GPU
  (Decisions; the open question answered).
- 2026-12-13 (owner, step 2's review): step 3 split into 3a (`--bench`
  and the march's budget) and 3b (forest, lighting, sky, the frame
  budget); the old step 3's content divided between them. Earlier text
  that says "step 3" means 3a for `--bench`, `render_scale` and the
  march's levers, 3b for the forest, shadows and sky.
- 2026-12-13 (step 3a, PR #10): `render_scale` is `1 / scale_factor`
  (one shaded pixel per logical pixel), not a constant (Design,
  "Frame"); it gives the benchmark's 1280×720 shaded in a 1280×720
  window on any display.
- 2026-12-13 (step 3a, PR #10): the march is over-relaxed with an
  overlap check (Keinert et al.) and calls a hit at 2/3 of a pixel,
  extrapolated to the surface (Design, "Terrain"); `FAR` stays 24 km,
  so fog still does not hide the cut-off from high poses ("Atmosphere";
  left to step 3b).
- 2026-12-13 (step 3a, PR #10): `--bench` has options beyond
  Validation, "Frame rate": `--headless` (offscreen, simulated time),
  `--no-vsync`, `--disable` (the feature toggles, `override` constants)
  and `--csv`; it reports GPU timestamps alongside frame intervals and
  exits 0 whether it passes or not.
- 2026-12-13 (step 3a, PR #10): the march keeps over-relaxing after a
  failed overlap check, where Keinert et al. stop relaxing for the rest
  of the ray (Design, "Terrain"; Step notes).
- 2026-12-13 (step 3a, PR #10): the march test's tunnelling bound
  (0.03% of rays per pose, repeated in the crate's `AGENTS.md`) was set
  after seeing the results: step 2's march tunnels 3 / 11 / 5 rays,
  step 3a's 3 / 5 / 10, of 57,600.
- 2026-12-13 (owner, step 3a's review): the no-mesh invariant is
  relaxed to allow a coarse CPU-generated mesh; rendering stays
  Shadertoy-style (Design, "Invariants"; Non-goals).
- 2026-12-13 (owner, step 3a's review): the frame-rate goal counts a
  frame of at most two refresh periods at 60 Hz (four at 120 Hz) as met,
  and `--bench` records the display's refresh rate; headless runs report
  a cost proxy without pass or fail (Goals, Validation, "Frame rate").
- 2026-12-13 (owner, step 3a's review): step 3a's "well under the
  budget" is the terrain alone at scene-pass p99 ≤ 14 ms headless; the
  levers are the cheaper lattice, then the cone pre-pass, with
  reprojection parked (Implementation steps; Step notes).
- 2026-12-13 (PR #13, owner's plan for 3a): the value noise reads its
  lattice from a 256² texture (bind group 1), periodic every 256 cells per
  octave, not from a PCG hash per corner (Design, "Frame": bind group 1;
  "Scene shader": "Terrain"); the landscape changed, and the screenshot and march-test
  poses are now start `0,0,0`, ridge `0,-2000,136`, peaks
  `3500,-5750,131` ([cheaper-lattice.md](cheaper-lattice.md)).
- 2026-12-13 (PR #12, owner's plan for 3a): a cone pre-pass runs before
  the scene pass and gives each 4×4 block of rays its start distance
  (Design, "Frame": pass 0, and pass 1's march; the scene pass's group 0
  gains the cone texture at binding 1; `--disable cone`;
  [march-start-bounds.md](march-start-bounds.md)).
- 2026-12-13 (step 3b, PR #15): the forest is marched by the terrain's
  march, not by a march of its own through the canopy layer (Design,
  "Forest"): the cones widen into the ground, so the forest is a height
  field on the terrain, and the march's safe ball is the terrain's or the
  trees' distance, whichever is less, where a tree could be the nearer;
  the cone pre-pass marches the same balls (march-start-bounds.md, Open
  questions). The separate canopy march was built first and cost 13 ms a
  frame (Step notes).
- 2026-12-13 (step 3b, PR #15): no smooth minimum between trees and
  ground (the cones go into the ground; Design, "Forest"), and the trees'
  normals are the cones' exact ones, not finite differences (Design,
  "Lighting").
- 2026-12-13 (step 3b, PR #15): beyond half of `FAR` the terrain fades
  into the background (the sky fogged over `FAR`), so the far fade, not
  the fog, hides the cut-off from every height (Design, "Atmosphere"
  gave the fog that job; the fog alone is too thin at high poses); the
  sky's horizon is the fog's color; ranges 12–24 km out fade away
  (Step notes; owner, Decisions).
- 2026-12-13 (step 3b, PR #15): the march test's reference marches the
  forest too and calls a tree hit within about 0.31 of a pixel; its
  tunnelling bound covers trees and terrain together; the march test
  also checks that no shadow ray starts inside the terrain, and a new
  test checks the forest's layout (Validation; the crate's `AGENTS.md`).
- 2026-12-13 (step 3b, PR #15): no noise on the trees' crowns (Design,
  "Forest" asked for it): deferred to after the MVP with the rest of the
  trees' look (owner, Decisions).
- 2026-12-13 (step 3b, PR #15): the camera's clearance is taken above the
  canopy where trees may stand (Design, "Camera"; Validation, "Camera
  clearance"; owner, Decisions).
- 2026-12-13 (step 3b, PR #15): the terrain's shadow march reaches 12 km
  (or the terrain's top) in steps that grow with the distance, and its
  penumbra is `16 × dy / s` (it was `10 × 0.35 × dy / s`, about 16°
  wide, which a long march turns into broad darkening); a test compares
  it with a 20 km reference (Validation; Step notes, "Long shadows").
- 2026-12-14 (after Implemented, PR #17): `--bench`'s summary reports
  the time recorded and its frame count, not only the time requested; a
  run that records under 99% of the requested time is cut short and, in
  the window, a FAIL (Validation, "Frame rate"; Step notes, "After
  Implemented").
- 2026-12-14 (after Implemented, PR #17): every `Source:` line names
  its `dreamfly.bib` key where it has one, and `check_sources.py` checks
  that the key's entry has the line's link and that no link alone has an
  entry (Design, "Sources in the code").
- 2026-12-14 (owner): reprojection, parked at step 3a's review, is
  closed: PR #11 closed unmerged, its branch `claude/reprojection-79a62f`
  kept; revisit later if needed (Decisions).
