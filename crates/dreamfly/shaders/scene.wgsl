// The scene shader: one ray per pixel of the offscreen target, marched
// against the terrain's height field and shaded (app-mvp.md, Design,
// "Scene shader").
//
// terrain.wgsl is prepended to this file (scene.rs); terrain_height,
// terrain_fbm, value_noise and the TERRAIN_* constants come from it. Units are meters; y is up. Output is
// linear color, tone-mapped here; the sRGB target does the gamma encoding.
// The forest stands on the terrain, and the march and the cone pass march
// both (scene_ball); soft shadows are a march towards the sun from
// each hit (terrain_shadow, canopy_shadow); app-mvp.md, step 3b.

struct SceneUniforms {
    resolution: vec2<f32>,
    time: f32,
    fov_y: f32,
    cam_pos: vec3<f32>,
    cam_right: vec3<f32>,
    cam_up: vec3<f32>,
    cam_fwd: vec3<f32>,
    sun_dir: vec3<f32>,
}

@group(0) @binding(0) var<uniform> u: SceneUniforms;
// The cone pre-pass's start distances, one texel per CONE_BLOCK x
// CONE_BLOCK block of pixels (fs_cone; scene.rs, ConePass). Read by
// fs_main when FEATURE_CONE is on; the cone pass itself does not bind it.
@group(0) @binding(1) var cone_tex: texture_2d<f32>;

// Feature toggles for `--bench --disable` (scene.rs, Features):
// pipeline-overridable constants, so a disabled feature is compiled out and
// the frame time without it can be measured.
override FEATURE_TERRAIN: bool = true;
override FEATURE_SHADING: bool = true;
override FEATURE_FOG: bool = true;
// The cone pre-pass (fs_cone): off, every ray is marched from NEAR.
override FEATURE_CONE: bool = true;
// The forest (scene_ball); off, the valleys show their forest floor.
override FEATURE_TREES: bool = true;
// Soft shadows (terrain_shadow, canopy_shadow); off, everything is sunlit.
override FEATURE_SHADOWS: bool = true;
// The sky (sky): gradient, sun disc and glow; off, a flat horizon color.
override FEATURE_SKY: bool = true;
// The cone pre-pass's block: one cone ray per CONE_BLOCK x CONE_BLOCK
// pixels (scene.rs, CONE_BLOCK, the same).
const CONE_BLOCK: i32 = 4;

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
// Source: quilez2002raymarching https://iquilezles.org/articles/terrainmarching/
// (Quilez, "Raymarching terrains": details shrink on screen inversely with
// distance, so the march's step, its error, may grow linearly with it.
// The article has the coarser steps only; it drops no octaves.)
// Source: quilez2019fbm https://iquilezles.org/articles/fbm/
// (Quilez, "fBM": detail added octave by octave makes a shape easy to
// band-limit for level of detail; one sentence, with no rule.)
// Ours: dropping octaves by the pixel's footprint at t, the two-pixel
// rule, the clamp and the fractional fade.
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
// 1 when the last march began below the terrain or inside a tree and
// started again from NEAR (a start distance that failed), for the march
// test.
var<private> march_restarts: i32;
// Whether the last march's hit is a tree (else the terrain), and the
// terrain's height under it, for shading.
var<private> march_hit_tree: bool;
var<private> march_hit_ground: f32;

// The scene's safe ball at p, a point dy above the terrain of height h,
// at distance t: a radius around p that holds no terrain (STEP_FACTOR *
// dy, on the slope bound) and no tree (the trees' distance, forest_sdf,
// times TREE_STEP: sphere tracing). Trees are looked at only where they
// could be nearer than the terrain's ball (canopy_free): in the canopy
// layer, low enough in the valleys, nearer than TREE_FAR. Sets
// `ball_tree` when a tree bounds the ball. One march for both, not a
// second march through the canopy after the terrain's: that second march
// started near the camera (the canopy is only about 10 m below it) and
// cost 13 ms a frame; here the cone pass brings each block's rays down to
// the treetops (app-mvp.md, Step notes, step 3b).
// Source: hart1996sphere https://doi.org/10.1007/s003710050084
// (Hart, "Sphere tracing: a geometric method for the antialiased ray
// tracing of implicit surfaces", The Visual Computer 1996.)
// Source: quilez2008raymarching https://iquilezles.org/articles/raymarchingdf/
// (Quilez, "Raymarching SDFs".)
var<private> ball_tree: bool;
fn scene_ball(p: vec3<f32>, dy: f32, h: f32, t: f32) -> f32 {
    let terrain = STEP_FACTOR * dy;
    ball_tree = false;
    if (!FEATURE_TREES || t > TREE_FAR) {
        return terrain;
    }
    let free = canopy_free(p.y, dy, h);
    if (free >= terrain) {
        return terrain;
    }
    let skip = tree_skip(dy);
    let tree = max(free, min(forest_sdf(p.xz, dy, forest_line(p.xz, h), tree_fade(t)).d, skip) * TREE_STEP);
    if (tree < terrain) {
        ball_tree = true;
        return tree;
    }
    return terrain;
}

// The distance along the ray (ro, rd) to the scene, the terrain and the
// forest on it, or -1 for none within FAR. Steps of the safe ball
// (scene_ball): proportional to the height above the terrain, or the
// distance to the nearest tree where that is less; at a crossing (below
// the terrain), the secant between the last point above and the first
// below, twice, finds the surface.
//
// Over-relaxed: the safe ball around a point holds nothing (the terrain's
// for slopes up to 2.68), so the safe step is its radius. The march steps
// RELAX times it instead, and checks at the new point that the two balls
// still overlap, which proves the step jumped over nothing; when they do
// not, it goes back to the safe step from the last point, and relaxes
// again after it. So it is as safe as the plain march (on the same slope
// bound), in fewer steps where the scene falls away from the ray.
// Source: quilez2002raymarching https://iquilezles.org/articles/terrainmarching/
// (Quilez, "Raymarching terrains".)
// Source: keinert2014enhanced https://doi.org/10.2312/stag.20141233
// (Keinert et al., "Enhanced Sphere Tracing", STAG 2014: over-relaxed
// sphere tracing with the overlap check.)
//
// It starts at t_start (the cone pre-pass's distance; NEAR without it).
// If its first point is below the terrain or inside a tree, the start
// distance failed (it rests on the same slope bound as the march, which
// the steepest 1% of the terrain exceeds), and the ray is marched again
// from NEAR.
fn march(ro: vec3<f32>, rd: vec3<f32>, t_start: f32) -> f32 {
    var t = max(NEAR, t_start);
    let begun_late = t > NEAR;
    march_hit_tree = false;
    // From above the highest terrain, skip to where the ray comes down to it.
    if (ro.y > TERRAIN_TOP) {
        if (rd.y >= 0.0) {
            return -1.0;
        }
        t = max(t, (ro.y - TERRAIN_TOP) / -rd.y);
    }
    var t_prev = t;
    var dy_prev = 0.0;
    var ball_prev = 0.0;
    var relaxed = false;
    var step = 0.0;
    march_steps = 0;
    march_octaves = 0.0;
    march_restarts = 0;
    var first = true;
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
        let h = terrain_height(p.xz, oct);
        let dy = p.y - h;
        let ball = scene_ball(p, dy, h, t);
        if (first && begun_late && (dy < 0.0 || ball < 0.0)) {
            first = false;
            march_restarts = 1;
            t = NEAR;
            continue;
        }
        first = false;
        // The last step was relaxed: if the safe balls around its two ends
        // do not overlap, it may have jumped over something; go back to
        // the safe step from the last point.
        if (relaxed && ball_prev + abs(ball) < step) {
            relaxed = false;
            t = t_prev + ball_prev;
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
        if (ball_tree && ball < HIT_PER_METER * t) {
            // A tree (or inside one, past a step the slope bound did not
            // hold for): near enough to call a hit. The ball is TREE_STEP
            // times the distance, so the hit is within HIT_PER_METER * t /
            // TREE_STEP of the crown, about 0.78 of a pixel (the terrain's,
            // 0.62): silhouettes grow by that much.
            march_hit_tree = true;
            march_hit_ground = h;
            return t;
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
        ball_prev = ball;
        // Over-relaxed everywhere, trees included: plain sphere tracing
        // near trees cost 11% more steps and the march test finds no ray
        // passing into a tree either way (app-mvp.md, Step notes, step 3b).
        relaxed = true;
        step = RELAX * ball;
        t += step;
    }
    // Out of steps: call it a hit if the ray ended near the ground (fog
    // covers it), so grazing rays do not show sky through hills.
    return select(-1.0, t, dy_prev < 0.02 * t);
}

// ---- The cone pre-pass -----------------------------------------------------

// The distance at which the pixel at `frag` may start its march: its
// block's cone distance (no terrain or tree lies on the ray before it, on
// the march's slope bound), or NEAR without the pre-pass. FAR or more:
// the ray meets nothing.
fn start_distance(frag: vec2<f32>) -> f32 {
    if (FEATURE_CONE) {
        return textureLoad(cone_tex, vec2<i32>(frag) / CONE_BLOCK, 0).r;
    }
    return NEAR;
}

// One ray through the center of a CONE_BLOCK-square block of pixels,
// marched with balls that hold the whole block's rays
// (march-start-bounds.md, Design, "Soundness"). Every pixel ray of the
// block is within `delta * t` of the central ray's point at distance t
// (|rd_i - rd_c| <= delta; cone_delta); the safe ball of radius rho
// around that point holds no terrain and no tree (scene_ball: the
// march's slope bound, and the trees' distance); so a step of
// (rho - delta * t) / (1 + delta) keeps every block ray's segment inside
// it. The march stops where the ball no longer comfortably holds the cone
// (its slack below a quarter of its radius), and the block's rays start
// there. With the forest, the ball is the scene's, so the block's rays
// start near the canopy, not near the ground under it.
// Source: amanatides1984ray https://doi.org/10.1145/964965.808589
// (Amanatides, "Ray Tracing with Cones", SIGGRAPH 1984: a cone per pixel
// set, intersected as a whole.)
// Source: sevenfulcrum2012rendering https://www.fulcrum-demo.org/wp-content/uploads/2012/04/Cone_Marching_Mandelbox_by_Seven_Fulcrum_LongVersion.pdf
// (Seven/Fulcrum, "Cone Marching Mandelbox", 2012: a coarse cone-marched
// pass giving the finer passes their start distance: passes of rising
// resolution, each starting from the last's depth, before the per-pixel
// march.)
fn cone_start(ro: vec3<f32>, rd: vec3<f32>, delta: f32) -> f32 {
    var t = NEAR;
    march_steps = 0;
    march_octaves = 0.0;
    for (var i = 0; i < 160; i++) {
        if (t > FAR) {
            return t;
        }
        let p = ro + rd * t;
        // Every block ray is above the terrain's top and rising.
        if (p.y - delta * t > TERRAIN_TOP && rd.y - delta >= 0.0) {
            return 2.0 * FAR;
        }
        let oct = lod_octaves(t);
        march_steps += 1;
        march_octaves += ceil(oct);
        let h = terrain_height(p.xz, oct);
        let rho = scene_ball(p, p.y - h, h, t);
        let slack = rho - delta * t;
        if (slack < 0.25 * rho) {
            return t;
        }
        t += slack / (1.0 + delta);
    }
    return t;
}

// The most a block ray's direction differs from the central ray's: the
// farthest pixel centers are 1.5 pixels off in x and in y, and on the
// image plane at distance 1 a pixel is 2 tan(fov/2) / rows; two directions
// at least 1 long differ, normalized, by at most their difference. 1%
// over, for rounding.
fn cone_delta() -> f32 {
    let half = 0.5 * f32(CONE_BLOCK - 1);
    return 1.01 * half * sqrt(2.0) * 2.0 * tan(0.5 * u.fov_y) / u.resolution.y;
}

// The cone pre-pass's fragment shader: one texel per block, its start
// distance (scene.rs, ConePass).
@fragment
fn fs_cone(@builtin(position) frag: vec4<f32>) -> @location(0) vec4<f32> {
    let block = floor(frag.xy);
    let center = block * f32(CONE_BLOCK) + vec2<f32>(0.5 * f32(CONE_BLOCK));
    let t = cone_start(u.cam_pos, camera_ray(center), cone_delta());
    return vec4<f32>(t, 0.0, 0.0, 1.0);
}

// ---- The forest ------------------------------------------------------------

// Conifers, one per TREE_CELL square of the ground, each a cone standing
// on the terrain (app-mvp.md, Design, "Forest"). The tree's shape is
// measured in the terrain's frame: the height of a point above the
// terrain under it, y = p.y - h(p.xz), stands in for its height above the
// tree's foot, so the march needs no extra terrain evaluation per tree
// (the trees shear a little on slopes; the forest grows only low, where
// the slopes are gentle). The cones widen downwards without end, into
// the ground, so the forest is a height field on the terrain, and the
// march marches both at once (scene_ball).
const TREE_CELL: f32 = 10.0;
// A tree's foot is at most this fraction of a cell from the cell's center.
const TREE_JITTER: f32 = 0.2;
// Trees are 55% to 100% of this tall (m), and their cone's base radius is
// TREE_RADIUS times their height (narrow, as spruce and fir are).
const TREE_MAX_HEIGHT: f32 = 24.0;
const TREE_RADIUS: f32 = 0.22;
// forest_sdf reads the 2x2 cells whose centers are nearest the point;
// every other cell's center is at least a cell away, so every other
// tree's foot is at least TREE_FAR_FOOT away horizontally. Every tree
// lies inside the tallest tree's cone standing on its foot (the cones
// share their angle, and widen downwards), so the other trees are at
// least tree_skip(y) away (2.7 m at the ground, 7.8 m at the canopy's
// top): forest_sdf's distance holds up to it.
const TREE_FAR_FOOT: f32 = TREE_CELL * (1.0 - TREE_JITTER);
const TREE_SKIP: f32 = TREE_FAR_FOOT - TREE_RADIUS * TREE_MAX_HEIGHT;
// The forest grows where the terrain is below FOREST_LINE, thinning over
// the 300 m below it; the line wanders by FOREST_WANDER with value noise,
// so no tree stands where the terrain is above FOREST_TOP.
const FOREST_LINE: f32 = 820.0;
const FOREST_WANDER: f32 = 100.0;
const FOREST_TOP: f32 = FOREST_LINE + FOREST_WANDER;
// No part of a tree is above this altitude.
const CANOPY_TOP: f32 = FOREST_TOP + TREE_MAX_HEIGHT;
// Trees are marched to this distance and sink into the ground over its
// last 30% (a tree there is a pixel or two across); farther, the valleys'
// dark forest floor stands in for them (albedo).
const TREE_FAR: f32 = 4000.0;
// The safe ball near trees is this fraction of the tree distance.
// Empirical, not a bound: the distance is measured in the terrain's
// frame, whose vertical is stretched by sqrt(1 + S^2) on a slope S, which
// 0.8 covers only up to S = 0.75; and the forest line and the far fade
// (forest_line, tree_fade), which change a tree's size with the terrain's
// height and the distance, add roughly 0.45 S + 0.17 more (the review of
// PR #15's estimate), so no slope is covered by proof. The march test
// counts the rays that pass into a tree (a hit more than 2.5 m, a
// quarter of the spacing, beyond the reference's): none at the three
// poses (app-mvp.md, Step notes, step 3b).
const TREE_STEP: f32 = 0.8;

// A 2D integer hash: two u32 from two.
// Source: https://jcgt.org/published/0009/03/02/
// (Jarzynski and Olano, "Hash Functions for GPU Rendering", JCGT 2020:
// pcg2d. No dreamfly.bib key yet: bibtool cannot add it, sally_workflow
// issue 30.)
fn pcg2d(v_in: vec2<u32>) -> vec2<u32> {
    var v = v_in * 1664525u + 1013904223u;
    v.x += v.y * 1664525u;
    v.y += v.x * 1664525u;
    v = v ^ (v >> vec2<u32>(16u));
    v.x += v.y * 1664525u;
    v.y += v.x * 1664525u;
    v = v ^ (v >> vec2<u32>(16u));
    return v;
}

// A tree cell's four random numbers in [0, 1): its foot's offset (x, y),
// its height (z) and its threshold against the forest's density (w). From
// a hash of the cell, not the lattice texture: the lattice repeats every
// 256 cells (2.56 km of trees), the hash every 2^32.
fn tree_cell(c: vec2<i32>) -> vec4<f32> {
    let h = pcg2d(bitcast<vec2<u32>>(c) + vec2<u32>(0x9e3779b9u, 0x7f4a7c15u));
    return vec4<f32>(
        f32(h.x >> 16u),
        f32(h.x & 0xffffu),
        f32(h.y >> 16u),
        f32(h.y & 0xffffu),
    ) * (1.0 / 65536.0);
}

// The forest's density in [0, 1] is the product of two terms, both ours
// (no published source). forest_line: where the terrain is at height h,
// at xz, full below the wandering line, none above it, thinning over the
// 300 m below it (gently: tree heights follow it, and the march's ball
// needs them to change slowly; TREE_STEP).
fn forest_line(xz: vec2<f32>, h: f32) -> f32 {
    let v = value_noise(xz * 0.002, vec2<i32>(0)).x;            // 500 m patches
    return 1.0 - smoothstep(FOREST_LINE - 300.0, FOREST_LINE, h + FOREST_WANDER * v);
}

// forest_clearing: clearings in 250 m patches, the other term, from
// value noise w (value_noise at xz * CLEARING_SCALE). Taken at a tree's
// foot (tree_at), so it fixes each tree's size: taken at the point being
// shaded, a clearing's edge would change the trees' heights by meters per
// meter and break the march's ball.
const CLEARING_SCALE: f32 = 0.004;
fn clearing_of(w: f32) -> f32 {
    return smoothstep(-0.75, -0.45, w);
}
fn clearing_noise(xz: vec2<f32>) -> vec3<f32> {
    return value_noise(xz * CLEARING_SCALE, vec2<i32>(91, 7));
}
fn forest_clearing(xz: vec2<f32>) -> f32 {
    return clearing_of(clearing_noise(xz).x);
}

// The forest's density at xz, where the terrain is at height h (for the
// forest floor).
fn forest_density(xz: vec2<f32>, h: f32) -> f32 {
    return forest_line(xz, h) * forest_clearing(xz);
}

// The signed distance from (r, y) to a cone with its apex at height
// `height` on the axis r = 0, widening downwards to radius `radius` at
// y = 0 (and on, below the ground): the distance to its side line, or
// to the apex above it. Exact outside the cone.
// Source: quilez2026distance https://iquilezles.org/articles/distfunctions/
// (Quilez, "Distance functions": the cone, reduced to 2D in (r, y).)
fn cone_sdf(q: vec2<f32>, height: f32, radius: f32) -> f32 {
    let qa = q - vec2<f32>(0.0, height);
    let side = vec2<f32>(radius, -height);
    if (dot(qa, side) < 0.0) {
        return length(qa);
    }
    return dot(qa, vec2<f32>(height, radius)) / length(side);
}

// One tree: its cell's foot and height where the forest line's term is
// `line` (forest_line, at the point being shaded), shrunk by `fade`
// (distance). The clearing noise at the foot is extrapolated from `w`,
// the noise and its gradient at xz (clearing_noise): one texture read
// for the four trees forest_sdf looks at, not four; within 10 m of a
// 250 m pattern the extrapolation's error is second order, and so is how
// it moves the tree as xz moves. xy: the foot in meters, z: height, w:
// the tree's random tint.
fn tree_at(c: vec2<i32>, line: f32, w: vec3<f32>, xz: vec2<f32>, fade: f32) -> vec4<f32> {
    let r = tree_cell(c);
    let foot = (vec2<f32>(c) + 0.5 + (r.xy - 0.5) * (2.0 * TREE_JITTER)) * TREE_CELL;
    let density = line * clearing_of(w.x + CLEARING_SCALE * dot(w.yz, foot - xz));
    // A tree stands where the density is above its cell's threshold,
    // growing in over the next 0.4: thinner, lower trees at the forest's
    // edges, and gaps everywhere.
    let size = smoothstep(0.75 * r.w, 0.75 * r.w + 0.4, density) * fade;
    let height = TREE_MAX_HEIGHT * (0.55 + 0.45 * r.z) * size;
    return vec4<f32>(foot, height, r.x * 0.7 + r.z * 0.3);
}

// The distance from a point at xz, y above the terrain, to the nearest
// tree (to tree_skip(y); beyond it, at least that), and that tree's
// height and tint (forest_sdf.yz). Domain repetition: only the 2x2 cells
// whose centers are nearest the point are read (TREE_FAR_FOOT says why).
// Source: quilez2023domain https://iquilezles.org/articles/sdfrepetition/
// (Quilez, "Domain Repetition": one cell's shape, repeated, with a random
// offset per cell, checking the neighbouring cells.)
struct Tree {
    d: f32,
    height: f32,
    tint: f32,
    foot: vec2<f32>,
}
fn forest_sdf(xz: vec2<f32>, y: f32, line: f32, fade: f32) -> Tree {
    let base = vec2<i32>(floor(xz / TREE_CELL - 0.5));
    let w = clearing_noise(xz);
    var best = Tree(1e9, 0.0, 0.0, xz);
    for (var j = 0; j < 2; j++) {
        for (var i = 0; i < 2; i++) {
            let tree = tree_at(base + vec2<i32>(i, j), line, w, xz, fade);
            let q = vec2<f32>(length(xz - tree.xy), y);
            var d = length(q);
            if (tree.z > 0.01) {
                d = cone_sdf(q, tree.z, TREE_RADIUS * tree.z);
            }
            if (d < best.d) {
                best = Tree(d, tree.z, tree.w, tree.xy);
            }
        }
    }
    return best;
}

// The outward normal of the tree `tree` at a point at xz, y above the
// ground: the cone's, exact (the gradient of cone_sdf): its side's normal
// turned to face the point, or the direction from its apex. The terrain's
// frame is taken as level.
fn tree_normal(tree: Tree, xz: vec2<f32>, y: f32) -> vec3<f32> {
    let v = xz - tree.foot;
    let r = length(v);
    let dir = select(vec2<f32>(1.0, 0.0), v / r, r > 1e-4);
    let qa = vec2<f32>(r, y - tree.height);
    let radius = TREE_RADIUS * tree.height;
    var n2 = normalize(vec2<f32>(tree.height, radius));
    if (dot(qa, vec2<f32>(radius, -tree.height)) < 0.0) {
        n2 = normalize(qa + vec2<f32>(1e-6, 0.0));
    }
    return vec3<f32>(n2.x * dir.x, n2.y, n2.x * dir.y);
}

// How far the point p, dy above the terrain of height h, is from every
// tree, whatever the trees: the largest of three balls that hold none.
// Above the canopy's top altitude (exact); above the canopy's top surface,
// h + TREE_MAX_HEIGHT (the march's ball, on the same slope bound: that
// surface is the terrain raised); and where the terrain is above
// FOREST_TOP, the horizontal distance the terrain needs to come down to it
// (again at slope 2.68, STEP_FACTOR). Ours, from the march's ball.
fn canopy_free(py: f32, dy: f32, h: f32) -> f32 {
    return max(py - CANOPY_TOP, STEP_FACTOR * max(dy - TREE_MAX_HEIGHT, h - FOREST_TOP));
}

// The least distance from a point y above the ground to a tree outside
// the 2x2 cells forest_sdf reads (TREE_FAR_FOOT): at least TREE_SKIP.
fn tree_skip(y: f32) -> f32 {
    return cone_sdf(vec2<f32>(TREE_FAR_FOOT, y), TREE_MAX_HEIGHT, TREE_RADIUS * TREE_MAX_HEIGHT);
}

// The trees' shrink factor at distance t (TREE_FAR).
fn tree_fade(t: f32) -> f32 {
    return 1.0 - smoothstep(0.7 * TREE_FAR, TREE_FAR, t);
}

// ---- Shadows ---------------------------------------------------------------

// The soft shadow march towards the sun: at most SHADOW_STEPS steps, to
// SHADOW_FAR or above TERRAIN_TOP, each at least SHADOW_GROWTH of the
// distance so far, so the steps grow geometrically (with the sun 20
// degrees up, a peak's shadow reaches about 10 km). Growth 0.15 left
// stripes where a ray grazes a ridge far out (the step passes over it);
// 0.05 matches a fine march (app-mvp.md, Step notes, step 3b, "Long
// shadows"). The penumbra is SHADOW_K * dy / s, about 1 / SHADOW_K
// radians wide.
const SHADOW_STEPS: i32 = 96;
const SHADOW_FAR: f32 = 12000.0;
const SHADOW_GROWTH: f32 = 0.05;
const SHADOW_K: f32 = 16.0;

// The octaves a shadow ray needs s meters from its origin: its finest
// cell at least s, so the octaves it leaves out are small against the
// ray's distance (a penumbra's width grows with it).
fn shadow_octaves(s: f32) -> f32 {
    return clamp(log2(1.0 / (TERRAIN_SCALE * max(s, 1e-3))), 3.0, TERRAIN_MAX_OCTAVES);
}

// The shadow ray's origin for a terrain point p hit at distance t: lifted
// above the surface by more than the hit's error (a hit stops within
// HIT_PER_METER * t of it), so the shadow never starts inside the terrain
// (the march test checks it).
fn shadow_origin(p: vec3<f32>, t: f32) -> vec3<f32> {
    return p + vec3<f32>(0.0, 0.003 * t + 0.05, 0.0);
}

// The terrain's soft shadow at o, a point seen from distance t: 1 lit, 0
// shadowed. March towards the sun: steps of twice the slope bound's safe
// step (2 * STEP_FACTOR * dy) or SHADOW_GROWTH of the distance, whichever
// is longer; the nearest the ray passes to the terrain relative to its
// distance, SHADOW_K * dy / s, gives the penumbra (dy, the height above
// the terrain, stands for the distance to it). Octaves: the hit's own near
// the origin, fewer farther out (shadow_octaves). The test
// terrain_shadows_reach_as_far_as_a_long_march (scene.rs) compares it with
// a fine march to 20 km.
// Source: quilez2010soft https://iquilezles.org/articles/rmshadows/
// (Quilez, "Soft Shadows in Raymarched SDFs": the penumbra from the
// nearest miss, k * d / t.)
var<private> shadow_octaves_used: f32;
fn terrain_shadow(o: vec3<f32>, t: f32) -> f32 {
    let oct0 = lod_octaves(t);
    shadow_octaves_used = 0.0;
    var res = 1.0;
    var s = 0.0;
    for (var i = 0; i < SHADOW_STEPS; i++) {
        let q = o + u.sun_dir * s;
        if (q.y > TERRAIN_TOP || s > SHADOW_FAR) {
            break;
        }
        let oct = min(oct0, shadow_octaves(s));
        shadow_octaves_used += ceil(oct);
        let dy = q.y - terrain_height(q.xz, oct);
        if (dy < 0.0) {
            return 0.0;
        }
        if (s > 0.0) {
            res = min(res, SHADOW_K * dy / s);
            if (res < 0.01) {
                return 0.0;
            }
        }
        s += max(2.0 * STEP_FACTOR * dy, 0.5 + SHADOW_GROWTH * s);
    }
    return smoothstep(0.0, 1.0, res);
}

// The trees' soft shadow at o, y0 above the terrain, in a forest of
// density `density`: the same penumbra rule against forest_sdf, with the
// ground taken as flat along the ray (it leaves the canopy within about
// 70 m), so it costs no terrain evaluation.
// Source: quilez2010soft https://iquilezles.org/articles/rmshadows/
// (Quilez, "Soft Shadows in Raymarched SDFs".)
fn canopy_shadow(o: vec3<f32>, y0: f32, line: f32, fade: f32) -> f32 {
    var res = 1.0;
    var s = 0.2;
    for (var i = 0; i < 8; i++) {
        let y = y0 + u.sun_dir.y * s;
        if (y > TREE_MAX_HEIGHT) {
            break;
        }
        let d = min(forest_sdf(o.xz + u.sun_dir.xz * s, y, line, fade).d, tree_skip(y));
        res = min(res, 4.0 * d / s);
        if (res < 0.01) {
            return 0.0;
        }
        s += max(d, 0.5);
    }
    return smoothstep(0.0, 1.0, res);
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

    // Vegetation on gentle slopes below about 1,100 m; the forest's floor
    // where the trees grow (forest_density): dark needles and shade, and,
    // beyond TREE_FAR, the trees' color seen from afar.
    let veg_slope = smoothstep(0.78, 0.90, n.y + 0.05 * w);
    let veg_alt = 1.0 - smoothstep(950.0, 1150.0, p.y + 150.0 * v);
    let veg = mix(grass, forest, forest_density(p.xz, p.y));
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

// Light reaching a surface with normal n: a key light (the sun), times
// its soft shadow `shadow`; a fill from the sky dome (more for normals
// facing up) and a bounce from the ground opposite the sun, which keeps
// shadowed slopes from going black, both times the occlusion `occ`.
// Source: quilez2013outdoors https://iquilezles.org/articles/outdoorslighting/
// (Quilez, "Outdoors lighting": sun, sky and indirect terms; the key light
// shadowed, the fill occluded.)
fn lighting(n: vec3<f32>, shadow: f32, occ: f32) -> vec3<f32> {
    let sun = max(dot(n, u.sun_dir), 0.0) * shadow;
    let sky = clamp(0.5 + 0.5 * n.y, 0.0, 1.0);
    // The ground opposite the sun, horizontal; with the sun straight up
    // there is no "opposite" (0/0), and the bounce term is dropped.
    let away = vec3<f32>(-u.sun_dir.x, 0.0, -u.sun_dir.z);
    let len = length(away);
    let back = select(vec3<f32>(0.0), away / len, len > 1e-4);
    let bounce = clamp(dot(n, back), 0.0, 1.0) * clamp(1.0 - n.y, 0.0, 1.0);
    return sun * SUN_COLOR + (sky * SKY_COLOR * 0.35 + bounce * BOUNCE_COLOR) * occ;
}

const FOG_DENSITY: f32 = 0.00012;   // per meter, at y = 0
const FOG_FALLOFF: f32 = 0.0007;    // per meter: density halves every 1 km
const FOG_COLOR: vec3<f32> = vec3<f32>(0.75, 0.85, 1.0);
const FOG_SUN_COLOR: vec3<f32> = vec3<f32>(1.3, 1.1, 0.8);
// Beyond this fraction of FAR the terrain fades into the background (what
// a ray that misses shows), fully at FAR, so the view's cut-off never
// shows, whatever the fog's height falloff leaves (app-mvp.md, Step notes,
// step 2: from 2 km up the fog alone covered only half of it).
const FAR_FADE: f32 = 0.5;

// The fog's color along rd: the sky's at the horizon, turning towards the
// sun's color looking towards the sun.
// Source: quilez2010better https://iquilezles.org/articles/fog/
// (Quilez, "Better fog": sun-colored inscattering.)
fn fog_color(rd: vec3<f32>) -> vec3<f32> {
    let sun = pow(max(dot(rd, u.sun_dir), 0.0), 8.0);
    return mix(FOG_COLOR, FOG_SUN_COLOR, sun);
}

const SKY_ZENITH: vec3<f32> = vec3<f32>(0.10, 0.25, 0.75);
const SUN_DISC: vec3<f32> = vec3<f32>(40.0, 34.0, 26.0);
// The sun's disc: 0.89 to 1.15 degrees across (2 acos of SUN_COS_INNER
// and SUN_COS_OUTER), about twice the real sun's 0.53, so a pixel of
// 0.08 degrees still draws it round, with a soft edge; cos of its radius
// and of its edge's start.
const SUN_COS_OUTER: f32 = 0.99995;
const SUN_COS_INNER: f32 = 0.99997;

// The sky seen along rd: the fog's color at the horizon (so the terrain's
// fade into the background meets it), deepening to the zenith's blue
// above it; a glow around the sun (a broad and a narrow lobe) and its
// disc. Off (FEATURE_SKY), the horizon's color everywhere. The glow
// builds on "Better fog", which colors the fog towards the sun by a power
// of the cosine between the ray and the sun (fog_color); the article
// varies that exponent with distance, which with the right settings fakes
// glowing or blooming, while our glow's two lobes are fixed exponents in
// angle, our own. The gradient and the sun's disc (a smoothstep on the same
// cosine at the sun's angular radius) are ours: no source read describes
// them. "Outdoors lighting" treats the sky as the fill light only, not as
// what is seen, so it is not cited here.
// Source: quilez2010better https://iquilezles.org/articles/fog/
// (Quilez, "Better fog": the power of the cosine to the sun the glow
// builds on.)
fn sky(rd: vec3<f32>) -> vec3<f32> {
    let horizon = fog_color(rd);
    if (!FEATURE_SKY) {
        return horizon;
    }
    let up = max(rd.y, 0.0);
    var col = mix(horizon, SKY_ZENITH, 1.0 - exp(-4.0 * up));
    let c = max(dot(rd, u.sun_dir), 0.0);
    col += vec3<f32>(1.0, 0.7, 0.4) * (0.25 * pow(c, 12.0) + 0.6 * pow(c, 300.0));
    col += SUN_DISC * smoothstep(SUN_COS_OUTER, SUN_COS_INNER, c);
    return col;
}

// Fog over the distance t along (ro, rd), for a density that falls off
// exponentially with height, d(y) = a exp(-b y); its integral along the
// ray is closed-form:
//   a exp(-b ro.y) (1 - exp(-b rd.y t)) / (b rd.y).
// Its color turns towards the sun's when looking towards the sun.
// Source: quilez2010better https://iquilezles.org/articles/fog/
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
    return mix(col, fog_color(rd), amount);
}

// What a ray that meets nothing shows: the sky, fogged over FAR.
fn background(ro: vec3<f32>, rd: vec3<f32>) -> vec3<f32> {
    if (FEATURE_FOG) {
        return apply_fog(sky(rd), ro, rd, FAR);
    }
    return sky(rd);
}

// A surface's color c at distance t, fogged, then faded into the
// background towards FAR (FAR_FADE; ours).
fn atmosphere(c: vec3<f32>, ro: vec3<f32>, rd: vec3<f32>, t: f32) -> vec3<f32> {
    if (!FEATURE_FOG) {
        return c;
    }
    let fogged = apply_fog(c, ro, rd, t);
    return mix(fogged, background(ro, rd), smoothstep(FAR_FADE * FAR, FAR, t));
}

// Filmic tone map: Narkowicz's rational fit of the ACES curve, from linear
// scene radiance to [0, 1] linear display values.
// Source: narkowicz2016aces https://knarkowicz.wordpress.com/2016/01/06/aces-filmic-tone-mapping-curve/
// (Narkowicz, "ACES Filmic Tone Mapping Curve", 2016.)
fn tone_map(x: vec3<f32>) -> vec3<f32> {
    return clamp((x * (2.51 * x + 0.03)) / (x * (2.43 * x + 0.59) + 0.14), vec3<f32>(0.0), vec3<f32>(1.0));
}

// ---- Entry points ---------------------------------------------------------

// The full-screen triangle: three vertices made from the vertex index, with
// no vertex buffer, covering the viewport with one triangle instead of two
// (no diagonal seam where pixel quads would be shaded twice).
// Source: https://www.gdcvault.com/play/1020624/Advanced-Visual-Effects-with-DirectX
// (Video: "Advanced Visual Effects with DirectX 11: Vertex Shader Tricks -
// New Ways to Use the Vertex Shader to Improve Performance", Bill Bilodeau
// (AMD), GDC Vault, GDC 2014. No dreamfly.bib entry: a talk known only as
// a recording is a video footnote, never an entry; tex/STYLE-project.md.)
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

// The color of the terrain hit at p, distance t along rd.
fn shade_terrain(p: vec3<f32>, t: f32) -> vec3<f32> {
    if (!FEATURE_SHADING) {
        return vec3<f32>(0.1);
    }
    // The normal from the fbm's analytic gradient, with more octaves than
    // the march used: n = normalize(-dh/dx, 1, -dh/dz).
    let f = terrain_fbm(p.xz, min(lod_octaves(t) + SHADING_EXTRA_OCTAVES, SHADING_MAX_OCTAVES));
    let n = normalize(vec3<f32>(-f.y, 1.0, -f.z));
    var shadow = 1.0;
    var occ = 1.0;
    if (FEATURE_SHADOWS) {
        let o = shadow_origin(p, t);
        if (dot(n, u.sun_dir) > 0.0) {
            shadow = terrain_shadow(o, t);
        }
    }
    if (FEATURE_TREES && p.y < FOREST_TOP && t < TREE_FAR) {
        // Under the trees: the canopy's shade, and less of the sky.
        let line = forest_line(p.xz, p.y);
        let density = line * forest_clearing(p.xz);
        let fade = tree_fade(t);
        occ = 1.0 - 0.6 * density * fade;
        if (FEATURE_SHADOWS && shadow > 0.0 && density > 0.0) {
            shadow *= canopy_shadow(shadow_origin(p, t), 0.0, line, fade);
        }
    }
    return albedo(p, n) * lighting(n, shadow, occ);
}

// The color of a tree hit at p, distance t along rd, the terrain under
// it at height h: its normal from its cone (tree_normal).
fn shade_tree(p: vec3<f32>, t: f32, h: f32) -> vec3<f32> {
    if (!FEATURE_SHADING) {
        return vec3<f32>(0.08);
    }
    let y = p.y - h;
    let line = forest_line(p.xz, h);
    let fade = tree_fade(t);
    let tree = forest_sdf(p.xz, y, line, fade);
    let n = tree_normal(tree, p.xz, y);
    // Dark needles, a little bluer or yellower per tree; the lower
    // branches in the crown's own shade, the inside of the forest darker
    // still (an occlusion that grows towards the ground); and whorls of
    // branches, bands about 1.8 m apart, each darker under its tips, faded
    // out where a band is under two pixels. All ours.
    let alb = mix(vec3<f32>(0.016, 0.032, 0.020), vec3<f32>(0.030, 0.040, 0.016), tree.tint);
    let rel = clamp(y / max(tree.height, 1.0), 0.0, 1.0);
    let band = fract(y / 1.8 + 7.0 * tree.tint);
    let whorl = mix(1.0, 0.55 + 0.45 * smoothstep(0.0, 0.7, band), 1.0 - smoothstep(0.3, 0.6, HIT_PER_METER * t));
    let occ = mix(0.25, 1.0, rel * rel);
    var shadow = 1.0;
    if (FEATURE_SHADOWS) {
        let o = p + n * (0.05 + 0.002 * t);
        if (dot(n, u.sun_dir) > -0.2) {
            shadow = terrain_shadow(o + vec3<f32>(0.0, 0.003 * t, 0.0), t);
            if (shadow > 0.0) {
                shadow *= canopy_shadow(o, y, line, fade);
            }
        } else {
            shadow = 0.0;
        }
    }
    // A little light wraps around the needles (they are not a solid
    // surface): the sun term from a normal bent towards the sun.
    let nw = normalize(n + 0.5 * u.sun_dir);
    return alb * whorl * lighting(nw, shadow, occ);
}

@fragment
fn fs_main(@builtin(position) frag: vec4<f32>) -> @location(0) vec4<f32> {
    let ro = u.cam_pos;
    let rd = camera_ray(frag.xy);
    var t = -1.0;
    if (FEATURE_TERRAIN) {
        let t0 = start_distance(frag.xy);
        if (t0 < FAR) {
            t = march(ro, rd, t0);
        }
    }
    var col: vec3<f32>;
    if (t > 0.0 && march_hit_tree) {
        col = atmosphere(shade_tree(ro + rd * t, t, march_hit_ground), ro, rd, t);
    } else if (t > 0.0) {
        col = atmosphere(shade_terrain(ro + rd * t, t), ro, rd, t);
    } else {
        col = background(ro, rd);
    }
    return vec4<f32>(tone_map(col), 1.0);
}
