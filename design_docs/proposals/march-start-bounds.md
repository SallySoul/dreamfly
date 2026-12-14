# Start distances for the terrain march: a cone pre-pass or a bounding mesh

- **Status:** Implemented (2026-12-13, PR #12; the cone pre-pass chosen by the owner the same day)
- **Author(s):** Russell Bentley (owner); first draft by Claude
- **Created:** 2026-12-13
- **Last updated:** 2026-12-13
- **Related:** [app-mvp.md](app-mvp.md) (step 3a's Step notes, "Where the
  time goes now" and "The levers left", lever 1; its invariant
  "Shadertoy-style rendering"); [cheaper-lattice.md](cheaper-lattice.md)
  (step 3a's first lever, before this one);
  [architecture.md](../architecture.md); the owner's
  question in chat, 2026-12-13: "Is there some way that sending a CPU
  generated coarse mesh could help?"

## Decisions

| Date | Decision | Where it applies |
|---|---|---|
| 2026-12-13 | "Otherwise your suggestions make sense to me!" (owner, at app-mvp step 3a's review, asked: the cheaper lattice, then the cone pre-pass, with reprojection parked; the cone resting on the march's slope assumption; app-mvp.md, Decisions): the approach is **the cone pre-pass**, its soundness resting on the march's slope bound, with the restart fallback kept. It is app-mvp step 3a's second lever, after the texture lattice (PR #13). | Design; Invariants; step 1 |
| 2026-12-13 | "I'm okay breaking the no mesh rule at this point, I think we can have a course CPU mesh and stay in the spirit of using shadertoy style rendering." (owner, at app-mvp step 3a's review): the no-mesh invariant is relaxed in app-mvp.md, so this proposal's own rewording of it is dropped. Asked then whether the bounding mesh, its rebuild on a worker thread, is worth adopting, the coordinator answered no: the cone still removes more (0.66× against 0.72× of the scene pass, in the prototype's interleaved runs), the mesh's CPU system and second terrain bound are not needed, and both together gain a few percent. The mesh's numbers stay here as the answer to the owner's question; its code is not merged (the prototype branch keeps it). The owner may revisit it (app-mvp.md, Step notes, step 3a). | Design, "The owner's question"; Invariants; Alternatives |

## Summary

Each ray of the terrain march spends about half its steps approaching
the terrain from high above it. A pass before the scene pass can give
every pixel a **start distance**, a point on its ray before which there
is provably no terrain, so the march skips most of that approach. Two
ways were built and measured: a **cone pre-pass** at a quarter of the
resolution (one cone per 4×4 pixels), and the owner's suggestion, a
**coarse mesh made on the CPU** that lies above the terrain and is
rasterized. Both work. On the old lattice the cone pre-pass removed more of the
cost (52–62% of the octave evaluations per ray and 34% of the scene pass's
GPU time, against 32–44% and 28% for the mesh) and needs no CPU work. The
owner chose the cone (Decisions); it is built (step 1, on the texture
lattice), and the mesh's numbers stay as the answer to the owner's
question.

## Context and motivation

After step 3a (app-mvp.md, PR #10) the terrain alone takes a scene-pass
GPU p99 of 26.7 ms in `--bench 60 --headless` at 1280×720 on the owner's
M1 Max: under the 33.3 ms budget, not under the proposed headroom target
of 16.7 ms that leaves room for step 3b's trees, soft shadows and sky
(app-mvp.md, Open questions, "Headroom for step 3b"; the owner has since
set it at 14 ms). The march is about
96% of the frame. Its rays take a mean of 31–44 steps (p99 118–134) and
330–475 octave evaluations at the three screenshot poses, and about half
of the steps are more than 12 pixels' height above the terrain: the
approach. Step 3a found no per-ray lever left that removes them (a
coarse envelope of fewer octaves saves little, because the coarse field
is nearly as steep as the full one); only work shared between
neighbouring rays, or between frames, does.

Two sibling investigations take the other levers: a cheaper noise
lattice (cost per evaluation; built first, PR #13: p99 15.4 ms, the
owner's target since being 14 ms; cheaper-lattice.md) and temporal
reprojection (sharing across frames; parked). This one shares work
across **pixels**, within a frame. The prototype below was measured on
the old lattice and poses; step 1 on the texture lattice and its new poses.

Constraints: native Rust + wgpu 30 on Metal (the M1 Max); the march's
geometry depends on the distance along the ray (its level of detail,
`lod_octaves(t)`: 11 octaves within about 600 m, falling to 5.7 at `FAR`,
24 km, with the last octave faded in by its fraction); the march's step
rests on a slope bound (`STEP_FACTOR` 0.35, safe up to slope 2.68, the
99th percentile; the steepest measured slope is 6.15), which no analytic
Lipschitz bound backs, so the march already tunnels through rare thin
ridges (0.005–0.017% of rays, against a test limit of 0.03%).

## Goals

- **Fewer octave evaluations per ray:** at least 30% fewer than step 3a
  at each of the three poses, counting the start pass's own evaluations
  (march test).
- **Measurably faster:** the scene pass's GPU time, start pass included,
  at least 20% lower than without it by paired alternating headless runs;
  and `--bench 60 --headless` scene-pass p99 at or under 14 ms on the
  M1 Max with the texture lattice (app-mvp's headroom target, owner,
  2026-12-13; it replaced the 16.7 ms first proposed here).
- **No new artefacts:** no ray starts past its surface (the march test's
  count "started past the hit" is 0 at every pose), tunnelling no worse
  than 0.03%, and screenshots at the three poses that differ from step
  3a's only by the shading's own sub-pixel noise.

## Non-goals

- Changing the terrain, the march's step or its hit test, or the shading.
- Temporal reuse (the reprojection investigation) and the lattice's cost
  (the cheaper-lattice investigation).
- Trees, shadows and sky (app-mvp step 3b). A start distance for the
  canopy layer or for shadow rays is later work, though the same pass
  could serve them (Open questions).

## Design

### What a start distance must satisfy

The scene shader's march meets the surface `y = H(x, z; o(t))`, where
`o(t) = lod_octaves(t)` is the octave count at the ray's distance `t`:

```text
H(x, z; o) = BASE + AMPLITUDE · Σ_k f_k(o) · a_k(x, z),
a_k = 0.5^k · n_k(p_k) / (1 + |d_k|²),   f_k(o) = clamp(o − k, 0, 1)
```

`a_k`, octave `k`'s damped term, does not depend on `o` (the damping's
`d_k` accumulates every octave's undamped gradient whatever the fade), so
the level of detail only scales each term by `f_k ∈ [0, 1]`. A start
distance `t₀` for a pixel is **sound** when the pixel's ray is above that
surface for every `t < t₀`: then starting at `t₀` gives the same hit as
starting at `NEAR`. The march also keeps a fallback: if its
first sample is already below the terrain, the start was wrong, and it
marches that ray again from `NEAR` (counted as "restarted" by the test).

### The design: a cone pre-pass

A fragment pass at a quarter of the resolution in each axis (320×180 for
the benchmark's 1280×720) writes one start distance per 4×4 block of
pixels into an `R32Float` texture; the scene pass reads its block's value
with `textureLoad` and starts its march there (`fs_cone`, `cone_start`,
`start_distance` in `shaders/scene.wgsl`; `ConePass` in `src/scene.rs`).
The cone pass's bind group 0 holds the uniforms only (it renders to the
texture); the scene pass's group 0 adds the texture at binding 1; both
bind the lattice as group 1. `FEATURE_CONE` (`--disable cone`) compiles
the read out and skips the pass, so one binary measures both. With the
pass, the benchmark's "scene pass" timestamp starts at the cone pass's
start, so the span is the terrain's whole cost.

Each block marches one ray, through the block's center. Every pixel ray
of the block differs from it in direction by at most

```text
δ = 1.01 · 1.5·√2 · 2 tan(fov/2) / rows      (0.0034 at 720 rows, 60°)
```

(the farthest pixel centers are 1.5 pixels off in each axis; on the
image plane at distance 1 a pixel is `2 tan(fov/2)/rows`, and two
direction vectors at least 1 long differ by no more once normalized,
since `|â − b̂| ≤ |a − b| / √(|a||b|)`; 1% margin). So a pixel ray's point
at distance `s` is within `s·δ` of the central ray's point at `s`.

At the central ray's point `p(t)`, a height `dy` above the terrain, the
march's own argument gives a ball of radius `ρ = STEP_FACTOR · dy` that
holds no terrain. A pixel ray's points for `s ∈ [t, t + Δ]` are within
`(t + Δ)δ + Δ` of `p(t)`, so they are inside the ball when

```text
Δ = (ρ − δ t) / (1 + δ).
```

The cone march takes that step, and stops when the ball no longer holds
the cone comfortably (`ρ − δt < ρ/4`), writing the distance it reached:
every block ray is above the terrain up to it. It also stops early when
every block ray is above the terrain's top and rising (`2·FAR`, sky), or
past `FAR`. In practice it stops where `dy ≈ δt / (0.75·0.35)`, about 8
pixels' height above the surface, and each pixel's own march does the
rest.

This is cone tracing (Amanatides 1984) used as a coarse pass that gives
finer passes their start, as the demoscene's "cone marching" does
(Seven/Fulcrum 2012, for distance fields; link not verified).

**Its soundness rests on the same slope bound as the march**, and the
same approximation about the level of detail: the ball at `p(t)` is free
of the surface `H(·; o(t))`, while a pixel ray at `s ≠ t` meets
`H(·; o(s))`, which differs by the fade of the finest octave (at most
`1500 · 0.5^k · |o(t) − o(s)|`; the march itself makes the same
approximation between its steps). Where the slope bound fails, a block's
start can land past a thin ridge or below the terrain; the second case is
caught by the restart, the first is tunnelling, which the march test
counts. Measured on the old lattice (Step notes, "Prototype"): no start
past the reference's hit at any pose, 21 restarts at `ridge` (0.04% of
rays), tunnelling 3 / 2 / 6 rays against step 3a's 3 / 5 / 10; on the
texture lattice (step 1), no start past the hit and no restart, tunnelling
3 / 9 / 7 against 2 / 11 / 9.

### The owner's question: a CPU-generated bounding mesh

The owner asked whether a coarse mesh made on the CPU could help. It
can, and it was built and measured on the prototype branch
(`claude/march-start-bounds-prototype`, old lattice); it is not merged
(Decisions). A mesh whose every point is above the
terrain gives, rasterized from the camera, each pixel the distance to the
mesh along its ray, a sound start distance: until the ray first crosses
the mesh from above, it is above the mesh and so above the terrain.

**The bound.** Per cell (an axis-aligned rectangle of the xz plane) the
CPU computes an upper bound `U` on `H(x, z; o)` over the cell for every
level of detail the march can use, by interval arithmetic over the
height function's own operations (Snyder 1992; `terrain::upper_bound`):

- for octave `k`, the cell's range in that octave's lattice coordinates
  (a rotated, scaled rectangle, enclosed in its bounding box, padded for
  the GPU's `f32` rounding);
- the noise's range there, **exact per lattice cell**: value noise is
  bilinear in the blend weights `(u(tx), u(ty))` and the quintic `u` is
  monotone, so over a sub-rectangle of a lattice cell its extremes are at
  the sub-rectangle's corners; the derivative's range is the product of
  `u'`'s range (it peaks at `t = ½`) and the bilinear factor's;
- the accumulated gradient `d_k`'s range (interval sums of the octaves'
  rotated gradient ranges), hence `|d_k|²`'s and the damping's,
  `[1/(1 + |d|²_max), 1/(1 + |d|²_min)]`, hence the term's range;
- the sum of the terms' upper ends, where octaves `k ≥ K` add
  `max(hi, 0)` because their fade may be anything in `[0, 1]`. `K =
  floor(o(FAR))` (5 at 720 rows and 60°): within `FAR` the octaves below
  `K` are always full. Octave ranges wider than 4 lattice cells take the
  noise's full ranges (`|n| ≤ 1`, `|∂n| ≤ 3.75`).
- a margin of 2 mm + 4·10⁻⁶ · r for the GPU's fast-math rounding (twice
  the CPU-reference test's tolerance).

A vertex's height is the largest `U` of the cells around it. A triangle
lies in one cell, and its points interpolate its three vertices, each at
least that cell's `U`, so **the mesh is above the terrain at every level
of detail, without the slope bound**. `upper_bound_holds` checks this on
17×17 samples in each of 1,200 boxes from 4 m to 2 km, at 5 to 11
octaves.

**The mesh.** A grid of 512×512 rectangular cells centered on the camera,
cells growing geometrically in each axis (a separable warp: 4 m cells at
the center, 24.3 km to each side, so a cell is about 14 pixels wide
wherever it is seen from near the center), in the spirit of geometry
clipmaps (Losasso and Hoppe 2004) but one watertight grid, so no seams
between rings. It is valid wherever it covers, whatever the camera does:
it only has to cover every point a ray reaches within `FAR`, so it is
rebuilt around the camera once the camera is 250 m from its center (every
3 s at 80 m/s). One rebuild is 262,144 interval bounds: 31 ms on the CPU
over all cores (load average about 45; Performance).

**The pass.** The mesh is drawn with depth testing into an `R32Float`
target and a 32-bit depth buffer; the fragment shader writes the distance
from the camera to the interpolated point, as color (less a margin of
`2·10⁻³·t + 1 m` for the rasterizer's sub-pixel rounding along grazing
rays) and as linear depth (`t / 100 km`: millimeter ordering). A back face
nearest means the ray starts under the mesh: start at `NEAR`. A pixel no
mesh covers sees no terrain within `FAR` when the camera is above the
mesh (a uniform, `mesh_above`, set by the CPU when the camera is at least
0.5 m above every vertex within 2 m, so the near plane, 0.25 m, clips
nothing), and is marched from `NEAR` otherwise.

**Why it does less than the cone.** The bound is loose by about the
cell's width (`upper_bound_holds`: above the highest sample by a median
of 11 m over 4 m cells, 105 m over 64 m cells, 314 m over 256 m cells),
mostly because interval arithmetic loses the damping wherever the
gradient's range contains zero, and because octaves finer than the cell
contribute their whole positive amplitude. With 14-pixel cells that is,
as an estimate (not measured per ray), some 15–40 pixels' height above
the terrain where rays start, against the cone's 8 (derived above). The march's remaining steps grow only with the logarithm of that
height (each step removes a fixed fraction of it), which is why even this
loose bound removes a third of the cost; but the cone removes more, and
costs less to own.

### Invariants

- **The march's result does not depend on the start pass**, except where
  the start is unsound: a sound start gives the same hit as `NEAR`. The
  march test counts starts past the reference's hit (must be 0, asserted)
  and restarts; the crate's `AGENTS.md` adds this invariant.
- The scene shader, cone pass and march test read the same `cone_start`
  and `cone_delta`; the WGSL and Rust `CONE_BLOCK` agree
  (`cone_block_matches_the_shader`).
- **app-mvp's invariants** are kept: the cone pre-pass is another
  full-screen fragment pass. (The mesh would have needed "No mesh
  geometry" relaxed; the owner has since relaxed it in app-mvp.md, to
  "Shadertoy-style rendering", which allows a coarse CPU-generated mesh,
  so the rewording proposed here is dropped; Decisions.)

## Alternatives considered

| Option | Pros | Cons | Why not chosen |
|---|---|---|---|
| **Bounding mesh from the CPU** (the owner's question; built) | Sound without the slope bound; no march in the pre-pass; the CPU already has `terrain::h` | 32–44% fewer octaves, against the cone's 52–62%; a 31 ms CPU rebuild every 3 s (a worker thread, a GPU upload); a second terrain function (`upper_bound`) that must track every change to the height | Less gain for more to own, even on a worker thread (Decisions); kept as the answer, measured |
| **Cone pre-pass at ¼ resolution** (built) | Largest gain; one small shader function and a pass; no CPU work; keeps the invariants | Rests on the march's slope bound (as the march does) | **Chosen** |
| Both: the cone starting from the mesh's distance | The cone's own approach (about a sixth of the remaining cost) shrinks | All of the mesh's costs, for a few percent | Not worth the mesh |
| A hierarchy of cone passes (1/16, then 1/4) | The ¼ pass's approach shrinks | Another pass; the ¼ pass is already 15–20% of the octaves | Later, if measured worth it |
| A min/max mip pyramid of the height field (a texture, as in maximum mipmaps for height-field tracing) | A tight, cheap bound per texel | The terrain is procedural and unbounded: a texture to fill and scroll around the camera, at what resolution; a new Rust–WGSL boundary | Much more machinery than the cone |
| Interval-arithmetic bound evaluated on the GPU per tile | Sound, no CPU | As loose as the mesh's bound; a costly evaluation per tile | Same gain as the mesh |

## Performance and scaling considerations

The start pass costs, per frame, one cone march for each 16 pixels
(14,400 rays at 1280×720), about 26–37 octave evaluations per pixel
spread over the block (march test), against 132–162 left in the pixels'
own marches. A ¼-resolution `R32Float` texture is 230 KB. The cone pass
scales with the pixel count like the scene pass; a larger block (8×8)
halves the pre-pass but doubles `δ`, so rays start higher.

The mesh costs 524,288 triangles rasterized a frame (cheap next to the
march; see the measured span below) and the CPU rebuild: 31 ms for
262,144 cells over all cores on the loaded machine. The prototype
rebuilds on the render thread, a 31 ms hitch every 3 s in the window;
built for real it would run on a worker thread and swap the vertex
buffer when ready, which is safe because any mesh that covers the view is
valid.

**Measured on the old lattice** (Step notes, "Prototype"): the scene pass's GPU time, start
pass included, is 0.66–0.71 of step 3a's with the cone and 0.71–0.76 with
the mesh (paired per frame, four runs; 0.660 and 0.717 in the quiet one),
and `--bench 60 --headless` gave the cone a p99 of 19.4 ms (mean 12.8):
from step 3a's 26.7 ms, near the 16.7 ms target but not under it alone. The time saved is smaller than
the octaves saved (−34% against −52 to −62% for the cone): a ray's cost
is not only its octaves (the hit, the shading, about 0.6 ms of the frame,
and SIMD divergence stay), and the cone pass itself costs about 2.85 ms, in
proportion to its share of the octaves (16–19%). The mesh pass costs about
0.12 ms. Levers left on the cone pass: over-relaxing its march (Keinert et
al. 2014, as the main march does), or a coarser level under it.

**On the texture lattice** (step 1): 0.68× the scene pass of the build
without it (six paired rounds, 0.668–0.705), and `--bench 60 --headless`
scene-pass p99 **9.89 ms** (mean 6.87) against 14.95 ms (mean 10.24)
without it in the same session: under app-mvp's 14 ms target.

## Validation

- `python3 tools/workflow/ci.py` (the `rust` job: fmt, clippy, tests,
  `check_sources.py`).
- **March test**, `cargo test --release the_march_matches -- --nocapture`:
  per mode and pose, steps and octave evaluations per ray (the start
  pass's included), tunnelled and short rays against the fine reference
  march, starts past the reference's hit (must be 0), restarts.
  Tunnelling under 0.03% at every pose.
- **The bound** (mesh only): `upper_bound_holds`.
- **Frame time:** `cargo run --release -- --bench 60 --headless` (the
  scene-pass span starts at the cone pass's beginning), and alternating
  short headless runs against the build without it (main before this step,
  or `--disable cone`), compared by the paired ratio of their mean
  scene-pass time (the crate's `AGENTS.md`, "Measuring performance").
- **The look:** `cargo run --release -- --screenshot
  build/shots/cone/<pose>.png --pose X,Z,H` at the three poses (start
  `0,0,0`, ridge `" 0,-2000,136"`, peaks `3500,-5750,131`), against the
  same from the build before it.

## Implementation steps

- [x] **1. The cone pre-pass** (PR #12). From the prototype branch
  (`claude/march-start-bounds-prototype`), rebased onto the texture
  lattice: the cone pass only (the mesh, `upper_bound` and its test
  dropped); `--disable cone` as the feature toggle (for A/B runs and the
  report's figure) instead of a `--start` option; the march test run with
  and without it, asserting no start past the hit; `architecture.md`,
  the crate's `AGENTS.md` and app-mvp's Design ("Frame", its pass list)
  and step 3a's Step notes updated. *Check:* `ci.py`; the march test's
  numbers; `--bench 60 --headless` before and after. *Owner reads:* the
  percentiles and the screenshots.

## Outcome

- **Fewer octave evaluations per ray** (at least 30%): met, −51% / −53%
  / −67% at start / ridge / peaks on the texture lattice, the pre-pass's
  own included (413 / 388 / 360 → 203 / 182 / 118).
- **Measurably faster** (at least 20%; p99 ≤ 14 ms): met, 0.68× the
  scene pass paired; `--bench 60 --headless` p99 9.89 ms (load average
  29 at the start, 23 at the end), against 14.95 ms without it.
- **No new artefacts:** met. No ray started past its surface at any
  pose, none restarted, tunnelling 3 / 9 / 7 rays of 57,600 (0.016% at
  worst) against 2 / 11 / 9 without it; the screenshots differ from
  main's only in scattered single pixels (Step notes, step 1).

## Step notes

- **Prototype** (2026-12-13, branch
  `claude/march-start-bounds-prototype`, not for merging: it adds the
  mesh before the owner has decided on "No mesh geometry"; `ci.py`
  passes on it). Both producers behind
  `DREAMFLY_START=none|mesh|cone` (`src/start.rs`), the scene shader
  reading a start texture (`start_distance`), the march taking a start
  distance with the restart fallback, and the march test run for all
  three modes through the real start pass.
  - **March test** (57,600 rays per pose; start / ridge / peaks):

    | Mode | Steps per ray (mean) | Octaves per ray, march + start pass | vs none | Tunnelled | Started past hit | Restarted |
    |---|---|---|---|---|---|---|
    | none (step 3a) | 30.9 / 44.4 / 44.4 | 332 / 458 / 474 | | 3 / 5 / 10 | 0 | 0 |
    | mesh, 512² cells | 21.1 / 26.3 / 24.6 | 226 / 272 / 264 | −32% / −41% / −44% | 3 / 3 / 9 | 0 / 0 / 0 | 0 / 0 / 0 |
    | cone, 4×4 blocks | 12.4 / 13.5 / 15.2 | 132+26 / 138+36 / 162+37 | −52% / −62% / −58% | 3 / 2 / 6 | 0 / 0 / 0 | 0 / 21 / 0 |

  - **GPU time, how measured.** Two sibling sessions were running
    their own headless benchmarks on the same GPU, and the load average
    ran from 11 to 69: alternating separate 10 s runs (6 rounds, as step
    3a did) gave paired ratios from 0.36 to 1.11 (no-start runs of 59–114
    ms mean, against 19 ms in step 3a), useless. So `DREAMFLY_START=ab
    --bench 20 --headless` renders each frame of the scripted flight with
    all six configurations below **in rotation in one process**, each
    pass waited for and timed alone, so contention falls on every mode
    alike, and compares them frame by frame. Three runs, under a lock
    file shared with the sibling sessions (`lockf`; the notes folder's
    `gpu-bench-lock.md`). Scene-pass span (start pass included), mean /
    p50 in ms, and the median per-frame ratio to `none`:

    | Run (load) | none | mesh | cone | mesh/none | cone/none | start pass alone: mesh / cone (p50, terrain off) |
    |---|---|---|---|---|---|---|
    | 1 (23) | 45.4 / 40.7 | 37.7 / 33.2 | 37.2 / 31.8 | 0.764 | 0.708 | 1.46 / 6.15 |
    | 2 (13) | 31.2 / 26.8 | 24.9 / 19.5 | 22.8 / 17.4 | 0.754 | 0.686 | 0.21 / 3.43 |
    | 3 (12–69) | 25.9 / 23.9 | 18.7 / 16.5 | 17.5 / 15.4 | 0.707 | 0.660 | 0.21 / 3.07 |
    | 4 (6–13, quiet) | 23.0 / 22.5 | 16.5 / 16.2 | 15.1 / 14.7 | 0.717 | 0.660 | 0.20 / 2.81 |

    In run 4 a frame without the terrain took 0.08 ms at every
    percentile (p99 0.12), as in step 3a: the GPU was ours. The start
    passes alone, less that: the mesh 0.12 ms, the cone 2.85 ms (p99
    3.6). Rotation runs each pass alone and waits, so its absolute times
    run higher than `--bench`'s; the ratios are the result.
  - **60 s headless** (`--bench 60 --headless`, one run per mode, under
    the lock), scene-pass span in ms, mean / p50 / p90 / p99 / max:

    | Mode | Set 1 (load 3–24) | Set 2 (load 3–29) |
    |---|---|---|
    | none | 31.9 / 30.0 / 47.1 / 57.8 / 71.0 | 21.3 / 20.1 / 27.4 / 54.0 / 67.8 |
    | mesh | 25.7 / 25.3 / 41.5 / 60.1 / 85.4 | 14.0 / 13.1 / 18.0 / 25.3 / 31.5 |
    | cone | 27.1 / 27.1 / 36.5 / 48.3 / 59.3 | **12.8 / 12.5 / 16.2 / 19.4 / 25.3** |

    Step 3a's `none` on a quiet machine: 19.0 / 19.2 / – / 26.7 / 31.1.
    Set 1 was contended throughout; in set 2 `none`'s p99 (54.0) caught
    load that started during its run (the load average went from 2.6 to
    25 by the next run). Scaling step 3a's quiet p99 by the rotation's
    ratio gives about **17.6 ms for the cone** and 19.1 ms for the mesh:
    near the proposed 16.7 ms target, not under it; set 2's cone p99,
    19.4 ms, agrees. To be re-measured by the owner on a quiet machine.
  - **Mesh rebuilds:** 31 ms of CPU per rebuild (262,144 cells over all
    cores, loaded machine), every 250 m of flight.
  - **Screenshots** (`build/shots/{none,mesh,cone}/`, not committed):
    the three modes look the same; per pose the mean difference from
    `none` is 0.24–0.88 levels of 255, in fine far detail only (the
    shading's sub-pixel noise, as step 3a found for its own changes).
  - **Not done in the prototype:** the mesh's rebuild on a worker
    thread; a `--start` option (an environment variable instead); the
    window was not opened with either mode (headless only).

- **Step 1 / the cone pre-pass** (2026-12-13, PR #12; the prototype's
  cone, rebased onto the texture lattice of PR #13, `a8abfaf`).
  - **Code.** `ConePass` in `scene.rs` (pipeline `fs_cone`, its
    `R32Float` texture at `cone_size`, recreated on resize, its group 0
    the uniforms only); the scene pass's group 0 gains the texture at
    binding 1 (a 1×1 placeholder when the pass is off);
    `FEATURE_CONE`/`Features::cone`; `march` takes `t_start` and keeps the
    restart; `terrain_compute_pipeline` takes any binding types and the
    override constants, so the march test binds the real cone texture.
    The prototype's `start.rs`, the mesh shader and `upper_bound` are not
    brought over.
  - **March test** (57,600 rays per pose; start / ridge / peaks; octaves
    per ray, march + cone pass):

    | | Steps (mean) | Octaves per ray | Tunnelled | Short | Started past hit | Restarted |
    |---|---|---|---|---|---|---|
    | without (main) | 38.3 / 36.4 / 35.4 | 413 / 388 / 360 | 2 / 11 / 9 | 10 / 10 / 0 | 0 | 0 |
    | cone | 15.9 / 14.3 / 8.9 | 171+32 / 152+30 / 89+29 = 203 / 182 / 118 | 3 / 9 / 7 | 2 / 2 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |

  - **Paired A/B** against main (`a8abfaf`, built separately), six
    alternating rounds of `--bench 6 --headless` under the shared GPU lock
    (load average 44 falling to 36: CPU load from sibling sessions; the
    GPU numbers were steady), mean scene pass: main 13.25–13.60 ms, cone
    9.07–9.39 ms; per-round ratio median **0.682** (0.668–0.705).
  - **60 s headless**, scene pass mean / p50 / p90 / p99 / max (ms):
    main 10.24 / 10.39 / 13.36 / 14.95 / 16.53 (load average 36, then 29);
    **cone 6.87 / 6.51 / 8.93 / 9.89 / 10.82** (load average 29, then 23).
    CSVs in `build/bench/60-{old,new}.csv` (local).
  - **Screenshots** (`build/shots/{main,cone}/`, local; diff images
    `build/shots/cone/*-diff.png`): mean difference 0.26 / 0.47 / 0.45
    levels of 255; 0.13–0.28% of pixels differ by more than 32 levels,
    97–98% of them with at most one differing neighbour, no 16-pixel tile
    over 7%: single-pixel speckle on far, fine detail, where a march from
    another start lands on a neighbouring sub-pixel hit. No structure
    moved.
  - Not done: the windowed `--bench 60` (it needs the owner's display).

## Open questions

- [x] **The approach: cone pre-pass or the bounding mesh?** Answered:
  the cone pre-pass (owner, 2026-12-13; Decisions).
- [x] **If the mesh: may "No mesh geometry" change?** Answered: the owner
  relaxed it in app-mvp.md (2026-12-13); the mesh is still not adopted,
  and this proposal's rewording is dropped (Decisions).
- [x] **The cone's soundness rests on the march's slope bound.**
  Answered: accepted, with the restart fallback kept (owner, 2026-12-13;
  Decisions).
- [x] **Later:** the same start texture could start step 3b's canopy and
  shadow rays; a second, coarser cone level. Worth a step when 3b is
  measured? *Step 3b (app-mvp.md, Step notes):* the canopy, yes, and
  done there: the forest is a height field on the terrain, and the cone
  pass's ball is now the scene's (the terrain's, or the trees' distance
  where less), so a block's rays start near the treetops; the march test
  still counts no ray started past its surface. Shadow rays, no: they
  start at surface points towards the sun, and the camera's cones do not
  hold them. The coarser cone level is not tried. Answered here, from
  app-mvp.md's Step notes, step 3b (PR #15); the coarser level stays
  untried, in Alternatives.
