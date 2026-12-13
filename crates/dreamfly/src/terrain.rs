//! The terrain's height function on the CPU: a port of `terrain_height`
//! and `terrain_fbm` in `shaders/terrain.wgsl`, operation for operation,
//! evaluated with the octaves the camera height uses (app-mvp.md, Design,
//! "Camera").
//!
//! The height field is `y = h(x, z)` in meters: fractal Brownian motion
//! (fbm) of value noise, each octave damped by the slope of the octaves
//! before it, for an eroded look (Design, "Terrain"). The shader evaluates
//! up to `MAX_OCTAVES` octaves near the camera and fewer far away; this
//! port evaluates `CAMERA_OCTAVES`. The octaves it leaves out add at most
//! `fine_bound()` meters (see there), which the camera adds to its
//! clearance.
//!
//! The two must agree: `terrain_matches_the_shader` runs the WGSL functions
//! in a compute pass and compares (app-mvp.md, Validation). Change both
//! files together, keeping the order of operations, so the `f32` results
//! stay within its tolerance.

/// Horizontal frequency of the first octave in cycles per meter: its
/// lattice cells are 4 km wide, a mountain or a valley per cell or two.
pub const SCALE: f32 = 0.00025;

/// Vertical scale in meters: the fbm sum, in about `[-2, 2]`, times this.
pub const AMPLITUDE: f32 = 1500.0;

/// Height of the fbm's zero in meters.
pub const BASE: f32 = 700.0;

/// The most octaves the shader's geometry uses (near the camera). The
/// finest is `2^10` times the first's frequency: 3.9 m cells.
pub const MAX_OCTAVES: u32 = 11;

/// The octaves this port evaluates for the camera's height; the finest has
/// 15.6 m cells, so the camera feels every hill it flies over.
pub const CAMERA_OCTAVES: u32 = 9;

/// Each octave's frequency is this times the previous one's; its
/// amplitude is the inverse, so `amplitude × frequency` is the same for
/// every octave (fbm with Hurst exponent 1).
const LACUNARITY: f32 = 2.0;

/// The rotation between octaves, `(cos φ, sin φ)` with `φ ≈ 36.87°` (the
/// 3-4-5 triangle: exact in binary to within an ulp, and no lattice axis
/// lines up between octaves).
const ROT: (f32, f32) = (0.8, 0.6);

/// Each octave's lattice is shifted by this, in lattice units, so the
/// origin is not a lattice corner (where every octave's gradient is 0).
/// Small on purpose: added to `2^k R^k p` it keeps the octave's
/// coordinates as small as the point's own, so their `f32` precision is
/// the point's (a shift fed back each octave, `p ← 2Rp + shift`, grows as
/// `2^k · shift`: 27,500 lattice units at octave 10 for a shift of
/// (17.13, -31.71), as if every point were 107 km out).
const SHIFT: (f32, f32) = (0.43, 0.29);

/// Octave `k` reads the lattice at cell `+ k · OCTAVE_CELLS`: different
/// random values for every octave, by an integer offset that is exact on
/// CPU and GPU alike.
const OCTAVE_CELLS: (i32, i32) = (1619, 31337);

/// The height in meters, from the shader's first `CAMERA_OCTAVES` octaves.
pub fn h(x: f32, z: f32) -> f32 {
    height(x, z, CAMERA_OCTAVES)
}

/// The most the octaves `CAMERA_OCTAVES..MAX_OCTAVES` can add to or take
/// from `h`, in meters. Octave `i` adds `AMPLITUDE × 0.5^i × n_i / (1 +
/// |d_i|²)` with `|n_i| ≤ 1` (value noise between lattice values in
/// `[-1, 1]`) and the damping at most 1, and an octave never changes the
/// ones before it; so the leftover is at most `AMPLITUDE × Σ 0.5^i` over
/// the octaves left out: 4.4 m.
pub fn fine_bound() -> f32 {
    (CAMERA_OCTAVES..MAX_OCTAVES)
        .map(|i| AMPLITUDE * LACUNARITY.powi(-(i as i32)))
        .sum()
}

/// The fbm: `(height in meters, ∂h/∂x, ∂h/∂z)` from `octaves` octaves.
///
/// Octave `k` adds `0.5^k · n_k(p_k) · damp_k`, where `p_k = 2^k R^k p +
/// SHIFT` (frequency doubled and rotated each octave; `n_k` reads its own
/// cells of the lattice) and `damp_k = 1 /
/// (1 + |d_k|²)`, with `d_k` the gradient of the undamped sum of octaves
/// `0..=k`: smooth where the terrain is steep, rough where it is flat, as
/// erosion leaves it. Because amplitude × frequency is 1 for every octave,
/// `d_k` is the sum of the octaves' noise gradients rotated back into the
/// first octave's frame, `Σ (R^i)ᵀ ∇n_i`.
///
/// The derivative is exact. Dropping the damping's own derivative (treating
/// `damp_k` as constant) is cheaper but wrong here: the fine octaves'
/// curvature makes `∇damp_k` as large as the rest, and the normals came
/// out flat and speckled (app-mvp.md, Step notes, step 2). The exact one
/// needs the noise's second derivatives: `∇damp_k = -2 damp_k² D_k d_k`,
/// with `D_k = Σ 2^i (R^i)ᵀ H_i R^i` the Jacobian of `d_k` (`H_i` the
/// Hessian of octave `i`'s noise).
///
/// Source: https://iquilezles.org/articles/fbm/
/// (Quilez, "fbm": octaves, lacunarity, gain and rotation between octaves.)
/// Source: https://iquilezles.org/articles/morenoise/
/// (Quilez, "Value noise derivatives": damping octaves by the accumulated
/// derivative for an eroded look.)
// The application needs only the height (the camera); this is the CPU
// reference of the shader's gradient, which the tests use.
#[cfg_attr(not(test), allow(dead_code))]
pub fn fbm(x: f32, z: f32, octaves: u32) -> (f32, f32, f32) {
    let mut q = (x * SCALE, z * SCALE); // 2^k R^k p
    let mut sum = 0.0f32; // the damped fbm
    let mut gain = 1.0f32; // octave amplitude, 0.5^k
    let mut freq = 1.0f32; // octave frequency, 2^k
    let mut d = (0.0f32, 0.0f32); // gradient of the undamped fbm, frame 0
    let mut dd = (0.0f32, 0.0f32, 0.0f32); // its Jacobian (xx, xy, yy)
    let mut g = (0.0f32, 0.0f32); // gradient of the damped fbm, frame 0
    let mut rot = (1.0f32, 0.0f32); // (cos, sin) of k·φ
    for k in 0..octaves as i32 {
        let n = value_noise_d2(q.0 + SHIFT.0, q.1 + SHIFT.1, octave_cells(k));
        let (c, s) = rot;
        // The octave's gradient in frame 0: (R^k)ᵀ ∇n. (Its frequency 2^k
        // cancels its amplitude 0.5^k.)
        let gx = c * n.dx + s * n.dy;
        let gy = c * n.dy - s * n.dx;
        d = (d.0 + gx, d.1 + gy);
        let damp = 1.0 / (1.0 + (d.0 * d.0 + d.1 * d.1));
        sum += gain * n.v * damp;
        // D += 2^k (R^k)ᵀ H R^k.
        dd = (
            dd.0 + freq * (n.dxx * c * c + 2.0 * n.dxy * c * s + n.dyy * s * s),
            dd.1 + freq * (n.dxy * (c * c - s * s) + (n.dyy - n.dxx) * c * s),
            dd.2 + freq * (n.dxx * s * s - 2.0 * n.dxy * c * s + n.dyy * c * c),
        );
        // ∇(gain·n·damp) = (R^k)ᵀ∇n · damp + gain·n·∇damp.
        let k = -2.0 * damp * damp * gain * n.v;
        g = (
            g.0 + gx * damp + k * (dd.0 * d.0 + dd.1 * d.1),
            g.1 + gy * damp + k * (dd.1 * d.0 + dd.2 * d.1),
        );
        gain *= 1.0 / LACUNARITY;
        freq *= LACUNARITY;
        // Next octave: q ← 2·R·q.
        q = (
            LACUNARITY * (ROT.0 * q.0 - ROT.1 * q.1),
            LACUNARITY * (ROT.1 * q.0 + ROT.0 * q.1),
        );
        rot = (c * ROT.0 - s * ROT.1, s * ROT.0 + c * ROT.1);
    }
    let slope = AMPLITUDE * SCALE;
    (BASE + AMPLITUDE * sum, slope * g.0, slope * g.1)
}

/// The fbm's height alone, in meters: `fbm(x, z, octaves).0` without the
/// second derivatives, for the camera (and `terrain_height`, its WGSL
/// twin, for the march). The same operations in the same order as `fbm`,
/// so the two agree to the bit.
pub fn height(x: f32, z: f32, octaves: u32) -> f32 {
    let mut q = (x * SCALE, z * SCALE);
    let mut sum = 0.0f32;
    let mut gain = 1.0f32;
    let mut d = (0.0f32, 0.0f32);
    let mut rot = (1.0f32, 0.0f32);
    for k in 0..octaves as i32 {
        let n = value_noise_d2(q.0 + SHIFT.0, q.1 + SHIFT.1, octave_cells(k));
        let (c, s) = rot;
        let gx = c * n.dx + s * n.dy;
        let gy = c * n.dy - s * n.dx;
        d = (d.0 + gx, d.1 + gy);
        let damp = 1.0 / (1.0 + (d.0 * d.0 + d.1 * d.1));
        sum += gain * n.v * damp;
        gain *= 1.0 / LACUNARITY;
        q = (
            LACUNARITY * (ROT.0 * q.0 - ROT.1 * q.1),
            LACUNARITY * (ROT.1 * q.0 + ROT.0 * q.1),
        );
        rot = (c * ROT.0 - s * ROT.1, s * ROT.0 + c * ROT.1);
    }
    BASE + AMPLITUDE * sum
}

/// Value noise and its first and second derivatives (the second only for
/// `fbm`).
#[derive(Clone, Copy, Debug)]
#[cfg_attr(not(test), allow(dead_code))]
pub struct Noise {
    pub v: f32,
    pub dx: f32,
    pub dy: f32,
    pub dxx: f32,
    pub dxy: f32,
    pub dyy: f32,
}

/// Value noise with its analytic derivatives, `n` in `[-1, 1]`, reading
/// the lattice shifted by `cells`. Random values on the integer lattice, blended across each cell by the quintic
/// `6t⁵ - 15t⁴ + 10t³`, whose first and second derivatives vanish at the
/// cell's edges: the gradient is continuous (no creases along lattice
/// lines) and the Hessian is too.
///
/// Source: https://iquilezles.org/articles/morenoise/
/// (Quilez, "Value noise derivatives": the noise and its derivative as a
/// bilinear polynomial in the blend weights.)
/// Source: https://doi.org/10.1145/566654.566636
/// (Perlin, "Improving Noise", SIGGRAPH 2002: the quintic blend.)
pub fn value_noise_d2(x: f32, y: f32, cells: (i32, i32)) -> Noise {
    let (fx, fy) = (x.floor(), y.floor());
    let (ix, iy) = (
        (fx as i32).wrapping_add(cells.0),
        (fy as i32).wrapping_add(cells.1),
    );
    let (tx, ty) = (x - fx, y - fy);
    let (ux, dux, ddux) = quintic(tx);
    let (uy, duy, dduy) = quintic(ty);
    let a = lattice(ix, iy);
    let b = lattice(ix.wrapping_add(1), iy);
    let c = lattice(ix, iy.wrapping_add(1));
    let e = lattice(ix.wrapping_add(1), iy.wrapping_add(1));
    let k1 = b - a;
    let k2 = c - a;
    let k3 = a - b - c + e;
    Noise {
        v: a + k1 * ux + k2 * uy + k3 * ux * uy,
        dx: dux * (k1 + k3 * uy),
        dy: duy * (k2 + k3 * ux),
        dxx: ddux * (k1 + k3 * uy),
        dxy: k3 * dux * duy,
        dyy: dduy * (k2 + k3 * ux),
    }
}

/// Octave `k`'s lattice offset.
fn octave_cells(k: i32) -> (i32, i32) {
    (
        k.wrapping_mul(OCTAVE_CELLS.0),
        k.wrapping_mul(OCTAVE_CELLS.1),
    )
}

/// `(u, u', u'')` at `t` for `u(t) = 6t⁵ - 15t⁴ + 10t³`.
fn quintic(t: f32) -> (f32, f32, f32) {
    let u = t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
    let du = 30.0 * t * t * (t * (t - 2.0) + 1.0);
    let ddu = 60.0 * t * ((2.0 * t - 3.0) * t + 1.0);
    (u, du, ddu)
}

/// The random value at a lattice point, in `[-1, 1)`: the top 24 bits of
/// an integer hash, exact in `f32` on CPU and GPU alike (a `sin`-based
/// hash would not be).
fn lattice(ix: i32, iy: i32) -> f32 {
    let h = pcg(pcg(iy as u32).wrapping_add(ix as u32));
    (h >> 8) as f32 * (1.0 / 8_388_608.0) - 1.0
}

/// An interval `[lo, hi]` of `f64`, for `upper_bound`.
#[derive(Clone, Copy, Debug)]
struct Iv {
    lo: f64,
    hi: f64,
}

impl Iv {
    fn new(a: f64, b: f64) -> Self {
        Self {
            lo: a.min(b),
            hi: a.max(b),
        }
    }
    fn union(self, o: Self) -> Self {
        Self {
            lo: self.lo.min(o.lo),
            hi: self.hi.max(o.hi),
        }
    }
    fn add(self, o: Self) -> Self {
        Self {
            lo: self.lo + o.lo,
            hi: self.hi + o.hi,
        }
    }
    fn scale(self, k: f64) -> Self {
        Self::new(self.lo * k, self.hi * k)
    }
    fn mul(self, o: Self) -> Self {
        let p = [
            self.lo * o.lo,
            self.lo * o.hi,
            self.hi * o.lo,
            self.hi * o.hi,
        ];
        Self {
            lo: p.iter().copied().fold(f64::INFINITY, f64::min),
            hi: p.iter().copied().fold(f64::NEG_INFINITY, f64::max),
        }
    }
    /// The range of `x²` over the interval.
    fn sq(self) -> Self {
        let (a, b) = (self.lo * self.lo, self.hi * self.hi);
        if self.lo <= 0.0 && self.hi >= 0.0 {
            Self {
                lo: 0.0,
                hi: a.max(b),
            }
        } else {
            Self::new(a, b)
        }
    }
}

/// The quintic blend and its derivative in `f64`.
fn quintic64(t: f64) -> (f64, f64) {
    (
        t * t * t * (t * (t * 6.0 - 15.0) + 10.0),
        30.0 * t * t * (t * (t - 2.0) + 1.0),
    )
}

/// The most cells of one octave's lattice, per axis, that `noise_ranges`
/// looks at; a box wider than this gets the noise's full ranges.
const BOUND_MAX_CELLS: i64 = 4;

/// The ranges of value noise and of its two partial derivatives over the
/// lattice-coordinate box `[x0, x1] × [y0, y1]` reading cells shifted by
/// `cells`: `(n, ∂n/∂x, ∂n/∂y)`, each enclosing every value in the box.
///
/// Exact for `n` in each cell: `n` is bilinear in the blend weights
/// `(u(tx), u(ty))` and `u` is monotone, so over a sub-rectangle of a cell
/// its extremes are at the sub-rectangle's corners. The derivative
/// `u'(tx)·(k1 + k3·u(ty))` is a product of two ranges (`u'` peaks at
/// `t = ½`).
fn noise_ranges(x0: f64, x1: f64, y0: f64, y1: f64, cells: (i32, i32)) -> (Iv, Iv, Iv) {
    let (cx0, cx1) = (x0.floor() as i64, x1.floor() as i64);
    let (cy0, cy1) = (y0.floor() as i64, y1.floor() as i64);
    if cx1 - cx0 >= BOUND_MAX_CELLS || cy1 - cy0 >= BOUND_MAX_CELLS {
        // |n| ≤ 1; |∂n| ≤ max u' × max |k1 + k3 u| = 1.875 × 2.
        let d = Iv {
            lo: -3.75,
            hi: 3.75,
        };
        return (Iv { lo: -1.0, hi: 1.0 }, d, d);
    }
    let du_range = |t0: f64, t1: f64| {
        let (a, b) = (quintic64(t0).1, quintic64(t1).1);
        let hi = if t0 <= 0.5 && t1 >= 0.5 {
            1.875
        } else {
            a.max(b)
        };
        Iv { lo: a.min(b), hi }
    };
    let mut out: Option<(Iv, Iv, Iv)> = None;
    for cy in cy0..=cy1 {
        let ty0 = (y0 - cy as f64).clamp(0.0, 1.0);
        let ty1 = (y1 - cy as f64).clamp(0.0, 1.0);
        let (uy0, uy1) = (quintic64(ty0).0, quintic64(ty1).0);
        let duy = du_range(ty0, ty1);
        for cx in cx0..=cx1 {
            let tx0 = (x0 - cx as f64).clamp(0.0, 1.0);
            let tx1 = (x1 - cx as f64).clamp(0.0, 1.0);
            let (ux0, ux1) = (quintic64(tx0).0, quintic64(tx1).0);
            let dux = du_range(tx0, tx1);
            let ix = (cx as i32).wrapping_add(cells.0);
            let iy = (cy as i32).wrapping_add(cells.1);
            let a = f64::from(lattice(ix, iy));
            let b = f64::from(lattice(ix.wrapping_add(1), iy));
            let c = f64::from(lattice(ix, iy.wrapping_add(1)));
            let e = f64::from(lattice(ix.wrapping_add(1), iy.wrapping_add(1)));
            let (k1, k2, k3) = (b - a, c - a, a - b - c + e);
            let n = |ux: f64, uy: f64| a + k1 * ux + k2 * uy + k3 * ux * uy;
            let nv = Iv::new(n(ux0, uy0), n(ux1, uy0)).union(Iv::new(n(ux0, uy1), n(ux1, uy1)));
            let lx = Iv::new(k1 + k3 * uy0, k1 + k3 * uy1);
            let ly = Iv::new(k2 + k3 * ux0, k2 + k3 * ux1);
            let r = (nv, dux.mul(lx), duy.mul(ly));
            out = Some(match out {
                None => r,
                Some(o) => (o.0.union(r.0), o.1.union(r.1), o.2.union(r.2)),
            });
        }
    }
    out.expect("at least one cell")
}

/// An upper bound, in meters, on the height the march can meet anywhere in
/// the world box `[x0, x1] × [z0, z1]`, at any level of detail with at
/// least `full_octaves` full octaves (`lod_octaves` in scene.wgsl is at
/// least that within `FAR`; the caller works it out from the resolution).
///
/// Interval arithmetic over `height`'s operations (Snyder 1992): for each
/// octave the box's range in its lattice coordinates, the noise's and its
/// gradient's ranges there (`noise_ranges`), the accumulated gradient `d`'s
/// range, hence the damping's (`1/(1 + |d|²)`, between the extremes of
/// `|d|²`), hence the term's. Octaves `full_octaves..MAX_OCTAVES` may be
/// faded in by any fraction in `[0, 1]`, so they add at most
/// `max(hi, 0)`. Includes a margin for the GPU's fast-math rounding (the
/// CPU-reference tolerance, doubled).
///
/// Source: https://doi.org/10.1145/142920.134024
/// (Snyder, "Interval Analysis for Computer Graphics", SIGGRAPH 1992.)
pub fn upper_bound(x0: f32, x1: f32, z0: f32, z1: f32, full_octaves: u32) -> f32 {
    let (x0, x1, z0, z1) = (f64::from(x0), f64::from(x1), f64::from(z0), f64::from(z1));
    let (rc, rs) = (f64::from(ROT.0), f64::from(ROT.1));
    let shift = (f64::from(SHIFT.0), f64::from(SHIFT.1));
    // m = 2^k R^k · SCALE, as a 2×2 matrix [[m00, m01], [m10, m11]].
    let s0 = f64::from(SCALE);
    let mut m = [[s0, 0.0], [0.0, s0]];
    let (mut c, mut s) = (1.0f64, 0.0f64);
    let mut d = (Iv { lo: 0.0, hi: 0.0 }, Iv { lo: 0.0, hi: 0.0 });
    let mut gain = 1.0f64;
    let mut sum = 0.0f64;
    for k in 0..MAX_OCTAVES as i32 {
        // The box's corners in octave k's lattice coordinates.
        let corners = [(x0, z0), (x1, z0), (x0, z1), (x1, z1)];
        let (mut qx0, mut qx1, mut qy0, mut qy1) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
        for (x, z) in corners {
            let qx = m[0][0] * x + m[0][1] * z + shift.0;
            let qy = m[1][0] * x + m[1][1] * z + shift.1;
            qx0 = qx0.min(qx);
            qx1 = qx1.max(qx);
            qy0 = qy0.min(qy);
            qy1 = qy1.max(qy);
        }
        // Pad for the shader's f32 rounding of its coordinates.
        let pad = 1e-3 + 1e-6 * qx0.abs().max(qx1.abs()).max(qy0.abs()).max(qy1.abs());
        let (n, nx, ny) = noise_ranges(qx0 - pad, qx1 + pad, qy0 - pad, qy1 + pad, octave_cells(k));
        // The octave's gradient in frame 0: (c·nx + s·ny, c·ny − s·nx).
        let gx = nx.scale(c).add(ny.scale(s));
        let gy = ny.scale(c).add(nx.scale(-s));
        d = (d.0.add(gx), d.1.add(gy));
        let r2 = d.0.sq().add(d.1.sq());
        let damp = Iv {
            lo: 1.0 / (1.0 + r2.hi),
            hi: 1.0 / (1.0 + r2.lo),
        };
        let term = n.mul(damp).scale(gain);
        sum += if (k as u32) < full_octaves {
            term.hi
        } else {
            term.hi.max(0.0)
        };
        gain *= 0.5;
        // Next octave: m ← 2·R·m; rotation (c, s) ← (c, s)·R.
        m = [
            [
                2.0 * (rc * m[0][0] - rs * m[1][0]),
                2.0 * (rc * m[0][1] - rs * m[1][1]),
            ],
            [
                2.0 * (rs * m[0][0] + rc * m[1][0]),
                2.0 * (rs * m[0][1] + rc * m[1][1]),
            ],
        ];
        (c, s) = (c * rc - s * rs, s * rc + c * rs);
    }
    let r = x0.abs().max(x1.abs()).hypot(z0.abs().max(z1.abs()));
    let margin = 2e-3 + 4e-6 * r;
    (f64::from(BASE) + f64::from(AMPLITUDE) * sum + margin) as f32
}

/// The PCG hash: one step of a linear congruential generator followed by
/// PCG's output permutation. Two dimensions by nesting, `pcg(x + pcg(y))`.
///
/// Source: https://jcgt.org/published/0009/03/02/
/// (Jarzynski and Olano, "Hash Functions for GPU Rendering", JCGT 2020.)
fn pcg(v: u32) -> u32 {
    let state = v.wrapping_mul(747_796_405).wrapping_add(2_891_336_453);
    let word = ((state >> ((state >> 28) + 4)) ^ state).wrapping_mul(277_803_737);
    (word >> 22) ^ word
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gpu::Gpu;

    /// Central differences of `f` at `(x, y)` with step `e`.
    fn central(f: impl Fn(f32, f32) -> f32, x: f32, y: f32, e: f32) -> (f32, f32) {
        (
            (f(x + e, y) - f(x - e, y)) / (2.0 * e),
            (f(x, y + e) - f(x, y - e)) / (2.0 * e),
        )
    }

    #[test]
    fn value_noise_derivatives_match_finite_differences() {
        let e = 4e-3f32;
        let close = |a: f32, b: f32| (a - b).abs() < 0.02 + 0.02 * b.abs();
        for i in 0..400 {
            // Inside cells, not on their edges: the third derivative jumps
            // across an edge, which a difference across it would see.
            let x = (i % 20) as f32 - 10.0 + 0.1 + 0.8 * ((i * 7 % 13) as f32 / 13.0);
            let y = (i / 20) as f32 + 0.1 + 0.8 * ((i * 5 % 11) as f32 / 11.0);
            let n = value_noise_d2(x, y, (0, 0));
            let (fx, fy) = central(|x, y| value_noise_d2(x, y, (0, 0)).v, x, y, e);
            assert!(close(n.dx, fx) && close(n.dy, fy), "{x} {y}");
            let (fxx, fxy) = central(|x, y| value_noise_d2(x, y, (0, 0)).dx, x, y, e);
            let (_, fyy) = central(|x, y| value_noise_d2(x, y, (0, 0)).dy, x, y, e);
            assert!(close(n.dxx, fxx), "{x} {y}: {} vs {fxx}", n.dxx);
            assert!(close(n.dxy, fxy), "{x} {y}: {} vs {fxy}", n.dxy);
            assert!(close(n.dyy, fyy), "{x} {y}: {} vs {fyy}", n.dyy);
        }
    }

    #[test]
    fn value_noise_stays_in_range_and_is_continuous_across_cells() {
        for i in 0..1000 {
            let x = (i as f32) * 0.173 - 80.0;
            assert!((-1.0..=1.0).contains(&value_noise_d2(x, x * 0.61, (0, 0)).v));
        }
        // Across a lattice line, neither the value nor the slope jumps.
        let a = value_noise_d2(2.0 - 1e-5, 0.4, (0, 0));
        let b = value_noise_d2(2.0, 0.4, (0, 0));
        assert!((a.v - b.v).abs() < 1e-3 && (a.dx - b.dx).abs() < 1e-2);
    }

    #[test]
    fn height_is_fbm_without_derivatives() {
        for i in 0..500 {
            let (x, z) = (i as f32 * 91.7 - 20_000.0, i as f32 * -53.1 + 7_000.0);
            for octaves in [1, CAMERA_OCTAVES, MAX_OCTAVES] {
                assert_eq!(height(x, z, octaves), fbm(x, z, octaves).0);
            }
        }
    }

    /// The fbm's gradient is the exact derivative of its height, damping
    /// included.
    #[test]
    fn fbm_gradient_matches_finite_differences() {
        let mut worst = 0.0f32;
        for i in 0..2000 {
            // Near the origin, where f32 resolves the 2 cm difference step
            // (far out, the rounding of the octaves' coordinates, not the
            // gradient, would dominate a difference that small), and over
            // more than the finest octave's 3.9 m cells.
            let x = i as f32 * 0.0731 - 70.0;
            let z = (i as f32 * 0.21).sin() * 60.0;
            let (_, gx, gz) = fbm(x, z, MAX_OCTAVES);
            let (fx, fz) = central(|x, z| fbm(x, z, MAX_OCTAVES).0, x, z, 0.02);
            worst = worst.max((gx - fx).abs().max((gz - fz).abs()));
        }
        assert!(worst < 0.02, "gradient off by {worst}");
    }

    #[test]
    fn fine_octaves_are_bounded() {
        // The bound of the doc comment, against what is measured.
        assert!((fine_bound() - 4.395).abs() < 1e-2);
        let mut worst = 0.0f32;
        for i in 0..4000 {
            let x = (i as f32) * 37.3 - 60_000.0;
            let z = (i as f32 * 0.37).sin() * 20_000.0;
            worst = worst.max((height(x, z, MAX_OCTAVES) - h(x, z)).abs());
        }
        assert!(worst <= fine_bound(), "{worst} > {}", fine_bound());
    }

    /// The terrain's slope `|∇h|` with the shader's full octaves, sampled
    /// every 12 m over 3.6 km × 3.6 km: the march's step (`STEP_FACTOR` in
    /// scene.wgsl, safe while `|∇h| ≤ √(1/STEP_FACTOR² - 1)`)
    /// depends on it. Pins the 99th percentile and the maximum, which
    /// app-mvp.md's Step notes quote.
    #[test]
    fn slopes_are_as_documented() {
        let mut slopes = Vec::new();
        for i in 0..300 {
            for j in 0..300 {
                let (_, gx, gz) = fbm(
                    i as f32 * 11.9 + 1234.0,
                    j as f32 * 11.9 - 777.0,
                    MAX_OCTAVES,
                );
                slopes.push(gx.hypot(gz));
            }
        }
        slopes.sort_by(f32::total_cmp);
        let at = |q: f64| slopes[((slopes.len() - 1) as f64 * q) as usize];
        println!(
            "slope |∇h|: p50 {:.2}, p99 {:.2}, p99.9 {:.2}, max {:.2}",
            at(0.5),
            at(0.99),
            at(0.999),
            at(1.0)
        );
        // STEP_FACTOR (0.35) is safe up to |∇h| = √(1/0.35² - 1) = 2.68.
        let safe = (1.0 / (STEP_FACTOR * STEP_FACTOR) - 1.0).sqrt();
        assert!((safe - 2.68).abs() < 5e-3, "update the comments: {safe}");
        assert!(at(0.99) < safe, "p99 slope {}", at(0.99));
        assert!(at(1.0) < 7.0, "max slope {}", at(1.0));
    }

    /// `upper_bound` holds over boxes from 4 m to 2 km wide, at every level
    /// of detail the march can use within `FAR` (5 to 11 octaves; a
    /// fractional count lies between two whole ones), on a 17 × 17 grid of
    /// samples per box; prints how far above the highest sample it is.
    #[test]
    fn upper_bound_holds() {
        let mut seed = 0x9e37_79b9u32;
        let mut rnd = || {
            seed = pcg(seed);
            seed as f32 / u32::MAX as f32
        };
        for size in [4.0f32, 16.0, 64.0, 256.0, 1024.0, 2048.0] {
            let mut slack = Vec::new();
            for _ in 0..200 {
                let x0 = (rnd() - 0.5) * 50_000.0;
                let z0 = (rnd() - 0.5) * 50_000.0;
                let ub = upper_bound(x0, x0 + size, z0, z0 + size, 5);
                let mut top = f32::MIN;
                for i in 0..17 {
                    for j in 0..17 {
                        let x = x0 + size * i as f32 / 16.0;
                        let z = z0 + size * j as f32 / 16.0;
                        for oct in 5..=MAX_OCTAVES {
                            let y = height(x, z, oct);
                            assert!(y <= ub, "{size} m box at ({x0}, {z0}): {y} > {ub}");
                            top = top.max(y);
                        }
                    }
                }
                slack.push(ub - top);
            }
            slack.sort_by(f32::total_cmp);
            let at = |q: f64| slack[((slack.len() - 1) as f64 * q) as usize];
            println!(
                "upper bound over {size} m boxes: above the highest sample by p10 {:.1}, \
                 p50 {:.1}, p90 {:.1} m",
                at(0.1),
                at(0.5),
                at(0.9)
            );
        }
    }

    /// The compute shader that evaluates terrain.wgsl at given points with
    /// `CAMERA_OCTAVES` octaves: `terrain_height`, and `terrain_fbm`'s
    /// height and gradient.
    fn reference_shader() -> String {
        format!(
            "{}\n\
             @group(0) @binding(0) var<storage, read> points: array<vec2<f32>>;\n\
             @group(0) @binding(1) var<storage, read_write> out: array<vec4<f32>>;\n\
             @compute @workgroup_size(64)\n\
             fn main(@builtin(global_invocation_id) id: vec3<u32>) {{\n\
                 if (id.x < arrayLength(&points)) {{\n\
                     let p = points[id.x];\n\
                     out[id.x] = vec4<f32>(terrain_height(p, {n}.0), terrain_fbm(p, {n}.0));\n\
                 }}\n\
             }}\n",
            include_str!("../shaders/terrain.wgsl"),
            n = CAMERA_OCTAVES
        )
    }

    /// Runs `reference_shader` on the GPU at `points`: per point,
    /// `(height, fbm height, ∂h/∂x, ∂h/∂z)`.
    fn gpu_terrain(points: &[[f32; 2]]) -> Vec<[f32; 4]> {
        use wgpu::util::DeviceExt;
        let gpu = pollster::block_on(Gpu::new(Gpu::instance(), None))
            .expect("this test needs a GPU (the owner's Mac has one)");
        let device = &gpu.device;
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("terrain reference"),
            source: wgpu::ShaderSource::Wgsl(reference_shader().into()),
        });
        let input = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("points"),
            contents: bytemuck::cast_slice(points),
            usage: wgpu::BufferUsages::STORAGE,
        });
        let size = (points.len() * 16) as u64;
        let output = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("terrain"),
            size,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });
        let readback = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("terrain readback"),
            size,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("terrain reference"),
            layout: None,
            module: &module,
            entry_point: Some("main"),
            compilation_options: Default::default(),
            cache: None,
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("terrain reference"),
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: input.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: output.as_entire_binding(),
                },
            ],
        });
        let mut encoder = device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_compute_pass(&Default::default());
            pass.set_pipeline(&pipeline);
            pass.set_bind_group(0, &bind_group, &[]);
            pass.dispatch_workgroups((points.len() as u32).div_ceil(64), 1, 1);
        }
        encoder.copy_buffer_to_buffer(&output, 0, &readback, 0, size);
        gpu.queue.submit([encoder.finish()]);
        let slice = readback.slice(..);
        slice.map_async(wgpu::MapMode::Read, |r| r.expect("map the readback"));
        device
            .poll(wgpu::PollType::wait_indefinitely())
            .expect("wait for the GPU");
        let mapped = slice.get_mapped_range().expect("read the readback");
        bytemuck::cast_slice(&mapped).to_vec()
    }

    /// The CPU reference of the shader terrain (app-mvp.md, Validation):
    /// `h` and `fbm` against the WGSL functions, same octaves, at 1,000
    /// points over the 50 km flight disc, near and far from the origin.
    ///
    /// Tolerance: Validation's `1e-3 m + 2e-6 · r` (owner, 2026-12-13; a
    /// flat 1e-3 m does not hold everywhere: app-mvp.md,
    /// Step notes, step 2). Metal compiles shaders with fast math (wgpu
    /// does not turn it off), whose division and fused multiply-adds round
    /// differently from IEEE `f32` on the CPU; and the octaves' lattice
    /// coordinates grow with the distance `r` from the origin: octave `k`'s
    /// is about `r · SCALE · 2^k`, one rounding of it is `2^-23` of that, and
    /// it moves the octave's term by up to `0.5^k · AMPLITUDE · |∇n|` per
    /// unit (`|∇n| ≤ 3.75` for this noise): `1.7e-7 · r` meters for every
    /// octave, whatever `k`, so `1.5e-6 · r` for nine. Hence
    /// `1e-3 m + 2e-6 · r`: 1 mm at the origin, 10 cm at 50 km, against
    /// `camera::CLEARANCE` (30 m). The CPU's own `f32` height is no more
    /// exact than that out there.
    #[test]
    fn terrain_matches_the_shader() {
        let tolerance = |r: f32| 1e-3 + 2e-6 * r;
        let points: Vec<[f32; 2]> = (0..1000)
            .map(|i| {
                // A spiral out to 50 km: every distance from the origin
                // the MVP supports, every direction.
                let r = 50_000.0 * ((i as f32 + 0.5) / 1000.0).sqrt();
                let a = i as f32 * 2.399_963; // the golden angle
                [r * a.cos(), r * a.sin()]
            })
            .collect();
        let gpu = gpu_terrain(&points);
        let (mut worst_h, mut worst_ratio, mut worst_g) = (0.0f32, 0.0f32, 0.0f32);
        for (p, g) in points.iter().zip(&gpu) {
            let r = p[0].hypot(p[1]);
            let cpu = fbm(p[0], p[1], CAMERA_OCTAVES);
            let dh = (h(p[0], p[1]) - g[0]).abs().max((cpu.0 - g[1]).abs());
            worst_h = worst_h.max(dh);
            worst_ratio = worst_ratio.max(dh / tolerance(r));
            assert!(dh <= tolerance(r), "|Δh| = {dh} m at {p:?} (r = {r:.0} m)");
            // The gradient, for shading only: within 1% of the slope, plus
            // the same rounding of the coordinates through the Hessian
            // terms, which weigh the fine octaves more (2e-7 per meter
            // from the origin: 0.01 at 50 km).
            let dg = (cpu.1 - g[2]).abs().max((cpu.2 - g[3]).abs());
            worst_g = worst_g.max(dg);
            let tol_g = 1e-3 + 0.01 * cpu.1.hypot(cpu.2) + 2e-7 * r;
            assert!(dg <= tol_g, "|Δ∇h| = {dg} at {p:?}");
        }
        println!(
            "CPU vs GPU terrain at 1000 points: max |Δh| {worst_h:.2e} m \
             ({:.0}% of the tolerance at worst), max |Δ∇h| {worst_g:.2e}",
            100.0 * worst_ratio
        );
    }

    /// The march's step factor, read from scene.wgsl so the slope test
    /// above checks the shader's own value.
    const STEP_FACTOR: f32 = 0.35;

    #[test]
    fn step_factor_matches_the_shader() {
        let module = wgpu::naga::front::wgsl::parse_str(crate::scene::SCENE_WGSL)
            .expect("the scene shader parses");
        let (_, c) = module
            .constants
            .iter()
            .find(|(_, c)| c.name.as_deref() == Some("STEP_FACTOR"))
            .expect("scene.wgsl has const STEP_FACTOR");
        match module.global_expressions[c.init] {
            wgpu::naga::Expression::Literal(wgpu::naga::Literal::F32(v)) => {
                assert_eq!(v, STEP_FACTOR)
            }
            ref e => panic!("STEP_FACTOR is not an f32 literal: {e:?}"),
        }
    }

    /// The constants the WGSL terrain and this port share.
    #[test]
    fn wgsl_constants_match() {
        let module = wgpu::naga::front::wgsl::parse_str(include_str!("../shaders/terrain.wgsl"))
            .expect("terrain.wgsl parses");
        let value = |name: &str| -> f32 {
            let (_, c) = module
                .constants
                .iter()
                .find(|(_, c)| c.name.as_deref() == Some(name))
                .unwrap_or_else(|| panic!("terrain.wgsl has no const {name}"));
            match module.global_expressions[c.init] {
                wgpu::naga::Expression::Literal(wgpu::naga::Literal::F32(v)) => v,
                ref e => panic!("{name} is not an f32 literal: {e:?}"),
            }
        };
        assert_eq!(value("TERRAIN_SCALE"), SCALE);
        assert_eq!(value("TERRAIN_AMPLITUDE"), AMPLITUDE);
        assert_eq!(value("TERRAIN_BASE"), BASE);
        assert_eq!(value("TERRAIN_MAX_OCTAVES"), MAX_OCTAVES as f32);
        assert_eq!(value("TERRAIN_LACUNARITY"), LACUNARITY);
    }
}
