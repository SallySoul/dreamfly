# Architecture

- **Status:** Draft

How the system works **today**: its parts, the boundaries between them and
the data that passes between them. Keep it current as the code grows.

## Today

The repository holds the workflow (from sally_workflow), the design docs,
the `tex/` build with its templates, and the application's **skeleton**
(step 1 of [app-mvp.md](proposals/app-mvp.md)): a window that draws a
placeholder sky with the three passes the design names, and the settings
panel. There is no terrain yet.

### The application (`crates/dreamfly`)

A Cargo workspace (`Cargo.toml`, `members = ["crates/*"]`) with one binary
crate, `dreamfly`; its invariants are in
[crates/dreamfly/AGENTS.md](../crates/dreamfly/AGENTS.md). Dependencies
are pinned exactly and `Cargo.lock` is committed: wgpu 30, winit 0.30 and
egui 0.38 (with egui-wgpu and egui-winit), the versions egui requires
(app-mvp.md, Step notes).

| File | Role |
|---|---|
| `src/main.rs` | Arguments: none (open the window), `--screenshot [PATH]` |
| `src/app.rs` | winit event loop; one frame per redraw; frame time as the mean interval between presents over the last second; the camera step clamped to 0.1 s |
| `src/gpu.rs` | Instance, adapter, device; the window surface (`Fifo`), its resize |
| `src/scene.rs` | `SceneUniforms`, the scene pass into an offscreen target, the blit pass |
| `src/camera.rs` | Camera position, heading and basis; flies straight ahead at the slider's speed |
| `src/ui.rs` | The egui panel: "Camera speed" slider (0–80 m/s, default 40), frame-time line |
| `src/screenshot.rs` | `--screenshot`: renders the start pose offscreen at 1280×720, writes a PNG |
| `shaders/scene.wgsl` | One ray per pixel from the camera; a placeholder sky gradient |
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
both shaders are parsed and validated by naga in `cargo test`.

**`--screenshot`** needs no window: it opens a device without a surface,
runs the scene and blit passes into a 1280×720 texture at the camera's
start pose, and writes `build/shots/screenshot.png` (or the given path).
The panel is not drawn.

**Sources in the code.** Each function that implements a published
technique carries a `// Source: <url>` comment (`// Source: <key> <url>`
once its source is in `dreamfly.bib`); `tools/check_sources.py` checks
their form and that every key is in the bibliography.

**Checks.** `python3 tools/workflow/ci.py` runs the `rust` job
(`workflow.json`) when `Cargo.*`, `crates/` or the source checker change:
`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
`cargo test`, the checker's tests and the checker. Opening the window
needs the owner's Mac and a display; it is not part of `ci.py`.

## The deliverables

- **The application** (Rust + wgpu, native for now): real-time flight through procedural
  landscapes, drawn mostly by fragment shaders that evaluate implicit
  geometry per pixel rather than by rasterizing meshes.
- **The report** (`tex/`): under 8 pages, citations not counted, on how
  the application was built and on its sources, set as a SIGGRAPH paper
  (`acmart`, `sigconf`). Its shards live in
  `tex/shards/` and the document in `tex/docs/`.
