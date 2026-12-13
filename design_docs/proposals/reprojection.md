# Temporal reprojection: the previous frame's depth as each ray's start

- **Status:** Proposed (2026-12-13)
- **Author(s):** Russell Bentley (owner); first draft by Claude
- **Created:** 2026-12-13
- **Last updated:** 2026-12-13
- **Related:** [app-mvp.md](app-mvp.md) (Alternatives, "Temporal
  reprojection"; Step notes, step 3a, "The levers left", lever 3; Open
  questions, "Headroom for step 3b"); [architecture.md](../architecture.md);
  the reference shader that uses reprojection,
  [prompts/example_2/NOTES.md](../../prompts/example_2/NOTES.md) (read for
  *which* technique it uses only: its code may not be copied, app-mvp.md,
  "Licensing"). Sibling levers investigated at the same time, out of this
  proposal's scope: a coarse cone or mesh pre-pass for the start distance,
  and a cheaper noise lattice.

## Decisions

| Date | Decision | Where it applies |
|---|---|---|

## Summary

Each ray of the scene pass starts not at the camera but just short of the
surface the previous frame saw along it, found by reprojecting the
previous frame's hit distances. The camera moves 2.7 m a frame at top
speed, so most of each ray's long approach from above the terrain is
known to be empty already. A prototype (on this proposal's branch, behind
`--disable reprojection`) cuts the march's steps per ray to 58–62% and
the scene pass's GPU time to **0.75–0.78× in mean and 0.83–0.85× at the
99th percentile** of the same build without it, with a measured cost in
the look (rare pinholes, up to eight frames each). That is not enough
alone for the proposed 16.7 ms headroom target (26.7 ms × 0.84 ≈ 22 ms);
it combines with the sibling levers. Colour reprojection (a checkerboard
reusing history) could save more (up to 0.60× measured, before its
resolve pass) but costs a new pass pair and ghosting; not recommended
now.

## Context and motivation

After step 3a the terrain's scene pass takes 19.0 ms mean, 26.7 ms at the
99th percentile, headless at 1280×720 on the owner's M1 Max; the proposed
headroom target for step 3b is a p99 of 16.7 ms (app-mvp.md, Open
questions; not decided). The march is about 96% of the pass. About half of
a ray's steps are its approach, more than 12 pixels' height above the
terrain; rays are marched alone, so only sharing work between pixels or
between frames removes much more (app-mvp.md, Step notes, step 3a).

The camera flies at up to 80 m/s and turns at most 0.5 rad/s; at 30 fps
it moves 2.7 m and turns 1° a frame. Consecutive frames see nearly the
same surfaces. Example 2 ("Rainforest", iq) reprojects its previous frame
to smooth the render; dreamfly may not copy its code, so this proposal
works from published descriptions:

- **Reusing the previous frame's ray hits as the next frame's starts:**
  Yagel and Shi, "Accelerating Volume Animation by Space-Leaping" (IEEE
  Visualization 1993, `https://doi.org/10.1109/VISUAL.1993.398852`): a
  per-pixel buffer of the first non-empty voxel's coordinates is
  transformed into the new view and starts each ray (forward
  projection). Read through secondary sources (a TU Wien thesis and
  course notes); the IEEE text is closed. Adelson and Hodges,
  "Generating Exact Ray-Traced Animation Frames by Reprojection" (IEEE
  CG&A 1995, `https://doi.org/10.1109/38.376612`), do the same for ray
  tracing, then verify each reprojected hit. de Groot and Wyvill,
  "Rayskip" (GRAPHITE 2005, `https://doi.org/10.1145/1101389.1101395`),
  start rays at the previous frame's distance on animated implicit
  surfaces (19–55% saved, per a search excerpt; full text not read).
- **Backward reprojection:** Nehab et al., "Accelerating Real-Time
  Shading with Reverse Reprojection Caching" (Graphics Hardware 2007,
  `https://doi.org/10.2312/EGGH/EGGH07/025-036`), and the survey by
  Scherzer et al., "Temporal Coherence Methods in Real-Time Rendering"
  (CGF 2012, `https://doi.org/10.1111/j.1467-8659.2012.03075.x`).
  Finding the previous pixel without the current depth, by fixed-point
  iteration: Bowles et al., "Iterative Image Warping" (CGF 2012,
  `https://doi.org/10.1111/j.1467-8659.2012.03002.x`; metadata checked,
  the method from memory, to check in the reference list).
- **Colour reprojection:** Karis, "High Quality Temporal Supersampling"
  (SIGGRAPH 2014 course, `https://advances.realtimerendering.com/s2014/`);
  Yang, Liu and Salvi, "A Survey of Temporal Antialiasing Techniques"
  (CGF 2020, `https://doi.org/10.1111/cgf.14018`); checkerboard
  rendering, El Mansouri, "Rendering Rainbow Six Siege" (GDC 2016,
  `https://gdcvault.com/play/1022990`) and Wihlidal, "4K Checkerboard in
  Battlefield 1 and Mass Effect Andromeda" (GDC 2017,
  `https://gdcvault.com/play/1024243`).

No peer-reviewed source was found that starts sphere tracing of a
distance field or a height field from the previous frame's depth with a
conservative margin; a blog post (jedjoud10, "Ray-Marching and Temporal
Depth Reprojection", `https://jedjoud10.github.io/blog/depth-reproj/`,
read through search excerpts) describes the idea. The free-space check
and the refresh below are ours, as far as this search found.

## Goals

- **Frame time:** the scene pass's GPU time on the benchmark's headless
  flight, on the owner's M1 Max, falls by at least 15% at the 99th
  percentile and 20% in mean against the same build without
  reprojection (`interleaved_ab_reprojection`; measured 15–17% and
  22–25%: Step notes). Not, alone, the proposed 16.7 ms p99 headroom
  target of app-mvp.md.
- **No worse than the march's own errors, nearly:** at the three poses,
  over a frame of the benchmark's flight, turning, a 0.1 s hitch, and
  after 1 s of flight, fewer than 0.04% of rays tunnel
  (`the_reprojected_start_does_not_tunnel_more`); the march from the
  camera stays under the march test's 0.03%. The bound is the owner's
  call (Open questions).
- **The look is the march's:** away from those pinholes, an image with
  reprojection matches one without it to within the march's own
  sub-pixel aliasing (`reprojection_artifacts`: mean difference under
  1 level of 255; step 3a's own change was 1.4–4.0).

## Non-goals

- Colour reprojection, temporal antialiasing or checkerboard shading
  (Alternatives: measured reasons not to do it now).
- Reprojection for step 3b's trees and shadows: the trees' canopy band and
  the shadow march may reuse the hit distance later; not designed here.
- Moving the march to a compute pass.

## Design

**Two hit-distance targets.** The scene pass writes, besides the colour,
each pixel's hit distance `t` (meters along its normalized ray; -1 for the
sky) into an `R32Float` target. There are two; they swap each frame: the
pass writes one and reads the other, the previous frame's, by
`textureLoad` (no sampler). `R32Float`, not `R16Float`: a half float's
step at 8 km is 4 m, larger than the margins near the camera's
look-ahead. 7.4 MB for both at 1280×720.

**The previous camera.** `SceneUniforms` grows by the previous frame's
camera position and basis, a `history` flag and a frame counter (96 →
160 bytes). `ScenePasses::write_uniforms` fills them from the last call;
`history` is 0 on the first frame, after a resize, and when the feature is
off. The Rust–WGSL boundary changes: this is why it is a proposal.

**The start of a ray** (`reprojected_start` in scene.wgsl), for the ray
`(ro, rd)` through pixel `p`:

1. **Backward reprojection by fixed-point iteration.** Guess
   `t` = the previous frame's distance at `p`. Three times: project
   `ro + rd t` into the previous view, read the surface point that pixel
   saw, and take its distance along this ray as the next `t`. (Bowles et
   al.) Give up (start at the camera) where the previous frame saw the sky,
   or the point falls outside its view: newly visible terrain at the view's
   edges.
2. **The nearest neighbour.** The nearest, along this ray, of the 3×3
   previous pixels around the last one, times `REPROJECT_BACKOFF` = 0.9:
   a silhouette that moved by a pixel is among the neighbours.
3. **The free-space check** (ours). A point is surely empty if the
   previous frame's camera saw nothing in front of it: it is nearer that
   camera than the surface its pixel saw. Ten points from the start towards
   the camera, half an octave apart (to start / 23), are checked, nearest
   first; the start stops short of the first that fails. This catches the
   commonest error: a near crest whose silhouette moved more than the
   neighbourhood covers, now in front of the far surface it used to reveal.
   A point inside terrain always fails it (the previous camera is above
   the terrain, so its ray met the surface first), and so does any point
   the previous frame could not see.
4. **The refresh** (ours). One 8×8 tile in `REPROJECT_REFRESH` = 8 marches
   from the camera each frame, in a pattern that visits every tile once in
   eight frames. Without it, a ray that tunnels (a pinhole through a thin
   ridge) writes a distance beyond the ridge, the next frame's check trusts
   that distance, and the pinhole lasts as long as the ridge is in view:
   measured, 59 tunnelled rays after 1 s at the ridge pose against 5 from
   the camera. Whole tiles, so a SIMD group takes one branch.

**The march** takes the start; if its first point is below the terrain (a
wrong guess), it goes back to the camera. In the test flights this never
happened: the free-space check stops such starts first.

**`--disable reprojection`** compiles it out, as the other `FEATURE_*`
toggles do; the targets are still written (their cost is in the A/B).

```wgsl
fn fs_main(...) -> SceneOut {
    let t = march(ro, rd, reprojected_start(ro, rd, frag.xy));
    ...
    return SceneOut(color, t);   // t: -1 for the sky
}
```

**What it costs in the look.** The image is the march's, except:

- **Pinholes** where a thin ridge is skipped: 0.012–0.035% of rays at the
  ridge pose (against 0.007–0.009% from the camera), 0.003–0.016%
  elsewhere; each lasts at most eight frames (the refresh).
- **Thin faces seen edge-on** that grow in the image faster than a pixel a
  frame can be skipped and stay skipped until the refresh reaches them:
  `build/shots/reprojection/` (ridge pose, after 3 s of the benchmark's
  flight, bottom left) shows a crest's lit rim missing in 8-pixel steps.
  A minimum start distance (300 m) or a faster refresh (every four frames)
  each halves these pixels for 6–14 more percentage points of steps
  (Step notes); neither removes them.
- **Shimmer** in fine far detail: a ray from a different start meets the
  surface at a slightly different point within the hit tolerance, so the
  sub-pixel aliasing step 3a measured changes from frame to frame. Mean
  difference 0.4–0.7 levels of 255 against the march from the camera.
- No ghosting: colour is not reused, only where to start.

### Invariants

- The march from a reprojected start is as safe as from the camera beyond
  the start (the same step bound); only `[0, start]` rests on the previous
  frame, and its errors are bounded by the refresh to eight frames.
- `history` is 0 whenever the previous target does not belong to the
  previous frame of this flight (first frame, resize, feature off).
- The march test (`the_march_matches_a_fine_reference_march`) still tests
  the march from the camera; the reprojection test bounds the rest.

## Alternatives considered

| Option | Pros | Cons | Why not chosen |
|---|---|---|---|
| **Depth reprojection as the start** (this proposal) | No change to the look beyond rare pinholes; no new pass; small state (two `R32Float` targets, previous camera) | Errors self-reinforce without a refresh; gains shrink with fast turns, hitches and disocclusions | Chosen |
| Forward reprojection (scatter last frame's hits into this frame with atomics), as Yagel and Shi | Exact for every surface point seen | A compute pass with `atomicMin` into a buffer, a hole-filling pass; more passes and bandwidth | The backward gather fits in the fragment pass; the free-space check covers what the scatter would |
| Checkerboard: march half the pixels a frame, reproject the rest from history (El Mansouri; Wihlidal) | Halves the march's pixels; measured upper bound 0.60× the scene pass (half of the 8×8 tiles skipped), before the resolve pass | In the fragment pass as it is, alternate pixels share SIMD groups and quads, so the skipped lanes wait for the marched ones: measured 0.999×, no saving (Step notes). Needs a half-width pass and a resolve pass with motion vectors from the depth. At 80 m/s the near ground moves 30+ pixels a frame: ghosting and smearing, disocclusion fill at every ridge, and fine far detail flickers at half rate | Not now: a new pass pair, and its look is worse than the step savings justify while the start alone gives most of the gain |
| Temporal accumulation (TAA-style jittered history; Karis) | Antialiases the shimmering far detail | Costs time instead of saving it; ghosting while flying and turning; history rejection and clamping to tune | A quality feature, not a lever for the budget: later, perhaps, for the look |
| Previous depth without the free-space check | Fewer texture reads | Tunnels 2–5× more at the ridge pose; near crests skipped | Measured worse (Step notes) |

## Performance and scaling considerations

Per pixel the start costs 3 + 9 + up to 10 texel reads and as many
projections, against about 30–45 march steps of 4–11 octaves each; the
second render target adds 4 bytes of write per pixel (on Apple's
tile-based GPU, stored from tile memory once).

**Steps per ray** (march test's rays, every fourth pixel at the three
poses, 57,600 each; the reprojection test): from the camera 29–44 mean,
p99 101–159; with reprojection 18–26 mean (**58–62%** with the refresh,
52–56% without), p99 76–134. About 70–95% of rays start late.

**What makes it worse:** a turn or a hitch (larger motion, more rays
outside the previous view or failing the check: a 0.1 s hitch at the
highest yaw rate costs 2–3 points); a lower frame rate (the headless
benchmark's 1/30 s a frame is the worst case of the goal's 30 fps; at
60 fps the motion per frame halves); the first frame and resizes (no
history: the full cost, once).

**The headless benchmark shows it.** Headless runs in simulated time,
1/30 s a frame, rendering every frame in order, so each frame reprojects
the frame before at the same motion as a real 30 fps flight: the gain
measured there is real and, for a 60 Hz window, conservative.

## Validation

- `python3 tools/workflow/ci.py` (`cargo test`): the layout test (160
  bytes), naga validation, the march test unchanged, and
  `the_reprojected_start_does_not_tunnel_more` (fails at 0.04% tunnelled;
  prints steps per ray against the march from the camera).
- `cargo test --release reprojection_artifacts -- --ignored --nocapture`:
  writes `build/shots/reprojection/<pose>-{with,without,diff}.png` after
  3 s of the benchmark's flight and prints the share of pixels that
  differ; the owner judges the images.
- `cargo test --release interleaved_ab_reprojection -- --ignored
  --nocapture` (`DREAMFLY_AB_SECONDS`, default 20): the headless flight
  rendered by both pipelines, frame by frame, and their paired ratio:
  robust to other programs on the GPU, unlike alternating runs.
- `--bench 60 --headless` and a windowed `--bench 60`, with and without
  `--disable reprojection`, and against step 3a's build by alternating
  runs (app-mvp.md, Step notes, step 3a) when the machine is quiet.

## Implementation steps

- [ ] **1. The reprojected start.** The prototype on this branch, with the
  owner's choices (Open questions) applied: the targets, the uniforms, the
  start, the refresh, the toggle, the tests; app-mvp.md's Step notes and
  architecture.md updated. *Check:* `ci.py`; `--bench 60 --headless`
  against step 3a by alternating runs. *Owner reads:* the A/B table, the
  images in `build/shots/reprojection/`, and flies it.

## Outcome

## Step notes

- **Prototype** (2026-12-13, this proposal's PR). Measured on the owner's
  M1 Max, shared with other sessions (load average 18–56 during the runs).
  - **Steps and tunnelling** (`the_reprojected_start_does_not_tunnel_more`,
    defaults: backoff 0.9, ten checks at half octaves, refresh 8), mean
    steps as a share of the march from the camera, and rays tunnelled of
    57,600 (from the camera in brackets):

    | Pose | 1/30 s straight | 1/30 s turning | 0.1 s turning | 1 s straight | 1 s turning |
    |---|---|---|---|---|---|
    | start | 62%, 3 (2) | 68%, 2 (1) | 69%, 2 (2) | 61%, 3 (1) | 67%, 9 (6) |
    | ridge | 59%, 10 (4) | 59%, 10 (5) | 61%, 20 (2) | 58%, 7 (5) | 61%, 15 (4) |
    | peaks | 59%, 4 (6) | 62%, 3 (6) | 63%, 5 (2) | 60%, 3 (2) | 62%, 2 (2) |

  - **How the design got there**, one change at a time at the ridge pose
    (straight, 1/30 s; after 1 s):
    - Fixed point and 3×3 neighbourhood alone: 53% of the steps, 20
      tunnelled (0.035%). The backoff did not matter (0.95 to 0.5: 19 to
      20): the tunnelled rays started at 1.7 km where a crest at 170 m had
      moved in front, beyond any margin.
    - + free-space check, five points an octave apart: 11 tunnelled; but
      after 1 s of rendered flight, 59 (0.10%): pinholes persisted.
    - + ten points half an octave apart: 20 after 1 s without the refresh;
      sixteen at third-octaves no better.
    - + refresh every 8 frames: 7 after 1 s, steps 58% (from 52%).
  - **Trade-offs measured for the owner** (after 1 s; steps as a share of
    the march from the camera; pixels differing by more than 64 of 255 in
    `reprojection_artifacts` at start / ridge / peaks):

    | Refresh | Minimum start | Steps | Pixels > 64 |
    |---|---|---|---|
    | 8 | 0 (prototype) | 58–67% | 578 / 619 / 1,988 |
    | 4 | 0 | 64–72% | 488 / 432 / 1,672 |
    | 8 | 300 m | 66–80% | 487 / 327 / 1,729 |
    | 4 | 300 m | 71–85% | 408 / 191 / 1,448 |
    | 8 | 1,000 m | 73–83% | 141 / 180 / 609 |

    Most of the peaks pose's differences are far-detail aliasing, not
    pinholes (`peaks-diff.png`).
  - **Timing.** Alternating whole runs failed here: other sessions were
    benchmarking on the same GPU, and step 3a's build took 47–67 ms a
    frame instead of 19 ms; six rounds of 8 s runs gave ratios from 0.67
    to 1.09. So `interleaved_ab_reprojection` (new, ignored) renders the
    headless flight twice per frame, with and without reprojection, back to
    back. Three runs of 20 s (600 frames each), scene pass GPU time:

    | Run | With (mean / p99 ms) | Without (mean / p99 ms) | Ratio of means | Ratio of p99s | Per-frame ratio p50 |
    |---|---|---|---|---|---|
    | 1 | 26.07 / 45.90 | 35.02 / 55.47 | 0.745 | 0.827 | 0.761 |
    | 2 | 39.81 / 69.28 | 50.89 / 81.33 | 0.782 | 0.852 | 0.804 |
    | 3 | 30.37 / 56.25 | 40.40 / 67.84 | 0.752 | 0.829 | 0.765 |

    The absolute times are the shared GPU's, not the build's (step 3a's
    unloaded mean is 19.0 ms); the ratios are the result. Steps fall to
    about 60% but time only to about 76%: the start's texel reads and
    checks, the refresh tiles, and divergence (neighbouring rays now start
    at different distances, and a SIMD group waits for its longest march).
    The cost of the second render target alone (`--disable reprojection`
    against step 3a, alternating runs) was 1.03× in median, within those
    runs' noise.
  - **Checkerboard, timing only** (throwaway builds, not on the branch;
    the same interleaved harness, reprojection off): returning early on
    alternate pixels, the scene pass took **0.999×** (per-frame p50 1.002):
    in a fragment pass the skipped lanes wait for the marched ones in
    their SIMD group. Returning early on alternate 8×8 tiles: **0.60×**
    (p99 0.66×): what a coherent half-width checkerboard pass could save,
    before its resolve pass and without its look.
  - **Windowed** `--bench 60` (vsync on, the display at 60 Hz, the GPU
    shared as above; one run each, back to back): with reprojection, scene
    pass mean 31.13 ms, p99 58.65 ms, intervals p50 33.51, p99 82.56 ms
    (43.5% under 33.3 ms); without, 34.58 / 57.39 ms, intervals 33.58 /
    67.57 ms (39.3%). Both FAIL, as step 2's build would on this load; the
    mean ratio is 0.90 and the p99 no better. Inconclusive: the window runs
    in real time, so a frame slowed by other programs also moves the camera
    farther, and reprojection finds less of the frame before; this needs
    rerunning on a quiet machine (Open questions).
  - **Headless** `--bench 60 --headless`, one run each, back to back
    (CPU load average 5 by then, the GPU still shared: step 3a's mean was
    39.3 ms, not 19.0): scene pass mean / p99, step 3a 39.32 / 66.55 ms;
    with reprojection 29.62 / 59.05 ms (0.75× / 0.89×); without
    (`--disable reprojection`) 37.33 / 70.66 ms (0.95× / 1.06×, within the
    noise). Intervals p99 78.4, 64.5 and 83.6 ms; all FAIL on this load.
    **The headless benchmark shows reprojection's gain:** it renders every
    frame in order at 1/30 s of motion, so each frame has the frame before
    as history, exactly as a 30 fps flight; its numbers are the gain at the
    goal's frame rate, and a 60 Hz window would gain a little more (half
    the motion per frame). The unloaded headless numbers are still to
    take on a quiet machine (Open questions).
  - **Sources:** checked by a search session (Crossref, DataCite,
    publisher pages; dblp refused automated access): Yagel and Shi read
    through secondary sources only; Bowles et al.'s fixed-point method from
    memory, metadata checked; Rayskip's mechanism from a search excerpt (the
    ACM page refused). None has a `dreamfly.bib` key yet; the code names
    links.

## Open questions

- [ ] **Adopt depth reprojection?** Recommended, as the prototype has it,
  if the owner accepts its look (below) after flying it.
- [ ] **The tunnelling bound:** 0.04% with reprojection (worst measured
  0.035%, a 0.1 s hitch at the ridge pose), against the march test's
  0.03% for the march from the camera (crates/dreamfly/AGENTS.md,
  invariants). Accept 0.04%, or tighten the design (refresh 4, a minimum
  start) to stay under 0.03%?
- [ ] **Refresh and minimum start:** refresh 8 and no minimum (most
  savings) or one of the trade-offs above (fewer skipped faces, fewer
  savings)?
- [ ] **A quiet machine:** every timing here ran with other sessions on
  the GPU; the ratios are consistent (interleaved: 0.75–0.78× mean,
  0.83–0.85× p99) but the owner's own `--bench 60 --headless` and
  windowed runs, with and without `--disable reprojection`, on a quiet
  machine would give the absolute numbers.
- [ ] **Colour reprojection later?** Checkerboard or temporal
  accumulation for the look (antialiasing the shimmering far detail), not
  for the budget: a later proposal, after step 3b?
