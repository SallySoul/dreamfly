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
/// Source: quilez2019fbm https://iquilezles.org/articles/fbm/
/// (Quilez, "fbm": octaves, lacunarity, gain and rotation between octaves.)
/// Source: quilez2008value https://iquilezles.org/articles/morenoise/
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

/// `height` with the slope damping as a switch, for the octaves figure
/// (`figures.rs`; report-figures.md §3.1): with `damped`, the same
/// operations in the same order as `height`, so the two agree to the bit
/// (`figures::tests::octaves_damped_profiles_are_the_height_function`);
/// without, every octave's `damp` is
/// 1, the plain fbm the damping changes. `height` stays as it is: its
/// agreement with the shader is tested on it, not on this twin.
pub fn profile_height(x: f32, z: f32, octaves: u32, damped: bool) -> f32 {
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
        let damp = if damped {
            1.0 / (1.0 + (d.0 * d.0 + d.1 * d.1))
        } else {
            1.0
        };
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
/// Source: quilez2008value https://iquilezles.org/articles/morenoise/
/// (Quilez, "Value noise derivatives": the noise and its derivative as a
/// bilinear polynomial in the blend weights.)
/// Source: perlin2002improving https://doi.org/10.1145/566654.566636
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

/// The lattice repeats every `LATTICE_SIZE` cells: the shader reads it from
/// a texture this wide and high (`lattice_corners` in terrain.wgsl, one
/// gather per cell; `LATTICE_SIZE` there). A power of two, so wrapping is a
/// mask and the gather's coordinates are exact. Octave `k` repeats every
/// `LATTICE_SIZE × 4 km / 2^k` (1 km for the finest). `ROT` is rational,
/// so the sum is periodic too, but only over about 3 × 10⁶ km; fine detail
/// recurs on 1–20 km scales, modulated by the coarse octaves
/// (cheaper-lattice.md, Design, "Periodicity").
pub const LATTICE_SIZE: u32 = 256;

/// The lattice texture's values, row by row: texel `(x, y)` is the
/// lattice value at `(x, y)`, so the shader's texture and `lattice` agree
/// exactly (`f32`, 24 bits of the hash: no rounding on upload).
pub fn lattice_texels() -> Vec<f32> {
    (0..LATTICE_SIZE as i32)
        .flat_map(|y| (0..LATTICE_SIZE as i32).map(move |x| lattice(x, y)))
        .collect()
}

/// Bind group layout 1 of every pipeline that evaluates the terrain: the
/// lattice texture and its sampler (repeat, nearest; `R32Float` is not
/// filterable without a device feature, and the gather does not filter).
pub fn lattice_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    let visibility = wgpu::ShaderStages::FRAGMENT | wgpu::ShaderStages::COMPUTE;
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("lattice bind group layout"),
        entries: &[
            wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: false },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 1,
                visibility,
                ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::NonFiltering),
                count: None,
            },
        ],
    })
}

/// The lattice texture, uploaded once, and its bind group for
/// `lattice_layout`.
pub fn lattice_bind_group(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    layout: &wgpu::BindGroupLayout,
) -> wgpu::BindGroup {
    use wgpu::util::DeviceExt;
    let texture = device.create_texture_with_data(
        queue,
        &wgpu::TextureDescriptor {
            label: Some("lattice"),
            size: wgpu::Extent3d {
                width: LATTICE_SIZE,
                height: LATTICE_SIZE,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::R32Float,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        },
        wgpu::util::TextureDataOrder::LayerMajor,
        bytemuck::cast_slice(&lattice_texels()),
    );
    let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("lattice sampler (repeat, nearest)"),
        address_mode_u: wgpu::AddressMode::Repeat,
        address_mode_v: wgpu::AddressMode::Repeat,
        ..Default::default()
    });
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("lattice"),
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(
                    &texture.create_view(&Default::default()),
                ),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::Sampler(&sampler),
            },
        ],
    })
}

/// A compute pipeline over the terrain, for the GPU tests and
/// `compute::scene_compute`: bind group 0
/// holds bindings of the given types at 0, 1, ...; bind group 1 is the
/// lattice; `constants` are the shader's pipeline-overridable constants.
/// Returns the pipeline, group 0's layout and group 1's bind group.
pub(crate) fn terrain_compute_pipeline(
    gpu: &crate::gpu::Gpu,
    module: &wgpu::ShaderModule,
    entry_point: &str,
    bindings: &[wgpu::BindingType],
    constants: &[(&str, f64)],
) -> (
    wgpu::ComputePipeline,
    wgpu::BindGroupLayout,
    wgpu::BindGroup,
) {
    let device = &gpu.device;
    let entries: Vec<_> = bindings
        .iter()
        .enumerate()
        .map(|(i, &ty)| wgpu::BindGroupLayoutEntry {
            binding: i as u32,
            visibility: wgpu::ShaderStages::COMPUTE,
            ty,
            count: None,
        })
        .collect();
    let layout0 = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("terrain test buffers"),
        entries: &entries,
    });
    let layout1 = lattice_layout(device);
    let lattice = lattice_bind_group(device, &gpu.queue, &layout1);
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some(entry_point),
        bind_group_layouts: &[Some(&layout0), Some(&layout1)],
        immediate_size: 0,
    });
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some(entry_point),
        layout: Some(&pipeline_layout),
        module,
        entry_point: Some(entry_point),
        compilation_options: wgpu::PipelineCompilationOptions {
            constants,
            ..Default::default()
        },
        cache: None,
    });
    (pipeline, layout0, lattice)
}

/// A buffer binding of type `ty`, for `terrain_compute_pipeline`.
pub(crate) fn buffer_binding(ty: wgpu::BufferBindingType) -> wgpu::BindingType {
    wgpu::BindingType::Buffer {
        ty,
        has_dynamic_offset: false,
        min_binding_size: None,
    }
}

/// The random value at a lattice point, in `[-1, 1)`: the top 24 bits of
/// an integer hash of the point wrapped to `LATTICE_SIZE`, exact in `f32`
/// (a `sin`-based hash would not be). The shader reads the same values
/// from the lattice texture, which `lattice_texels` fills with this.
fn lattice(ix: i32, iy: i32) -> f32 {
    let mask = LATTICE_SIZE - 1;
    let h = pcg(pcg(iy as u32 & mask).wrapping_add(ix as u32 & mask));
    (h >> 8) as f32 * (1.0 / 8_388_608.0) - 1.0
}

/// The PCG hash: one step of a linear congruential generator followed by
/// PCG's output permutation. Two dimensions by nesting, `pcg(x + pcg(y))`.
///
/// Source: https://jcgt.org/published/0009/03/02/
/// (Jarzynski and Olano, "Hash Functions for GPU Rendering", JCGT 2020. No
/// `dreamfly.bib` key yet: `bibtool` cannot add it, sally_workflow issue 30.)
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
        let (pipeline, layout0, lattice) = terrain_compute_pipeline(
            &gpu,
            &module,
            "main",
            &[
                buffer_binding(wgpu::BufferBindingType::Storage { read_only: true }),
                buffer_binding(wgpu::BufferBindingType::Storage { read_only: false }),
            ],
            &[],
        );
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("terrain reference"),
            layout: &layout0,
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
            pass.set_bind_group(1, &lattice, &[]);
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
        let (_, c) = module
            .constants
            .iter()
            .find(|(_, c)| c.name.as_deref() == Some("LATTICE_SIZE"))
            .expect("terrain.wgsl has const LATTICE_SIZE");
        match module.global_expressions[c.init] {
            wgpu::naga::Expression::Literal(wgpu::naga::Literal::U32(v)) => {
                assert_eq!(v, LATTICE_SIZE)
            }
            ref e => panic!("LATTICE_SIZE is not a u32 literal: {e:?}"),
        }
        assert!(LATTICE_SIZE.is_power_of_two());
    }
}
