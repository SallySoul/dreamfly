# A cheaper lattice for the terrain's value noise

- **Status:** Implemented (2026-12-13, PR #13; accepted by the owner the same day)
- **Author(s):** Russell Bentley (owner); first draft by Claude
- **Created:** 2026-12-13
- **Last updated:** 2026-12-13
- **Related:** [app-mvp.md](app-mvp.md) (Step notes, step 3a: "the levers
  left", (2) a cheaper lattice; Open questions, "Headroom for step 3b");
  [architecture.md](../architecture.md); sibling investigations of
  the same budget, a start-distance pre-pass and reprojection (their own
  proposals); original request: the step 3a hand-over (2026-12-13)

## Decisions

| Date | Decision | Where it applies |
|---|---|---|
| 2026-12-13 | "I don't care about how the look changes at this point, so no worries on that front." (owner): the texture lattice's landscape is accepted as it is; no other seed or table contents to choose. | Non-goals; Open questions |
| 2026-12-13 | "Otherwise your suggestions make sense to me!" (owner, at app-mvp step 3a's review, asked: lattice then cone, reprojection parked; the 256² table and new poses; …; app-mvp.md, Decisions): the proposal is adopted as step 3a's first lever, with a **256²** table, and **new screenshot poses** that show a ridge and peaks in the new landscape (chosen in step 1: ridge `0,-2000,136`, peaks `3500,-5750,131`). | Design; Validation; step 1 |
| 2026-12-13 | The headroom target is decided in app-mvp.md (owner): the terrain alone at scene-pass p99 ≤ 14 ms in `--bench 60 --headless` on the M1 Max, expected with the cone pre-pass too; this proposal's goal of 16.7 ms is replaced by it, and the lattice alone is reported against it. | Goals |

## Summary

The terrain's value noise reads its random lattice values from a
256×256 `R32Float` texture, a cell's four corners in one `textureGather`,
where today it computes eight nested PCG hashes per cell. Measured on the
same terrain and the same flight, this halves the scene pass (0.47×);
on the 60 s headless benchmark the scene pass's p99 falls from 26.67 ms
to 15.42 ms, not yet under the owner's 14 ms headroom target, which the
cone pre-pass is to close. The lattice becomes periodic (every 256 cells
per octave) and the landscape changes: every mountain moves, which the
owner accepted.

## Context and motivation

Step 3a left the terrain alone at a headless scene-pass p99 of 26.7 ms
(28.4 ms in this session's run of the same build), against a proposed
target of 16.7 ms (half the 33.3 ms budget) to leave room for step 3b's
forest and shadows. The march spends its time in octave evaluations: 330
to 475 per ray at the three poses, each a value-noise cell. Each cell
needs its four corners' lattice values, and today each value is the top
24 bits of `pcg(pcg(y) + x)` (Jarzynski and Olano, JCGT 2020): eight PCG
permutations per cell, six after Metal shares the row hashes.

Step 3a estimated hashing at a quarter of the march's cost. **It is about
half** (Performance): computing the hash a second time, masked by a zero
the compiler cannot see, adds 13.4 ms to a 23.7 ms frame on the same
terrain.

Constraints: `terrain::h` on the CPU must match the shader
(`terrain_matches_the_shader`, `1e-3 m + 2e-6·r`); the camera's fine bound
(`fine_octaves_are_bounded`), the slope statistics the march's step rests
on (`slopes_are_as_documented`) and the tunnelling bound
(`the_march_matches_a_fine_reference_march`, under 0.03%) must hold.

## Goals

- The terrain alone at **scene-pass p99 ≤ 14 ms** in
  `--bench 60 --headless` on the M1 Max (app-mvp's headroom target,
  owner, 2026-12-13; Decisions), with the cone pre-pass after this. The
  lattice alone: 15.42 ms (step 1; 16.7 ms was this proposal's first,
  undecided goal).
- `cargo test` passes unchanged in its tolerances: the CPU reference, the
  slope test, the fine bound, the clearance test, the march test.
- The CPU evaluates exactly the shader's lattice: the texture's texels are
  the CPU's own values, bit for bit.

## Non-goals

- Keeping today's landscape. No cheaper lattice keeps it: any change of
  values moves every mountain (the cheaper hashes too).
- Changing the noise itself (value noise, quintic blend, slope-damped
  fbm), the octave count or the march.

## Design

### The lattice texture

- **Contents.** `LATTICE_SIZE`² texels, `LATTICE_SIZE = 256`, format
  `R32Float`; texel `(x, y)` holds `lattice(x, y)`, the same 24-bit value
  in `[-1, 1)` as today's hash gives at `(x, y)`, which is exact in `f32`,
  so the upload does no rounding. The CPU makes it once
  (`terrain::lattice_texels`), 256 KB.
- **Wrapping.** The lattice repeats every `LATTICE_SIZE` cells: corner
  `i` reads texel `i mod LATTICE_SIZE` (the integer `i & 255`, on the
  two's-complement bits, so negative cells wrap too). Octave `k` reads
  cells `floor(2^k R^k p + shift) + k·(1619, 31337)` as today, wrapped.
- **One gather per cell** (`lattice_corners` in terrain.wgsl):

  ```wgsl
  let m = vec2<f32>(bitcast<vec2<u32>>(i) & vec2<u32>(LATTICE_SIZE - 1u));
  let g = textureGather(0, lattice_texture, lattice_sampler, (m + 1.0) * (1.0 / f32(LATTICE_SIZE)));
  // a, b, c, e at i, i + (1, 0), i + (0, 1), i + (1, 1):
  return vec4<f32>(g.w, g.z, g.x, g.y);
  ```

  The coordinate is the corner between texels `m` and `m + 1`, where
  bilinear filtering's 2×2 footprint is exactly those texels; it is exact
  in `f32` (a small integer over a power of two), so the texel choice
  has no rounding to get wrong, and the sampler's repeat addressing wraps
  `m = 255` to texel 0. The order of the gather's components is WGSL's.
  Four `textureLoad`s give the same values (checked: identical images)
  and measured 11% slower.
- **CPU.** `terrain::lattice(ix, iy)` hashes the wrapped point,
  `pcg(pcg(iy & 255) + (ix & 255))`, and the texture is filled by the
  same function, so CPU and GPU agree exactly; the CPU reference test
  then checks the gather's corner order and wrapping at 1,000 points out
  to 50 km (it failed for every mismatched prototype). The shader no
  longer contains a hash.

### The Rust–WGSL boundary

A new **bind group 1** for every pipeline that evaluates the terrain:
binding 0 the texture (`texture_2d<f32>`, sample type
`Float { filterable: false }`, since `R32Float` is not filterable without
a device feature), binding 1 a sampler (`NonFiltering`, repeat, nearest;
the gather does not filter). `terrain::lattice_layout` and
`terrain::lattice_bind_group` make them; `ScenePasses::new` takes the
queue to upload the texture, and the scene pass sets group 1. The two
GPU tests' compute pipelines get an explicit layout for the same group
(`terrain::terrain_compute_pipeline`). Group 0 is unchanged, so a sibling
change to the uniforms (reprojection) does not conflict with this one
beyond `ScenePasses::new`'s arguments.

### Periodicity

Octave `k` repeats every `256 × 4 km / 2^k`: 1,024 km for the first,
4 km for the ninth, 1 km for the eleventh (3.9 m cells, about 1.5 m of
relief). Each octave is rotated by 36.87° against the one before and
offset by `k·(1619, 31337)` cells (mod 256: different texels). The
rotation `(0.8, 0.6)` is rational (a Pythagorean 3-4-5 triple), so the
octaves' lattices are commensurable and **the sum is exactly periodic**,
but over a very long period. Joint periods (computed at review, 2026-12-13;
octaves 9 and 10 checked here: the shortest vector common to both
lattices is `2R·(2, 1) = (2, 4)` cells of octave 10, 4.47 km): octave 10
alone 1 km; octaves 9–10 about 4.47 km; 8–10 about 20 km; 7–10 about
89 km; all eleven about 3.2 × 10⁶ km. So fine-octave detail recurs on
1–20 km scales, but the coarse octaves modulate it (through the slope
damping as well as the sum), and no repetition was visible in the
screenshots or in a hillshade of the full-detail terrain over 6 km ×
6 km at 3 m spacing. **For step 3b:** tree placement must not reuse this
table unoffset: at 10 m tree cells it would repeat every 2.56 km. A `LATTICE_SIZE` of 1024 (4 MB) measured the same cost and
lengthens every period fourfold, if the owner prefers.

### Invariants

- The texture's texels are `terrain::lattice` at the same points,
  exactly; `LATTICE_SIZE` is a power of two and the same in Rust and WGSL
  (`wgsl_constants_match`).
- The crate's invariants (`crates/dreamfly/AGENTS.md`) keep their
  tolerances (CPU reference, slope, fine bound, tunnelling), with two
  changes: the CPU-reference invariant adds that the lattice texture
  holds `terrain::lattice`'s own values with `LATTICE_SIZE` the same on
  both sides, and the tunnelling invariant names the new screenshot poses
  (start `0,0,0`, ridge `0,-2000,136`, peaks `3500,-5750,131`). A
  convention is added: every pipeline that includes `terrain.wgsl` binds
  group 1, the lattice.

## Alternatives considered

Every option changes the landscape; the tests (slopes, tunnelling, CPU
reference) pass for all of them except where noted.

| Option | Pros | Cons | Why not chosen |
|--------|------|------|----------------|
| **Texture, one gather per cell** (chosen) | 0.47× the scene pass on the same terrain; exact on the CPU; no hash left in the shader | A new binding; the lattice is periodic | — |
| Texture, four `textureLoad`s | Same values, no sampler | 0.52× (11% slower than the gather) | Slower |
| Texture, 1024² | Periods 4× longer | 4 MB; tunnelled 0.023% at the peaks pose on its landscape (limit 0.03%) | Same speed; 256² suffices to the eye; owner may prefer it |
| `pcg2d`, one 2D PCG-style hash per corner (JCGT 2020) | No binding | Same-terrain estimate 0.82×; net run on its own landscape 1.01× | Saves too little |
| xxHash32 on two lanes (JCGT 2020) | No binding | Estimate 0.94×; net 0.93× | Saves too little |
| `iqint3`, Quilez's integer hash III (evaluated in JCGT 2020) | No binding; cheapest hash | Estimate 0.86×; net 0.64× is mostly an easier landscape; fails the CPU-reference gradient tolerance at one point (0.0144) | Saves too little; shader-licence question for the code |
| `pcg` of one mixed 32-bit word, `pcg(x + 2654435769 y)` | No binding | Estimate 0.89× (step 3a measured 0.91×); net 1.19× on a harder landscape | Saves too little |
| Keep today's lattice | Keeps the landscape | p99 28 ms | Misses the headroom target |

"Estimate" is the same-terrain cost: today's frame, minus the measured
cost of today's hash, plus the measured cost of the candidate
(Performance). "Net" is the candidate's own landscape, which changes the
march's work as much as the hash does.

## Performance and scaling considerations

All numbers: M1 Max, `--bench --headless` (simulated time, the same
frames every run), mean scene-pass GPU time unless stated; the machine
was shared with sibling sessions, so A/B rounds held a GPU lock shared
with them (an `flock` on a file in the sessions' notes folder) and ran
the builds back to back within a round.

**The lattice's cost, same terrain.** Two controlled measurements:

- *Decoys* (today's terrain): each build computes today's lattice and
  also the candidate, masked by `select(0, ~0, u.fov_y > 100.0)`, a zero
  the compiler cannot fold. Extra time over today's 23.7 ms (6 s runs;
  only the uncontended rounds count, 1 to 3 per build):
  today's hash again +13.4 ms; `pcg1` +10.9; `pcg2d` +9.2;
  xxhash32 +11.9; iqint3 +9.6 to +10.2; one gather +2.2 to +2.5;
  four loads +2.8 to +3.3. So today's hash is about 13 of 24 ms.
- *Wrapped hash vs texture* (the texture's landscape): the hash evaluated
  on wrapped coordinates gives exactly the texture's lattice (identical
  images but for 0.02% of pixels, fast-math rounding). Six alternating
  rounds of 6 s, minima: wrapped hash 28.77 ms, **gather 13.44 ms
  (0.467×)**, four loads 14.91 ms (0.518×); at 1024², wrapped hash
  26.25 ms, gather 12.46 ms (0.475×). Rounds agreed within ±2%.

**Net, each on its own landscape** (six alternating 6 s rounds, ratio of
minima to today's 23.54 ms): `pcg1` 1.185, `pcg2d` 1.008, xxhash32 0.930,
iqint3 0.644, gather 256² 0.573, loads 256² 0.630, gather 1024² 0.535.

**60 s, headless, all features** (`build/bench/<name>.csv`):

| Build | Scene pass mean / p50 / p99 / max (ms) | Interval p50 / p99 (ms) | Under 33.3 ms |
|---|---|---|---|
| Today (step 3a) | 19.53 / 19.61 / 28.42 / 34.24 | 20.14 / 29.13 | 99.9% |
| **Gather, 256²** | **10.30 / 10.38 / 16.15 / 18.59** | 10.86 / 16.71 | 100.0% |
| Gather, 1024² | 10.21 / 10.32 / 15.65 / 18.19 | 10.82 / 16.10 | 100.0% |

**The march test** (octave evaluations per ray, mean; tunnelled rays of
57,600; at start / ridge / peaks):

| Lattice | Octaves per ray | Tunnelled |
|---|---|---|
| Today | 332 / 458 / 474 | 3 / 5 / 10 |
| `pcg1` | 518 / 396 / 275 | 3 / 4 / 3 |
| `pcg2d` | 450 / 549 / 398 | 7 / 4 / 6 |
| xxhash32 | 402 / 345 / 403 | 3 / 4 / 2 |
| iqint3 | 471 / 547 / 355 | 6 / 2 / 3 |
| **Gather, 256²** | 413 / 284 / 375 | 2 / 1 / 5 |
| Gather, 1024² | 395 / 374 / 360 | 8 / 3 / 13 |

**Slopes** (`slopes_are_as_documented`; p50 / p99 / p99.9 / max of
`|∇h|`; the step factor is safe to 2.68 and the test asserts p99 below it
and max below 7): today 0.63 / 2.35 / 3.18 / 6.15; gather 256² 0.55 /
2.24 / 3.23 / 6.46; gather 1024² 0.58 / 2.18 / 3.09 / 5.35; `pcg1` 0.62 /
2.51 / 3.72 / 6.27; `pcg2d` 0.54 / 2.14 / 2.95 / 4.78; xxhash32 0.57 /
2.17 / 3.11 / 5.22; iqint3 0.58 / 2.29 / 3.27 / 4.93. The fine bound
(4.4 m) holds for all.

**Memory and bandwidth.** 256 KB of texture, read by one gather per
octave evaluation (about 11 per march step near the camera); the table
fits the GPU's caches, and 1024² (4 MB) measured no slower, so the reads
are not the bottleneck. Nothing changes with resolution beyond the
number of rays. The CPU's camera height is unaffected (it hashes, as
before, on wrapped coordinates).

**After this, the march is the approach again**: the hash's half of the
frame is gone, and what is left is the steps themselves, which the
sibling proposals (a start-distance pre-pass, reprojection) attack; their
savings and this one multiply.

## Validation

- `python3 tools/workflow/ci.py` (fmt, clippy `-D warnings`, `cargo test`
  with the GPU tests, `check_sources.py`): passes at step 1.
- `cargo test --release -- --nocapture terrain_matches_the_shader
  slopes_are_as_documented the_march_matches_a_fine_reference_march`
  prints the numbers above; tolerances unchanged.
- `cargo run --release -- --bench 60 --headless`: scene-pass p99 against
  app-mvp's 14 ms target on the M1 Max (15.42 ms measured at step 1; the
  cone pre-pass is to close the rest); an A/B against the old lattice's build
  as `crates/dreamfly/AGENTS.md`, "Measuring performance", describes.
- Screenshots at the three poses: start `--pose 0,0,0`, ridge
  `--pose " 0,-2000,136"`, peaks `--pose 3500,-5750,131` (a leading space
  keeps a negative number from reading as a flag), in
  `build/shots/after/`; the old lattice in `build/shots/before/`
  (`start`, `ridge`, `peaks` at the old poses, `ridge-newpose`,
  `peaks-newpose` at the new); the other candidates in
  `build/shots/<name>/` at the old poses (local, gitignored).

## Implementation steps

- [x] **1. The lattice texture** (PR #13). the texture, bind
  group 1, the CPU's wrapped lattice, the tests' layouts;
  new screenshot poses (the march test's too); `architecture.md` (the new
  binding, the periodic lattice), the crate's `AGENTS.md` and app-mvp's
  step 3a Step notes updated. *Done:* `ci.py` passes; the 60 s headless
  p99 is reported against the 14 ms target. *Check:*
  `python3 tools/workflow/ci.py`; `cargo run --release -- --bench 60
  --headless`. *Owner reads:* the screenshots before and after, and the
  60 s table.

## Outcome

- **p99 ≤ 14 ms (app-mvp's target):** not by the lattice alone. 60 s
  headless on the M1 Max, scene pass: **mean 10.39 ms, p99 15.42 ms**
  (load average 18.2 at the start, 15.0 at the end), against the old
  lattice's mean 19.11 ms, p99 26.67 ms in the same session (load average
  15.0, then 10.3). The cone pre-pass (app-mvp, step 3a) is next.
- **`cargo test` unchanged in its tolerances:** met (CPU vs GPU height at
  most 17% of the tolerance; slopes p99 2.24, max 6.46; tunnelling at
  most 0.019% at the new poses).
- **The CPU's lattice is the shader's, bit for bit:** met by
  construction (the texture holds `terrain::lattice`'s values) and checked
  by the CPU reference.

## Step notes

- **Prototype** (2026-12-13, before acceptance; the branch's first commit
  has every candidate, switchable, and the second keeps the chosen one):
  - The look, for the owner (`build/shots/before/` against
    `build/shots/after/`): the same character, eroded slope-damped ridges,
    grass on the flats, snow high up, and no grid or tiling artefacts
    visible; but other mountains. At the start pose the large massif on
    the right survives (octave 0's cells there are small and positive, so
    most of its corners keep today's values). The ridge pose now looks at
    a close, shadowed cliff wall, and the "peaks" pose puts the camera in
    a valley at 273 m (was 1,967 m on a summit), facing a cliff: darker,
    and no snow in frame. The poses were chosen for today's landscape.
  - **Why the net timings mislead:** each lattice is a different
    landscape, and the landscape moves the march's work as much as the
    hash (octaves per ray at a pose vary 275 to 549 across candidates).
    `iqint3`'s 0.64× net is mostly an easier flight; `pcg1`'s 1.19× a
    harder one. The decoy and wrapped-hash measurements remove that.
  - A first A/B was ruined by three sessions benchmarking at once (today's
    build read 61 ms in some rounds); the sessions then shared a GPU lock
    (march-start-bounds' proposal in the notes folder), and only rounds
    under it are quoted. The decoy run's rounds were still partly
    contended (a sibling not yet on the lock), so its numbers are per
    uncontended round, not medians.
  - The vec4 refactor of the corners alone changes 0.4% of pixels (grazing
    hits; Metal's fast math compiles it differently); the texture decoys
    were measured against that refactored build.
  - **Sources:** Green, "Implementing Improved Perlin Noise", GPU Gems 2
    ch. 26 (2005), fetched: noise's permutation and gradient tables in
    wrap-addressed textures, and a 256×256 2D table replacing nested
    lookups by one; a 2D table of the lattice values themselves, gathered
    four at once, is ours. textureGather's footprint and component order:
    the WGSL specification. The hashes compared: Jarzynski and Olano, JCGT
    2020 (pcg2d, xxhash32 and iqint3 are among the hashes it evaluates);
    `iqint3`'s code was written from that description, and a Quilez
    Shadertoy shader is its original, whose licence we do not hold: a
    question only if it were chosen. iquilezles.org was not fetched.

- **Step 1 / the lattice texture** (2026-12-13, PR #13). The
  prototype's second commit, rebased onto app-mvp step 3a's merge
  (`fa72c2c`), is the step; the first commit keeps every candidate.
  - **New poses** (owner, 2026-12-13; Decisions), from a scan of `h` every
    250 m over ±15 km for summits: the highest group is a range from
    about (2250, −5250) to (6500, −9000), summits 2,280–2,450 m.
    **Ridge `0,-2000,136`**: the camera at 482 m on a grassy flank, a ridge
    rising to the right towards a snow-capped summit. **Peaks
    `3500,-5750,131`**: at 2,346 m on a 2,312 m summit, looking along the
    snow-covered range. Start stays `0,0,0`. The march test uses the same
    three poses with their headings (`Camera::at` takes radians).
    Screenshots: `build/shots/after/{start,ridge,peaks}.png`.
  - **March test at the new poses** (octaves per ray; tunnelled rays of
    57,600): start 413, 2 (0.003%); ridge 388, 11 (0.019%); peaks 360, 9
    (0.016%). Under the 0.03% bound; the worst equals step 2's worst
    (0.019%) and is a little above step 3a's 0.017% at the old poses,
    which are other terrain.
  - The baseline binary for the 60 s comparison was built from step 3a's
    branch before its merge; the merge changed only `--bench`'s report
    and the windowed pass rule, not the shaders or the headless frames.
  - Not done here: the windowed `--bench 60` (it needs the owner's
    display).

## Open questions

- [x] **Accept the landscape change?** Answered: yes, the look may change
  (owner, 2026-12-13; Decisions).
- [x] **Table size:** answered, 256² (owner, 2026-12-13; Decisions).
- [x] **Screenshot poses:** answered, new ones for the new landscape
  (owner, 2026-12-13); chosen in step 1 (Step notes).
- [x] **The headroom target:** decided in app-mvp.md, p99 ≤ 14 ms
  (owner, 2026-12-13); the lattice alone reaches 15.42 ms.
