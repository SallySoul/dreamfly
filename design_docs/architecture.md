# Architecture

- **Status:** Draft

How the system works **today**: its parts, the boundaries between them and
the data that passes between them. Keep it current as the code grows.

## Today

The repository holds the workflow (from sally_workflow), the design docs,
the `tex/` build with its templates, and the application, the MVP of
[app-mvp.md](proposals/app-mvp.md) (all its steps): a window in which the
camera flies over a ray-marched height-field terrain (rock, grass, snow)
with a conifer forest in the valleys, steered by the mouse, with sun,
sky and bounce lighting, soft shadows, a sky with the sun, height fog
and the settings panel; and `--bench`, which times a scripted flight.
The march is fast enough for the frame-rate goal on the owner's M1 Max
with the texture lattice of
[cheaper-lattice.md](proposals/cheaper-lattice.md) and the cone
pre-pass of [march-start-bounds.md](proposals/march-start-bounds.md)
(app-mvp.md, Step notes, steps 3a and 3b).

### The application (`crates/dreamfly`)

A Cargo workspace (`Cargo.toml`, `members = ["crates/*"]`) with one binary
crate, `dreamfly`; its invariants are in
[crates/dreamfly/AGENTS.md](../crates/dreamfly/AGENTS.md). Dependencies
are pinned exactly and `Cargo.lock` is committed: wgpu 30, winit 0.30 and
egui 0.38 (with egui-wgpu and egui-winit), the versions egui requires
(app-mvp.md, Step notes).

| File | Role |
|---|---|
| `src/main.rs` | Arguments: none (open the window), `--screenshot [PATH] [--pose X,Z,HEADING]`, `--bench SECONDS [--headless] [--no-vsync] [--disable LIST] [--csv PATH]`, `--figures [NAME…] [--out DIR] [--check DIR]` |
| `src/app.rs` | winit event loop; one frame per redraw; the cursor's horizontal position as the steering input (ignored while egui wants the pointer); frame time as the mean interval between presents over the last second; the camera step clamped to 0.1 s |
| `src/gpu.rs` | Instance, adapter, device (with `TIMESTAMP_QUERY` when the adapter has it); the window surface (`Fifo`; `AutoNoVsync` for `--bench --no-vsync`), its resize |
| `src/scene.rs` | `SceneUniforms`, the cone pre-pass (`ConePass`) and its texture, the scene pass into an offscreen target, the blit pass, their GPU timestamps; the render scale; the feature toggles (`Features`); the march, forest and shadow tests |
| `src/compute.rs` | `scene_compute`: runs a compute entry point appended to the scene shader (never one in `scene.wgsl`), with the uniforms, the cone texture, an output buffer and the lattice bound, after the cone pre-pass when it is on; the GPU tests and `--figures` evaluate the shader's own WGSL functions with it |
| `src/bench.rs` | `--bench`: the scripted flight, frame intervals and GPU times per frame, percentiles, the CSV; the headless loop and the timestamp readback |
| `src/camera.rs` | The flight model: forward at the slider's speed, yaw rate eased towards the mouse's, roll into the turn, a fixed pitch down; height from `ground` (`terrain::h`, its fine bound, and the tallest tree where trees may stand) along the next 2 s of the path plus a clearance |
| `src/terrain.rs` | The CPU port of `terrain.wgsl`: the height `h` from the first 9 octaves (the camera's), the bound on the octaves it leaves out, the full fbm with its gradient (tests); `profile_height`, the height with the slope damping as a switch (the octaves figure); the lattice (a PCG hash of the cell wrapped to 256), the lattice texture made from it and its bind group |
| `src/ui.rs` | The egui panel: "Camera speed" slider (0–80 m/s, default 40), frame-time line |
| `src/screenshot.rs` | `--screenshot`: renders a pose offscreen at 1280×720, writes a PNG |
| `src/figures.rs` | `--figures`: the report's figure data as pgfplots tables and `manifest.json` ([report-figures.md](proposals/report-figures.md)); the octaves figure (`terrain::profile_height` along a line, simplified by Douglas–Peucker); `--check` compares with the committed copies |
| `src/figures/march.rs` | The height-field march figure: a traced copy of `march`'s loop, appended to the scene shader as a compute entry point and run with `compute::scene_compute` beside `march` itself (checked bit for bit), on one ray from a pose's camera; the terrain under it from `terrain::height` |
| `src/figures/teaser.rs` | The teaser (and the long form's frame): the `valley` pose rendered by `screenshot::render`, written as a PNG with its provenance in text chunks; refused unless `crates/` and `Cargo.lock` are clean; its manifest entry records the commit, and `--check` warns when the frame's inputs changed since |
| `src/figures/forest.rs` | The forest figure: a compute entry point appended to the scene shader and run with `compute::scene_compute`, evaluating `tree_at`, `terrain_height`, `forest_sdf` and `tree_skip` for one row of eight tree cells and one sample point |
| `shaders/terrain.wgsl` | The height field: value noise (lattice values from the lattice texture, a cell's four in one gather; quintic blend) and its derivatives, slope-damped fbm (`terrain_height` for the march, `terrain_fbm` with the exact gradient for shading) |
| `shaders/scene.wgsl` | The forest (cones on a 10 m grid with a hashed offset, height and threshold per cell, in the terrain's frame, so a height field on the terrain; `forest_sdf` reads the 2×2 nearest cells); the cone pre-pass (`fs_cone`: one cone-marched ray per 4×4 pixels, its start distance); one ray per pixel: the march of terrain and forest together (`scene_ball`: the terrain's ball, or the trees' distance where less; from its block's start distance, again from the camera if that start is below the terrain or in a tree; over-relaxed steps, checked; octaves falling with distance; secant refinement at a crossing, extrapolation at a near hit), materials, sun/sky/bounce lighting with soft shadows (a march towards the sun against the terrain, its steps growing with the distance, to 12 km or the terrain's top; a short one against the trees), the sky (gradient, sun glow and disc), height fog fading into the background before `FAR`, ACES tone map; the `FEATURE_*` toggles |
| `shaders/blit.wgsl` | Bilinear upscale of the offscreen target to the output |

**A frame**, in one command encoder: (0) the **cone pre-pass** draws a
full-screen triangle into an `R32Float` texture of a quarter of the
offscreen target's size in each axis (320×180 at 1280×720), one texel per
4×4 block of pixels: a ray through the block's center is marched with
steps small enough that the safe ball around each point holds every
pixel ray of the block (a cone), and it writes the distance it reached,
before which no ray of the block meets the terrain, on the march's slope
bound ([march-start-bounds.md](proposals/march-start-bounds.md)), and
no tree either: its balls are the scene's, terrain and forest (app-mvp.md,
step 3b), so in a forest the block's rays start near the treetops;
(1) the **scene pass** draws a
full-screen triangle into an offscreen `Rgba8UnormSrgb` texture of
`render_scale` × the window's size, where `render_scale` is
`1 / scale_factor`: one shaded pixel per logical pixel, so a 1280×720
window is shaded at 1280×720 on a Retina display too (the benchmark's
resolution; owner, 2026-12-13); the
fragment shader builds a ray per pixel from `SceneUniforms` (camera
position and basis, field of view, time, sun direction), marches it from
its block's start distance against the terrain and the forest, and
shades what it hits (a soft-shadow march towards the sun for each lit
pixel) or the sky;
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
octaves and adds the bound on the other two (4.4 m) to its clearance, and
the tallest tree (24 m) wherever the terrain may be low enough for trees
(`camera::ground`); the clearance test flies 10 min at 80 m/s with a
scripted mouse and asserts the margin above that ground.

**`--screenshot`** needs no window: it opens a device without a surface,
runs the scene and blit passes into a 1280×720 texture at a pose (the
start pose, or `--pose X,Z,HEADING`: meters and degrees, at the height the
flight model aims for there), and writes `build/shots/screenshot.png` (or
the given path). The panel is not drawn.

**`--figures [NAME…]`** writes the report's figure data
([report-figures.md](proposals/report-figures.md)) to
`build/figures/<topic>/` (or `--out DIR`): per figure, a generated
`<name>-data.tex` of inline pgfplots tables, and the topic's
`manifest.json` (each file's kind, command and inputs). So far it makes
`octaves`: the height along the line from the start pose along +z, 4 km,
every 1 m, after 1, 2, 4 and 11 octaves, damped and undamped, both from
`terrain::profile_height` (the damped values equal `terrain::height`'s
bit for bit, a test checks), each simplified by
Douglas–Peucker to within 0.05 pt of the 1 m samples at the printed
vertical scale; and `heightfield-march`: one ray's march, sample by
sample. `march` keeps no record of its steps, so a compute entry point
appended to the scene shader (with trees and the cone pre-pass off, the
march from `NEAR`) runs a traced copy of its loop, calling the shader's
own `lod_octaves`, `terrain_height` and `scene_ball` and writing each
step to a storage buffer, then `march` itself on the same ray; a test
requires the same hit, `march_steps` and `march_octaves`, bit for bit.
The refinement points are written once the march returns: written
inside the loop, they changed the GPU compiler's rounding and the copy's
hit differed by a few ulps. The ray is the image's center column at one
row from a pose's camera, chosen from candidate rows so that its march
hits within 500 m (every point at 11 octaves), rejects no relaxed step
and ends at a crossing refined by the secant; the terrain along its ground
track is `terrain::height(·, 11)`. And `forest`: a compute entry point
appended to the scene shader evaluates the shader's own forest for one
row of eight tree cells along +x in the forest valley at the start pose,
at full forest density (so `tree_at` gives each tree the same size
wherever it is evaluated): each cell's tree from `tree_at` at its own
foot, the terrain there and under the row's center line from
`terrain_height` (11 octaves), and at one sample point `forest_sdf`'s
distance and nearest tree, `tree_skip`, and the trees of the 2×2 cells it
reads. The sample point is in the vertical plane of its nearest tree's
axis, where the terrain is at the foot's height (the shader measures
height above the terrain under a point), so the drawn bound is tangent
to the drawn cone; the tests check it within 1 cm. GPU numbers are
written to the millimeter. `--out` and `--check` may not name the same directory. The
committed copies are in `tex/figures/` (below); `--check tex/figures`
regenerates into `build/figures/` and compares, byte for byte for data
computed on the CPU and within 1 mm for GPU data, and is the `figures`
job of `ci.py`.

**`--figures teaser`** is the one rendered figure, made only when named:
the `valley` pose `1200,-900,200` rendered by `screenshot::render`
(1280×720, every feature, render scale 1, time 0, no panel), written as
`teaser.png` with tEXt chunks naming the commit, pose, camera position,
size, render scale, features, time and GPU adapter. It refuses to run
while `git status --porcelain -- crates Cargo.lock` lists anything, so
the commit is what made it. Its `manifest.json` entry (`"kind":
"rendered"`, the same provenance and the date) is kept when the derived
figures are regenerated: `--figures` reads the manifest back from
`--check`'s directory, else `--out`'s, and writes a rendered entry as it
stands unless the figure is remade. `--check` does not compare the PNG
(a GPU's rounding moves pixels); it requires the PNG to be there and to
name the manifest's commit, and warns, without failing, when a file the
frame depends on (`crates/dreamfly/shaders/`, `src/scene.rs`,
`src/terrain.rs`, `src/camera.rs`, `src/screenshot.rs`) differs from that
commit in the working tree (`git diff --name-only`, and untracked files
there). The rule is `tex/WORKFLOW-project.md`, "Screenshots".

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
percentiles and writes `build/bench/frametimes.csv`. The summary
starts with the time recorded and its frame count, beside the time
requested; a run that recorded less than 99% of it (the window closed
early) is reported as cut short. In the window it
also records the display's refresh rate and prints PASS when the run is
whole and at least
99% of the intervals take at most the refreshes that fit in 33.3 ms (two
at 60 Hz, four at 120 Hz; owner, 2026-12-13), FAIL otherwise; headless
prints no pass or fail. In the window the
flight runs in real time and the window is fixed at 1280×720 logical;
headless it runs in simulated time, 1/30 s a frame, so two builds render
the same frames (the mode for comparing them). `--disable` compiles
features out of the scene shader (`terrain`, `shading`, `fog`, `cone`,
`trees`, `shadows`, `sky`: WGSL `override` constants, `FEATURE_*`;
`cone` also skips the pre-pass, so every ray is marched from the camera)
to measure each one's cost. The panel
is drawn as in the app; the mouse does not steer.

**Sources in the code.** Each function that implements a published
technique carries a `// Source: <key> <url>` comment naming its
`dreamfly.bib` key, or `// Source: <url>` for a source with no entry
(the JCGT hash paper, waiting on `bibtool`; Bilodeau's talk, a video
footnote); `tools/check_sources.py` checks their form, that every key is
in the bibliography with that link as its `url` or `doi`, and that no
link alone is an entry's.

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
pass), and pins how often the march tunnels through thin ridges or into
a tree, that no ray's start distance is past its surface and that no
shadow ray starts inside the terrain; it also prints the march's
steps and octave evaluations per ray, the pre-pass's share included,
and its tree hits. The forest layout test (`the_forest_layout_holds`)
checks in a compute pass that the tree hash does not repeat with the
lattice's 256 cells, that a tree's foot stays within its cell's jitter,
and that `forest_sdf`'s 2×2 cells, capped, are never farther than the
trees of the 6×6 cells around a point. The shadow test
(`terrain_shadows_reach_as_far_as_a_long_march`) compares `terrain_shadow`
at every eighth pixel of four poses (the three and `valley`
`1200,-900,200`) with a fine march to 20 km, and pins the share of
pixels lit where the long march finds shadow. Opening the window needs the owner's Mac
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
technique comes from; the topic is complete (Implemented, 2026-12-14).
It has its annotated reference list,
`tex/shards/procedural-landscape/references.tex`, whose entries are in
`tex/bib/dreamfly.bib`; its long form,
`tex/shards/procedural-landscape/long.tex`; and its short form,
`tex/shards/procedural-landscape/short.tex`, each approved by the owner.
The short form is the body of the report,
`tex/docs/report/main.tex` (`\documentclass[sigconf,nonacm]{acmart}`),
built by `make -C tex check-doc DOC=report` into
`build/tex/docs/report/`. Its figures are being made from the
application's own code ([report-figures.md](proposals/report-figures.md)):
each is a hand-written pgfplots/TikZ drawing,
`tex/figures/<topic>/<name>.tex`, that `\input`s the data `--figures`
generated beside it, and both forms `\input` the same drawing into their
own float. `preamble/dreamfly-local.sty` loads pgfplots and defines the
figure vocabulary as TikZ styles (`df camera`, `df ray`, `df sample`,
`df bound`, `df surface`, `df terrain`, `df cell`);
`tex/texlive-packages-project.txt` lists `pgf` and `pgfplots`. Made so
far: the octaves, height-field march and forest figures, and the teaser,
`teaser.png`, which the report's `teaserfigure` in
`tex/docs/report/main.tex` (`acmart` sets a teaser only before
`\maketitle`) and the long form's frame figure both
`\includegraphics`. The frame-time figure is still a placeholder in both
forms.
