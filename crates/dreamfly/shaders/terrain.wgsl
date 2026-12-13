// The terrain's height field, y = h(x, z) in meters: fbm of value noise
// with slope-damped octaves (app-mvp.md, Design, "Terrain").
//
// Prepended to scene.wgsl (WGSL has no includes) and to the compute shader
// of the CPU-reference test. src/terrain.rs ports terrain_height and
// terrain_fbm operation for operation; change both together (the test
// compares them; its tolerance is explained there).

const TERRAIN_SCALE: f32 = 0.00025;     // first octave: 4 km lattice cells
const TERRAIN_AMPLITUDE: f32 = 1500.0;  // meters per unit of the fbm sum
const TERRAIN_BASE: f32 = 700.0;        // meters at fbm = 0
const TERRAIN_MAX_OCTAVES: f32 = 11.0;  // geometry near the camera
const TERRAIN_LACUNARITY: f32 = 2.0;
const TERRAIN_ROT: vec2<f32> = vec2<f32>(0.8, 0.6);      // (cos, sin) between octaves
// Each octave's lattice is shifted by TERRAIN_SHIFT (small, so the octave's
// coordinates are as small as the point's: no precision lost) and reads
// its own cells, k * TERRAIN_OCTAVE_CELLS (an exact integer offset).
const TERRAIN_SHIFT: vec2<f32> = vec2<f32>(0.43, 0.29);
const TERRAIN_OCTAVE_CELLS: vec2<i32> = vec2<i32>(1619, 31337);

// The PCG hash; two dimensions by nesting, pcg(x + pcg(y)).
// Source: https://jcgt.org/published/0009/03/02/
// (Jarzynski and Olano, "Hash Functions for GPU Rendering", JCGT 2020.)
fn pcg(v: u32) -> u32 {
    let state = v * 747796405u + 2891336453u;
    let word = ((state >> ((state >> 28u) + 4u)) ^ state) * 277803737u;
    return (word >> 22u) ^ word;
}

// PROTOTYPE: candidate lattice hashes (cheaper-lattice proposal).
fn hash_pcg_nested(c: vec2<u32>) -> u32 {
    return pcg(pcg(c.y) + c.x);
}
fn hash_pcg1(c: vec2<u32>) -> u32 {
    return pcg(c.x + c.y * 2654435769u);
}
fn hash_pcg2d(c: vec2<u32>) -> u32 {
    var v = c * 1664525u + 1013904223u;
    v.x += v.y * 1664525u;
    v.y += v.x * 1664525u;
    v = v ^ (v >> vec2<u32>(16u));
    v.x += v.y * 1664525u;
    v.y += v.x * 1664525u;
    return v.y ^ (v.y >> 16u);
}
fn hash_xxhash32(c: vec2<u32>) -> u32 {
    var h = c.y + 374761393u + c.x * 3266489917u;
    h = 668265263u * ((h << 17u) | (h >> 15u));
    h = 2246822519u * (h ^ (h >> 15u));
    h = 3266489917u * (h ^ (h >> 13u));
    return h ^ (h >> 16u);
}
fn hash_iqint3(c: vec2<u32>) -> u32 {
    let q = 1103515245u * ((c >> vec2<u32>(1u)) ^ c.yx);
    return 1103515245u * (q.x ^ (q.y >> 3u));
}

// The random value at a lattice point, in [-1, 1): 24 bits of the hash,
// exact in f32 on CPU and GPU alike.
fn lattice(c: vec2<i32>) -> f32 {
    let h = hash_pcg_nested(bitcast<vec2<u32>>(c));
    return f32(h >> 8u) * (1.0 / 8388608.0) - 1.0;
}

// PROTOTYPE: a cell's four lattice values (a, b, c, e) at i, i + (1, 0),
// i + (0, 1) and i + (1, 1), by the hash or from the lattice texture.
fn lattice_corners(i: vec2<i32>) -> vec4<f32> {
    return corners_gather(i);
}

fn corners_hash(i: vec2<i32>) -> vec4<f32> {
    return vec4<f32>(
        lattice(i),
        lattice(i + vec2<i32>(1, 0)),
        lattice(i + vec2<i32>(0, 1)),
        lattice(i + vec2<i32>(1, 1)),
    );
}

// The texture's lattice by the hash: the same values, for measuring.
fn corners_wrapped(i: vec2<i32>) -> vec4<f32> {
    let mask = vec2<u32>(LATTICE_SIZE - 1u);
    let m0 = bitcast<vec2<u32>>(i) & mask;
    let m1 = (m0 + vec2<u32>(1u)) & mask;
    return vec4<f32>(
        lattice(bitcast<vec2<i32>>(m0)),
        lattice(bitcast<vec2<i32>>(vec2<u32>(m1.x, m0.y))),
        lattice(bitcast<vec2<i32>>(vec2<u32>(m0.x, m1.y))),
        lattice(bitcast<vec2<i32>>(m1)),
    );
}

// The lattice texture: LATTICE_SIZE^2 values, texel (x, y) holding the
// lattice value at (x, y); the lattice repeats every LATTICE_SIZE cells.
// The CPU fills it (terrain.rs, lattice_texture) with `lattice` itself.
const LATTICE_SIZE: u32 = 256u;
@group(1) @binding(0) var lattice_texture: texture_2d<f32>;
@group(1) @binding(1) var lattice_sampler: sampler;

// One gather: the 2x2 texels bilinear filtering would read at the corner
// between texels m and m + 1, (m + 1) / LATTICE_SIZE, exact in f32. The
// gather's components are (min x, max y), (max, max), (max, min),
// (min, min); the sampler repeats.
// Source: https://www.w3.org/TR/WGSL/#texturegather
fn corners_gather(i: vec2<i32>) -> vec4<f32> {
    let m = vec2<f32>(bitcast<vec2<u32>>(i) & vec2<u32>(LATTICE_SIZE - 1u));
    let g = textureGather(0, lattice_texture, lattice_sampler, (m + 1.0) * (1.0 / f32(LATTICE_SIZE)));
    return vec4<f32>(g.w, g.z, g.x, g.y);
}

// Four loads, wrapped by integer masks.
fn corners_load(i: vec2<i32>) -> vec4<f32> {
    let mask = vec2<u32>(LATTICE_SIZE - 1u);
    let m0 = bitcast<vec2<u32>>(i) & mask;
    let m1 = (m0 + vec2<u32>(1u)) & mask;
    return vec4<f32>(
        textureLoad(lattice_texture, m0, 0).x,
        textureLoad(lattice_texture, vec2<u32>(m1.x, m0.y), 0).x,
        textureLoad(lattice_texture, vec2<u32>(m0.x, m1.y), 0).x,
        textureLoad(lattice_texture, m1, 0).x,
    );
}

// Value noise and its analytic derivatives: (n, dn/dx, dn/dy), n in
// [-1, 1], reading the lattice shifted by `cells`. The quintic blend's first and second derivatives vanish at the
// cell's edges, so the derivative is continuous across lattice lines.
// Source: https://iquilezles.org/articles/morenoise/
// (Quilez, "Value noise derivatives".)
// Source: https://doi.org/10.1145/566654.566636
// (Perlin, "Improving Noise", SIGGRAPH 2002: the quintic blend.)
fn value_noise(p: vec2<f32>, cells: vec2<i32>) -> vec3<f32> {
    let f = floor(p);
    let i = vec2<i32>(f) + cells;
    let t = p - f;
    let u = t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
    let du = 30.0 * t * t * (t * (t - 2.0) + 1.0);
    let l = lattice_corners(i);
    let a = l.x;
    let b = l.y;
    let c = l.z;
    let e = l.w;
    let k1 = b - a;
    let k2 = c - a;
    let k3 = a - b - c + e;
    return vec3<f32>(
        a + k1 * u.x + k2 * u.y + k3 * u.x * u.y,
        du.x * (k1 + k3 * u.y),
        du.y * (k2 + k3 * u.x),
    );
}

// Value noise with its first and second derivatives, for terrain_fbm.
struct Noise2 {
    v: f32,
    d: vec2<f32>,
    // The Hessian (d2/dx2, d2/dxdy, d2/dy2).
    h: vec3<f32>,
}

// As value_noise, plus the Hessian, from the quintic's second derivative
// u'' = 60 t (2t^2 - 3t + 1).
// Source: https://iquilezles.org/articles/morenoise/
// (Quilez, "Value noise derivatives".)
fn value_noise_d2(p: vec2<f32>, cells: vec2<i32>) -> Noise2 {
    let f = floor(p);
    let i = vec2<i32>(f) + cells;
    let t = p - f;
    let u = t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
    let du = 30.0 * t * t * (t * (t - 2.0) + 1.0);
    let ddu = 60.0 * t * ((2.0 * t - 3.0) * t + 1.0);
    let l = lattice_corners(i);
    let a = l.x;
    let b = l.y;
    let c = l.z;
    let e = l.w;
    let k1 = b - a;
    let k2 = c - a;
    let k3 = a - b - c + e;
    var n: Noise2;
    n.v = a + k1 * u.x + k2 * u.y + k3 * u.x * u.y;
    n.d = vec2<f32>(du.x * (k1 + k3 * u.y), du.y * (k2 + k3 * u.x));
    n.h = vec3<f32>(ddu.x * (k1 + k3 * u.y), k3 * du.x * du.y, ddu.y * (k2 + k3 * u.x));
    return n;
}

// The terrain's height in meters at world xz from `octaves` octaves, for
// the march: terrain_fbm's height without its derivatives (same
// operations). A fractional count fades the last octave in by its
// fraction, so the level of detail can fall with distance without popping.
//
// Octave k adds 0.5^k n_k(p_k) / (1 + |d_k|^2), p_k = 2^k R^k p + shift,
// n_k reading its own cells,
// with d_k the gradient of the undamped sum of octaves 0..=k in the first
// octave's frame (amplitude x frequency is 1, so it is the sum of the
// octaves' noise gradients rotated back): smooth on steep slopes, rough on
// flat ground, as erosion leaves it.
// Source: https://iquilezles.org/articles/fbm/
// (Quilez, "fbm".)
// Source: https://iquilezles.org/articles/morenoise/
// (Quilez, "Value noise derivatives": slope-damped octaves.)
fn terrain_height(xz: vec2<f32>, octaves: f32) -> f32 {
    var q = xz * TERRAIN_SCALE; // 2^k R^k p
    var sum = 0.0;
    var gain = 1.0;
    var d = vec2<f32>(0.0);
    var rot = vec2<f32>(1.0, 0.0);
    let count = i32(ceil(octaves));
    for (var k = 0; k < count; k++) {
        let n = value_noise(q + TERRAIN_SHIFT, k * TERRAIN_OCTAVE_CELLS);
        let c = rot.x;
        let s = rot.y;
        let gx = c * n.y + s * n.z;
        let gy = c * n.z - s * n.y;
        d = vec2<f32>(d.x + gx, d.y + gy);
        let damp = 1.0 / (1.0 + (d.x * d.x + d.y * d.y));
        let fade = clamp(octaves - f32(k), 0.0, 1.0);
        sum += fade * (gain * n.x * damp);
        gain *= 1.0 / TERRAIN_LACUNARITY;
        q = vec2<f32>(
            TERRAIN_LACUNARITY * (TERRAIN_ROT.x * q.x - TERRAIN_ROT.y * q.y),
            TERRAIN_LACUNARITY * (TERRAIN_ROT.y * q.x + TERRAIN_ROT.x * q.y),
        );
        rot = vec2<f32>(c * TERRAIN_ROT.x - s * TERRAIN_ROT.y, s * TERRAIN_ROT.x + c * TERRAIN_ROT.y);
    }
    return TERRAIN_BASE + TERRAIN_AMPLITUDE * sum;
}

// The fbm with its exact gradient: (height in meters, dh/dx, dh/dz), for
// shading. The damping's own derivative is kept: grad damp_k =
// -2 damp_k^2 D_k d_k, with D_k = sum 2^i (R^i)^T H_i R^i the Jacobian of
// d_k (H_i octave i's Hessian). Dropping it gave flat, speckled normals
// (app-mvp.md, Step notes, step 2).
// Source: https://iquilezles.org/articles/fbm/
// (Quilez, "fbm".)
// Source: https://iquilezles.org/articles/morenoise/
// (Quilez, "Value noise derivatives": slope-damped octaves, analytic
// normals.)
fn terrain_fbm(xz: vec2<f32>, octaves: f32) -> vec3<f32> {
    var q = xz * TERRAIN_SCALE; // 2^k R^k p
    var sum = 0.0;
    var gain = 1.0;
    var freq = 1.0;
    var d = vec2<f32>(0.0);
    var dd = vec3<f32>(0.0); // Jacobian of d: (xx, xy, yy)
    var g = vec2<f32>(0.0);
    var rot = vec2<f32>(1.0, 0.0);
    let count = i32(ceil(octaves));
    for (var k = 0; k < count; k++) {
        let n = value_noise_d2(q + TERRAIN_SHIFT, k * TERRAIN_OCTAVE_CELLS);
        let c = rot.x;
        let s = rot.y;
        let gx = c * n.d.x + s * n.d.y;
        let gy = c * n.d.y - s * n.d.x;
        d = vec2<f32>(d.x + gx, d.y + gy);
        let damp = 1.0 / (1.0 + (d.x * d.x + d.y * d.y));
        let fade = clamp(octaves - f32(k), 0.0, 1.0);
        sum += fade * (gain * n.v * damp);
        dd = vec3<f32>(
            dd.x + freq * (n.h.x * c * c + 2.0 * n.h.y * c * s + n.h.z * s * s),
            dd.y + freq * (n.h.y * (c * c - s * s) + (n.h.z - n.h.x) * c * s),
            dd.z + freq * (n.h.x * s * s - 2.0 * n.h.y * c * s + n.h.z * c * c),
        );
        let kd = -2.0 * damp * damp * gain * n.v;
        g += fade * vec2<f32>(
            gx * damp + kd * (dd.x * d.x + dd.y * d.y),
            gy * damp + kd * (dd.y * d.x + dd.z * d.y),
        );
        gain *= 1.0 / TERRAIN_LACUNARITY;
        freq *= TERRAIN_LACUNARITY;
        q = vec2<f32>(
            TERRAIN_LACUNARITY * (TERRAIN_ROT.x * q.x - TERRAIN_ROT.y * q.y),
            TERRAIN_LACUNARITY * (TERRAIN_ROT.y * q.x + TERRAIN_ROT.x * q.y),
        );
        rot = vec2<f32>(c * TERRAIN_ROT.x - s * TERRAIN_ROT.y, s * TERRAIN_ROT.x + c * TERRAIN_ROT.y);
    }
    let slope = TERRAIN_AMPLITUDE * TERRAIN_SCALE;
    return vec3<f32>(TERRAIN_BASE + TERRAIN_AMPLITUDE * sum, slope * g);
}
