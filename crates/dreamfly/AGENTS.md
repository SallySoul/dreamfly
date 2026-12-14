# crates/dreamfly

The application: a native Rust + wgpu fly-through of a ray-marched
procedural landscape. Its design is
[app-mvp.md](../../design_docs/proposals/app-mvp.md); what exists today is
in [architecture.md](../../design_docs/architecture.md). Read both before
changing the render passes, the uniforms or the boundary between Rust
and WGSL (proposal first: `workflow/AGENTS.md`, rule 2).

## Invariants

From app-mvp.md, Design, "Invariants". If a change needs to break one,
stop and ask.

- **Shadertoy-style rendering:** the scene is drawn by fragment shaders
  that ray-march implicit surfaces over full-screen triangles. A coarse
  CPU-generated mesh is allowed (owner, 2026-12-13), e.g. to bound or
  start the march; it does not replace the implicit surfaces as what is
  drawn.
- **No copied shader code:** no code is copied from the reference shaders
  (`prompts/example_*`) or from any shader whose license we do not hold;
  techniques come from their articles and papers, in our own code.
- **Every function that implements a published technique names its
  source** in a comment, `// Source: <url>` or, once the source has a
  `dreamfly.bib` key, `// Source: <key> <url>`.
  A source with an entry is named by its key: `python3
  tools/check_sources.py` checks the form and the keys, and fails a link
  alone that is an entry's `url` or `doi`; review checks that no
  technique lacks one.
- **`terrain::h` and the shader's terrain agree** on the octaves the camera
  height uses (`terrain_matches_the_shader`, in a compute pass on the GPU).
  `src/terrain.rs` and `shaders/terrain.wgsl` change together, in the same
  order of operations. **The lattice texture holds `terrain::lattice`'s
  own values** (`lattice_texels`, `R32Float`, exact), and `LATTICE_SIZE`
  is the same power of two on both sides (`wgsl_constants_match`): the
  lattice agrees bit for bit, so only the blending's rounding differs
  ([cheaper-lattice.md](../../design_docs/proposals/cheaper-lattice.md)).
- **The camera never goes below the terrain or into the canopy**
  (`ten_minutes_at_top_speed_stay_above_the_terrain`: above `camera::ground`,
  which adds the tallest tree wherever trees may stand).
- **Terrain shadows reach as far as a long march:** at four poses, fewer
  than 2% of sun-facing terrain pixels more than 0.1 brighter than a
  fine march to 20 km (`terrain_shadows_reach_as_far_as_a_long_march`).
- **The march does not tunnel more:** at the three screenshot poses
  (start `0,0,0`, ridge `0,-2000,136`, peaks `3500,-5750,131`, chosen
  for the texture lattice's landscape) it
  passes through terrain or into a tree on fewer than 0.03% of rays
  (`the_march_matches_a_fine_reference_march`; step 2's march: 0.019% at
  worst; the bound was set after seeing step 3a's results; with the
  forest of step 3b, no ray passes into a tree, counted as the march
  stopping more than 2.5 m, a quarter of the trees' spacing, past the
  reference's tree hit, or missing it). The tree step, `TREE_STEP`, is
  empirical, not a bound: this test is what holds it. Its step factor
  rests on the terrain's slope (`slopes_are_as_documented`).
- **The cone pre-pass never starts a ray past its surface,** the
  terrain's or a tree's: the march
  test counts, with the pre-pass, the rays whose start distance is beyond
  the reference march's hit, and that count is 0 at every pose. The
  pre-pass rests on the march's slope bound (owner, 2026-12-13;
  [march-start-bounds.md](../../design_docs/proposals/march-start-bounds.md)),
  and the march keeps its fallback: a ray whose first point is below the
  terrain or inside a tree is marched again from the camera.
- **A shadow ray never starts inside the terrain** (`shadow_origin`;
  the march test checks every terrain hit at the three poses).
- **The trees' layout is not the lattice table:** each tree cell's
  offset, height and threshold come from an integer hash of the cell
  (`tree_cell`, pcg2d), so trees do not repeat every 256 cells; a tree's
  foot stays within `TREE_JITTER` of its cell's center, on which
  `tree_skip` rests (`the_forest_layout_holds`). A tree's size must not
  change fast with the point being shaded (the march's ball needs it):
  the clearing term is taken at the tree's foot.
- **Output:** benchmark CSVs and screenshots go to the repo-root
  `build/`; Cargo's output stays in `target/`. `--figures` writes to
  `build/figures/` too, unless given `--out tex/figures`: the report's
  figure data is committed there (root `AGENTS.md`, "Conventions"), and
  the `figures` job fails when a derived file there no longer matches
  what `--figures` generates. A change to `terrain.rs` (or anything a
  figure reads) that changes a figure is followed by
  `cargo run --release -- --figures --out tex/figures` in the same PR,
  and the figure is read again. The teaser, `teaser.png`, is rendered,
  not derived: `--figures teaser` makes it only from a clean tree and
  records the commit; the `figures` job warns (never fails) when its
  inputs (`shaders/`, `scene.rs`, `terrain.rs`, `camera.rs`,
  `screenshot.rs`) changed since, and the owner decides when to remake
  it (`tex/WORKFLOW-project.md`, "Screenshots"). `ci.py` prints only
  `pass` for the job: read `build/ci/figures.log` for the warning
  (sally_workflow issue 53).

## Conventions

- Units are meters; `y` is up; the world is right-handed. The camera
  looks along `+z` at heading 0, so its right is `-x`.
- `SceneUniforms` (`src/scene.rs`) and `SceneUniforms` in
  `shaders/scene.wgsl` change together; a test checks the Rust layout.
- The cone pre-pass and the scene pass share `cone_start`, `cone_delta`
  and `CONE_BLOCK` (scene.wgsl; `CONE_BLOCK` in scene.rs is the same,
  `cone_block_matches_the_shader`). The scene pass's group 0 binds the
  cone texture at binding 1; the cone pass's group 0 holds the uniforms
  only. `--disable cone` skips the pre-pass (the march from the camera,
  as before) for A/B runs in one binary.
- Bind group 1 is the lattice texture and its sampler
  (`terrain::lattice_layout`); every pipeline whose shader includes
  `terrain.wgsl` binds it, compute pipelines in tests and `--figures` too
  (`terrain::terrain_compute_pipeline`).
- **Evaluating the shader's own WGSL from Rust:** `compute::scene_compute`
  runs a compute entry point appended to `SCENE_WGSL` (never one in
  `scene.wgsl`, whose render path stays as it is), with the uniforms, the
  cone texture, an output buffer and the lattice bound. The GPU tests use
  it, and so does `--figures` (the forest figure evaluates `tree_at`,
  `forest_sdf` and `tree_skip` this way: `src/figures/forest.rs`; a
  change to the forest's layout or distance changes that figure, which
  `--figures --out tex/figures` regenerates). The march figure's `traced_march`
  (`src/figures/march.rs`) is a copy of `march`'s loop, so **a change to
  `march` is made in the copy too**, in the same PR:
  `traced_march_agrees_with_march` fails when they differ.
- Dependencies are pinned exactly (`=x.y.z`) and `Cargo.lock` is
  committed. egui decides the wgpu and winit versions (egui-wgpu and
  egui-winit depend on them); upgrade the three together.
- **Measuring performance:** `--bench SECONDS --headless` renders the
  same frames every run (simulated time), so two builds can be compared;
  the machine's load moves a run by several percent, so alternate short
  runs of the two builds and compare the scene pass's GPU time, run by
  run (app-mvp.md, Step notes, step 3a). The march test's octave
  evaluations per ray are a noise-free proxy, but not the whole cost
  (branches and divergence count too). Record each optimisation's before
  and after in the Step notes.
- Feature toggles for `--bench --disable` are `override` constants in
  scene.wgsl (`FEATURE_*`), listed in `scene::Features`: terrain,
  shading, fog, cone, trees, shadows, sky. A new feature gets one.
- The steering sign: the mouse left of center (`steer < 0`) turns left,
  which is increasing heading (`mouse_left_of_center_turns_left`).
- Checks: `python3 tools/workflow/ci.py` runs the `rust` job (fmt, clippy
  with `-D warnings`, tests, `check_sources.py`) and the `figures` job
  (`--figures --check tex/figures`). `cargo test` assumes a
  GPU (Metal on the owner's Mac; owner, 2026-12-13): the CPU-reference
  test fails when there is none.
  Opening the window and judging screenshots need the owner's Mac and are
  not part of `ci.py`.

## Running

```sh
cargo run --release                                        # the window
cargo run --release -- --screenshot build/shots/<name>.png # a still, no window
cargo run --release -- --screenshot build/shots/<name>.png --pose X,Z,HEADING
cargo run --release -- --bench 60                          # the frame-rate check, in a window (PASS/FAIL; a cut-short run FAILs)
cargo run --release -- --bench 60 --headless               # offscreen cost, the same frames every run
cargo run --release -- --bench 60 --disable shading,fog    # a feature's cost
cargo run --release -- --figures                           # the report's figure data, into build/figures/
cargo run --release -- --figures octaves --out tex/figures # regenerate the committed copy (also heightfield-march, forest)
cargo run --release -- --figures --check tex/figures       # the figures job: regenerate and compare; warn if the teaser is stale
cargo run --release -- --figures teaser --out tex/figures  # the teaser, from a clean tree (crates/, Cargo.lock), at the valley pose
```
