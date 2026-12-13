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

- **No mesh geometry:** the scene is drawn by fragment shaders over
  full-screen triangles.
- **No copied shader code:** no code is copied from the reference shaders
  (`prompts/example_*`) or from any shader whose license we do not hold;
  techniques come from their articles and papers, in our own code.
- **Every function that implements a published technique names its
  source** in a comment, `// Source: <url>` or, once the source has a
  `dreamfly.bib` key, `// Source: <key> <url>`.
  `python3 tools/check_sources.py` checks the form and the keys; review
  checks that no technique lacks one.
- **`terrain::h` and the shader's terrain agree** on the octaves the camera
  height uses (`terrain_matches_the_shader`, in a compute pass on the GPU).
  `src/terrain.rs` and `shaders/terrain.wgsl` change together, in the same
  order of operations.
- **The camera never goes below the terrain**
  (`ten_minutes_at_top_speed_stay_above_the_terrain`).
- **Output:** benchmark CSVs and screenshots go to the repo-root
  `build/`; Cargo's output stays in `target/`.

## Conventions

- Units are meters; `y` is up; the world is right-handed. The camera
  looks along `+z` at heading 0, so its right is `-x`.
- `SceneUniforms` (`src/scene.rs`) and `SceneUniforms` in
  `shaders/scene.wgsl` change together; a test checks the Rust layout.
- Dependencies are pinned exactly (`=x.y.z`) and `Cargo.lock` is
  committed. egui decides the wgpu and winit versions (egui-wgpu and
  egui-winit depend on them); upgrade the three together.
- The steering sign: the mouse left of center (`steer < 0`) turns left,
  which is increasing heading (`mouse_left_of_center_turns_left`).
- Checks: `python3 tools/workflow/ci.py` runs the `rust` job (fmt, clippy
  with `-D warnings`, tests, `check_sources.py`). `cargo test` assumes a
  GPU (Metal on the owner's Mac; owner, 2026-12-13): the CPU-reference
  test fails when there is none.
  Opening the window and judging screenshots need the owner's Mac and are
  not part of `ci.py`.

## Running

```sh
cargo run --release                                        # the window
cargo run --release -- --screenshot build/shots/<name>.png # a still, no window
cargo run --release -- --screenshot build/shots/<name>.png --pose X,Z,HEADING
```
