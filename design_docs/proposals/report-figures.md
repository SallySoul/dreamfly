# The report's figures: generated from the application's own code

- **Status:** Accepted (2026-12-14, owner)
- **Author(s):** Russell Bentley (owner); first draft by Claude
- **Created:** 2026-12-14
- **Last updated:** 2026-12-14
- **Related:** [procedural-landscape-writing.md](procedural-landscape-writing.md)
  (§4's figure table, its Decisions of 2026-12-14 and its Changes);
  [app-mvp.md](app-mvp.md) (`--screenshot`, `--bench`, `--disable`, the
  poses, the CPU height function; Step notes, step 3b, "Each feature's
  cost"); [architecture.md](../architecture.md);
  [crates/dreamfly/AGENTS.md](../../crates/dreamfly/AGENTS.md);
  [tex/AGENTS.md](../../tex/AGENTS.md) ("Figure placeholders", "Topic
  files", "arXiv smoke test", "TeX Live packages");
  [tex/WORKFLOW-project.md](../../tex/WORKFLOW-project.md) ("Figure
  vocabulary"; the Known open item on screenshots);
  [tex/STYLE.md](../../tex/STYLE.md) §6, §7;
  [sally_workflow-issues.md](../reports/sally_workflow-issues.md),
  issues 50 and 51; the owner's request in chat, 2026-12-14: "Can we
  generate the missing figures for the writeup?"

## Decisions

| Date | Decision | Where it applies |
|---|---|---|
| 2026-12-14 | "Can we generate the missing figures for the writeup?" (owner, in chat): real figures and their tooling are now in scope, replacing the placeholders; recorded in procedural-landscape-writing.md's Changes. | Whole proposal |
| 2026-12-14 | Q1, the tooling: "Accept all, valley" (owner, 2026-12-14, answering "Do you accept recommendations 1, 2, 4, 5 and 6, and which teaser pose do you want: ridge, valley or start?", relayed by the coordinator session). (a): `dreamfly --figures` writes each figure's data from the application's own code, and hand-written pgfplots/TikZ files draw it; `pgf` and `pgfplots` go in `texlive-packages-project.txt`. | §1; step 1 |
| 2026-12-14 | Q2, committing generated files: "Accept all, valley" (owner, 2026-12-14, answering "Do you accept recommendations 1, 2, 4, 5 and 6, and which teaser pose do you want: ridge, valley or start?", relayed by the coordinator session). (a): generated files are committed under `tex/figures/<topic>/` with a `manifest.json` and the regeneration check, a written exception to "generated output goes to `build/`" (`AGENTS.md`, "Conventions", at step 1). | §2; §7; step 1 |
| 2026-12-14 | Q3, the teaser's pose and look: "Accept all, valley" (owner, 2026-12-14, answering "Do you accept recommendations 1, 2, 4, 5 and 6, and which teaser pose do you want: ridge, valley or start?", relayed by the coordinator session). (c): the `valley` pose `1200,-900,200`, overriding this proposal's recommendation of `ridge`; the full 16:9 frame, the same image for the long form's frame; cropped only if the page count needs it. The coordinator's view, given with the question: ridge's lower half is a dark, shadowed slope that would read as a black band at column width, while valley shows the peak, the forested slopes, rock and the trees' shadows in full sun. | §3.4; §4; step 4 |
| 2026-12-14 | Q4, the frame-time numbers: "Accept all, valley" (owner, 2026-12-14, answering "Do you accept recommendations 1, 2, 4, 5 and 6, and which teaser pose do you want: ridge, valley or start?", relayed by the coordinator session). (a): re-measured on the figures' build with app-mvp.md step 3b's procedure (paired headless rounds; a windowed run on the owner's display), and the numbers in `long.tex` and `short.tex` updated to match. | §3.5; step 5 |
| 2026-12-14 | Q5, the march figure: "Accept all, valley" (owner, 2026-12-14, answering "Do you accept recommendations 1, 2, 4, 5 and 6, and which teaser pose do you want: ridge, valley or start?", relayed by the coordinator session). (a): the march is drawn as built, over-relaxed (steps 1.5 times the bound, overlapping circles), its caption gaining "over-relaxed". | §3.2; step 2 |
| 2026-12-14 | Q6, stale figures: "Accept all, valley" (owner, 2026-12-14, answering "Do you accept recommendations 1, 2, 4, 5 and 6, and which teaser pose do you want: ridge, valley or start?", relayed by the coordinator session). (a): the `figures` job warns when a rendered or measured figure predates a change to its inputs; derived (computed) figures fail when stale. | §4; §7 |
| 2026-12-14 | The proposal: "Accept all, valley" (owner, 2026-12-14, answering "Do you accept recommendations 1, 2, 4, 5 and 6, and which teaser pose do you want: ridge, valley or start?", relayed by the coordinator session). Accepted, with the answers above; the Known open item on reproducible screenshots (`tex/WORKFLOW-project.md`) is decided by §4, its rule written there at step 4. | Whole proposal |
| 2026-12-14 | At step 1's gate, the owner chose not to add "vertical scale compressed" to the octaves captions: "Fixes only" (owner, 2026-12-14). The captions stay unchanged. | §3.1; step 1 |
| 2026-12-14 | The march figure's ray: no ray from the named poses crosses the terrain. Of 1,440 rays (the image's center column, every row of its lower half, at start, ridge, peaks and valley), none ends at a crossing refined by the secant; all stop within the hit tolerance. Over a grid of 12 × 12 positions × 8 headings (414,720 rays), 1,010 cross (0.24%) and 64 meet §3.2's rule. So the march figure uses a pose of its own, `-2100,-1400,225` at row 600.5 (28.0° down, hit at 466 m), recorded in `manifest.json` and not in the tests: "(a1) New pose, 28° (Recommended)" (owner, 2026-12-14, answering the step 2 session's options, relayed by the coordinator session). The captions keep "refined where it crosses" and the description its secant. | §3.2; step 2 |

## Summary

The report and the long form of `procedural-landscape` have five figures,
all still `\figureplaceholder` boxes. This proposal makes each from the
application's own code: a new `dreamfly --figures` subcommand writes each
figure's data, computed by the same CPU height function and the same WGSL
functions the renderer runs, as small generated `.tex` data files under
`tex/figures/`, and hand-written pgfplots/TikZ files there draw them in
the accepted figure vocabulary, in the document's own fonts. The teaser
is a `--screenshot` frame whose commit, pose and settings are recorded,
and the frame-time figure comes from paired headless benchmark runs on
the owner's M1 Max, with their provenance kept beside the data. A `ci.py`
job regenerates every derived figure and fails when one no longer
matches the code.

## Context and motivation

**What exists.** Five figure floats, each a `\figureplaceholder` with the
caption and label the real figure will have (`tex/AGENTS.md`, "Figure
placeholders"), planned in procedural-landscape-writing.md §4:

| Long form (`long.tex`) | Short form | Shows |
|---|---|---|
| `procedural-landscape:fig:frame` (column `figure`, §1) | `procedural-landscape:short:fig:teaser` (`teaserfigure` in `tex/docs/report/main.tex`) | A frame of the fly-through |
| `…:fig:heightfield-march` (§2) | `…:short:fig:heightfield-march` | A ray marching the height field |
| `…:fig:octaves` (§3) | `…:short:fig:octaves` | Terrain profiles by octave, with and without slope damping |
| `…:fig:forest` (§4) | `…:short:fig:forest` | The tree layer: cells, cones, the canopy band, one distance bound |
| `…:fig:frametime` (§8) | `…:short:fig:frametime` | Each feature's cost; the windowed frame interval against the budget |

The writing proposal made real figures and figure tooling non-goals, and
`tex/WORKFLOW-project.md` lists how screenshots are made reproducible as
a Known open item (owner, 2026-12-12: later). The owner now asks for the
figures (Decisions). This is new tooling at the boundary between Rust,
WGSL and LaTeX, so it is designed first (`workflow/AGENTS.md`, rule 2).

**What the code can supply** (read at `7d53b81`):

- `terrain::height(x, z, octaves)` (`src/terrain.rs`): the shader's
  `terrain_height`, operation for operation, with the octave count as a
  parameter (`MAX_OCTAVES` = 11 for the geometry near the camera). The
  slope damping has no switch.
- The march (`march`, `scene_ball`, `lod_octaves` in `shaders/scene.wgsl`):
  WGSL only. `STEP_FACTOR` 0.35, over-relaxation `RELAX` 1.5 with the
  overlap check, two false-position refinements, a hit within
  `HIT_PER_METER` 0.001 of the distance. It records only its step and
  octave counts (`march_steps`, `march_octaves`, private variables the
  march test reads).
- The forest (`tree_cell`, `tree_at`, `forest_sdf`, `forest_line`,
  `cone_sdf`, `tree_skip`): WGSL only. 10 m cells, feet within
  `TREE_JITTER` 0.2 of a cell of its center, heights 55–100% of 24 m,
  base radius 0.22 of the height, the 2×2 nearest cells read.
- The tests' `scene_compute` (`src/scene.rs`, `#[cfg(test)]`): compiles
  the scene shader with an extra compute entry point and runs it; the
  march, forest and shadow tests use it. It is the way to evaluate WGSL
  functions from Rust, but today only tests can call it.
- `--screenshot PATH --pose X,Z,HEADING`: 1280×720, all features, render
  scale 1, time 0, no panel; it prints the camera's height. It records
  nothing else. The poses are `start` `0,0,0`, `ridge` `0,-2000,136`,
  `peaks` `3500,-5750,131` (the march test's) and `valley`
  `1200,-900,200` (the shadow test's).
- `--bench SECONDS [--headless] [--disable LIST] [--csv PATH]`: per-frame
  CSV (`frame,time_s,interval_ms,gpu_scene_ms,gpu_frame_ms,cam_x,…`),
  headless in simulated time so runs render the same frames. The CSV
  records no commit, feature set, mode or machine; the printed summary
  says the mode and features.

**Constraints.** A shard loads no packages and needs no shell escape
(`tex/AGENTS.md`, "Shards"); a package only this project needs goes in
`preamble/dreamfly-local.sty` and `texlive-packages-project.txt`.
`arxiv-smoke` copies only the graphics files latexpand lists
(`\includegraphics`) and fails on one outside `tex/`; `\input` files are
flattened into the bundle. Generated output goes to the repo-root
`build/` (`AGENTS.md`, "Conventions"). A figure shows nothing the long
form does not state (`tex/STYLE.md` §7), and no number that was not
measured (§6). Nothing from the reference shaders appears in a figure
(writing proposal, Invariants).

## Goals

- **Every figure is real:** `make -C tex check-doc DOC=report` lists no
  `\figureplaceholder`, and `make -C tex arxiv-smoke/report` passes with
  the real graphics.
- **Every derived figure matches the code, checked:** a `ci.py` job
  regenerates the four derived figures (march, octaves, forest, and the
  frame-time figure's drawing from its committed measurements) and fails
  when one differs from what is committed; the unit tests below tie each
  figure's data to the functions it claims to show.
- **The teaser and the frame-time figure can be reproduced:** each
  records the commit, command, pose or runs, settings and machine that
  made it, and one command remakes it.
- **The report stays under 8 pages without citations** with the real
  figures (writing proposal, Decisions, Q3; measured as for issue 47).

## Non-goals

- Changing the application's rendering. The figures read the code; they
  do not change `march`, the forest or the shading. (One move of test
  code into the crate's library code, `scene_compute`, is needed:
  Design, "The figures subcommand".)
- New figures, or a sixth (owner, 2026-12-14: five figures, no sixth).
- A new figure vocabulary: the accepted one is used as it stands
  (`tex/WORKFLOW-project.md`).
- Anything from the reference shaders (`prompts/example_*`): no frame,
  color, pose or code of theirs.
- Changing a managed file (`tex/Makefile`, the guides, `dreamfly.sty`):
  where one misses a case, it is logged (issues 50, 51).
- A figures pipeline for other projects: sally_workflow may take one up
  from issue 50.

## Design

### 1. The tooling

The data comes from Rust; the drawing is LaTeX.

- **`dreamfly --figures [NAME…] [--out DIR] [--check DIR]`**, a fourth
  mode beside the window, `--screenshot` and `--bench` (`src/figures.rs`,
  with `src/main.rs` parsing it). `NAME` is one of `octaves`,
  `heightfield-march`, `forest`, `teaser`, `frametime`; with none, the
  derived figures (`octaves`, `heightfield-march`, `forest`) and the
  frame-time drawing data. It writes to `--out` (default
  `build/figures/`), never into `tex/` unless `--out tex/figures` is
  given; `--check tex/figures` regenerates into `build/figures/` and
  compares (§7).
- **Generated data files** `tex/figures/procedural-landscape/<name>-data.tex`:
  numbers only, as pgfplots tables read inline,

  ```latex
  % Generated by `cargo run --release -- --figures octaves`; do not edit.
  % Inputs and provenance: manifest.json.
  \pgfplotstableread{
  x h1 h1u h2 h2u h4 h4u h11 h11u
  0.0 812.413 812.413 …
  }\dfOctavesData
  ```

  so the bundle needs no data file beside the `.tex` (the reason for
  inline tables: `arxiv-smoke` copies only `\includegraphics` files, and
  a pgfplots `table {file.csv}` would be missing there; issue 51).
- **Hand-written drawing files** `tex/figures/procedural-landscape/<name>.tex`:
  one `tikzpicture` each, which `\input`s its data file and draws it in
  the vocabulary. The vocabulary is defined once, as TikZ styles in
  `preamble/dreamfly-local.sty`:

  ```latex
  \RequirePackage{pgfplots}\pgfplotsset{compat=1.18}
  \tikzset{
    df camera/.style={draw, fill=white, circle, inner sep=1.4pt},   % a hollow circle
    df ray/.style={-{Latex[length=4pt]}, semithick},                % an arrow from the camera
    df sample/.style={fill, circle, inner sep=1pt},                 % a filled dot
    df bound/.style={dashed, thin},                                 % a dashed circle
    df surface/.style={very thick},                                 % a solid thick line
    df terrain/.style={df surface, fill=black!12},                  % filled below
    df cell/.style={dotted, thin},                                  % a band or cell boundary
  }
  \providecommand\Description[2][]{}  % acmart's; a no-op in check-shard's article build
  ```

  Colors are greys, so the figures read in print; text in a figure is
  the document's own font (Libertine and newtxmath in the report, Latin
  Modern in `check-shard`'s article build), at `\footnotesize`.
- **In the shards,** each placeholder becomes the drawing file and a
  `\Description`, keeping the float, caption and label:

  ```latex
  \begin{figure}[t]
    \input{figures/procedural-landscape/octaves}
    \Description{Four terrain profiles … (the placeholder's text, kept)}
    \caption{…}\label{procedural-landscape:fig:octaves}
  \end{figure}
  ```

  The long and short forms `\input` the same drawing file; each keeps its
  own float, caption and label (§5).
- **Packages:** `pgf` and `pgfplots` go in a new
  `tex/texlive-packages-project.txt` (the format of
  `texlive-packages.txt`; `tlmgr info --list` confirms the names at
  step 1). Both are in TeX Live 2025 here
  (`kpsewhich pgfplots.sty tikz.sty`). No externalization (it needs
  shell escape).

**Why this split.** The numbers that must match the code are written by
the code that defines them, so a test can tie them to it, and a
regeneration diff shows when they drift. The drawing, which is a matter
of layout and taste, stays in LaTeX, where the owner can read and adjust
it, and it inherits the document's fonts and sizes with nothing to match
by hand. The output is vector, and pgfplots is in TeX Live, so arXiv
builds it with plain `pdflatex`. Alternatives are below.

### 2. Where the files live, and what is committed

The repository's rule is that generated output goes to `build/`; the
arXiv rule is that a document's graphics are inside `tex/`. They meet
here:

```
tex/figures/procedural-landscape/
  manifest.json            what made each generated file (below)
  octaves.tex              drawing, hand-written
  octaves-data.tex         generated: --figures octaves
  heightfield-march.tex    drawing
  heightfield-march-data.tex   generated
  forest.tex, forest-data.tex
  frametime.tex            drawing
  frametime-data.tex       generated from the measured runs
  teaser.png               generated: --figures teaser (a rendered frame)
```

**Recommended: commit the generated files under `tex/figures/`**, each
with a header naming its command, plus a `manifest.json` per topic; the
regeneration check (§7) keeps the derived ones honest. They are small
(a few hundred kB of tables at most; the PNG about 1–2 MB). This is a
stated exception to "generated output goes to `build/`", to be written
in `AGENTS.md`, "Conventions", at step 1 (Decisions, Q2).

`manifest.json` records, per generated file: its kind (`derived`: a
function of the code; `rendered`: a GPU frame; `measured`: benchmark
runs), the command, its inputs (the profile line, the ray, the row of
cells, the pose), and for `rendered` and `measured` files the commit
they were made at (from a clean tree: the tool refuses `teaser` and
`frametime` when `git status --porcelain -- crates Cargo.lock` is not
empty), the date, the GPU adapter's name, and for `measured` files the
runs (below). A derived file records no commit: the check proves it
matches every commit at which `ci.py` passes.

Options considered:

| Option | For | Against |
|---|---|---|
| **(a) Commit generated files in `tex/figures/`, with a manifest and a regeneration check** (recommended) | The TeX build needs no GPU or Cargo; arXiv sees ordinary files; a diff shows when a figure changes | Generated files in git, an exception to the `build/` rule; a PNG regenerated adds to the history |
| (b) `make -C tex` runs `cargo run -- --figures` into `build/`, and the documents read from there | Nothing generated is committed | The `tex` job and every TeX build then need Cargo and a GPU; `arxiv-smoke` fails on graphics outside `tex/`; the Makefile is managed |
| (c) Commit only finished PDFs of the figures (made by any tool) | Simple to `\includegraphics` | The figure's numbers can no longer be compared with the code; fonts are fixed at export |

### 3. The figures, one by one

Each figure shows only what the long form states; the statement it
rests on is named. Units are meters; the axes are labelled in meters.

**3.1 `octaves`: terrain profiles by octave.**
- *Data:* `terrain::height` along one line, a few kilometers long, after
  1, 2, 4 and 11 octaves, each with and without the slope damping. The
  damping needs a switch: a new `terrain::profile_height(x, z, octaves,
  damped)` beside `height`, the same operations in the same order, with
  `damp = 1` when `damped` is false. `height` itself is not touched (its
  bit-for-bit agreement with the shader stays as it is).
- *The line:* through the start pose along +z (heading 0), about 4 km,
  so it crosses the valley the flight begins in and the peaks ahead
  (the start screenshot's view); fixed at step 1 and recorded in the
  manifest.
- *Sampling:* every 1 m (the 11th octave's cells are 3.9 m), then each
  polyline simplified (Douglas–Peucker) to within 0.05 pt at the
  printed size, so the plotted vertices are exact values of the function
  and the drawn line is within a twentieth of a point of it; a few
  hundred vertices per curve.
- *Drawn:* four stacked panels sharing the x axis, damped as a solid
  thick line filled below (the vocabulary's terrain), undamped as a thin
  line. Vertical scale exaggerated if a panel would be too flat to read;
  the caption then says by how much.
- *Long form:* §3 states the octaves, the gain, the rotation, the damping
  and Equation `eq:fbm`; the figure's caption already says "1, 2, 4 and
  all octaves … with and without slope damping".

**3.2 `heightfield-march`: a ray marching the height field.**
- *Data:* the march's own samples for one ray: `t`, the point, its height
  `dy` above the terrain, the safe ball (`0.35 dy`), whether the step was
  relaxed, and the two refinement points; and the terrain's profile
  along the ray's ground track from `terrain::height`.
- *How the samples are obtained:* `march` keeps no per-step record, and
  this proposal does not change it (Non-goals). A compute entry point
  for the figure, appended to the scene shader as the tests' are, runs a
  **traced copy of `march`'s loop** that calls the shader's own
  `scene_ball`, `terrain_height` and `lod_octaves` and writes each step to
  a storage buffer. A test runs both on the figure's ray and requires the
  same hit `t`, the same `march_steps` and the same `march_octaves`, bit
  for bit (same GPU, same operations), so a change to `march` that the
  copy does not follow fails the test. Specialized with
  `FEATURE_TREES = false` and the cone pre-pass off (start at `NEAR`),
  so the figure shows the height-field march alone, from the camera.
- *The ray:* from a pose's camera, in its heading's vertical plane,
  pitched down so that the hit is within about 500 m. There
  `lod_octaves` is 11 all along the ray (a pixel spans `0.0016 t` at 720
  rows and 60°, so it falls below 11 only beyond about 610 m), so one
  profile, `height(·, 11)`, is
  exactly the surface every sample saw; the generator asserts it. Among
  candidate pitches it takes one whose march has no rejected relaxed
  step (so the vocabulary needs no mark for one) and at least one
  crossing refined by the secant; the choice is recorded.
- *Drawn:* at 1:1 scale, so each distance bound is a circle (a vertical
  exaggeration would turn them into ellipses and misstate the bound);
  the camera as a hollow circle, the ray as an arrow, samples as filled
  dots each with its dashed circle of radius `0.35 dy`, the terrain as a
  thick line filled below, and the secant between the last point above
  and the first below as a thin line. With `RELAX` 1.5 each step is 1.5
  times its circle's radius and consecutive circles overlap, which is
  the overlap check the long form describes (the march as built:
  Decisions, Q5).
- *Long form:* §2 states the step `c Δy` with `c = 0.35`
  (`eq:height-step`), over-relaxation with ω = 1.5 and its overlap
  check, and the two false-position refinements.

**3.3 `forest`: the tree layer.**
- *Data:* the shader's own forest, evaluated on the GPU by a compute
  entry point (as `the_forest_layout_holds` does): for one row of about
  eight cells in the forest valley near the start pose, each cell's foot,
  height and tint from `tree_at`, the terrain from `terrain_height`, and,
  at one sample point, `forest_sdf`'s distance and `tree_skip`.
- *Drawn:* an elevation of the row, viewed across it: the terrain
  profile under the row's center line as a thick filled line; the cell
  boundaries as thin dotted vertical lines 10 m apart; each tree as its
  section through its own axis (a triangle, thick outline) standing on
  the terrain under its foot, offset from its cell's center by its
  jitter along the row; the canopy band as two thin dotted lines (the
  terrain, and the terrain raised by 24 m); one sample point (a filled
  dot) with its dashed distance bound. The sample point is placed in the
  vertical plane of its nearest tree's axis, so that the circle drawn is
  tangent to that tree's drawn outline (in any other plane the true
  section of a cone is a hyperbola, not the triangle drawn). A small plan
  inset shows the 2×2 cells the point reads, shaded, and the four feet.
- *What it states that the elevation flattens:* the jitter across the
  row is not visible in an elevation; the inset shows it.
- *Long form:* §4 states the cone (`eq:cone`), 13–24 m, radius 0.22 of
  the height, the 10 m cells, feet within 2 m of the center per axis,
  the 2×2 cells, the 2.7 m and 7.8 m caps, the canopy band.

**3.4 `teaser` / `frame`: a frame of the fly-through.**
- *Data:* `--figures teaser` renders a pose as `--screenshot` does (same
  code path, `screenshot::render`), 1280×720, all features, render scale
  1, time 0, and writes `tex/figures/procedural-landscape/teaser.png`
  with its provenance in the manifest and in the PNG's own text chunks
  (commit, pose, camera position, size, features, time, adapter).
- *Which pose:* **`valley` `1200,-900,200`** (camera at 708 m), the
  owner's choice (Decisions, Q3; this proposal had recommended `ridge`):
  a forested hill and valley in full sun, with rock, the trees' shadows
  and a snowy peak at the right edge. The candidates were the existing
  poses, rendered for this proposal at `7d53b81`:
  - **ridge** `0,-2000,136` (camera at 506 m): a snow-capped peak above
    dark conifer forest and a hill's shadow over the meadow in front; its
    lower half is a dark, shadowed slope, which would read as a black
    band at column width.
  - **start** `0,0,0` (654 m): the forest valley the flight begins in, in
    low, hazy light, with the peaks behind; the forest fills the lower
    two thirds and is very dark.
  - **valley** `1200,-900,200` (708 m): a forested hill and valley in full
    sun, with one snowy peak at the right edge. Chosen.
  - **peaks** `3500,-5750,131` (2,346 m): snow and rock, no forest; it
    does not show the caption's forest, so it is not a candidate for the
    teaser.

  A new pose is possible too, found by flying the app; it is then
  added to the manifest, not to the tests.
- *Drawn:* `\includegraphics[width=\textwidth]` in the teaser and
  `[width=\linewidth]` in the long form's column figure: the same file.
  1280×720 is what the application renders (the long form's "1280×720
  shaded pixels"); at the teaser's 17.8 cm it is 183 dpi. A crop to a
  wider band is made only if the page count needs it (Decisions, Q3).
- *Long form:* §1's caption and the teaser's describe what is in the
  frame; the frame must show it (the owner judges). Both were written
  before a pose was chosen ("snow-capped peaks in low sunlight … dark
  conifer forest filling the valley"); the valley frame is in full sun
  with one snowy peak, so step 4 compares them with it and, where they
  differ, rewords both forms' captions and `\Description`s to what it
  shows, for the owner to read at the gate.

**3.5 `frametime`: frame time by feature.**
- *Data, left panel:* for each feature (trees, shadows, sky, fog), the
  scene pass's GPU time with all features and with that one disabled,
  from paired headless runs: the first 10 s of the flight (the forest
  valley, where the cost is highest), three alternating rounds per
  feature, each round an all-features run then a one-off run; per round
  the mean scene-pass GPU time of each; plotted, the median over rounds
  of each mean, and printed above each pair the median of the rounds'
  ratios (the long form's measure: "1.44 times"). This repeats the
  procedure of app-mvp.md, Step notes, step 3b ("Each feature's cost"),
  on the figures' build (Decisions, Q4).
- *Data, right panel:* one windowed run of the whole scene,
  `--bench 60` with vsync on the owner's display: the 50th and 99th
  percentiles of the frame interval, against a horizontal line at the
  33.3 ms budget; the display's refresh rate, the share of intervals
  within four refreshes (at 120 Hz) and the scene pass's GPU mean and
  p99 recorded beside them.
- *How it is run:* `--figures frametime --measure` runs the headless
  rounds in one process, alternating, through `bench::run_headless` with
  `--csv` paths under `build/figures/frametime/`, then reads a windowed
  run's CSV given by `--windowed build/figures/frametime/windowed.csv`
  (the windowed run is the existing `--bench 60 --csv …`, run in its own
  process because it opens the window). It writes `frametime-data.tex`
  (the plotted numbers) and the manifest's entry: commit, date, machine
  (M1 Max, the adapter's name), macOS version, display refresh, the load
  average before and after each run, the rounds' per-run means and p99s,
  and the CSV paths. `--figures frametime` without `--measure` only
  redraws from the committed numbers (what the check runs).
- *Who runs it:* the measurements are made on the owner's M1 Max, the
  machine every number in the report comes from. The headless rounds may
  be run by the step's session on that machine, with nothing else
  running; the windowed run needs the display and is the owner's (or the
  session's, if the owner agrees at the step). The raw per-frame CSVs
  stay in `build/` (not committed, as for earlier measurements); the
  numbers the figure plots and every per-run summary are committed, and
  the step's Step note records the run as app-mvp.md's notes do.
- *Drawn:* grouped horizontal bars (all features / that one off) per
  feature, in ms, with the ratio printed; beside them, two bars (p50,
  p99) of the frame interval and a thin solid budget line labelled
  33.3 ms (not dashed or dotted, which the vocabulary reserves for
  bounds and boundaries).
- *Long form:* §8 states the procedure and the numbers. Re-measured
  numbers replace the stated ones in `long.tex` and `short.tex` in the
  same PR, so the text and the figure agree (STYLE.md §6, §7).

### 4. Reproducibility of a screenshot (the Known open item)

`tex/WORKFLOW-project.md` lists as open how figures taken from the
running application are made reproducible: the commit, settings and
camera they record. This proposal answers it for dreamfly, and the
answer is written there once accepted (step 4):

- A screenshot in a document is made only by `--figures teaser` (or a
  later `--figures` name), never by hand or from the window.
- It records the commit (clean tree), the pose `X,Z,HEADING` and the
  camera position the flight model gives it, the size, render scale,
  feature set and time, and the GPU adapter: in the manifest and in the
  PNG's text chunks.
- Remaking it is `git checkout <commit> && cargo run --release --
  --figures teaser` with the pose from the manifest; on the same machine
  the PNG is expected to be byte-identical (the render is deterministic
  on one GPU and driver), elsewhere close.
- The check (§7) reports a rendered figure as **stale** when the files
  it depends on (`crates/dreamfly/shaders/`, `src/scene.rs`,
  `src/terrain.rs`, `src/camera.rs`, `src/screenshot.rs`) changed since its
  commit: a warning, not a failure (Decisions, Q6).

### 5. One figure, two forms

The same drawing file serves both forms; the float, caption and label
stay in the shard that shows them (`tex/AGENTS.md`, "Topic files": no
figures shard; the drawing files hold no float and no `\shardtopic`, so
they are not shards).

| Drawing file | Long form label | Short form label | Width |
|---|---|---|---|
| `teaser.png` | `procedural-landscape:fig:frame` | `procedural-landscape:short:fig:teaser` (in `main.tex`) | `\linewidth` / `\textwidth` |
| `heightfield-march.tex` | `…:fig:heightfield-march` | `…:short:fig:heightfield-march` | `\linewidth` |
| `octaves.tex` | `…:fig:octaves` | `…:short:fig:octaves` | `\linewidth` |
| `forest.tex` | `…:fig:forest` | `…:short:fig:forest` | `\linewidth` |
| `frametime.tex` | `…:fig:frametime` | `…:short:fig:frametime` | `\linewidth` |

The captions stay as written; each form's caption that states the
vocabulary keeps doing so (the long form's march figure, the report's
teaser). A caption changes only where the figure needs a word the
placeholder lacked (a vertical exaggeration; over-relaxed steps),
in both forms at once. Every drawing is sized to `\linewidth`, which is a
column in `sigconf` and the text width in the long form's article build,
so one file fits both; pgfplots' `width=\linewidth` scales the axes, not
the text.

### 6. Licensing

Nothing in a figure comes from the reference shaders or any shader
whose license we do not hold (writing proposal, Invariants;
`crates/dreamfly/AGENTS.md`, "No copied shader code"): every number is
computed by dreamfly's own code, the teaser is dreamfly's own render at
one of its own poses, and no reference frame is shown, traced, cropped
or used to choose colors. The vocabulary and the drawings are ours.
TeX Live's `pgf` and `pgfplots` (LPPL / GPL) are used as tools; nothing
of theirs is redistributed beyond what any LaTeX document using them
contains.

### 7. Checks

- **Regeneration (a new `figures` job in `workflow.json`):** `cargo run
  --release --locked -- --figures --check tex/figures` regenerates the
  derived data files and the frame-time drawing data into
  `build/figures/` and compares them with `tex/figures/`: data computed
  on the CPU byte for byte; data from the GPU (march, forest) as numbers
  within 1 mm (they are written to the millimeter; a last-bit difference
  in a GPU's arithmetic must not fail it). It reports rendered and
  measured figures as stale when their inputs changed since their commit
  (§4). Paths: `^crates/`, `^Cargo\.lock$`, `^tex/figures/`. It needs the
  GPU, as `cargo test` does.
- **Unit tests (in the `rust` job):**
  - the octaves profile's vertices equal `terrain::height` at those
    points, bit for bit, for the damped curves, and `profile_height(…,
    true)` equals `height` everywhere it is sampled; the simplified
    polyline is within its tolerance of the 1 m samples;
  - the traced march agrees with `march` on the figure's ray (hit `t`,
    steps, octaves; bit for bit), and every sample's `lod_octaves` is 11;
  - the forest figure's trees are `tree_at`'s, the sample point's bound
    is `forest_sdf`'s distance, and the drawn circle is tangent to its
    tree's drawn outline within 1 cm;
  - the frame-time data's ratios and medians recompute from the
    manifest's per-run means.
- **TeX:** `check-shard` on `long.tex` and `short.tex`, `make -C tex
  check selftest arxiv-smoke` and `make -C tex arxiv-smoke/report` (issue
  46: the report is not in the default), with the drawing and data files
  flattened into the bundle and `teaser.png` copied; `check-doc
  DOC=report` lists no placeholder; the report's length measured.
- **The owner's eye:** at each step's gate the owner reads the rebuilt
  report PDF (`build/tex/docs/report/main.pdf`) and the long form in
  `make -C tex all-shards`.

### Invariants

- A figure's numbers are computed by the code whose behavior it shows:
  `terrain::height` (or its switchable twin, checked against it), the
  shader's own WGSL functions, or a traced copy of `march` checked
  against `march` bit for bit.
- Committed derived data equals what `--figures` generates at that
  commit (the `figures` job).
- A rendered or measured figure names, in the manifest, the clean commit
  and settings that made it.
- No figure shows anything the long form does not state; when one needs
  a number or word the text lacks, the text is changed in the same PR
  and the owner reads it at the gate.
- Nothing from the reference shaders appears in a figure.
- The render path is unchanged: `--figures` adds compute entry points
  appended to the shader source, as the tests do, never code in
  `scene.wgsl`'s fragment path.

## Alternatives considered

| Option | Pros | Cons | Why not chosen |
|---|---|---|---|
| **Rust writes data, pgfplots/TikZ draws it** (recommended) | Data tied to the code by tests; drawing in the document's fonts, vector, editable; pgfplots is in TeX Live, arXiv builds it; no new language | Two new TeX Live packages; pgfplots is slow on large tables (kept to hundreds of points); drawing code is TikZ | Chosen |
| Rust writes the whole `tikzpicture` | One place for data and drawing; no pgfplots | Layout and style in Rust string formatting; harder for the owner to adjust; still TikZ | Taste belongs in the drawing file, numbers in Rust |
| Python + matplotlib (PDF or PGF backend) | Fast to write; matplotlib 3.11 is in the owner's venv | A Python dependency to pin for a Rust project, and `ci.py` would need it; data still has to come from Rust (CSV); fonts must be matched to Libertine by hand, and differ in the article build; PDFs hide their numbers from review | Adds a stack and a font-matching problem for no gain |
| A Rust plotting crate (e.g. `plotters`) to SVG/PNG | All in Rust | No PDF; SVG needs a converter or shell escape; raster text; fonts not the document's | Not vector-in-LaTeX |
| A CPU port of the march and forest, instead of evaluating the WGSL | Plain Rust; no GPU in the check | A second copy of hundreds of lines of WGSL to keep in step (the terrain's already is, with a test); drifts silently where untested | The GPU evaluates the shader's own functions; only `march`'s loop is copied, and a test pins it |
| Add a per-step trace to `march` itself (a private array written under an `override` flag) | No copied loop | Changes the render path's shader; a dead array in the fragment shader may cost registers; needs a frame-time re-check | Non-goals: the figures do not change the renderer |
| Plot the per-feature costs recorded in app-mvp.md's Step notes | No new runs | They were measured before the long shadows and the canopy clearance, on another build than the windowed total and the rest of the report | Decisions, Q4: re-measured instead |

## Performance and scaling considerations

- **Render path:** unchanged (Invariants); the compute entry points and
  the traced loop exist only in `--figures` and tests.
- **`--figures` (derived):** a few thousand height evaluations on the CPU
  and two small compute dispatches; seconds, dominated by device set-up.
  The `figures` job adds a release build's run to `ci.py`.
- **`--figures frametime --measure`:** 4 features × 3 rounds × 2 runs of
  11 s of simulated flight (1 s warm-up) headless, each about 330 frames
  at 10–25 ms: a few minutes; plus the owner's 61 s windowed run.
- **TeX:** each figure a few hundred points per curve; pgfplots compile
  time grows with the points, so simplification keeps the report's build
  within seconds of today's. The teaser PNG is the only raster (1–2 MB).
- **Page budget:** the placeholders hold the figures' planned sizes (5 cm
  each, the teaser 6 cm). A 16:9 teaser at the full text width is about
  10 cm tall, 4 cm more than its placeholder: step 4 measures the report
  and a crop is made only if the count needs it (Decisions, Q3).

## Validation

At every step: `python3 tools/workflow/ci.py` (the `rust`, `tex` and,
from step 1, `figures` jobs), `make -C tex check-shard
SHARD=procedural-landscape/long` and `…/short`, `make -C tex
arxiv-smoke/report`, and `make -C tex all-shards`. The step's tests are
listed with it. The owner reads the rebuilt report PDF and the long
form's PDF.

## Implementation steps

Steps 2–5 each need step 1 and are otherwise independent; each replaces
its figure in both forms.

- [x] **1. Tooling and the octaves figure.** (#23) `src/figures.rs` and
  `--figures` (with `--out`, `--check`), `terrain::profile_height`, the
  manifest, the `figures` CI job; `dreamfly-local.sty` (pgfplots, the
  vocabulary's styles, `\Description`'s fallback),
  `texlive-packages-project.txt`; `octaves.tex`, its data, and the
  figure in `long.tex` and `short.tex`; `AGENTS.md` ("Conventions": the
  `tex/figures/` exception), `crates/dreamfly/AGENTS.md` (Running,
  Output), `architecture.md`. *Done:* the octaves placeholders are gone;
  the job passes and fails on a deliberately stale data file. *Check:*
  `ci.py`, `arxiv-smoke/report`. *Owner reads:* the report PDF (the
  octaves figure) and the long form's.
- [x] **2. The height-field march figure.** (#24) `scene_compute` moved from
  `scene.rs`'s tests into library code (`src/compute.rs`) used by tests
  and `--figures`; the traced march entry point and its agreement test;
  the ray chosen; `heightfield-march.tex`. *Done:* placeholders gone;
  agreement test bit for bit. *Check:* `ci.py`, `arxiv-smoke/report`.
  *Owner reads:* the report PDF (the figure; its caption if it changed).
- [x] **3. The forest figure.** (#25) The forest compute entry point, the row
  and the sample point, the tangency test; `forest.tex` with its plan
  inset. *Check:* `ci.py`, `arxiv-smoke/report`. *Owner reads:* the
  report PDF.
- [x] **4. The teaser and the long form's frame.** (#26) `--figures teaser` at
  the `valley` pose `1200,-900,200` (Decisions, Q3), with provenance;
  both forms' captions checked against the frame;
  `\includegraphics` in `main.tex` and `long.tex`; the Known open item
  in `tex/WORKFLOW-project.md` (decided by the acceptance: §4) written
  there as the project's rule; the report's length measured. *Check:* `ci.py`,
  `arxiv-smoke/report` (the PNG copied into the bundle). *Owner reads:*
  the report PDF's first page and the long form's frame.
- [ ] **5. The frame-time figure, and close-out.** `--figures frametime
  [--measure]`; the headless rounds on the M1 Max and the owner's
  windowed run; `frametime.tex`; the numbers in `long.tex` and
  `short.tex` updated to the re-measured ones (Decisions, Q4); the Outcome
  filled in, this proposal Implemented, the writing proposal's Changes
  noted. *Done:* `check-doc DOC=report` lists no placeholder; the report
  under 8 pages without citations. *Check:* `ci.py`,
  `arxiv-smoke/report`, `make -C tex check STRICT=1` reported (issue
  48's box may remain). *Owner reads:* the report PDF, and the frame-time
  table in the Step note.

## Outcome

<!-- Filled in by the last step. -->

## Step notes

<!-- One dated entry per step. -->

**Step 1, 2026-12-14 (#23): tooling and the octaves figure.**

- *The line:* `x = 0`, `z` from 0 to 4000 m: the start pose `0,0,0`
  along its heading, +z, sampled every 1 m (4001 samples). It is in
  `manifest.json` (`line`).
- *The tolerance:* the drawn line is within 0.05 pt of the 1 m samples,
  measured vertically (at least the perpendicular distance, and
  independent of the figure's width, so it holds in the sigconf column
  and the long form's article width alike). Each panel is 28 pt tall over
  a shared 200–2100 m range (the profiles' extremes rounded out to
  100 m), so 0.05 pt is 3.39 m. Douglas–Peucker on that distance keeps
  19 to 218 vertices per curve (218 for 11 octaves undamped). The data
  file sets `\dfOctavesPanelHeight`, `\dfOctavesYmin` and `\dfOctavesYmax`,
  and the drawing uses them, so the drawing cannot change the scale the
  tolerance assumes.
- *No vertical exaggeration:* the panels are compressed vertically, not
  exaggerated; the axes are labelled in meters. The axis is
  `\linewidth-14.5mm` wide: in the report's sigconf column (241.1 pt)
  that is 199.9 pt for 4 km across, against 28 pt for 1.9 km up, so
  about 3.4 times; in the long form's article build (345 pt) it is
  303.7 pt, about 5.2 times. The captions are unchanged (Decisions,
  2026-12-14, step 1's gate).
- *Heights* are written in Rust's shortest form that reads back as the
  same `f32`, so each plotted vertex is an exact value of
  `profile_height` (`octaves_data_file_holds_the_vertices`); the damped
  ones equal `terrain::height` bit for bit.
- *How the check compares:* `--figures --check tex/figures` regenerates
  into `build/figures/` and compares each file with the committed one:
  data computed on the CPU (the octaves data, `manifest.json`) byte for
  byte; GPU data (from step 2) word by word, each number within 1 mm
  (`Compare::Numbers`, unit-tested, unused until then). With the first
  data byte changed it failed (`octaves-data.tex: differs from line 12`)
  and passed again once restored.
- *Left to later steps:* the manifest is written whole from the tool's
  own entries; step 4's rendered entry (commit, date, adapter) must be
  kept across reruns, which means reading the manifest back, and the
  stale warning for rendered and measured figures (§4, §7) comes with
  the first such figure, since there is none to check yet.
- *Drawing:* the legend sits above the top panel (inside it, it crossed
  the 1-octave undamped curve). No managed file was edited; issue 52
  (no lint of `tex/figures/*.tex`) was logged, and `chktex` run by hand
  on `octaves.tex` reports nothing.

**Step 2, 2026-12-14 (#24): the height-field march figure.**

- *The traced copy:* `traced_march` (`src/figures/march.rs`) is `march`'s
  loop, appended to the scene shader with an entry point that runs it and
  then `march` on the same ray, with `FEATURE_TREES` and the cone
  pre-pass off (from `NEAR`). `traced_march_agrees_with_march` requires
  the same hit, `march_steps` and `march_octaves`, bit for bit, and every
  point at 11 octaves. *A rounding fix:* with the two refinement points
  written to the buffer inside the copy's refinement loop, the copy's hit
  differed from `march`'s by 1 to 21 ulps (same steps and octaves) on 231
  of the 1,010 rays that cross in the grid below, 23%: the stores changed
  how the GPU's compiler rounded the loop's arithmetic. The copy now keeps
  each refinement point's `t` in a private array and the entry point
  records them once the march returns, recomputing the point and its
  height with `march`'s own operations; then all 414,720 rays agree bit
  for bit.
- *The survey and the ray:* rays through the image's center column, every
  row of its lower half (360.5 to 719.5). At the named poses (start,
  ridge, peaks, valley; 1,440 rays) none crosses the terrain: every one
  stops within the hit tolerance. Over a grid of 12 × 12 positions 700 m
  apart × 8 headings (414,720 rays), 1,010 cross (0.24%; 699 within
  500 m) and 64 meet the rule (hit within 500 m, 11 octaves at every point,
  no rejected relaxed step, a crossing). The owner chose a pose of the
  figure's own, `-2100,-1400,225` (Decisions, 2026-12-14), in the
  manifest and not in the tests. Its candidate rows are 560.5 to 623.5;
  25 meet the rule (560.5, 565.5–568.5, 573.5–575.5, 579.5, 580.5, 584.5,
  585.5, 589.5, 592.5, 595.5, 597.5, 600.5, 601.5, 603.5, 607.5, 612.5,
  613.5, 615.5, 617.5, 618.5). Row 600.5 is drawn: 27.97° down, the hit at
  465.8 m. Its steps (along the ray) first grow, 30.8, 35.7 and 41.6 m up
  to 44.6 m, then shrink to 6.3 m as it skims a slope, grow again to
  17.0 m, and the last, 16.1 m, lands 15.6 m below the terrain. The generator asserts
  the rule for that row and fails, naming the candidates, if it no longer
  holds. `cargo test --release survey_rows -- --ignored --nocapture`
  repeats the survey.
- *The samples:* 24 samples (the first from `NEAR`, 23 reached by relaxed
  steps), no rejected relaxed step, then the two refinement points. The
  terrain under the ray, `terrain::height(·, 11)` every 0.25 m along its
  ground track, is simplified to within 5 cm; a test checks that each
  sample's terrain is that function's within 1 cm and that its ball is
  `0.35 dy`. The ground track is computed on the CPU alone, from the
  pose: the camera's position from `Camera::at` (which the GPU's
  `u.cam_pos` is, exactly) along the heading's `(sin, cos)`, since the
  ray through the center column lies in the heading's vertical plane;
  the test checks it against the GPU's sample points within 1 cm. So the
  profile's heights depend on no GPU number and are compared exactly.
  (Its extent, `\dfMarchXmax`, is the hit's distance plus 8%, rounded
  up to 10 m: a GPU number, which could change the profile only by
  crossing a 10 m boundary, and then fails the check on its own line.)
- *Drawn:* at 1:1 (`axis equal image`). The crossing is a few meters
  across, under a point at this scale, so an inset magnifies it, still at
  1:1, with its window marked in the main plot; the ray goes on past the
  hit, as a plain line, to the first sample below. In the inset the ray
  has no arrowhead, which hid the second refinement point. Both axes are
  drawn on top of the terrain's fill (`axis on top`), so the inset's
  frame shows on every side. Ticks are every 100 m at both widths and the
  axis is `\linewidth` less 13 mm: with pgfplots' own ticks, the long
  form's article build labelled 450 at the right end and the figure ran
  12.4 pt past the text width; neither log now has an overfull box from
  it. The description gains "magnified in an inset", both captions
  "over-relaxed".
- *How the data file is compared:* line by line (`Compare::PerLine`).
  The comments, the table headers, the terrain profile, the camera's
  height (`Camera::at`), `\dfMarchYmin` (from the profile) and the
  pitch in the header (computed on the CPU from the camera's basis) are
  compared exactly, byte for byte. The GPU's numbers (the samples, the
  secant's ends, the refinement points, the hit, the first sample below,
  and the drawn range and inset window rounded out from them) are
  written to the millimeter and compared within 1 mm (plus a hair, for
  two roundings a millimeter apart), numbers inside a word such as
  `\def\dfMarchHitS{411.403}` included. Checked by hand: a terrain
  height moved by 0.9 mm fails (`line 26 differs`), so does the camera's
  height moved by 0.9 mm (`line 16 differs`) and one space added to a
  comment (`line 2 differs`); the hit moved by 0.9 mm passes, by 3 mm it
  fails. Before the review's fix, the whole file was compared within
  1 mm, CPU data and comments included.
- *Review fixes from step 1:* `--out` equal to `--check` is refused (the
  check would compare the files with themselves), however the two paths
  are written (`./tex/figures`, a trailing slash, an absolute path: both
  are resolved before they are compared); the `figures` job's
  paths gain `^Cargo\.toml$`; the root `AGENTS.md` "Layout" lists
  `tex/figures/` and `tex/texlive-packages-project.txt`.
- *chktex:* run by hand (issue 52), it follows `\input` into the data
  files and found `}\dfMarchTerrain` (and step 1's `}\dfOctaves…`) ending
  a line, warning 1; the generators now end those lines with `%`, so the
  octaves data changed by that character on its 8 table lines. `chktex` reports nothing on
  `heightfield-march.tex` or `octaves.tex`. No managed file was edited.

**Step 3, 2026-12-14 (#25): the forest figure.**

- *The entry point:* `forest_main` (`src/figures/forest.rs`), appended to
  the scene shader and run by `compute::scene_compute`. Each tree is
  `tree_at` evaluated at its own foot (the forest line's term and the
  clearing noise there, no fade; a first call finds the foot, which does
  not depend on them), the terrain is `terrain_height` at 11 octaves, and
  at the sample point it runs `forest_sdf` and `tree_skip` as `scene_ball`
  does near the camera, and `tree_at` for the 2×2 cells `forest_sdf`
  reads, as it calls it. Nothing in `scene.wgsl` changed.
- *The row:* cells (0,−10) to (7,−10) along +x, center line z = −95 m,
  95 m behind the start pose, in the full-density forest around it.
  `survey_forest` (`cargo test --release survey_forest -- --ignored
  --nocapture`) maps 160 × 160 cells around the start and lists the rows
  of eight cells along x or z where every foot is at full density (the
  forest line's term 1, the clearing noise at least 0.15 above where
  clearings begin to thin it): 6,635 rows; this is the flattest, the
  terrain at its feet spanning 1.02 m. At full density `tree_at` gives a
  tree the same foot and height wherever it is evaluated, so the drawn
  trees are the ones `forest_sdf` sees at the sample point (a test checks
  the two shared cells bit for bit). Heights 16.5 to 22.9 m; feet up to
  1.92 m from the cell's center along the row, 1.83 m across it.
- *The sample point:* beside the tree of cell (6,−10) (foot 66.444,
  −95.453; 19.16 m), 4.80 m from its foot along −x, in the vertical plane
  of its axis (its z is the foot's, bit for bit), 12 m above the terrain:
  `forest_sdf`'s distance 3.150 m, `tree_skip` 5.235 m, nearest tree that
  one, the 2×2 cells from (5,−11). *Why there along the row:* the shader
  measures a point's height above the terrain under it, not above the
  foot (long form §4, "the terrain's frame"), so the circle drawn around
  the point's true altitude is tangent to the triangle drawn on the foot
  only where the terrain at the point is at the foot's height. Along this
  line the terrain rises 0.24 m per meter at the point (the 11th octave),
  so an arbitrary offset would miss tangency by about 0.2 times the
  height difference: at 1 m off, 5 cm. The survey lists, for each tree of
  the flattest rows, where the terrain along the row is back at its
  foot's height; u = −4.80 m is one (the terrain there is 0.9 mm below
  the foot's). `Forest::compute` fails, naming what to change, if a tree
  of the row is no longer at full density, if the point's nearest tree
  is another, or if its distance is not below `tree_skip`.
- *The tangency:* `drawn_circle_is_tangent_to_its_tree` takes the numbers
  as the data file writes them (to the millimeter) and measures the
  distance from the drawn point to the drawn sides of its tree's triangle:
  it is the drawn radius within 0.5 mm (the test's bound is 1 cm), and
  every other drawn tree is outside the circle.
  `the_bound_is_forest_sdfs_distance` checks that the drawn radius is
  `forest_sdf`'s distance, that it equals the least cone distance over
  the four trees read, recomputed on the CPU (within 0.1 mm), and that it
  is below `tree_skip`; `the_figures_trees_are_tree_ats` checks the trees
  (full density, feet within 0.2 of a cell, heights 55–100% of 24 m, the
  shared cells bit for bit, the nearest tree the one placed beside).
- *How the data file is compared:* line by line, as step 2's. The
  comments, table headers, the constants (the row's x range, the canopy's
  24 m, the inset's room and window, the read cells' corner) are compared
  exactly; the GPU's numbers (terrain, feet, heights, the tree table's
  half-widths and tints, the sample point, the bound, the read trees, and
  the drawn y range rounded out from the terrain) within 1 mm. Checked by
  hand: the canopy's 24 m moved by 0.9 mm fails (`line 12 differs`), so
  does the read cells' corner (`line 364 differs`); the bound or a
  terrain height moved by 0.9 mm passes, the bound by 3 mm fails; restored,
  it passes.
- *Drawn:* at 1:1. The trees are drawn as the two sides of their
  triangles: the cones go on into the ground, and a base line at the
  foot's height read as a box floating above the terrain under the
  center line. The canopy band's lower line is the terrain itself, so it
  shows as the terrain's thick line; its upper line is that profile
  raised by 24 m. The plan inset is in the room above the canopy (22 m of
  the elevation's scale), at its own 1:1 scale, z down, so the
  elevation's viewer is at its lower side; feet as small crosses inside
  their base circles. The axis is `\linewidth` less 15 mm: with 13 mm,
  the long form's article build ran 5.1 pt past the text width (the x
  axis ends at a labelled 80). Neither log now has an overfull box from
  it; the report is still 8 pages, references from page 7, as on main
  (the issue-48 box no longer appears: the page breaks moved). The
  description gains "in a plan inset"; the captions are unchanged.
  `chktex` reports nothing on `forest.tex` (issue 52). No managed file
  was edited.

**Step 4, 2026-12-14 (#26): the teaser and the long form's frame.**

- *The render:* `--figures teaser` (`src/figures/teaser.rs`) renders the
  `valley` pose `1200,-900,200` with `screenshot::render`, made
  `pub(crate)` for it and otherwise unchanged (its pixels equal
  `--screenshot --pose 1200,-900,200`'s, decoded and compared): 1280×720,
  every feature, render scale 1, time 0, no panel; camera at
  (1200, 708.4112, −900) m. The PNG (1.37 MB) carries tEXt chunks for the
  commit, pose, camera, size, render scale, features, time and adapter
  (Apple M1 Max, Metal), and no date, so that a rerun gives the same
  bytes; the manifest's entry adds the date and the inputs.
- *The commit:* rendered at `3a82e6b2229cfb5bc048c3d5664b31c3ce702314`,
  the PR's first commit, from a clean tree; the tool refuses while
  `git status --porcelain -- crates Cargo.lock` lists anything (tried
  before that commit: it listed the four changed files and stopped). A
  rerun at that commit on the M1 Max gave a **byte-identical** PNG
  (`cmp`). No later commit of the PR touches a watched file.
- *The manifest read back:* `--figures` takes each rendered entry from the
  committed manifest (`--check`'s directory, else `--out`'s), as it
  stands, between its first line and its closing `    }` (the manifest's
  fixed form; there is no JSON parser in the crate's dependencies, and
  none was added), and writes it unchanged unless the figure is remade.
  `cargo run --release -- --figures --out tex/figures` at the PR's head
  leaves `tex/figures/` unchanged, the teaser's commit, date and adapter
  included; `manifest_keeps_a_rendered_entry` tests the round trip.
- *Staleness:* `--check` does not compare the PNG (a GPU's rounding moves
  pixels). It fails if the PNG is missing or its `Commit` chunk is not
  the manifest's, and warns, exiting 0, when `git diff --name-only
  <commit>` (the working tree against the commit, so uncommitted edits
  count) or untracked files list anything under `crates/dreamfly/shaders/`
  or in `src/scene.rs`, `src/terrain.rs`, `src/camera.rs`,
  `src/screenshot.rs` (pathspecs from the repository's root, `:(top)`). A
  commit not in the repository gives a warning that staleness cannot be
  told. Shown on a scratch branch, since deleted, with a comment appended
  to `scene.wgsl` and committed: `warning: tex/figures/procedural-landscape/teaser.png
  is stale: rendered at 3a82e6b…, and its inputs changed since:
  crates/dreamfly/shaders/scene.wgsl`, the check passing. `ci.py` shows
  only `pass` for the job, so the warning is in `build/ci/figures.log`
  alone (sally_workflow issue 53). Not watched, though the frame depends
  on them: `src/ui.rs` (`DEFAULT_SPEED` sets the camera's height in
  `Camera::at`) and `src/gpu.rs` (the adapter's choice); §4's list was
  kept as accepted.
- *The page count* (as for issue 47): the report is 8 pages with
  references; the text ends on page 8, left column, after 9 lines, and
  the references start there, so 7 pages and 9 lines without citations,
  under 8. On `main` the references began on page 7; the full 16:9
  teaser moved them a page. Not cropped (Decisions, Q3). The frame-time
  figure's placeholder already holds its 5 cm.
- *The captions,* compared with the frame (full sun; a hill of conifer
  forest with bare rock at its top and the trees' shadows on it; forest
  filling the valley to its right; one snow-capped peak at the right
  edge, small snowy peaks in the distance; no low sun, no mountain
  shadow, the forest mid-green, not dark). Both forms, the same words:
  - caption, old: "A frame of the fly-through: snow-capped peaks above
    dark conifer forest in the valleys." New: "A frame of the
    fly-through: a forested hill and valley in full sun, below a
    snow-capped peak." The teaser's vocabulary sentence follows,
    unchanged.
  - description, old: "A frame of the fly-through rendered by the
    application at a fixed pose (its screenshot mode): snow-capped peaks
    in low sunlight, soft mountain shadows, and dark conifer forest
    filling the valley in front of the camera." New: "A frame of the
    fly-through rendered by the application at a fixed pose (its
    screenshot mode), in full sun: in front, a hill covered in conifer
    forest, with bare rock at its top and the trees' shadows on the rock;
    to its right, conifer forest filling the valley; at the right edge, a
    snow-capped peak, and more snowy peaks in the distance."
- *Checks:* no overfull box from the figure in the report's log (none at
  all) or the long form's (its four are in prose elsewhere); only the
  frame-time placeholder is left in `check-doc DOC=report`;
  `arxiv-smoke/report` copies `figures/procedural-landscape/teaser.png`
  into the bundle. No `.tex` file was added under `tex/figures/`, so
  there was nothing for `chktex` by hand (issue 52). The rule is in
  `tex/WORKFLOW-project.md`, "Screenshots"; the Known open items there
  are now none. No managed file was edited.

## Open questions

All six decided by the owner, 2026-12-14 ("Accept all, valley";
Decisions): 1, 2, 4, 5 and 6 as recommended, 3 as `valley`. The options
are kept as they were put.

- [x] **1. The tooling.** (a) Rust writes the data, hand-written
  pgfplots/TikZ files draw it, with `pgf` and `pgfplots` added to
  `texlive-packages-project.txt` (§1); (b) Rust writes whole TikZ
  pictures; (c) Python and matplotlib. *Recommended: (a).*
- [x] **2. Committing generated files.** (a) Commit them under
  `tex/figures/<topic>/` with a manifest and the regeneration check, an
  exception to "generated output goes to `build/`" written in
  `AGENTS.md`; (b) regenerate them into `build/` at every TeX build; (c)
  commit finished PDFs only (§2). *Recommended: (a).*
- [x] **3. The teaser's pose and look** (yours to choose). *Decided: (c), `valley`, full frame (Decisions, Q3).* (a) `ridge`
  `0,-2000,136`: a snowy peak above forest, a hill's shadow; (b) `start`
  `0,0,0`: the forest valley in low, hazy light; (c) `valley`
  `1200,-900,200`: a forested hill in full sun; (d) a new pose you fly
  to. And its shape: the full 16:9 frame (about 10 cm tall at the text
  width), or a crop to a wider band if the report then runs past 7
  pages. *Recommended: (a), full frame, the same image for the long
  form's frame; a crop only if the page count needs it.*
- [x] **4. The frame-time numbers.** (a) Re-measure on the figures'
  build with the procedure of app-mvp.md's step 3b (paired headless
  rounds; a windowed run on your display), and update the numbers in
  `long.tex` and `short.tex` to match; (b) plot the numbers already
  recorded in app-mvp.md's Step notes, from a build before the long
  shadows, beside the later windowed total, and say so in the caption.
  *Recommended: (a): one build for the whole figure, measured by a
  command whose provenance is kept; the text changes you read at step
  5's gate.*
- [x] **5. The march as built, or plain sphere tracing.** (a) Draw the
  march as the code runs it: steps 1.5 times the bound with overlapping
  circles (the long form describes both), its caption gaining "over-relaxed";
  (b) a plain march (steps equal to the bound), which `march` does not
  run, so its trace could not be checked against `march`.
  *Recommended: (a).*
- [x] **6. A stale rendered or measured figure.** When the renderer
  changes after the teaser or the frame-time runs were made: (a) the
  `figures` job warns, and the hand-over says the figure predates the
  change; (b) it fails until they are remade. *Recommended: (a), since
  remaking the teaser needs your eye and the frame time your machine; the
  derived figures fail regardless.*
