# Architecture

- **Status:** Draft

How the system works **today**: its parts, the boundaries between them and
the data that passes between them. Keep it current as the code grows.

## Today

There is no application code yet. The repository holds the workflow (from
sally_workflow), the design docs and the `tex/` build with its templates.
The shape of the application (crates, the render pipeline, how the scene
is described) is decided by proposals in `proposals/`, and this file
describes it once it is built.

## The deliverables

- **The application** (Rust + wgpu, native for now): real-time flight through procedural
  landscapes, drawn mostly by fragment shaders that evaluate implicit
  geometry per pixel rather than by rasterizing meshes.
- **The report** (`tex/`): under 8 pages, citations not counted, on how
  the application was built and on its sources, set as a SIGGRAPH paper
  (`acmart`, `sigconf`). Its shards live in
  `tex/shards/` and the document in `tex/docs/`.
