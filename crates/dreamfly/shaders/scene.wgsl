// The scene shader: one ray per pixel of the offscreen target, marched
// against the terrain's height field and shaded (app-mvp.md, Design,
// "Scene shader").
//
// terrain.wgsl is prepended to this file (scene.rs); terrain_height,
// terrain_fbm, value_noise and the TERRAIN_* constants come from it. Units are meters; y is up. Output is
// linear color, tone-mapped here; the sRGB target does the gamma encoding.
// Forest, soft shadows and the sky are step 3's.

struct SceneUniforms {
    resolution: vec2<f32>,
    time: f32,
    fov_y: f32,
    cam_pos: vec3<f32>,
    cam_right: vec3<f32>,
    cam_up: vec3<f32>,
    cam_fwd: vec3<f32>,
    sun_dir: vec3<f32>,
    // The previous frame's camera, for the reprojected start
    // (reprojected_start); `history` is 1 when the previous frame's hit
    // distances in `prev_depth` belong to it (same size, same flight), 0
    // after a resize or on the first frame.
    prev_cam_pos: vec3<f32>,
    history: f32,
    prev_right: vec3<f32>,
    // Frames rendered since the history began, for the refresh pattern.
    frame: f32,
    prev_up: vec3<f32>,
    prev_fwd: vec3<f32>,
}

@group(0) @binding(0) var<uniform> u: SceneUniforms;
// The previous frame's hit distance per pixel (meters along its ray from
// prev_cam_pos), or -1 where it saw the sky; the scene pass writes this
// frame's into a second target, and the two swap each frame (scene.rs).
@group(0) @binding(1) var prev_depth: texture_2d<f32>;

// The scene pass's two targets: the color, and the hit distance that the
// next frame reprojects.
struct SceneOut {
    @location(0) color: vec4<f32>,
    @location(1) depth: f32,
}

// Feature toggles for `--bench --disable` (scene.rs, Features):
// pipeline-overridable constants, so a disabled feature is compiled out and
// the frame time without it can be measured.
override FEATURE_TERRAIN: bool = true;
override FEATURE_SHADING: bool = true;
override FEATURE_FOG: bool = true;
// Temporal reprojection of the hit distance as each ray's start
// (reprojected_start); off, every ray marches from the camera.
override FEATURE_REPROJECTION: bool = true;

// ---- Marching -------------------------------------------------------------

// A ray's step is this times its height above the terrain. For a height
// field whose slope is at most S, a point h above it is at least
// h / sqrt(1 + S^2) from it, so steps of that size never pass through it;
// 0.35 is safe up to S = 2.68 (70 degrees), the 99th percentile of the
// terrain's slope is 2.35 and its maximum about 6 (terrain.rs,
// slopes_are_as_documented); there a step may overshoot, which
// the crossing test catches and the refinement undoes (app-mvp.md, Step
// notes, step 2).
const STEP_FACTOR: f32 = 0.35;
// Over-relaxation: each step is this times the safe step, and is checked
// (march). Measured with the march test (scene.rs) at the three poses:
// 1.4 to 1.6 save about 30% of the octave evaluations; from 1.8 the
// checks fail so often that the march gets slower (app-mvp.md, Step
// notes, step 3a).
const RELAX: f32 = 1.5;
const MAX_STEPS: i32 = 300;
const NEAR: f32 = 0.5;
const FAR: f32 = 24000.0;
// A hit is a height above the terrain below this fraction of the
// distance: about two thirds of a pixel at 720 rows and 60 degrees (a
// pixel is 0.0016 t). Step 2's third of a pixel cost 10% more frame time
// for no visible difference once the hit is extrapolated to the surface
// (march; app-mvp.md, Step notes, step 3a).
const HIT_PER_METER: f32 = 0.001;
// The fbm sum is within [-2, 2], so the terrain is below this.
const TERRAIN_TOP: f32 = TERRAIN_BASE + 2.0 * TERRAIN_AMPLITUDE;
// Shading uses this many octaves more than the geometry at the same
// distance: detail the normals show that the march does not pay for.
const SHADING_EXTRA_OCTAVES: f32 = 2.0;
const SHADING_MAX_OCTAVES: f32 = 13.0;

// Octaves of the geometry at distance t: the finest octave's lattice cell
// stays about two pixels wide or more, so the march does not pay for
// detail a pixel cannot show; at most TERRAIN_MAX_OCTAVES near the
// camera, at least 3 far away. Fractional, so octaves fade in and out.
// Source: https://iquilezles.org/articles/terrainmarching/
// (Quilez, "Raymarching terrains": fewer octaves, coarser steps, farther.)
fn lod_octaves(t: f32) -> f32 {
    let pixel = t * 2.0 * tan(0.5 * u.fov_y) / u.resolution.y;
    let cell0 = 1.0 / TERRAIN_SCALE;
    return clamp(log2(cell0 / (2.0 * pixel)), 3.0, TERRAIN_MAX_OCTAVES);
}

// The cost of the last march, for the march test (scene.rs): its steps
// and the octaves it evaluated. Unused by the fragment shader (the
// compiler drops the stores).
var<private> march_steps: i32;
var<private> march_octaves: f32;
var<private> march_fallbacks: i32;

// The distance along the ray (ro, rd) to the terrain, or -1 for none
// within FAR. Steps proportional to the height above the terrain; at a
// crossing (below the terrain), the secant between the last point above
// and the first below, twice, finds the surface.
//
// Over-relaxed: a point dy above the terrain has a ball of radius
// STEP_FACTOR * dy around it that holds no terrain (for slopes up to
// 2.68), so the safe step is that radius. The march steps RELAX times
// it instead, and checks at the new point that the two balls still
// overlap, which proves the step jumped over nothing; when they do not,
// it goes back to the safe step from the last point, and relaxes again
// after it. So it is as safe as the plain march (on the same slope
// bound), in fewer steps where the terrain falls away from the ray.
// Source: https://iquilezles.org/articles/terrainmarching/
// (Quilez, "Raymarching terrains".)
// Source: https://doi.org/10.2312/stag.20141233
// (Keinert et al., "Enhanced Sphere Tracing", STAG 2014: over-relaxed
// sphere tracing with the overlap check.)
//
// `t_start` is where to begin when a cheaper bound says the ray meets no
// terrain before it (reprojected_start), else NEAR. The bound is a guess
// from the previous frame, not a proof: if the first point is below the
// terrain, the march starts again from NEAR.
fn march(ro: vec3<f32>, rd: vec3<f32>, t_start: f32) -> f32 {
    var t = NEAR;
    // From above the highest terrain, skip to where the ray comes down to it.
    if (ro.y > TERRAIN_TOP) {
        if (rd.y >= 0.0) {
            return -1.0;
        }
        t = max(t, (ro.y - TERRAIN_TOP) / -rd.y);
    }
    let t_fallback = t;
    var started_late = t_start > t;
    t = max(t, t_start);
    var t_prev = t;
    var dy_prev = 0.0;
    var relaxed = false;
    var step = 0.0;
    march_steps = 0;
    march_octaves = 0.0;
    march_fallbacks = 0;
    for (var i = 0; i < MAX_STEPS; i++) {
        if (t > FAR) {
            return -1.0;
        }
        let p = ro + rd * t;
        if (p.y > TERRAIN_TOP && rd.y >= 0.0) {
            return -1.0;
        }
        let oct = lod_octaves(t);
        march_steps += 1;
        march_octaves += ceil(oct);
        let dy = p.y - terrain_height(p.xz, oct);
        // A reprojected start below the terrain: the guess was wrong (a
        // disocclusion, or terrain that moved into the view); march from
        // the camera instead.
        if (started_late) {
            started_late = false;
            if (dy < 0.0) {
                t = t_fallback;
                march_fallbacks += 1;
                continue;
            }
        }
        // The last step was relaxed: if the safe balls around its two ends
        // do not overlap, it may have jumped over terrain; go back to the
        // safe step from the last point.
        if (relaxed && STEP_FACTOR * (dy_prev + abs(dy)) < step) {
            relaxed = false;
            t = t_prev + STEP_FACTOR * dy_prev;
            continue;
        }
        if (dy < 0.0) {
            // Crossed: refine between t_prev (above) and t (below).
            var a = t_prev;
            var fa = dy_prev;
            var b = t;
            var fb = dy;
            for (var k = 0; k < 2; k++) {
                let m = a + (b - a) * fa / (fa - fb);
                let q = ro + rd * m;
                let fm = q.y - terrain_height(q.xz, lod_octaves(m));
                if (fm < 0.0) {
                    b = m;
                    fb = fm;
                } else {
                    a = m;
                    fa = fm;
                }
            }
            return a + (b - a) * fa / (fa - fb);
        }
        if (dy < HIT_PER_METER * t) {
            // Near enough to call a hit, but up to HIT_PER_METER * t above
            // the surface, and a grazing ray meets the surface far beyond
            // that (dy / tan of its angle): extrapolate the height along
            // the ray to zero from the last two samples (at most one more
            // step), so shading samples the ground the pixel shows.
            if (dy_prev > dy) {
                return t + min(dy * (t - t_prev) / (dy_prev - dy), t - t_prev);
            }
            return t;
        }
        t_prev = t;
        dy_prev = dy;
        relaxed = true;
        step = RELAX * STEP_FACTOR * dy;
        t += step;
    }
    // Out of steps: call it a hit if the ray ended near the ground (fog
    // covers it), so grazing rays do not show sky through hills.
    return select(-1.0, t, dy_prev < 0.02 * t);
}

// ---- Materials ------------------------------------------------------------

// Albedo of the terrain at p with normal n: dark forest floor in the
// valleys, grass above it, rock on steep slopes and high up, snow above a
// noisy altitude line where the slope can hold it. Linear color. The rules
// and numbers are ours (no published source); the noise is value noise
// (terrain.wgsl).
fn albedo(p: vec3<f32>, n: vec3<f32>) -> vec3<f32> {
    let rock_a = vec3<f32>(0.05, 0.045, 0.04);
    let rock_b = vec3<f32>(0.13, 0.115, 0.10);
    let grass = vec3<f32>(0.045, 0.06, 0.02);
    let forest = vec3<f32>(0.012, 0.022, 0.012);
    let snow = vec3<f32>(0.62, 0.66, 0.72);

    let v = value_noise(p.xz * 0.002, vec2<i32>(0)).x;          // 500 m patches
    let w = value_noise(p.xz * 0.03, vec2<i32>(0)).x;           // 33 m patches
    var col = mix(rock_a, rock_b, clamp(0.5 + 0.4 * v + 0.2 * w, 0.0, 1.0));

    // Vegetation on gentle slopes below about 1,100 m; forest (its floor,
    // until step 3 grows the trees) below about 800 m, the valleys.
    let veg_slope = smoothstep(0.78, 0.90, n.y + 0.05 * w);
    let veg_alt = 1.0 - smoothstep(950.0, 1150.0, p.y + 150.0 * v);
    let forest_amount = 1.0 - smoothstep(650.0, 850.0, p.y + 120.0 * v + 60.0 * w);
    let veg = mix(grass, forest, forest_amount);
    col = mix(col, veg, veg_slope * veg_alt);

    // Snow above a line near 1,450 m that wanders by +-200 m, lower on
    // flatter ground; none on slopes steeper than about 50 degrees.
    let line = 1450.0 + 200.0 * v + 50.0 * w;
    let lift = 400.0 * (n.y - 0.8);
    let snow_alt = smoothstep(line - 60.0, line + 60.0, p.y + lift);
    let snow_slope = smoothstep(0.58, 0.72, n.y + 0.06 * w);
    col = mix(col, snow, snow_alt * snow_slope);
    return col;
}

// ---- Lighting and atmosphere ----------------------------------------------

const SUN_COLOR: vec3<f32> = vec3<f32>(5.0, 4.3, 3.4);
const SKY_COLOR: vec3<f32> = vec3<f32>(0.55, 0.75, 1.1);
const BOUNCE_COLOR: vec3<f32> = vec3<f32>(0.35, 0.28, 0.2);

// Light reaching a surface with normal n: a key light (the sun), a fill
// from the sky dome (more for normals facing up) and a bounce from the
// ground opposite the sun, which keeps shadowed slopes from going black.
// No shadows yet (step 3).
// Source: https://iquilezles.org/articles/outdoorslighting/
// (Quilez, "Outdoors lighting": sun, sky and indirect terms.)
fn lighting(n: vec3<f32>) -> vec3<f32> {
    let sun = max(dot(n, u.sun_dir), 0.0);
    let sky = clamp(0.5 + 0.5 * n.y, 0.0, 1.0);
    // The ground opposite the sun, horizontal; with the sun straight up
    // there is no "opposite" (0/0), and the bounce term is dropped.
    let away = vec3<f32>(-u.sun_dir.x, 0.0, -u.sun_dir.z);
    let len = length(away);
    let back = select(vec3<f32>(0.0), away / len, len > 1e-4);
    let bounce = clamp(dot(n, back), 0.0, 1.0) * clamp(1.0 - n.y, 0.0, 1.0);
    return sun * SUN_COLOR + sky * SKY_COLOR * 0.35 + bounce * BOUNCE_COLOR;
}

// Placeholder sky: a blend from a pale horizon to a deeper zenith blue.
// Not a published technique; step 3 replaces it with the sky of Design,
// "Atmosphere".
fn sky(dir: vec3<f32>) -> vec3<f32> {
    let zenith = vec3<f32>(0.10, 0.25, 0.75);
    let horizon = vec3<f32>(0.75, 0.85, 1.0);
    return mix(horizon, zenith, sqrt(max(dir.y, 0.0)));
}

const FOG_DENSITY: f32 = 0.00012;   // per meter, at y = 0
const FOG_FALLOFF: f32 = 0.0007;    // per meter: density halves every 1 km
const FOG_COLOR: vec3<f32> = vec3<f32>(0.75, 0.85, 1.0);
const FOG_SUN_COLOR: vec3<f32> = vec3<f32>(1.3, 1.1, 0.8);

// Fog over the distance t along (ro, rd), for a density that falls off
// exponentially with height, d(y) = a exp(-b y); its integral along the
// ray is closed-form:
//   a exp(-b ro.y) (1 - exp(-b rd.y t)) / (b rd.y).
// Its color turns towards the sun's when looking towards the sun.
// Source: https://iquilezles.org/articles/fog/
// (Quilez, "Better fog": height falloff, sun-colored inscattering.)
fn apply_fog(col: vec3<f32>, ro: vec3<f32>, rd: vec3<f32>, t: f32) -> vec3<f32> {
    let a = FOG_DENSITY;
    let b = FOG_FALLOFF;
    var depth = a * exp(-b * ro.y) * t;
    let k = b * rd.y * t;
    if (abs(k) > 1e-4) {
        depth *= (1.0 - exp(-k)) / k;
    }
    let amount = 1.0 - exp(-depth);
    let sun = pow(max(dot(rd, u.sun_dir), 0.0), 8.0);
    let fog = mix(FOG_COLOR, FOG_SUN_COLOR, sun);
    return mix(col, fog, amount);
}

// Filmic tone map: Narkowicz's rational fit of the ACES curve, from linear
// scene radiance to [0, 1] linear display values.
// Source: https://knarkowicz.wordpress.com/2016/01/06/aces-filmic-tone-mapping-curve/
// (Narkowicz, "ACES Filmic Tone Mapping Curve", 2016.)
fn tone_map(x: vec3<f32>) -> vec3<f32> {
    return clamp((x * (2.51 * x + 0.03)) / (x * (2.43 * x + 0.59) + 0.14), vec3<f32>(0.0), vec3<f32>(1.0));
}

// ---- Entry points ---------------------------------------------------------

// The full-screen triangle: three vertices made from the vertex index, with
// no vertex buffer, covering the viewport with one triangle instead of two
// (no diagonal seam where pixel quads would be shaded twice).
// Source: https://www.gdcvault.com/play/1020624/Advanced-Visual-Effects-with-DirectX
// (Bilodeau, "Vertex Shader Tricks", GDC 2014; attribution to be checked
// by the reference list, roadmap item 4.1.)
@vertex
fn vs_main(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let p = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u)); // (0,0), (2,0), (0,2)
    return vec4<f32>(p * 2.0 - 1.0, 0.0, 1.0);
}

// The view ray through a pixel of a pinhole camera with vertical field of
// view fov_y. `frag` is in pixels from the top-left corner.
fn camera_ray(frag: vec2<f32>) -> vec3<f32> {
    // ndc: x in [-aspect, aspect], y in [-1, 1], y up.
    let ndc = vec2<f32>(2.0 * frag.x - u.resolution.x, u.resolution.y - 2.0 * frag.y) / u.resolution.y;
    let t = tan(0.5 * u.fov_y);
    return normalize(ndc.x * t * u.cam_right + ndc.y * t * u.cam_up + u.cam_fwd);
}

// ---- Temporal reprojection ------------------------------------------------

// The start distance is this fraction of the nearest reprojected surface
// around the ray: a margin for what the previous frame could not see (a
// ridge's far side, terrain entering past the view's edge) and for the
// fixed-point iteration's error. Measured with the reprojection test
// (scene.rs): tunnelling and steps against it (Step notes).
override REPROJECT_BACKOFF: f32 = 0.9;
// Fixed-point iterations of the backward reprojection: each one texel.
const REPROJECT_ITERATIONS: i32 = 3;
// The refresh: each frame, one 8x8 tile in REPROJECT_REFRESH marches from
// the camera, in a pattern that visits every tile once in that many
// frames. A ray that tunnelled (a pinhole through a thin ridge) writes a
// distance beyond the ridge, which the next frame trusts; without the
// refresh the pinhole lasts as long as the ridge is in view. Whole tiles,
// so a SIMD group takes one branch. 0 turns it off. Ours (reprojection.md).
override REPROJECT_REFRESH: i32 = 8;

// Reprojected starts nearer than this (meters) are not used: near the
// camera the parallax between frames is largest, and a thin face seen
// edge-on can be skipped and then stay skipped (the free-space check
// trusts what the previous frame saw); such rays are short and cheap to
// march from the camera. Measured with reprojection_artifacts (Step notes).
override REPROJECT_MIN_START: f32 = 0.0;

// Points of the free-space check, at the start and towards the camera,
// REPROJECT_CHECK_STEP octaves apart (start / 2^(k step), k <
// REPROJECT_CHECKS: ten at half octaves reach start / 23). Measured with
// the reprojection test: five at octaves let more thin crests through at
// a hitch (0.1 s); sixteen at third-octaves no better (Step notes).
override REPROJECT_CHECKS: i32 = 10;
override REPROJECT_CHECK_STEP: f32 = 0.5;

// The previous frame's view ray through pixel position `frag` (pixels from
// the top-left corner): camera_ray with the previous basis.
fn prev_camera_ray(frag: vec2<f32>) -> vec3<f32> {
    let ndc = vec2<f32>(2.0 * frag.x - u.resolution.x, u.resolution.y - 2.0 * frag.y) / u.resolution.y;
    let t = tan(0.5 * u.fov_y);
    return normalize(ndc.x * t * u.prev_right + ndc.y * t * u.prev_up + u.prev_fwd);
}

// The previous frame's pixel that saw world point p (camera_ray inverted),
// or (-1, -1) when p was behind its camera or outside its view.
fn prev_pixel(p: vec3<f32>) -> vec2<i32> {
    let v = p - u.prev_cam_pos;
    let z = dot(v, u.prev_fwd);
    if (z <= NEAR) {
        return vec2<i32>(-1);
    }
    let t = tan(0.5 * u.fov_y);
    let ndc = vec2<f32>(dot(v, u.prev_right), dot(v, u.prev_up)) / (z * t);
    let frag = 0.5 * vec2<f32>(ndc.x * u.resolution.y + u.resolution.x, u.resolution.y - ndc.y * u.resolution.y);
    if (any(frag < vec2<f32>(0.0)) || any(frag >= u.resolution)) {
        return vec2<i32>(-1);
    }
    return vec2<i32>(frag);
}

// The surface point the previous frame saw at pixel `pix`, as (point, 1),
// or (_, 0) where it saw the sky.
fn prev_point(pix: vec2<i32>) -> vec4<f32> {
    let d = textureLoad(prev_depth, pix, 0).x;
    if (d < 0.0) {
        return vec4<f32>(0.0);
    }
    let dir = prev_camera_ray(vec2<f32>(pix) + vec2<f32>(0.5));
    return vec4<f32>(u.prev_cam_pos + dir * d, 1.0);
}

// A distance along this frame's ray (ro, rd), through pixel `frag`, short
// of the terrain it will meet, from the previous frame's hit distances: or
// NEAR where there is no history, the previous frame saw the sky, or the
// point lies outside its view (disocclusions at the edges).
//
// Backward reprojection by fixed-point iteration: guess the distance t
// (the previous frame's at the same pixel), find the previous pixel that
// saw ro + rd t, take the surface point it saw, and its distance along
// this ray is the next guess. Then the nearest of the 3x3 previous pixels
// around the last one, times REPROJECT_BACKOFF: near a silhouette that
// moved, the nearer surface is among the neighbours. Not a proof that
// [0, t] is empty (terrain the previous frame could not see can lie
// there): the free-space check below (ours) cuts the start back where the
// previous frame did not see empty space, march checks that the start is
// above the terrain, and the reprojection test measures what tunnels
// (reprojection.md, Step notes).
// Source: https://doi.org/10.1109/VISUAL.1993.398852
// (Yagel and Shi, "Accelerating Volume Animation by Space-Leaping", IEEE
// Visualization 1993: rays start from the previous frame's hits, there
// projected forward into the new frame; here looked up backward.)
// Source: https://doi.org/10.1111/j.1467-8659.2012.03002.x
// (Bowles et al., "Iterative Image Warping", Eurographics 2012: backward
// reprojection by fixed-point iteration.)
fn reprojected_start(ro: vec3<f32>, rd: vec3<f32>, frag: vec2<f32>) -> f32 {
    if (!FEATURE_REPROJECTION || u.history < 0.5) {
        return NEAR;
    }
    if (REPROJECT_REFRESH > 0) {
        let tile = vec2<i32>(frag) / 8;
        // Consecutive tiles in a row refresh three frames apart, rows
        // five apart: the refreshed tiles of a frame are spread out.
        if ((tile.x * 3 + tile.y * 5 + i32(u.frame)) % max(REPROJECT_REFRESH, 1) == 0) {
            return NEAR;
        }
    }
    let here = textureLoad(prev_depth, vec2<i32>(frag), 0).x;
    if (here < 0.0) {
        return NEAR;
    }
    var t = here;
    var pix = vec2<i32>(-1);
    for (var k = 0; k < REPROJECT_ITERATIONS; k++) {
        pix = prev_pixel(ro + rd * t);
        if (pix.x < 0) {
            return NEAR;
        }
        let q = prev_point(pix);
        if (q.w == 0.0) {
            return NEAR;
        }
        t = dot(q.xyz - ro, rd);
        if (t <= NEAR) {
            return NEAR;
        }
    }
    let size = vec2<i32>(u.resolution) - vec2<i32>(1);
    var nearest = t;
    for (var j = -1; j <= 1; j++) {
        for (var i = -1; i <= 1; i++) {
            let q = prev_point(clamp(pix + vec2<i32>(i, j), vec2<i32>(0), size));
            if (q.w != 0.0) {
                nearest = min(nearest, dot(q.xyz - ro, rd));
            }
        }
    }
    // The free-space check: a point the previous frame's camera saw
    // nothing in front of (closer than the surface its pixel saw) is
    // empty. Terrain that has moved in front of the reprojected surface (a
    // near crest whose silhouette moved more than the neighbourhood) is
    // not, and neither is anything behind it: check points at fractions of
    // the start, nearest first, and stop short of the first that the
    // previous frame did not see as empty.
    var start = REPROJECT_BACKOFF * nearest;
    if (start < REPROJECT_MIN_START) {
        return NEAR;
    }
    var safe = NEAR;
    for (var k = REPROJECT_CHECKS - 1; k >= 0; k--) {
        let s = start * exp2(-REPROJECT_CHECK_STEP * f32(k));
        if (!prev_saw_empty(ro + rd * s)) {
            return max(NEAR, REPROJECT_BACKOFF * safe);
        }
        safe = s;
    }
    return max(NEAR, start);
}

// Whether the previous frame saw point p as empty space: in its view and
// nearer its camera than the surface its pixel saw (or that pixel saw the
// sky). Ours: no published source found (reprojection.md, Context).
fn prev_saw_empty(p: vec3<f32>) -> bool {
    let pix = prev_pixel(p);
    if (pix.x < 0) {
        return false;
    }
    let d = textureLoad(prev_depth, pix, 0).x;
    return d < 0.0 || length(p - u.prev_cam_pos) < d;
}

@fragment
fn fs_main(@builtin(position) frag: vec4<f32>) -> SceneOut {
    let ro = u.cam_pos;
    let rd = camera_ray(frag.xy);
    var t = -1.0;
    if (FEATURE_TERRAIN) {
        t = march(ro, rd, reprojected_start(ro, rd, frag.xy));
    }
    var col: vec3<f32>;
    if (t < 0.0) {
        col = sky(rd);
        if (FEATURE_FOG) {
            col = apply_fog(col, ro, rd, FAR);
        }
    } else {
        let p = ro + rd * t;
        if (FEATURE_SHADING) {
            // The normal from the fbm's analytic gradient, with more octaves
            // than the march used: n = normalize(-dh/dx, 1, -dh/dz).
            let f = terrain_fbm(p.xz, min(lod_octaves(t) + SHADING_EXTRA_OCTAVES, SHADING_MAX_OCTAVES));
            let n = normalize(vec3<f32>(-f.y, 1.0, -f.z));
            col = albedo(p, n) * lighting(n);
        } else {
            col = vec3<f32>(0.1);
        }
        if (FEATURE_FOG) {
            col = apply_fog(col, ro, rd, t);
        }
    }
    return SceneOut(vec4<f32>(tone_map(col), 1.0), t);
}
